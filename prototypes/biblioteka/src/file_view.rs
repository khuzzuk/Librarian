use crate::{
    Library, changes,
    file_jobs::{self, Job},
    materials::Number,
    record,
};
use anyhow::{Context, Result, ensure};
use eframe::egui;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

struct MergeDraft {
    records: [Value; 2],
    keep: usize,
    choices: BTreeMap<String, usize>,
}

fn display_title(data: &Value) -> &str {
    ["title", "caseName", "nameOfAct", "subject", "key"]
        .iter()
        .find_map(|k| data[*k].as_str().filter(|v| !v.is_empty()))
        .unwrap_or("Brak tytułu")
}

fn field_value(value: &Value) -> String {
    match value {
        Value::Null => "—".into(),
        Value::String(s) if s.is_empty() => "—".into(),
        Value::String(s) => s.clone(),
        Value::Array(values) => values
            .iter()
            .map(|v| {
                if let Some(role) = v["creatorType"].as_str() {
                    let name = v["name"].as_str().map(str::to_owned).unwrap_or_else(|| {
                        format!(
                            "{} {}",
                            v["firstName"].as_str().unwrap_or(""),
                            v["lastName"].as_str().unwrap_or("")
                        )
                        .trim()
                        .to_owned()
                    });
                    let role = record::schema()["locales"]["pl-PL"]["creatorTypes"][role]
                        .as_str()
                        .unwrap_or(role);
                    format!("{role} — {name}")
                } else {
                    v.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(", "),
        value => value.to_string(),
    }
}

impl MergeDraft {
    fn read(path: &Path, ids: (String, String)) -> Result<Self> {
        ensure!(ids.0 != ids.1, "Wybierz dwa różne opisy.");
        let db = changes::database(path)?;
        let tx = db.unchecked_transaction()?;
        let records = [changes::data(&tx, &ids.0)?, changes::data(&tx, &ids.1)?];
        tx.commit()?;
        let mut choices = BTreeMap::new();
        for doc in &records {
            for key in doc
                .as_object()
                .context("Nieprawidłowy opis Zotero.")?
                .keys()
            {
                if matches!(
                    key.as_str(),
                    "itemType"
                        | "key"
                        | "version"
                        | "dateAdded"
                        | "dateModified"
                        | "deleted"
                        | "collections"
                        | "tags"
                        | "relations"
                        | "archiveLocation"
                        | "parentItem"
                        | "inPublications"
                ) {
                    continue;
                }
                if records[0][key] != records[1][key] {
                    choices.insert(key.clone(), 0);
                }
            }
        }
        Ok(Self {
            records,
            keep: 0,
            choices,
        })
    }

    fn choose_identity(&mut self, keep: usize) {
        if self.keep != keep {
            self.keep = keep;
            self.choices.values_mut().for_each(|side| *side = keep);
        }
    }

    fn supported(&self, key: &str) -> bool {
        if key == "creators" {
            return true;
        }
        let kind = &self.records[self.keep]["itemType"];
        let schema = record::schema();
        schema["itemTypes"]
            .as_array()
            .and_then(|types| types.iter().find(|ty| ty["itemType"] == *kind))
            .and_then(|ty| ty["fields"].as_array())
            .is_none_or(|fields| fields.iter().any(|f| f["field"] == key))
    }

    fn prepare(&self, lib: &Library) -> Result<Job> {
        let kept = &self.records[self.keep];
        let mut selected = kept.clone();
        let data = selected
            .as_object_mut()
            .context("Nieprawidłowa zawartość opisu.")?;
        for (key, side) in &self.choices {
            if self.supported(key) {
                match self.records[*side].get(key) {
                    Some(value) => {
                        data.insert(key.clone(), value.clone());
                    }
                    None => {
                        data.remove(key);
                    }
                }
            }
        }
        if let Some(Number::Valid(n)) = lib
            .materials
            .numbers
            .get(kept["key"].as_str().context("Brak klucza opisu.")?)
        {
            let number = crate::materials::catalog_number(
                selected["archiveLocation"].as_str().unwrap_or(""),
                selected["abstractNote"].as_str().unwrap_or(""),
            );
            if number != Number::Valid(*n)
                || changes::catalog_field(kept["itemType"].as_str().unwrap_or_default())
                    == Some("abstractNote")
            {
                let source = *self.choices.get("abstractNote").unwrap_or(&self.keep);
                changes::set_catalog_number(&mut selected, *n, &self.records[source])?;
            }
        }
        file_jobs::merge(lib, kept, &self.records[1 - self.keep], selected)
    }

    fn fields(&mut self, ui: &mut egui::Ui) {
        ui.label("Który opis ma zachować swój klucz Zotero i numer katalogowy?");
        let mut keep = self.keep;
        for (i, d) in self.records.iter().enumerate() {
            ui.radio_value(
                &mut keep,
                i,
                format!("{} · {}", display_title(d), d["key"].as_str().unwrap_or("")),
            );
        }
        self.choose_identity(keep);
        let fields = self
            .choices
            .keys()
            .filter(|k| self.supported(k))
            .cloned()
            .collect::<Vec<_>>();
        ui.separator();
        for key in fields {
            let label = if key == "creators" {
                "Twórcy"
            } else {
                record::schema()["locales"]["pl-PL"]["fields"][&key]
                    .as_str()
                    .unwrap_or(&key)
            };
            ui.strong(label);
            ui.columns(2, |cols| {
                for (i, col) in cols.iter_mut().enumerate() {
                    col.radio_value(
                        self.choices.get_mut(&key).unwrap(),
                        i,
                        field_value(&self.records[i][&key]),
                    );
                }
            });
        }
    }
}

enum Request {
    Merge((String, String)),
    Undo(String),
    Purge(Vec<String>),
}

struct Preview {
    request: Request,
    ready: Vec<Job>,
    unavailable: Vec<(String, String)>,
    renamed: Vec<String>,
}

impl Preview {
    fn purge(lib: &Library, ids: &[String]) -> Self {
        let mut ready = Vec::new();
        let mut unavailable = Vec::new();
        for id in ids.iter().collect::<BTreeSet<_>>() {
            match file_jobs::purge(lib, id) {
                Ok(job) => ready.push(job),
                Err(e) => unavailable.push((id.clone(), format!("{e:#}"))),
            }
        }
        Self {
            request: Request::Purge(ids.into()),
            ready,
            unavailable,
            renamed: vec![],
        }
    }
    fn undo(lib: &Library, removed: &str) -> Result<Self> {
        let job = file_jobs::undo(lib, removed)?;
        let db = changes::database(&lib.path)?;
        let saved: String = db.query_row(
            "SELECT body FROM merge_backup WHERE removed=?",
            [removed],
            |r| r.get(0),
        )?;
        let original: Job = serde_json::from_str(&saved)?;
        let mut renamed = vec![];
        for movement in &job.moves {
            if let Some(old) = original.moves.iter().find(|m| m.to == movement.from)
                && old.from != movement.to
            {
                renamed.push(format!(
                    "Dawna nazwa jest zajęta: {}. Proponowana ścieżka: {}",
                    old.from.display(),
                    movement.to.display()
                ));
            }
        }
        Ok(Self {
            request: Request::Undo(removed.into()),
            ready: vec![job],
            unavailable: vec![],
            renamed,
        })
    }
    fn counts(&self) -> (usize, usize, usize, usize) {
        let remote = self
            .ready
            .iter()
            .filter(|job| job.before[0]["version"].as_i64().unwrap_or(0) > 0)
            .count();
        let dirs = self
            .ready
            .iter()
            .flat_map(|job| &job.moves)
            .filter(|m| m.from.is_dir())
            .count();
        let entries = self.ready.iter().map(|job| job.moves.len()).sum::<usize>();
        (self.ready.len(), remote, entries - dirs, dirs)
    }
    fn display(&self, ui: &mut egui::Ui) {
        match &self.request {
            Request::Purge(_) => {
                let (local, remote, files, dirs) = self.counts();
                ui.strong("Trwałe usunięcie publikacji");
                ui.label(format!("Opisy usuwane z kosza lokalnego: {local}. Z kosza Zotero po synchronizacji: {remote}."));
                ui.label(format!(
                    "Materiały do przeniesienia do bin: {files} plików i {dirs} katalogów."
                ));
                ui.label("Numery katalogowe pozostaną zarezerwowane.");
                ui.collapsing("Publikacje i materiały", |ui| self.paths(ui));
            }
            Request::Merge(_) => {
                let job = &self.ready[0];
                ui.label(format!(
                    "Zachowany opis: {} · {}",
                    display_title(&job.after[0]),
                    job.after[0]["key"].as_str().unwrap_or("")
                ));
                ui.label(format!(
                    "Do kosza: {} · {}",
                    display_title(&job.before[1]),
                    job.before[1]["key"].as_str().unwrap_or("")
                ));
                ui.label(format!(
                    "Tagi: {}. Kolekcje: {}.",
                    job.after[0]["tags"].as_array().map_or(0, Vec::len),
                    job.after[0]["collections"].as_array().map_or(0, Vec::len)
                ));
                self.paths(ui);
            }
            Request::Undo(_) => {
                ui.label("Przywrócić oba opisy i ich materiały do stanu sprzed scalenia?");
                for warning in &self.renamed {
                    ui.strong(warning);
                }
                self.paths(ui);
            }
        }
        for (id, why) in &self.unavailable {
            ui.label(format!("Pominięta pozycja {id} — {why}"));
        }
    }
    fn paths(&self, ui: &mut egui::Ui) {
        for job in &self.ready {
            ui.label(display_title(&job.before[0]));
            for m in &job.moves {
                ui.label(format!("{} → {}", m.from.display(), m.to.display()));
            }
        }
    }
}

enum Dialog {
    Merge(MergeDraft),
    Preview(Preview),
    Result {
        messages: Vec<String>,
        retry: Option<Request>,
    },
}

#[derive(Default)]
pub struct FileView {
    dialog: Option<Dialog>,
    pending: Option<Vec<i64>>,
    pending_error: Option<String>,
}

impl FileView {
    pub fn invalidate(&mut self) {
        self.pending = None;
        self.pending_error = None;
    }
    pub fn prepare_merge(&mut self, lib: &Library, ids: (String, String)) {
        self.dialog = Some(match MergeDraft::read(&lib.path, ids.clone()) {
            Ok(draft) => Dialog::Merge(draft),
            Err(e) => Dialog::Result {
                messages: vec![format!("{e:#}")],
                retry: Some(Request::Merge(ids)),
            },
        });
    }
    pub fn prepare_purge(&mut self, lib: &Library, ids: &[String]) {
        if !ids.is_empty() {
            self.dialog = Some(Dialog::Preview(Preview::purge(lib, ids)));
        }
    }
    pub fn prepare_undo(&mut self, lib: &Library, id: &str) {
        self.dialog = Some(match Preview::undo(lib, id) {
            Ok(p) => Dialog::Preview(p),
            Err(e) => Dialog::Result {
                messages: vec![format!("Nie można przygotować cofnięcia: {e:#}")],
                retry: Some(Request::Undo(id.into())),
            },
        });
    }
    fn begin(&mut self, lib: &Library, request: Request) {
        match request {
            Request::Merge(ids) => self.prepare_merge(lib, ids),
            Request::Undo(id) => self.prepare_undo(lib, &id),
            Request::Purge(ids) => self.prepare_purge(lib, &ids),
        }
    }
    fn apply(&mut self, path: &Path, preview: Preview) -> bool {
        let mut messages = vec![];
        let mut skipped: Vec<_> = preview
            .unavailable
            .into_iter()
            .map(|(id, why)| {
                messages.push(format!("{id} — {why}"));
                id
            })
            .collect();
        let mut scheduled = false;
        let mut complete = 0;
        for job in &preview.ready {
            let title = display_title(&job.before[0]);
            match file_jobs::schedule(path, job) {
                Ok(number) => {
                    scheduled = true;
                    match file_jobs::finish(path, number) {
                        Ok(()) => complete += 1,
                        Err(e) => messages.push(format!("{title} — oczekuje na ponowienie: {e:#}")),
                    }
                }
                Err(e) => {
                    messages.push(format!("{title} — {e:#}"));
                    if let Some(id) = job.before[0]["key"].as_str() {
                        skipped.push(id.to_owned());
                    }
                }
            }
        }
        if messages.is_empty() {
            self.dialog = None;
        } else {
            messages.insert(0, format!("Zakończone operacje: {complete}."));
            let retry = if skipped.is_empty() {
                None
            } else {
                Some(match preview.request {
                    Request::Purge(_) => Request::Purge(skipped),
                    request => request,
                })
            };
            self.dialog = Some(Dialog::Result { messages, retry });
        }
        self.invalidate();
        scheduled
    }

    pub fn retry_toolbar(&mut self, ui: &mut egui::Ui, lib: &Library) -> bool {
        if self.pending.is_none() && self.pending_error.is_none() {
            match changes::database(&lib.path).and_then(|db| file_jobs::pending(&db)) {
                Ok(ids) => self.pending = Some(ids),
                Err(e) => self.pending_error = Some(format!("{e:#}")),
            }
        }
        if let Some(error) = &self.pending_error {
            ui.label(error);
            if ui.button("Ponów odczyt operacji").clicked() {
                self.invalidate();
            }
        }
        let Some(ids) = self.pending.as_ref() else {
            return false;
        };
        if ids.is_empty()
            || !ui
                .button(format!("Ponów operacje na materiałach ({})", ids.len()))
                .clicked()
        {
            return false;
        }
        let mut errors = vec![];
        let mut changed = false;
        for &id in ids {
            match file_jobs::finish(&lib.path, id) {
                Ok(()) => changed = true,
                Err(e) => errors.push(format!("Operacja {id} — {e:#}")),
            }
        }
        if !errors.is_empty() {
            self.dialog = Some(Dialog::Result {
                messages: errors,
                retry: None,
            });
        }
        self.invalidate();
        changed
    }

    pub fn form_open(&self) -> bool {
        self.dialog.is_some()
    }
    pub fn show(&mut self, ui: &mut egui::Ui, lib: &Library) -> bool {
        let Some(mut dialog) = self.dialog.take() else {
            return false;
        };
        let mut open = true;
        let mut confirm = false;
        let mut cancel = false;
        crate::catalog::form(ui, "Operacje na publikacjach", &mut open, |ui| {
            match &mut dialog {
                Dialog::Merge(draft) => {
                    draft.fields(ui);
                    confirm = ui.button("Podgląd scalenia").clicked();
                }
                Dialog::Preview(p) => {
                    p.display(ui);
                    let label = match &p.request {
                        Request::Purge(_) => "Usuń trwale",
                        Request::Merge(_) => "Scal opisy",
                        Request::Undo(_) if !p.renamed.is_empty() => {
                            "Akceptuję nowe nazwy i cofam scalenie"
                        }
                        Request::Undo(_) => "Cofnij scalenie",
                    };
                    confirm = ui
                        .add_enabled(!p.ready.is_empty(), egui::Button::new(label))
                        .clicked();
                }
                Dialog::Result { messages, retry } => {
                    for text in messages {
                        ui.label(text.as_str());
                    }
                    if retry.is_some() {
                        confirm = ui.button("Przygotuj ponownie").clicked();
                    }
                }
            }
            cancel = ui
                .button(if matches!(dialog, Dialog::Result { .. }) {
                    "Zamknij"
                } else {
                    "Anuluj"
                })
                .clicked();
        });
        if cancel || !open {
            return false;
        }
        if !confirm {
            self.dialog = Some(dialog);
            return false;
        }
        match dialog {
            Dialog::Merge(draft) => {
                let ids = (
                    draft.records[0]["key"].as_str().unwrap_or("").into(),
                    draft.records[1]["key"].as_str().unwrap_or("").into(),
                );
                self.dialog = Some(match draft.prepare(lib) {
                    Ok(job) => Dialog::Preview(Preview {
                        request: Request::Merge(ids),
                        ready: vec![job],
                        unavailable: vec![],
                        renamed: vec![],
                    }),
                    Err(e) => Dialog::Result {
                        messages: vec![format!("{e:#}")],
                        retry: Some(Request::Merge(ids)),
                    },
                });
            }
            Dialog::Preview(preview) => return self.apply(&lib.path, preview),
            Dialog::Result {
                retry: Some(request),
                ..
            } => self.begin(lib, request),
            Dialog::Result { .. } => {}
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;

    fn fixture(trashed: bool) -> Result<(tempfile::TempDir, Library)> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("test.db");
        let root = dir.path().join("materials");
        fs::create_dir(&root)?;
        let mut lib = Library::open(&path, false)?;
        let mut db = changes::database(&path)?;
        let tx = db.transaction()?;
        for (i, id) in ["A", "B"].iter().enumerate() {
            let number = format!("{:04}", i + 1);
            fs::write(root.join(format!("{number}.pdf")), id)?;
            let mut item = json!({"key":id,"version":3,"itemType":"book","title":format!("Tytuł {id}"),"archiveLocation":number,"dateAdded":"2025-01-01","dateModified":"2025-02-01","tags":[{"tag":id}],"creators":[],"collections":[]});
            if trashed {
                item["deleted"] = json!(1);
                tx.execute("INSERT INTO trash VALUES(?,'test')", [id])?;
            }
            record::store_data(&tx, &item)?;
        }
        tx.commit()?;
        lib.materials.configure(&path, &root)?;
        Ok((dir, Library::open(&path, false)?))
    }

    #[test]
    fn merge_chooses_identity_and_field_then_previews_undo_collision() -> Result<()> {
        let (_dir, lib) = fixture(false)?;
        let root = lib.materials.root.as_ref().unwrap();
        let mut view = FileView::default();
        view.prepare_merge(&lib, ("A".into(), "B".into()));
        let Some(Dialog::Merge(mut draft)) = view.dialog.take() else {
            panic!("brak wyboru pól")
        };
        draft.choose_identity(1);
        draft.choices.insert("title".into(), 0);
        let job = draft.prepare(&lib)?;
        assert_eq!(job.after[0]["key"], "B");
        assert_eq!(job.after[0]["title"], "Tytuł A");
        assert_eq!(job.after[0]["tags"], json!([{"tag":"B"},{"tag":"A"}]));
        assert!(file_jobs::pending(&changes::database(&lib.path)?)?.is_empty());
        assert!(root.join("0001.pdf").is_file());
        assert!(view.apply(
            &lib.path,
            Preview {
                request: Request::Merge(("A".into(), "B".into())),
                ready: vec![job],
                unavailable: vec![],
                renamed: vec![]
            }
        ));
        assert_eq!(fs::read(root.join("0002a.pdf"))?, b"A");
        fs::write(root.join("0001.pdf"), "Zajęty")?;
        let lib = Library::open(&lib.path, false)?;
        let undo = Preview::undo(&lib, "A")?;
        assert_eq!(undo.renamed.len(), 1);
        assert_eq!(undo.ready[0].moves[0].to, root.join("0001a.pdf"));
        assert!(lib.trash.contains_key("A"));
        assert!(view.apply(&lib.path, undo));
        assert_eq!(fs::read(root.join("0001.pdf"))?, "Zajęty".as_bytes());
        assert_eq!(fs::read(root.join("0001a.pdf"))?, b"A");
        let db = changes::database(&lib.path)?;
        assert_eq!(changes::data(&db, "B")?["title"], "Tytuł B");
        assert!(Library::open(&lib.path, false)?.trash.is_empty());
        Ok(())
    }

    #[test]
    fn group_purge_preserves_failed_item_and_can_resume_after_restart() -> Result<()> {
        let (_dir, lib) = fixture(true)?;
        let root = lib.materials.root.as_ref().unwrap();
        let ids = vec!["A".into(), "B".into(), "X".into(), "A".into()];
        let plan = Preview::purge(&lib, &ids);
        assert_eq!(plan.counts(), (2, 2, 2, 0));
        assert_eq!(plan.unavailable[0].0, "X");
        fs::create_dir_all(root.join("bin"))?;
        fs::write(root.join("bin/0001.pdf"), "Istniejący")?;
        let mut view = FileView::default();
        assert!(view.apply(&lib.path, plan));
        let db = changes::database(&lib.path)?;
        assert!(changes::data(&db, "A").is_ok());
        assert!(changes::data(&db, "B").is_err());
        assert_eq!(
            fs::read(root.join("bin/0001.pdf"))?,
            "Istniejący".as_bytes()
        );
        assert_eq!(fs::read(root.join("bin/0002.pdf"))?, b"B");
        fs::remove_file(root.join("bin/0001.pdf"))?;
        let pending = file_jobs::pending(&db)?;
        assert_eq!(pending.len(), 1);
        file_jobs::finish(&lib.path, pending[0])?;
        assert_eq!(fs::read(root.join("bin/0001.pdf"))?, b"A");
        assert!(file_jobs::pending(&db)?.is_empty());
        assert!(Library::open(&lib.path, false)?.trash.is_empty());
        Ok(())
    }
}
