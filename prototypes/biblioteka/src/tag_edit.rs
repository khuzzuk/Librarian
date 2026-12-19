use crate::{
    changes,
    library::{Library, Scope},
    query::fold,
};
use anyhow::{Context, Result, ensure};
use eframe::egui;
use rusqlite::{Connection, TransactionBehavior, params};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

struct Document {
    title: String,
    trashed: bool,
    names: BTreeSet<String>,
}

type Names = BTreeSet<String>;
type Pair = (String, String);
fn pair(a: &str, b: &str) -> Pair {
    (a.min(b).into(), a.max(b).into())
}

struct Index {
    docs: BTreeMap<String, Document>,
    counts: BTreeMap<String, usize>,
    groups: BTreeMap<String, Vec<String>>,
    distinct: BTreeSet<Pair>,
}
impl Index {
    fn read(db: &Connection) -> Result<Self> {
        let mut docs = BTreeMap::new();
        let mut counts = BTreeMap::new();
        let mut stmt=db.prepare("SELECT p.id,p.title,EXISTS(SELECT 1 FROM trash t WHERE t.item=p.id),
            coalesce(json_extract(z.body,'$.data.tags'),'[]') FROM publication p JOIN zotero_record z ON z.id=p.id")?;
        for row in stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, bool>(2)?,
                r.get::<_, String>(3)?,
            ))
        })? {
            let (id, title, trashed, tags) = row?;
            let values: Vec<Value> = serde_json::from_str(&tags)?;
            let names = values
                .iter()
                .filter_map(|v| v["tag"].as_str())
                .map(str::to_owned)
                .collect::<Names>();
            for name in &names {
                *counts.entry(name.clone()).or_insert(0) += 1;
            }
            docs.insert(
                id,
                Document {
                    title,
                    trashed,
                    names,
                },
            );
        }
        let mut groups = BTreeMap::<_, Vec<_>>::new();
        for name in counts.keys() {
            groups.entry(fold(name)).or_default().push(name.clone());
        }
        let distinct = db
            .prepare("SELECT a,b FROM distinct_tag")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(Self {
            docs,
            counts,
            groups,
            distinct,
        })
    }

    fn proposed(&self, names: &[String]) -> bool {
        names.iter().enumerate().any(|(i, a)| {
            names[..i]
                .iter()
                .any(|b| !self.distinct.contains(&pair(a, b)))
        })
    }
    fn proposal_count(&self) -> usize {
        self.groups
            .values()
            .filter(|names| self.proposed(names))
            .count()
    }
    fn selections(&self, ids: &Names) -> BTreeMap<&str, usize> {
        let mut result = BTreeMap::new();
        for doc in ids.iter().filter_map(|id| self.docs.get(id)) {
            for name in &doc.names {
                *result.entry(name.as_str()).or_insert(0) += 1;
            }
        }
        result
    }
    fn suggestions(&self, lib: &Library, scope: &Scope, input: &str) -> Vec<String> {
        let filter = fold(input);
        let mut matches = BTreeSet::new();
        for item in lib.rows(scope) {
            if let Some(doc) = self.docs.get(&item.id) {
                for tag in &doc.names {
                    if fold(tag).contains(&filter) {
                        matches.insert(tag.clone());
                    }
                }
            }
        }
        matches.into_iter().collect()
    }
}

#[derive(Clone)]
enum Operation {
    Add(String),
    Delete(String),
    Remove(String),
    Unify { from: Names, to: String },
}
#[derive(Clone)]
struct Plan {
    operation: Operation,
    selection: Names,
    affected: Names,
    matching_names: Vec<String>,
}
impl Plan {
    fn new(index: &Index, operation: Operation, selection: Names) -> Self {
        let target = match &operation {
            Operation::Add(t) | Operation::Remove(t) | Operation::Delete(t) => t,
            Operation::Unify { to, .. } => to,
        };
        let matching_names = index.groups.get(&fold(target)).cloned().unwrap_or_default();
        let affected = index
            .docs
            .iter()
            .filter(|(id, doc)| {
                let selected = selection.contains(*id);
                match &operation {
                    Operation::Add(tag) => selected && !doc.names.contains(tag),
                    Operation::Remove(tag) => selected && doc.names.contains(tag),
                    Operation::Delete(tag) => doc.names.contains(tag),
                    Operation::Unify { from, to } => {
                        !from.is_disjoint(&doc.names) || (selected && !doc.names.contains(to))
                    }
                }
            })
            .map(|(id, _)| id.clone())
            .collect();
        Self {
            operation,
            selection,
            affected,
            matching_names,
        }
    }

    fn commit(&self, path: &Path) -> Result<bool> {
        let mut db = changes::database(path)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let current = Index::read(&tx)?;
        ensure!(
            self.selection
                .iter()
                .all(|id| current.docs.contains_key(id)),
            "Zaznaczony opis został usunięty. Otwórz ponownie wybór tagu."
        );
        let fresh = Self::new(&current, self.operation.clone(), self.selection.clone());
        ensure!(
            self.affected == fresh.affected && self.matching_names == fresh.matching_names,
            "Lista zmienianych opisów uległa zmianie. Otwórz ponownie podsumowanie."
        );
        if let Operation::Unify { from, to } = &self.operation {
            ensure!(
                !from.contains(to)
                    && from.iter().all(|name| fold(name) == fold(to)
                        && !current.distinct.contains(&pair(name, to))),
                "Nazwy oznaczono jako różne. Sprawdź propozycję ponownie."
            );
            for (a, b) in &current.distinct {
                ensure!(
                    !(from.contains(a) && from.contains(b)),
                    "Nie można połączyć nazw oznaczonych jako celowo różne."
                );
            }
        }
        for id in &self.affected {
            let old = changes::data(&tx, id)?;
            let mut next = old.clone();
            let tags = next["tags"]
                .as_array_mut()
                .context("Nieprawidłowa lista tagów.")?;
            match &self.operation {
                Operation::Add(name) => tags.push(json!({"tag":name})),
                Operation::Remove(name) | Operation::Delete(name) => {
                    tags.retain(|v| v["tag"] != name.as_str())
                }
                Operation::Unify { from, to } => {
                    // Keep the existing target (including its Zotero tag type).
                    // With no target, rename the first source in its original slot.
                    let mut has_target = tags.iter().any(|v| v["tag"] == to.as_str());
                    tags.retain_mut(|v| {
                        if !v["tag"].as_str().is_some_and(|s| from.contains(s)) {
                            return true;
                        }
                        if has_target {
                            return false;
                        }
                        v["tag"] = json!(to);
                        has_target = true;
                        true
                    });
                    if !has_target && self.selection.contains(id) {
                        tags.push(json!({"tag":to}));
                    }
                }
            }
            if current.docs[id].trashed {
                next["deleted"] = json!(1);
            }
            changes::edit(&tx, &old, next)?;
        }
        if let Operation::Unify { from, to } = &self.operation {
            for (a, b) in &current.distinct {
                if from.contains(a) || from.contains(b) {
                    let other = if from.contains(a) { b } else { a };
                    let (left, right) = pair(to, other);
                    tx.execute("DELETE FROM distinct_tag WHERE a=? AND b=?", params![a, b])?;
                    tx.execute(
                        "INSERT OR IGNORE INTO distinct_tag VALUES(?1,?2)",
                        params![left, right],
                    )?;
                }
            }
            crate::tag_tree::Tree::merge(&tx, from, to)?;
        }
        if let Operation::Delete(tag) = &self.operation {
            tx.execute("UPDATE tag_node SET parent=(SELECT parent FROM tag_node WHERE name=?1) WHERE parent=?1", [tag])?;
            tx.execute("DELETE FROM tag_node WHERE name=?", [tag])?;
            tx.execute("DELETE FROM tag_color WHERE name=?", [tag])?;
            tx.execute("DELETE FROM distinct_tag WHERE a=?1 OR b=?1", [tag])?;
        }
        tx.commit()?;
        Ok(!self.affected.is_empty() || matches!(self.operation, Operation::Delete(_)))
    }
}

enum Mode {
    Rename(String),
    Closed,
    Add,
    Remove,
    Groups,
    Distinct,
    Variants(Vec<String>),
    Confirm(Plan),
}
enum Action {
    Cancel,
    Submit(String),
    Choose(Vec<String>),
    Existing(String),
    Prepare(Operation),
    Confirm,
    Groups,
    Distinct,
    Mark(Pair, bool),
}

pub struct TagEditor {
    pub deleted: Option<String>,
    pub renamed: Option<(String, String)>,
    focus_rename: bool,
    mode: Mode,
    ids: Names,
    input: String,
    index: Option<Index>,
    error: Option<String>,
}
impl Default for TagEditor {
    fn default() -> Self {
        Self {
            deleted: None,
            renamed: None,
            focus_rename: false,
            mode: Mode::Closed,
            ids: Names::new(),
            input: String::new(),
            index: None,
            error: None,
        }
    }
}

impl TagEditor {
    pub fn begin_delete(&mut self, lib: &Library, name: String) {
        self.begin(&[], Mode::Groups);
        self.load(lib);
        if let Some(idx) = &self.index {
            self.mode = Mode::Confirm(Plan::new(idx, Operation::Delete(name), Names::new()));
        }
    }

    pub fn begin_rename(&mut self, name: String) {
        self.begin(&[], Mode::Rename(name.clone()));
        self.input = name;
        self.focus_rename = true;
    }

    fn rename(path: &Path, old: &str, new: &str) -> Result<()> {
        ensure!(
            !new.trim().is_empty() && old != new,
            "Wpisz nową nazwę tagu."
        );
        let mut db = changes::database(path)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let index = Index::read(&tx)?;
        let exists = |name: &str| -> Result<bool> {
            Ok(index.counts.contains_key(name) || tx.query_row("SELECT EXISTS(SELECT 1 FROM tag_node WHERE name=?1 UNION ALL SELECT 1 FROM tag_color WHERE name=?1 UNION ALL SELECT 1 FROM distinct_tag WHERE a=?1 OR b=?1)",[name],|r|r.get::<_,bool>(0))?)
        };
        ensure!(exists(old)?, "Tag już nie istnieje.");
        ensure!(!exists(new)?, "Tag o tej nazwie już istnieje.");
        for (id, doc) in &index.docs {
            if !doc.names.contains(old) {
                continue;
            }
            let before = changes::data(&tx, id)?;
            let mut next = before.clone();
            for tag in next["tags"]
                .as_array_mut()
                .context("Nieprawidłowa lista tagów.")?
            {
                if tag["tag"] == old {
                    tag["tag"] = json!(new);
                }
            }
            changes::edit(&tx, &before, next)?;
        }
        tx.execute(
            "UPDATE tag_color SET name=?2 WHERE name=?1",
            params![old, new],
        )?;
        tx.execute(
            "UPDATE tag_node SET name=?2 WHERE name=?1",
            params![old, new],
        )?;
        tx.execute(
            "UPDATE tag_node SET parent=?2 WHERE parent=?1",
            params![old, new],
        )?;
        for (a, b) in index.distinct {
            if a == old || b == old {
                let (left, right) = pair(new, if a == old { &b } else { &a });
                tx.execute(
                    "UPDATE distinct_tag SET a=?3,b=?4 WHERE a=?1 AND b=?2",
                    params![a, b, left, right],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }
    pub fn invalidate(&mut self) {
        self.index = None;
        self.error = None;
    }
    fn begin(&mut self, ids: &[String], mode: Mode) {
        self.ids = ids.iter().cloned().collect();
        self.input.clear();
        self.error = None;
        self.mode = mode;
    }
    pub fn begin_add(&mut self, ids: &[String]) {
        if !ids.is_empty() {
            self.begin(ids, Mode::Add);
        }
    }
    pub fn begin_remove(&mut self, ids: &[String]) {
        if !ids.is_empty() {
            self.begin(ids, Mode::Remove);
        }
    }

    fn load(&mut self, lib: &Library) {
        if self.index.is_none() && self.error.is_none() {
            match changes::database(&lib.path).and_then(|db| {
                let tx = db.unchecked_transaction()?;
                let index = Index::read(&tx)?;
                tx.commit()?;
                Ok(index)
            }) {
                Ok(index) => self.index = Some(index),
                Err(e) => self.error = Some(format!("Nie można odczytać tagów ({e}).")),
            }
        }
    }
    pub fn toolbar(&mut self, ui: &mut egui::Ui, lib: &Library, selection: &[String]) {
        self.load(lib);
        let count = self.index.as_ref().map_or(0, Index::proposal_count);
        ui.menu_button("Tagi", |ui| {
            if selection.len() > 1 && ui.button("Dodaj tag do zaznaczonych…").clicked() {
                self.begin_add(selection);
                ui.close_menu();
            }
            if count > 0 {
                ui.label(format!("Grupy pisowni tagów: {count}"));
            }
            if ui.button("Warianty pisowni").clicked() {
                self.begin(&[], Mode::Groups);
                ui.close_menu();
            }
            if ui.button("Celowo różne nazwy").clicked() {
                self.begin(&[], Mode::Distinct);
                ui.close_menu();
            }
        });
    }

    fn handle(&mut self, action: Action, path: &Path) -> Result<bool> {
        let idx = self.index.as_ref().context("Brak aktualnej listy tagów.")?;
        match action {
            Action::Cancel => self.mode = Mode::Closed,
            Action::Submit(name) => {
                let name = name.trim();
                if name.is_empty() {
                    return Ok(false);
                }
                match idx
                    .groups
                    .get(&fold(name))
                    .map(Vec::as_slice)
                    .unwrap_or_default()
                {
                    [] => {
                        self.mode = Mode::Confirm(Plan::new(
                            idx,
                            Operation::Add(name.into()),
                            self.ids.clone(),
                        ))
                    }
                    [only] => return self.handle(Action::Existing(only.clone()), path),
                    group => self.mode = Mode::Variants(group.to_vec()),
                }
            }
            Action::Existing(name) => {
                let plan = Plan::new(idx, Operation::Add(name), self.ids.clone());
                if self.ids.len() > 1 {
                    self.mode = Mode::Confirm(plan);
                    return Ok(false);
                }
                let changed = plan.commit(path)?;
                self.mode = Mode::Closed;
                self.invalidate();
                return Ok(changed);
            }
            Action::Prepare(op) => self.mode = Mode::Confirm(Plan::new(idx, op, self.ids.clone())),
            Action::Choose(names) => self.mode = Mode::Variants(names),
            Action::Confirm => {
                if let Mode::Confirm(plan) = &self.mode {
                    let changed = plan.commit(path)?;
                    if let Operation::Delete(name) = &plan.operation {
                        self.deleted = Some(name.clone());
                    }
                    self.mode = Mode::Closed;
                    self.invalidate();
                    return Ok(changed);
                }
            }
            Action::Distinct => self.mode = Mode::Distinct,
            Action::Groups => self.mode = Mode::Groups,
            Action::Mark((a, b), mark) => {
                let (a, b) = pair(&a, &b);
                let db = changes::database(path)?;
                if mark {
                    db.execute(
                        "INSERT OR IGNORE INTO distinct_tag(a,b) VALUES(?1,?2)",
                        params![a, b],
                    )?;
                } else {
                    db.execute(
                        "DELETE FROM distinct_tag WHERE a=?1 AND b=?2",
                        params![a, b],
                    )?;
                }
                self.mode = if mark { Mode::Groups } else { Mode::Distinct };
                self.invalidate();
            }
        }
        Ok(false)
    }

    pub fn form_open(&self) -> bool {
        !matches!(self.mode, Mode::Closed)
    }
    pub fn show(&mut self, ui: &mut egui::Ui, lib: &Library, scope: &Scope) -> bool {
        if let Mode::Rename(old) = &self.mode {
            let mut open = true;
            let mut save = false;
            crate::catalog::form(ui, "Edytuj tag", &mut open, |ui| {
                ui.label(format!("Nazwa tagu „{old}” w całej bibliotece"));
                let id = ui.make_persistent_id("rename-tag-input");
                if std::mem::take(&mut self.focus_rename) {
                    use egui::text::{CCursor, CCursorRange};
                    ui.memory_mut(|m| m.request_focus(id));
                    let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
                    state.cursor.set_char_range(Some(CCursorRange::two(
                        CCursor::new(0),
                        CCursor::new(self.input.chars().count()),
                    )));
                    state.store(ui.ctx(), id);
                }
                let field = ui.add(egui::TextEdit::singleline(&mut self.input).id(id));
                let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let valid = !self.input.trim().is_empty() && self.input.trim() != old;
                save = ui
                    .add_enabled(valid, crate::catalog::confirm_button("Zapisz nazwę"))
                    .clicked()
                    || (valid && enter);
                if field.changed() {
                    self.error = None;
                }
                if let Some(e) = &self.error {
                    ui.label(e);
                }
            });
            if !open {
                self.mode = Mode::Closed;
            } else if save {
                let new = self.input.trim();
                match Self::rename(&lib.path, old, new) {
                    Ok(()) => {
                        self.renamed = Some((old.clone(), new.into()));
                        self.mode = Mode::Closed;
                        self.invalidate();
                        return true;
                    }
                    Err(e) => self.error = Some(e.to_string()),
                }
            }
            return false;
        }
        if matches!(self.mode, Mode::Closed) {
            return false;
        }
        self.load(lib);
        let mut open = true;
        let mut action = None;
        let title = match self.mode {
            Mode::Add => "Dodaj tag",
            Mode::Remove => "Usuń tag z zaznaczonych publikacji",
            Mode::Groups | Mode::Variants(_) => "Warianty pisowni tagów",
            Mode::Distinct => "Celowo różne nazwy",
            Mode::Confirm(_) => "Potwierdzenie zmiany tagów",
            Mode::Closed | Mode::Rename(_) => unreachable!(),
        };
        crate::catalog::form(ui, title, &mut open, |ui| {
            if let Some(error) = &self.error {
                ui.colored_label(egui::Color32::DARK_RED, error);
                if ui.button("Zamknij").clicked() {
                    action = Some(Action::Cancel);
                }
                return;
            }
            let Some(idx) = &self.index else {
                return;
            };
            match &self.mode {
                Mode::Add => {
                    let response =
                        ui.add(egui::TextEdit::singleline(&mut self.input).hint_text("Nazwa tagu"));
                    if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
                        || ui
                            .add_enabled(!self.input.trim().is_empty(), egui::Button::new("Dodaj"))
                            .clicked()
                    {
                        action = Some(Action::Submit(self.input.clone()));
                    }
                    for name in idx.suggestions(lib, scope, &self.input) {
                        if crate::catalog::nav_item(ui, false, &name) {
                            action = Some(Action::Submit(name));
                        }
                    }
                }
                Mode::Remove => {
                    let selected = idx.selections(&self.ids);
                    if selected.is_empty() {
                        ui.label("Zaznaczone opisy nie mają tagów.");
                    }
                    for (name, n) in selected {
                        if crate::catalog::nav_item(
                            ui,
                            false,
                            &format!("{name} ({n} z {})", self.ids.len()),
                        ) {
                            action = Some(Action::Prepare(Operation::Remove(name.into())));
                        }
                    }
                }
                Mode::Groups => {
                    let mut any = false;
                    for names in idx.groups.values().filter(|names| idx.proposed(names)) {
                        any = true;
                        let label = names
                            .iter()
                            .map(|n| format!("{} ({})", n, idx.counts[n]))
                            .collect::<Vec<_>>()
                            .join("  ·  ");
                        if crate::catalog::nav_item(ui, false, &label) {
                            action = Some(Action::Choose(names.clone()));
                        }
                    }
                    if !any {
                        ui.label("Brak wariantów do przejrzenia.");
                    }
                    if ui.button("Celowo różne nazwy").clicked() {
                        action = Some(Action::Distinct);
                    }
                }
                Mode::Distinct => {
                    if idx.distinct.is_empty() {
                        ui.label("Brak oznaczonych par.");
                    }
                    for (a, b) in &idx.distinct {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(format!("{a}  ·  {b}"));
                            if ui.button("Cofnij oznaczenie").clicked() {
                                action = Some(Action::Mark(pair(a, b), false));
                            }
                        });
                    }
                    if ui.button("Warianty pisowni").clicked() {
                        action = Some(Action::Groups);
                    }
                }
                Mode::Variants(names) => {
                    action = variant_actions(ui, idx, names, !self.ids.is_empty())
                }
                Mode::Confirm(plan) => {
                    match &plan.operation {
                        Operation::Add(tag) => {
                            ui.label(format!(
                                "Przypisać tag „{tag}”? Liczba zmienianych opisów: {} z {}.",
                                plan.affected.len(),
                                plan.selection.len()
                            ));
                        }
                        Operation::Remove(tag) => {
                            ui.label(format!(
                                "Usunąć tag „{tag}” z {} opisów?",
                                plan.affected.len()
                            ));
                        }
                        Operation::Delete(tag) => {
                            ui.label(format!("Usunąć tag „{tag}” z całej biblioteki?"));
                            ui.label(format!(
                                "Liczba opisów z przypisanym tagiem (łącznie z koszem): {}.",
                                plan.affected.len()
                            ));
                            ui.label(
                                "Podtagi przejdą o poziom wyżej i zachowają swoje przypisania.",
                            );
                        }
                        Operation::Unify { from, to } => {
                            ui.label(format!(
                                "Zastępowane nazwy: {}",
                                from.iter().cloned().collect::<Vec<_>>().join(", ")
                            ));
                            ui.label(format!("Docelowa nazwa: {to}"));
                            ui.label(format!(
                                "Liczba zmienianych publikacji: {}",
                                plan.affected.len()
                            ));
                        }
                    }
                    ui.collapsing("Zmieniane publikacje", |ui| {
                        for id in &plan.affected {
                            if let Some(doc) = idx.docs.get(id) {
                                ui.label(format!(
                                    "{}{}",
                                    doc.title,
                                    if doc.trashed { " (w koszu)" } else { "" }
                                ));
                            }
                        }
                    });
                    if ui
                        .add_enabled(
                            !plan.affected.is_empty()
                                || matches!(
                                    plan.operation,
                                    Operation::Unify { .. } | Operation::Delete(_)
                                ),
                            crate::catalog::confirm_button("Zatwierdź"),
                        )
                        .clicked()
                    {
                        action = Some(Action::Confirm);
                    }
                }
                Mode::Closed | Mode::Rename(_) => {}
            }
            if ui.button("Anuluj").clicked() {
                action = Some(Action::Cancel);
            }
        });
        if !open || matches!(action, Some(Action::Cancel)) {
            self.mode = Mode::Closed;
            self.error = None;
            return false;
        }
        if let Some(action) = action {
            match self.handle(action, &lib.path) {
                Ok(changed) => return changed,
                Err(e) => self.error = Some(format!("{e:#}")),
            }
        }
        false
    }
}

fn variant_actions(
    ui: &mut egui::Ui,
    idx: &Index,
    names: &[String],
    assign: bool,
) -> Option<Action> {
    let mut action = None;
    let protected = names
        .iter()
        .any(|a| names.iter().any(|b| idx.distinct.contains(&pair(a, b))));
    for name in names {
        let count = idx.counts.get(name).copied().unwrap_or_default();
        if protected {
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("{name} ({count})"));
                if assign && ui.button("Przypisz ten tag").clicked() {
                    action = Some(Action::Existing(name.clone()));
                }
            });
        } else if ui
            .button(format!("Ujednolić do „{name}” ({count})"))
            .clicked()
        {
            action = Some(Action::Prepare(Operation::Unify {
                from: names.iter().filter(|n| *n != name).cloned().collect(),
                to: name.clone(),
            }));
        }
    }
    ui.separator();
    for (i, a) in names.iter().enumerate() {
        for b in &names[..i] {
            if idx.distinct.contains(&pair(a, b)) {
                continue;
            }
            ui.label(format!("{a}  ·  {b}"));
            ui.horizontal_wrapped(|ui| {
                if protected {
                    for (from, to) in [(a, b), (b, a)] {
                        if ui.button(format!("{from} → {to}")).clicked() {
                            action = Some(Action::Prepare(Operation::Unify {
                                from: Names::from([from.clone()]),
                                to: to.clone(),
                            }));
                        }
                    }
                }
                if ui.button("Celowo różne").clicked() {
                    action = Some(Action::Mark(pair(a, b), true));
                }
            });
        }
    }
    action
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn delete_tag_requires_confirmation_and_preserves_descendants() -> Result<()> {
        let (_dir, lib) = fixture()?;
        let db = changes::database(&lib.path)?;
        let before = Index::read(&db)?;
        crate::tag_tree::Tree::place(&lib.path, "Łódź", Some("Miasta"))?;
        crate::tag_tree::Tree::place(&lib.path, "Centrum", Some("Łódź"))?;
        db.execute("INSERT INTO tag_color VALUES('Łódź',2)", [])?;
        let mut editor = TagEditor::default();
        editor.begin_delete(&lib, "Łódź".into());
        let Mode::Confirm(plan) = &editor.mode else {
            panic!("Brak monitu")
        };
        assert_eq!(plan.affected.len(), before.counts["Łódź"]);
        editor.handle(Action::Cancel, &lib.path)?;
        assert_eq!(Index::read(&db)?.counts, before.counts);
        editor.begin_delete(&lib, "Łódź".into());
        assert!(editor.handle(Action::Confirm, &lib.path)?);
        let after = Library::open(&lib.path, false)?;
        assert_eq!(after.tag_tree.parent("Centrum"), Some("Miasta"));
        assert!(!after.tag_colors.contains_key("Łódź"));
        let mut expected = before.counts;
        expected.remove("Łódź");
        assert_eq!(Index::read(&db)?.counts, expected);
        editor.begin_delete(&after, "Miasta".into());
        assert!(editor.handle(Action::Confirm, &lib.path)?);
        assert_eq!(crate::tag_tree::Tree::load(&db)?.parent("Centrum"), None);
        Ok(())
    }

    #[test]
    fn rename_by_typing_and_enter_without_clicking_field() -> Result<()> {
        let (_dir, lib) = fixture()?;
        let ctx = egui::Context::default();
        let mut editor = TagEditor::default();
        editor.begin_rename("Łódź".into());
        let mut frame = |events| {
            let _ = ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default()
                        .show(ctx, |ui| editor.show(ui, &lib, &Scope::All));
                },
            );
        };
        frame(vec![]);
        frame(vec![egui::Event::Text("Miasto".into())]);
        frame(vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }]);
        assert_eq!(editor.renamed, Some(("Łódź".into(), "Miasto".into())));
        assert!(
            Index::read(&changes::database(&lib.path)?)?
                .counts
                .contains_key("Miasto")
        );
        Ok(())
    }

    #[test]
    fn rename_preserves_assignments_color_and_children() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("test.db");
        Library::open(&path, true)?;
        let db = changes::database(&path)?;
        let before = Index::read(&db)?;
        let ids: Vec<_> = before
            .docs
            .iter()
            .filter(|(_, doc)| doc.names.contains("metody"))
            .map(|(id, _)| id.clone())
            .collect();
        assert!(!ids.is_empty());
        crate::tag_tree::Tree::place(&path, "metody", Some("Nauka"))?;
        crate::tag_tree::Tree::place(&path, "Analiza", Some("metody"))?;
        db.execute("INSERT INTO tag_color VALUES('metody',2)", [])?;
        assert!(TagEditor::rename(&path, "metody", "Analiza").is_err());
        TagEditor::rename(&path, "metody", "Metodologia")?;
        let lib = Library::open(&path, false)?;
        assert_eq!(
            lib.tag_tree.path("Analiza"),
            ["Nauka", "Metodologia", "Analiza"]
        );
        assert_eq!(lib.tag_colors.get("Metodologia"), Some(&2));
        let after = Index::read(&db)?;
        assert!(!after.counts.contains_key("metody"));
        for id in ids {
            assert!(after.docs[&id].names.contains("Metodologia"));
        }
        Ok(())
    }
    fn fixture() -> Result<(tempfile::TempDir, Library)> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("test.db");
        Library::open(&path, false)?;
        let mut db = changes::database(&path)?;
        let tx = db.transaction()?;
        for (id, names, trashed) in [
            ("A", vec!["Łódź"], false),
            ("B", vec!["Lodz"], false),
            ("C", vec!["Lodz", "Łódź"], true),
            ("D", vec!["Inny"], false),
        ] {
            let tags = names
                .into_iter()
                .map(|name| json!({"tag":name}))
                .collect::<Vec<_>>();
            let mut data = json!({"key":id,"version":1,"itemType":"book","title":format!("Tytuł {id}"),"dateAdded":"2025-01-01","dateModified":"2025-02-01","tags":tags,"creators":[],"collections":[]});
            if trashed {
                data["deleted"] = json!(1);
                tx.execute("INSERT INTO trash VALUES(?,'test')", [id])?;
            }
            crate::record::store_data(&tx, &data)?;
        }
        tx.commit()?;
        let library = Library::open(&path, false)?;
        Ok((dir, library))
    }

    #[test]
    fn global_unify_confirms_once_preserves_trash_and_skips_unchanged() -> Result<()> {
        let (_dir, lib) = fixture()?;
        let db = changes::database(&lib.path)?;
        let mut editor = TagEditor::default();
        editor.begin_add(&["D".into()]);
        editor.load(&lib);
        assert_eq!(editor.index.as_ref().unwrap().counts["Łódź"], 2);
        assert_eq!(editor.index.as_ref().unwrap().counts["Lodz"], 2);
        editor.handle(Action::Submit("lodz".into()), &lib.path)?;
        assert!(matches!(editor.mode, Mode::Variants(_)));
        editor.handle(
            Action::Prepare(Operation::Unify {
                from: Names::from(["Lodz".into()]),
                to: "Łódź".into(),
            }),
            &lib.path,
        )?;
        let Mode::Confirm(plan) = &editor.mode else {
            panic!("brak podsumowania");
        };
        assert_eq!(
            plan.affected,
            Names::from(["B".into(), "C".into(), "D".into()])
        );
        assert!(editor.index.as_ref().unwrap().docs["C"].trashed);
        assert!(changes::history(&db, "C")?.is_empty());
        assert!(editor.handle(Action::Confirm, &lib.path)?);
        assert_eq!(changes::data(&db, "C")?["tags"], json!([{"tag":"Łódź"}]));
        assert_eq!(changes::data(&db, "C")?["deleted"], 1);
        assert_eq!(
            changes::data(&db, "D")?["tags"],
            json!([{"tag":"Inny"},{"tag":"Łódź"}])
        );
        assert_eq!(
            db.query_row("SELECT reason FROM trash WHERE item='C'", [], |r| r
                .get::<_, String>(0))?,
            "test"
        );
        assert_eq!(
            db.query_row("SELECT count(*) FROM outbox", [], |r| r.get::<_, i64>(0))?,
            0
        );
        assert!(changes::history(&db, "A")?.is_empty());
        editor.begin_add(&["A".into(), "B".into()]);
        editor.load(&lib);
        assert!(!editor.handle(Action::Submit("lodz".into()), &lib.path)?);
        assert_eq!(changes::history(&db, "B")?.len(), 1);
        Ok(())
    }

    #[test]
    fn marked_pair_protects_names_when_third_variant_appears() -> Result<()> {
        let (_dir, lib) = fixture()?;
        let mut editor = TagEditor::default();
        editor.load(&lib);
        editor.handle(Action::Mark(pair("Łódź", "Lodz"), true), &lib.path)?;
        editor.load(&lib);
        assert_eq!(editor.index.as_ref().unwrap().proposal_count(), 0);
        editor.begin_add(&["D".into()]);
        editor.handle(Action::Submit("Lodz".into()), &lib.path)?;
        assert!(matches!(editor.mode, Mode::Variants(_)));
        editor.handle(Action::Existing("Łódź".into()), &lib.path)?;
        let db = changes::database(&lib.path)?;
        let old = changes::data(&db, "D")?;
        let mut new = old.clone();
        new["tags"] = json!([{"tag":"LODZ"}]);
        changes::save(&lib.path, &old, new)?;
        editor.begin(&[], Mode::Groups);
        editor.load(&lib);
        let idx = editor.index.as_ref().unwrap();
        assert_eq!(idx.proposal_count(), 1);
        let bad = Plan::new(
            idx,
            Operation::Unify {
                from: Names::from(["Łódź".into(), "Lodz".into()]),
                to: "LODZ".into(),
            },
            Names::new(),
        );
        assert!(bad.commit(&lib.path).is_err());
        let yes = Plan::new(
            idx,
            Operation::Unify {
                from: Names::from(["LODZ".into()]),
                to: "Łódź".into(),
            },
            Names::new(),
        );
        assert!(yes.commit(&lib.path)?);
        editor.invalidate();
        editor.load(&lib);
        assert_eq!(editor.index.as_ref().unwrap().proposal_count(), 0);
        editor.handle(Action::Mark(pair("Łódź", "Lodz"), false), &lib.path)?;
        editor.load(&lib);
        assert_eq!(editor.index.as_ref().unwrap().proposal_count(), 1);
        Ok(())
    }

    #[test]
    fn new_name_and_remove_only_change_confirmed_selection() -> Result<()> {
        let (_dir, lib) = fixture()?;
        let mut editor = TagEditor::default();
        let ids = vec!["A".into(), "D".into()];
        editor.begin_add(&ids);
        editor.load(&lib);
        assert!(!editor.handle(Action::Submit("Inny".into()), &lib.path)?);
        let Mode::Confirm(plan) = &editor.mode else {
            panic!("Brak monitu dla istniejącego tagu")
        };
        assert_eq!(plan.affected, Names::from(["A".into()]));
        editor.handle(Action::Cancel, &lib.path)?;
        editor.begin_add(&ids);
        editor.handle(Action::Submit("mapa".into()), &lib.path)?;
        assert!(matches!(editor.mode, Mode::Confirm(_)));
        editor.handle(Action::Cancel, &lib.path)?;
        assert!(!editor.index.as_ref().unwrap().counts.contains_key("mapa"));
        editor.begin_add(&ids);
        editor.handle(Action::Submit("mapa".into()), &lib.path)?;
        assert!(editor.handle(Action::Confirm, &lib.path)?);
        editor.begin_remove(&["A".into(), "B".into(), "D".into()]);
        editor.load(&lib);
        assert_eq!(
            editor.index.as_ref().unwrap().selections(&editor.ids)["mapa"],
            2
        );
        editor.handle(Action::Prepare(Operation::Remove("mapa".into())), &lib.path)?;
        assert!(editor.handle(Action::Confirm, &lib.path)?);
        let db = changes::database(&lib.path)?;
        assert_eq!(changes::data(&db, "A")?["tags"], json!([{"tag":"Łódź"}]));
        assert_eq!(changes::data(&db, "D")?["tags"], json!([{"tag":"Inny"}]));
        assert!(changes::history(&db, "B")?.is_empty());
        Ok(())
    }
}
