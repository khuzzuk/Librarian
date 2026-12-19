use crate::library::{Library, Publication, Scope};
use crate::{catalog, changes, record};
use anyhow::{Context, Result, ensure};
use eframe::egui::{self, RichText};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

fn pl<'a>(group: &str, key: &'a str) -> &'a str {
    record::schema()["locales"]["pl-PL"][group][key]
        .as_str()
        .unwrap_or(key)
}

pub(crate) fn field_label(key: &str) -> &str {
    match key {
        "creators" => "Twórcy",
        "tags" => "Tagi",
        "deleted" => "W koszu",
        "dateAdded" => "Data dodania",
        "dateModified" => "Data zmiany",
        "collections" => "Kolekcje",
        "relations" => "Powiązania",
        "itemType" => "Typ publikacji",
        _ => pl("fields", key),
    }
}

fn item_type(data: &Value) -> Option<&'static Value> {
    let kind = data["itemType"].as_str()?;
    record::schema()["itemTypes"]
        .as_array()?
        .iter()
        .find(|t| t["itemType"] == kind)
}

pub(crate) fn title_field(data: &Value) -> &'static str {
    item_type(data).map(title_field_for_type).unwrap_or("title")
}

fn title_field_for_type(ty: &'static Value) -> &'static str {
    ty["fields"]
        .as_array()
        .and_then(|fields| fields.iter().find(|f| f["baseField"] == "title"))
        .and_then(|f| f["field"].as_str())
        .unwrap_or("title")
}

fn canonical_field_key(key: &str) -> Option<&'static str> {
    match key {
        "dateAdded" => Some("dateAdded"),
        "dateModified" => Some("dateModified"),
        other => crate::extra_fields::names().get(other).copied(),
    }
}

fn default_fields_for_type(kind: &str) -> BTreeSet<String> {
    let Some(ty) = record::schema()["itemTypes"]
        .as_array()
        .and_then(|types| types.iter().find(|t| t["itemType"] == kind))
    else {
        return BTreeSet::new();
    };
    let title = title_field_for_type(ty);
    let mut fields: BTreeSet<String> = ty["fields"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| f["field"].as_str())
        .filter(|key| *key != title && !matches!(*key, "key" | "itemType"))
        .map(str::to_owned)
        .collect();
    fields.insert("dateAdded".into());
    fields.insert("dateModified".into());
    fields
}

pub(crate) fn default_visible_fields() -> BTreeMap<String, BTreeSet<String>> {
    record::schema()["itemTypes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|ty| ty["itemType"].as_str())
        .filter(|kind| !matches!(*kind, "annotation" | "attachment" | "note"))
        .map(|kind| (kind.to_owned(), default_fields_for_type(kind)))
        .collect()
}

pub(crate) fn normalize_visible_fields(visible_fields: &mut BTreeMap<String, BTreeSet<String>>) {
    let defaults = default_visible_fields();
    visible_fields.retain(|kind, _| defaults.contains_key(kind));
    for (kind, default_set) in defaults {
        let title = record::schema()["itemTypes"]
            .as_array()
            .and_then(|types| types.iter().find(|t| t["itemType"] == kind))
            .map(title_field_for_type)
            .unwrap_or("title");
        match visible_fields.get_mut(&kind) {
            Some(fields) => {
                fields.retain(|key| {
                    key != title
                        && !matches!(key.as_str(), "key" | "itemType")
                        && canonical_field_key(key).is_some()
                });
            }
            None => {
                visible_fields.insert(kind, default_set);
            }
        }
    }
}

pub(crate) fn choose_type(ui: &mut egui::Ui, kind: &mut String) {
    let combo = egui::ComboBox::from_id_salt("bibliographic-type")
        .selected_text(if kind.is_empty() {
            "Wybierz typ"
        } else {
            pl("itemTypes", kind)
        })
        .show_ui(ui, |ui| {
            let mut types: Vec<_> = record::schema()["itemTypes"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|t| t["itemType"].as_str())
                .filter(|s| !matches!(*s, "annotation" | "attachment" | "note"))
                .collect();
            types.sort_by_cached_key(|s| pl("itemTypes", s).to_lowercase());
            for ty in types {
                ui.selectable_value(kind, ty.into(), pl("itemTypes", ty));
            }
        });
    ui.ctx().accesskit_node_builder(combo.response.id, |node| {
        node.set_label("Typ publikacji");
        node.set_value(if kind.is_empty() {
            "Wybierz typ"
        } else {
            pl("itemTypes", kind)
        });
    });
}

pub(crate) fn creator_name(person: &Value) -> String {
    if let Some(name) = person["name"].as_str() {
        return name.into();
    }
    [
        person["firstName"].as_str().unwrap_or(""),
        person["lastName"].as_str().unwrap_or(""),
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

pub(crate) fn display_value(key: &str, value: &Value) -> String {
    if value.is_null() {
        return "—".into();
    }
    match key {
        "creators" => value
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| {
                format!(
                    "{} · {}",
                    creator_name(p),
                    pl("creatorTypes", p["creatorType"].as_str().unwrap_or(""))
                )
            })
            .collect::<Vec<_>>()
            .join("\n"),
        "tags" => value
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|t| t["tag"].as_str())
            .collect::<Vec<_>>()
            .join(", "),
        "itemType" => pl("itemTypes", value.as_str().unwrap_or("")).into(),
        "deleted" => (if value == 1 { "Tak" } else { "Nie" }).into(),
        _ => value
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| value.to_string()),
    }
}

struct CreateForm {
    kind: String,
    title: String,
    number: u16,
    orphan: bool,
    collection: Option<String>,
}

struct Snapshot {
    fields: Value,
    data: Value,
    history: Vec<Value>,
}

struct Selected {
    id: String,
    snapshot: Result<Option<Snapshot>, String>,
}

impl Selected {
    fn load(lib: &Library, id: &str) -> Self {
        fn read(lib: &Library, id: &str) -> Result<Option<Snapshot>> {
            let db = changes::database(&lib.path)?;
            let data = match changes::data(&db, id) {
                Ok(value) => value,
                Err(e)
                    if matches!(
                        e.downcast_ref::<rusqlite::Error>(),
                        Some(rusqlite::Error::QueryReturnedNoRows)
                    ) =>
                {
                    return Ok(None);
                }
                Err(e) => return Err(e),
            };
            Ok(Some(Snapshot {
                fields: crate::extra_fields::view(&data),
                data,
                history: changes::history(&db, id)?,
            }))
        }
        Self {
            id: id.into(),
            snapshot: read(lib, id).map_err(|e| format!("{e:#}")),
        }
    }
}

struct FieldEdit {
    base: Value,
    field: String,
    value: Value,
    focus: bool,
}

impl FieldEdit {
    fn begin(data: &Value, field: &str) -> Self {
        let view = crate::extra_fields::view(data);
        let value = view.get(field).cloned().unwrap_or_else(|| match field {
            "creators" | "tags" => json!([]),
            _ => json!(""),
        });
        Self {
            base: data.clone(),
            focus: true,
            field: field.into(),
            value,
        }
    }

    fn result(&self) -> Result<Value> {
        if self.field == "itemType" {
            return changes::convert_type(&self.base, self.value.as_str().context("Wybierz typ.")?);
        }
        if self.field == title_field(&self.base) {
            ensure!(
                self.value.as_str().is_some_and(|s| !s.trim().is_empty()),
                "Podaj tytuł publikacji."
            );
        }
        if self.field == "tags" {
            let mut seen = BTreeSet::new();
            for entry in self.value.as_array().context("Błędna lista tagów.")? {
                let tag = entry["tag"].as_str().unwrap_or("").trim();
                ensure!(!tag.is_empty(), "Wpisz nazwę tagu lub usuń pusty wiersz.");
                ensure!(seen.insert(tag), "Ten tag jest już przypisany.");
            }
        }
        if self.field == "creators" {
            for creator in self.value.as_array().context("Błędna lista twórców.")? {
                ensure!(
                    !creator_name(creator).trim().is_empty(),
                    "Wpisz dane twórcy lub usuń pusty wiersz."
                );
            }
        }
        let mut new = crate::extra_fields::view(&self.base);
        if new.get(&self.field) == Some(&self.value)
            || (new.get(&self.field).is_none() && self.value.as_str() == Some(""))
        {
            return Ok(self.base.clone());
        }
        new[&self.field] = self.value.clone();
        Ok(crate::extra_fields::wire(new))
    }
}

struct BatchReview {
    focus_confirmation: bool,
    ids: BTreeSet<String>,
    active: String,
    label: String,
    rows: Vec<(Value, Value)>,
    unchanged: Vec<Value>,
}

impl BatchReview {
    fn prepare(
        lib: &Library,
        ids: &BTreeSet<String>,
        active: &Value,
        action: &Action,
        draft: Option<&FieldEdit>,
    ) -> Result<Self> {
        let db = changes::database(&lib.path)?;
        let label = match action {
            Action::Save { .. } => {
                let draft = draft.context("Brak edytowanego pola.")?;
                format!(
                    "{} · {}",
                    field_label(&draft.field),
                    display_value(&draft.field, &draft.value)
                )
            }
            Action::AddTag(name) => format!("Dodaj tag „{name}”"),
            Action::RemoveTag(name) => format!("Usuń tag „{name}”"),
            _ => anyhow::bail!("Nieobsługiwana zmiana grupowa."),
        };
        let mut rows = Vec::new();
        let mut unchanged = Vec::new();
        for id in ids {
            let old = changes::data(&db, id)?;
            ensure!(old["deleted"] != 1, "Opis {id} jest w koszu.");
            let new = match action {
                Action::Save { .. } => {
                    let draft = draft.unwrap();
                    if active["key"] == id.as_str() {
                        ensure!(draft.base == old, "Opis zmienił się podczas edycji.");
                    }
                    let field = if draft.field == title_field(active) {
                        title_field(&old)
                    } else {
                        &draft.field
                    };
                    let mut edit = FieldEdit::begin(&old, field);
                    edit.value = draft.value.clone();
                    edit.result()?
                }
                Action::AddTag(name) | Action::RemoveTag(name) => {
                    let mut new = old.clone();
                    if matches!(action, Action::AddTag(_)) {
                        if new["tags"].is_null() {
                            new["tags"] = json!([]);
                        }
                        let tags = new["tags"].as_array_mut().context("Błędna lista tagów.")?;
                        if !tags.iter().any(|t| t["tag"] == *name) {
                            tags.push(json!({"tag": name}));
                        }
                    } else if let Some(tags) = new["tags"].as_array_mut() {
                        tags.retain(|t| t["tag"] != *name);
                    }
                    new
                }
                _ => unreachable!(),
            };
            if new != old {
                rows.push((old, new));
            } else {
                unchanged.push(old);
            }
        }
        Ok(Self {
            ids: ids.clone(),
            focus_confirmation: true,
            active: active["key"].as_str().context("Brak klucza opisu.")?.into(),
            label,
            rows,
            unchanged,
        })
    }

    fn commit(&self, path: &std::path::Path) -> Result<()> {
        let mut db = changes::database(path)?;
        let tx = db.transaction()?;
        for old in &self.unchanged {
            let id = old["key"].as_str().context("Brak klucza opisu.")?;
            ensure!(
                changes::data(&tx, id)? == *old,
                "Zaznaczone opisy zmieniły się. Przygotuj podsumowanie ponownie."
            );
        }
        for (old, new) in &self.rows {
            changes::edit(&tx, old, new.clone())?;
        }
        Ok(tx.commit()?)
    }
}

fn isbn_actions(ui: &mut egui::Ui, isbn: &str, can_import: bool) -> bool {
    let labels = ["Pobierz opis z BN", "Szukaj w WorldCat"];
    let size = catalog::button_group_size(ui, &labels);
    egui::ScrollArea::horizontal()
        .id_salt(("isbn_actions", isbn))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let import =
                    can_import && ui.add_sized(size, egui::Button::new(labels[0])).clicked();
                if ui
                    .add_sized(size, egui::Button::new(labels[1]))
                    .on_hover_text(isbn)
                    .clicked()
                {
                    ui.ctx()
                        .open_url(egui::OpenUrl::new_tab(crate::chapters::worldcat_url(isbn)));
                }
                import
            })
            .inner
        })
        .inner
}

struct EditionPreview {
    source: crate::edition_lookup::Source,
    isbn: String,
    pending: Option<std::sync::mpsc::Receiver<Result<Vec<Value>>>>,
    records: Vec<Value>,
    message: String,
}

impl EditionPreview {
    fn start(ctx: &egui::Context, isbn: String, source: crate::edition_lookup::Source) -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        let number = isbn.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = crate::edition_lookup::fetch(&number, source);
            let _ = tx.send(result);
            ctx.request_repaint();
        });
        Self {
            source,
            isbn,
            pending: Some(rx),
            records: vec![],
            message: format!("Pobieranie opisu · {}…", source.label()),
        }
    }

    fn show(&mut self, ui: &mut egui::Ui, data: &Value) -> Option<Value> {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(Ok(rows)) => {
                    self.message = if rows.is_empty() {
                        "Brak wydania z tym ISBN.".into()
                    } else {
                        String::new()
                    };
                    self.records = rows;
                }
                Ok(Err(err)) => self.message = format!("{}: {err}", self.source.label()),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.message = "Przerwano pobieranie.".into()
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ui.label(&self.message);
                    return None;
                }
            }
            self.pending = None;
        }
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
        for (index, record) in self.records.iter().enumerate() {
            ui.label(format!(
                "{} · {} · {}",
                record["title"].as_str().unwrap_or(""),
                record["publisher"].as_str().unwrap_or(""),
                record["date"].as_str().unwrap_or("")
            ));
            let mut view = crate::extra_fields::view(data);
            let mut added = Vec::new();
            for key in [
                "title",
                "creators",
                "publisher",
                "place",
                "edition",
                "date",
                "language",
                "libraryCatalog",
                "url",
            ] {
                let old = &view[key];
                if (old.is_null()
                    || old.as_str().is_some_and(|s| s.trim().is_empty())
                    || old.as_array().is_some_and(Vec::is_empty))
                    && !record[key].is_null()
                    && !record[key].as_array().is_some_and(Vec::is_empty)
                {
                    view[key] = record[key].clone();
                    added.push(field_label(key));
                }
            }
            if added.is_empty() {
                ui.weak("Wszystkie dostępne pola są już uzupełnione.");
            } else {
                ui.label(added.join(", "));
                if ui
                    .push_id(index, |ui| ui.button("Uzupełnij puste pola"))
                    .inner
                    .clicked()
                {
                    return Some(crate::extra_fields::wire(view));
                }
            }
        }
        None
    }
}

#[derive(Default)]
pub struct Editor {
    edition_preview: Option<EditionPreview>,
    field_prefix: String,
    field_choice: Option<usize>,
    batch: Option<BatchReview>,
    tag_input: crate::tag_ui::TagInput,
    create: Option<CreateForm>,
    selected: Option<Selected>,
    field: Option<FieldEdit>,
    next_field: Option<(String, String)>,
    pub created: Option<String>,
    pub filter_tag: Option<String>,
    pub edit_tag: Option<String>,
    pub delete_tag: Option<String>,
    error: Option<String>,
}

impl Editor {
    /// Refresh the persisted snapshot after sync; an in-progress field edit keeps
    /// its own original version for the optimistic check during save.
    pub fn invalidate(&mut self) {
        self.selected = None;
    }

    pub fn begin_create(&mut self, lib: &Library, scope: &Scope, orphan: Option<u16>) {
        let number = match orphan {
            Some(n) => Ok(n),
            None => changes::database(&lib.path)
                .and_then(|db| changes::next_number(&db, &lib.materials.files)),
        };
        match number {
            Ok(number) => {
                self.error = None;
                self.create = Some(CreateForm {
                    kind: String::new(),
                    title: String::new(),
                    number,
                    orphan: orphan.is_some(),
                    collection: match scope {
                        Scope::Collection(id) if orphan.is_none() => Some(id.clone()),
                        _ => None,
                    },
                });
            }
            Err(e) => self.error = Some(format!("{e:#}")),
        }
    }

    pub fn form_open(&self) -> bool {
        self.create.is_some() || self.error.is_some()
    }
    pub fn show(&mut self, ui: &mut egui::Ui, lib: &Library) -> bool {
        if let Some(text) = &self.error {
            let mut dismiss = false;
            let mut open = true;
            crate::catalog::form(ui, "Nie udało się wykonać operacji", &mut open, |ui| {
                ui.label(text);
                dismiss = ui.button("Zamknij").clicked();
            });
            if dismiss || !open {
                self.error = None;
            }
            return false;
        }
        let Some(form) = self.create.as_mut() else {
            return false;
        };
        let mut open = true;
        let mut cancel = false;
        let mut submit = false;
        crate::catalog::form(ui, "Nowa publikacja", &mut open, |ui| {
            ui.label("Typ publikacji");
            choose_type(ui, &mut form.kind);
            let title_label = ui.label("Tytuł");
            ui.add(egui::TextEdit::singleline(&mut form.title).desired_width(330.))
                .labelled_by(title_label.id);
            let field = changes::catalog_field(&form.kind);
            let label = match field {
                Some("archiveLocation") => "Miejsce w archiwum",
                Some("abstractNote") => "Numer na początku abstraktu",
                _ => "Numer katalogowy",
            };
            ui.label(format!("{label}: {:04}", form.number));
            ui.weak(if form.orphan {
                "Numer z nazwy materiału"
            } else {
                "Numer nadany automatycznie"
            });
            ui.horizontal_wrapped(|ui| {
                let size = catalog::button_group_size(ui, &["Zapisz", "Anuluj"]);
                submit = ui
                    .add_enabled(
                        field.is_some() && !form.title.trim().is_empty(),
                        catalog::confirm_button("Zapisz").min_size(size),
                    )
                    .clicked();
                cancel = ui.add(egui::Button::new("Anuluj").min_size(size)).clicked();
            });
        });
        if !open || cancel {
            self.create = None;
            return false;
        }
        if !submit {
            return false;
        }
        match changes::create(
            &lib.path,
            &form.kind,
            &form.title,
            form.collection.as_deref(),
            form.number,
            form.orphan,
            &lib.materials.files,
        ) {
            Ok(id) => {
                self.created = Some(id);
                self.create = None;
                self.invalidate();
                true
            }
            Err(e) => {
                self.error = Some(format!("{e:#}"));
                false
            }
        }
    }

    #[cfg(test)]
    pub fn inspect(
        &mut self,
        ui: &mut egui::Ui,
        lib: &Library,
        item: &Publication,
        selection: &BTreeSet<String>,
        materials: &mut crate::material_view::MaterialView,
        visible_fields: &mut BTreeMap<String, BTreeSet<String>>,
    ) -> bool {
        self.inspect_with_client(ui, lib, item, selection, materials, visible_fields, None)
    }

    pub fn inspect_with_client(
        &mut self,
        ui: &mut egui::Ui,
        lib: &Library,
        item: &Publication,
        selection: &BTreeSet<String>,
        materials: &mut crate::material_view::MaterialView,
        visible_fields: &mut BTreeMap<String, BTreeSet<String>>,
        mut client: Option<&mut crate::client::ClientView>,
    ) -> bool {
        let read_only = client.is_some();
        let group = !read_only && selection.len() > 1 && selection.contains(&item.id);
        if self
            .batch
            .as_ref()
            .is_some_and(|p| !group || &p.ids != selection || p.active != item.id)
        {
            self.batch = None;
        }
        if let Some(plan) = &mut self.batch {
            ui.strong(&plan.label);
            ui.label(format!(
                "Czy zastosować zmianę? Liczba zmienianych opisów: {} z {}.",
                plan.rows.len(),
                plan.ids.len()
            ));
            if let Some(error) = &self.error {
                ui.colored_label(egui::Color32::DARK_RED, error);
            }
            let (confirmed, cancelled) = ui
                .horizontal_wrapped(|ui| {
                    let size = catalog::button_group_size(ui, &["Zatwierdź", "Anuluj"]);
                    let confirm = ui.add_enabled(
                        !plan.rows.is_empty(),
                        catalog::confirm_button("Zatwierdź").min_size(size),
                    );
                    if std::mem::take(&mut plan.focus_confirmation) && confirm.enabled() {
                        confirm.request_focus();
                    }
                    let repeated_enter = ui.input(|i| {
                        i.events.iter().any(|e| {
                            matches!(
                                e,
                                egui::Event::Key {
                                    key: egui::Key::Enter,
                                    pressed: true,
                                    repeat: true,
                                    ..
                                }
                            )
                        })
                    });
                    (
                        confirm.clicked() && !repeated_enter,
                        ui.add(egui::Button::new("Anuluj").min_size(size)).clicked(),
                    )
                })
                .inner;
            if confirmed {
                match plan.commit(&lib.path) {
                    Ok(()) => {
                        self.batch = None;
                        self.field = None;
                        self.tag_input = Default::default();
                        self.error = None;
                        self.invalidate();
                        return true;
                    }
                    Err(e) => self.error = Some(e.to_string()),
                }
            }
            if cancelled {
                self.batch = None;
                self.error = None;
            }
            return false;
        }
        if group {
            ui.strong(format!("Edycja zaznaczonych opisów ({})", selection.len()));
        }
        if self.selected.as_ref().is_none_or(|s| s.id != item.id) {
            self.edition_preview = None;
            if self
                .field
                .as_ref()
                .is_some_and(|edit| edit.base["key"] != item.id)
            {
                self.field = None;
            }
            self.selected = Some(Selected::load(lib, &item.id));
        }
        let current = self.selected.as_ref().unwrap();
        let snapshot = match &current.snapshot {
            Ok(Some(snapshot)) => snapshot,
            Ok(None) => {
                if let Some(client) = client.as_deref_mut() {
                    client.item_links(ui, &item.id, lib);
                }
                match catalog::details(ui, lib, item, materials) {
                    Some(catalog::TagClick::Filter(tag)) => self.filter_tag = Some(tag),
                    Some(catalog::TagClick::Edit(tag)) if !read_only => self.edit_tag = Some(tag),
                    Some(catalog::TagClick::Delete(tag)) if !read_only => {
                        self.delete_tag = Some(tag)
                    }
                    _ => {}
                }
                return false;
            }
            Err(error) => {
                if let Some(client) = client.as_deref_mut() {
                    client.item_links(ui, &item.id, lib);
                } else {
                    materials.item_links(ui, &item.id, lib);
                }
                ui.label(format!("Nie można odczytać danych edytora. {error}"));
                if ui.button("Spróbuj ponownie").clicked() {
                    self.invalidate();
                }
                return false;
            }
        };
        let data = &snapshot.data;
        let mut action = None;
        let trashed = data["deleted"] == 1;
        if let Some(reason) = lib.trash.get(&item.id) {
            ui.label(format!("Kosz · {reason}"));
        }
        let editable = !read_only && !trashed;
        let title_key = title_field(data);
        if let Some(edit) = self.field.as_mut().filter(|e| e.field == "itemType") {
            field_editor(ui, lib, edit, &mut action);
        } else if clickable(
            ui,
            RichText::new(&item.kind).color(catalog::TEAL).strong(),
            "Typ publikacji",
            editable,
        ) {
            action = Some(Action::Begin("itemType".into()));
        }
        if let Some((id, key)) = self.next_field.take()
            && id == item.id
            && editable
        {
            self.field = Some(FieldEdit::begin(data, &key));
        }
        if let Some(edit) = self.field.as_mut().filter(|e| e.field == title_key) {
            field_editor(ui, lib, edit, &mut action);
        } else if clickable(ui, catalog::heading(&item.title, 23.), "Tytuł", editable) {
            action = Some(Action::Begin(title_key.into()));
        }
        if let Some(edit) = self.field.as_mut().filter(|e| e.field == "creators") {
            field_editor(ui, lib, edit, &mut action);
        } else {
            for creator in data["creators"].as_array().into_iter().flatten() {
                let role = pl(
                    "creatorTypes",
                    creator["creatorType"].as_str().unwrap_or(""),
                );
                if clickable(
                    ui,
                    RichText::new(format!("{role} · {}", creator_name(creator))),
                    "Twórca",
                    editable,
                ) {
                    action = Some(Action::Begin("creators".into()));
                }
            }
            if editable && ui.small_button("Edytuj twórców…").clicked() {
                action = Some(Action::Begin("creators".into()));
            }
        }
        if !item.year.is_empty() {
            ui.label(RichText::new(&item.year).color(catalog::MUTED));
        }
        let tags: Vec<&str> = data["tags"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|t| t["tag"].as_str())
            .collect();
        match catalog::publication_tags(ui, tags.iter().copied(), editable, lib, |ui| {
            if editable && let Some(name) = self.tag_input.show(ui, lib, &item.id, &tags) {
                action = Some(Action::AddTag(name));
            }
        }) {
            Some(catalog::TagClick::Filter(tag)) => self.filter_tag = Some(tag),
            Some(catalog::TagClick::Edit(tag)) if !read_only => self.edit_tag = Some(tag),
            Some(catalog::TagClick::Delete(tag)) if !read_only => self.delete_tag = Some(tag),
            Some(catalog::TagClick::Remove(tag)) if editable => {
                action = Some(Action::RemoveTag(tag))
            }
            _ => {}
        }
        ui.separator();
        if self.field.as_ref().is_some_and(|e| e.field == "tags") {
            field_editor(ui, lib, self.field.as_mut().unwrap(), &mut action);
        }

        if let Some(client) = client.as_deref_mut() {
            client.item_links(ui, &item.id, lib);
        } else {
            materials.item_links(ui, &item.id, lib);
        }
        ui.strong("Metadane");
        let kind = data["itemType"].as_str().unwrap_or("");
        let mut fields = ordered_fields(&snapshot.fields, title_key, visible_fields.get(kind));
        if std::mem::take(&mut self.tag_input.advance)
            && let Some(key) = fields
                .iter()
                .copied()
                .find(|k| !matches!(*k, "dateAdded" | "dateModified"))
        {
            self.field = Some(FieldEdit::begin(data, key));
        }
        if let Some(edit) = &self.field
            && let Some(&key) = crate::extra_fields::names().get(edit.field.as_str())
            && key != title_key
            && !fields.contains(&key)
        {
            fields.push(key);
        }
        for &key in &fields {
            let value = snapshot
                .fields
                .get(key)
                .and_then(Value::as_str)
                .unwrap_or("");
            ui.add_space(3.);
            if !read_only {
                let locked = visible_fields.get(kind).map_or_else(
                    || default_fields_for_type(kind).contains(key),
                    |set| set.contains(key),
                );
                let toggled = ui
                    .horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.;
                        let toggled = field_lock_button(ui, key, locked);
                        ui.label(
                            RichText::new(field_label(key))
                                .size(12.)
                                .color(catalog::MUTED),
                        );
                        toggled
                    })
                    .inner;
                if toggled {
                    let set = visible_fields
                        .entry(kind.to_owned())
                        .or_insert_with(|| default_fields_for_type(kind));
                    if !set.remove(key) {
                        set.insert(key.to_owned());
                    }
                    if let Some(edit) = self.field.as_mut().filter(|e| e.field == key) {
                        edit.focus = true;
                    }
                    ui.ctx().request_repaint();
                }
            } else {
                ui.label(
                    RichText::new(field_label(key))
                        .size(12.)
                        .color(catalog::MUTED),
                );
            }
            if let Some(edit) = self.field.as_mut().filter(|e| e.field == key) {
                field_editor(ui, lib, edit, &mut action);
            } else if clickable(
                ui,
                RichText::new(if value.is_empty() { "—" } else { value }),
                field_label(key),
                editable && !matches!(key, "dateAdded" | "dateModified"),
            ) {
                action = Some(Action::Begin(key.into()));
            }
            if key == "ISBN" {
                let numbers = crate::inbox::isbns(value);
                for isbn in &numbers {
                    if numbers.len() > 1 {
                        ui.label(isbn);
                    }
                    let can_import =
                        editable && !group && self.field.is_none() && data["itemType"] == "book";
                    if isbn_actions(ui, isbn, can_import) {
                        self.edition_preview = Some(EditionPreview::start(
                            ui.ctx(),
                            isbn.clone(),
                            crate::edition_lookup::Source::NationalLibrary,
                        ));
                    }
                    if can_import {
                        if let Some(preview) =
                            self.edition_preview.as_mut().filter(|p| &p.isbn == isbn)
                            && let Some(updated) = preview.show(ui, data)
                        {
                            action = Some(Action::ImportEdition(updated));
                        }
                    }
                }
            }
        }
        if editable {
            let salt = ("additional_field", &item.id);
            let button_id = ui.make_persistent_id(egui::Id::new(salt));
            let opening = !egui::ComboBox::is_open(ui.ctx(), button_id);
            egui::ComboBox::from_id_salt(salt)
                .selected_text("Dodaj pole…")
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                .show_ui(ui, |ui| {
                    let input_id = ui.make_persistent_id("prefix");
                    if opening {
                        self.field_prefix.clear();
                        self.field_choice = Some(0);
                    }
                    let mut down = false;
                    let mut up = false;
                    let mut enter = false;
                    if !opening {
                        ui.input_mut(|i| {
                            down = i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown);
                            up = i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp);
                            enter = i.consume_key(egui::Modifiers::NONE, egui::Key::Enter);
                        });
                    }
                    let input = ui.add(
                        egui::TextEdit::singleline(&mut self.field_prefix)
                            .id(input_id)
                            .return_key(None)
                            .lock_focus(true)
                            .hint_text("Początek nazwy pola"),
                    );
                    if opening {
                        input.request_focus();
                        input.scroll_to_me(None);
                    }
                    if input.changed() {
                        self.field_choice = Some(0);
                    }
                    let prefix = self.field_prefix.to_lowercase();
                    let mut available: Vec<_> = crate::extra_fields::names()
                        .iter()
                        .copied()
                        .chain(["dateAdded", "dateModified"].into_iter().filter(|k| {
                            snapshot
                                .fields
                                .get(*k)
                                .and_then(Value::as_str)
                                .is_some_and(|s| !s.is_empty())
                        }))
                        .filter(|key| *key != title_key && !fields.contains(key))
                        .filter(|key| field_label(key).to_lowercase().starts_with(&prefix))
                        .collect();
                    available.sort_by_cached_key(|k| (field_label(k).to_lowercase(), *k));
                    let mut chosen = None;
                    if available.is_empty() {
                        self.field_choice = None;
                        ui.label("Brak pasujących pól.");
                    } else {
                        let last = available.len() - 1;
                        let mut selected = self.field_choice.unwrap_or(0).min(last);
                        if down {
                            selected = (selected + 1).min(last);
                        }
                        if up {
                            selected = selected.saturating_sub(1);
                        }
                        self.field_choice = Some(selected);
                        if enter {
                            chosen = Some(available[selected]);
                        }
                    }
                    for (index, key) in available.into_iter().enumerate() {
                        let selected = self.field_choice == Some(index);
                        let option =
                            ui.selectable_label(selected, format!("{} ({key})", field_label(key)));
                        if (down || up) && selected {
                            option.scroll_to_me(None);
                        }
                        if option.clicked() {
                            chosen = Some(key);
                        }
                    }
                    if let Some(key) = chosen {
                        if matches!(key, "dateAdded" | "dateModified") {
                            visible_fields
                                .entry(kind.to_owned())
                                .or_insert_with(|| default_fields_for_type(kind))
                                .insert(key.to_owned());
                        } else {
                            action = Some(Action::Begin(key.into()));
                        }
                        input.surrender_focus();
                        ui.memory_mut(|memory| memory.close_popup());
                        ui.ctx().request_repaint();
                    }
                });
        }
        ui.separator();
        ui.collapsing(
            format!("Historia opisu ({})", snapshot.history.len()),
            |ui| {
                if snapshot.history.is_empty() {
                    ui.label("Brak poprzednich wersji.");
                }
                for (i, past) in snapshot.history.iter().enumerate() {
                    ui.push_id(i, |ui| {
                        let when = past["dateModified"].as_str().unwrap_or("bez daty");
                        ui.collapsing(format!("{} · {when}", snapshot.history.len() - i), |ui| {
                            for (key, value) in past
                                .as_object()
                                .into_iter()
                                .flatten()
                                .filter(|(k, _)| !matches!(k.as_str(), "key" | "version"))
                            {
                                ui.label(
                                    RichText::new(field_label(key))
                                        .small()
                                        .color(catalog::MUTED),
                                );
                                ui.label(display_value(key, value));
                            }
                            if !read_only
                                && ui
                                    .add_enabled(editable, egui::Button::new("Przywróć tę wersję"))
                                    .clicked()
                            {
                                action = Some(Action::Restore(i));
                            }
                        });
                    });
                }
            },
        );
        if !read_only {
            let button = ui.button(if trashed {
                "Przywróć z kosza"
            } else {
                "Przenieś do kosza"
            });
            let clicked = if trashed {
                button.clicked()
            } else {
                button
                    .on_hover_text("Delete — przenieś tę publikację do kosza")
                    .clicked()
            };
            if clicked
                || (!trashed
                    && self.field.is_none()
                    && ui.is_enabled()
                    && delete_shortcut(ui.ctx()))
            {
                action = Some(Action::Trash(!trashed));
            }
        }
        if read_only {
            return false;
        }
        let Some(action) = action else {
            return false;
        };
        if group
            && matches!(
                action,
                Action::Save { .. } | Action::AddTag(_) | Action::RemoveTag(_)
            )
        {
            let result = BatchReview::prepare(lib, selection, data, &action, self.field.as_ref());
            match result {
                Ok(plan) => {
                    self.batch = Some(plan);
                    self.error = None;
                }
                Err(e) => self.error = Some(e.to_string()),
            }
            return false;
        }
        let mut next = None;
        let result = match action {
            Action::ImportEdition(updated) => changes::save(&lib.path, data, updated),
            Action::Begin(field) => {
                self.field = Some(FieldEdit::begin(data, &field));
                return false;
            }
            Action::Cancel => {
                self.field = None;
                return false;
            }
            Action::Save { advance } => {
                let draft = self.field.as_ref().unwrap();
                if advance {
                    let mut keys = std::iter::once(title_key)
                        .chain(fields)
                        .filter(|k| !matches!(*k, "dateAdded" | "dateModified"));
                    if keys.any(|k| k == draft.field) {
                        next = keys.next().map(|k| (item.id.clone(), k.to_owned()));
                    }
                }
                draft
                    .result()
                    .and_then(|new| changes::save(&lib.path, &draft.base, new))
            }
            Action::Restore(i) => changes::save(&lib.path, data, snapshot.history[i].clone()),
            Action::AddTag(name) => {
                let mut new = data.clone();
                if new["tags"].is_null() {
                    new["tags"] = json!([]);
                }
                if let Some(tags) = new["tags"].as_array_mut()
                    && !tags.iter().any(|t| t["tag"] == name)
                {
                    tags.push(json!({"tag":name}));
                }
                changes::save(&lib.path, data, new).inspect(|_| self.tag_input.saved(&name))
            }
            Action::RemoveTag(name) => {
                let mut new = data.clone();
                if let Some(tags) = new["tags"].as_array_mut() {
                    tags.retain(|entry| entry["tag"] != name);
                }
                changes::save(&lib.path, data, new)
            }
            Action::Trash(trash) => {
                let mut new = data.clone();
                if trash {
                    new["deleted"] = json!(1)
                } else {
                    new.as_object_mut().unwrap().remove("deleted");
                }
                changes::save(&lib.path, data, new)
            }
        };
        match result {
            Ok(()) => {
                self.next_field = next;
                self.field = None;
                self.invalidate();
                true
            }
            Err(e) => {
                self.error = Some(format!("{e:#}"));
                self.invalidate();
                false
            }
        }
    }
}

fn delete_shortcut(ctx: &egui::Context) -> bool {
    let pressed=ctx.input(|i|i.events.iter().any(|e|matches!(e,egui::Event::Key{key:egui::Key::Delete,pressed:true,repeat:false,modifiers,..} if modifiers.is_none())));
    if !pressed {
        return false;
    }
    let (focused, overlay) = ctx.memory(|m| {
        (
            m.focused(),
            m.any_popup_open()
                || m.areas().visible_layer_ids().iter().any(|layer| {
                    matches!(layer.order, egui::Order::Middle | egui::Order::Foreground)
                }),
        )
    });
    !overlay
        && focused.is_none_or(|id| egui::TextEdit::load_state(ctx, id).is_none())
        && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Delete))
}

enum Action {
    ImportEdition(Value),
    RemoveTag(String),
    AddTag(String),
    Begin(String),
    Cancel,
    Save { advance: bool },
    Restore(usize),
    Trash(bool),
}

fn clickable(ui: &mut egui::Ui, text: RichText, field: &str, enabled: bool) -> bool {
    if enabled {
        let response = ui
            .add(egui::Label::new(text).wrap().sense(egui::Sense::click()))
            .on_hover_text("Kliknij, aby edytować");
        ui.ctx().accesskit_node_builder(response.id, |node| {
            if let Some(value) = node.value() {
                node.set_label(format!("{field}: {value}"));
                node.clear_value();
            }
            node.set_role(egui::accesskit::Role::Button);
            node.set_description("Edytuj pole");
        });
        response.clicked()
    } else {
        ui.label(text);
        false
    }
}

fn field_lock_button(ui: &mut egui::Ui, key: &str, locked: bool) -> bool {
    let label = format!(
        "{}: {}",
        if locked {
            "Odepnij pole"
        } else {
            "Przypnij pole"
        },
        field_label(key)
    );
    let (rect, response) = ui.allocate_exact_size(egui::vec2(16., 16.), egui::Sense::click());
    let response = response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(if locked {
            "Pole przypięte na stałe dla tego typu dokumentu — kliknij, aby odpiąć"
        } else {
            "Pole tymczasowe — kliknij, aby przypiąć na stałe dla tego typu dokumentu"
        });
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), &label)
    });
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if response.hovered() || response.has_focus() {
            painter.rect_filled(rect, 3., egui::Color32::from_rgb(225, 237, 232));
        }
        if response.has_focus() {
            painter.rect_stroke(
                rect,
                3.,
                egui::Stroke::new(1.0_f32, catalog::TEAL),
                egui::StrokeKind::Inside,
            );
        }
        let color = if response.hovered() || response.has_focus() {
            catalog::TEAL
        } else if locked {
            egui::Color32::from_rgb(56, 112, 104)
        } else {
            egui::Color32::from_rgb(142, 156, 152)
        };
        let c = rect.center();
        let body = egui::Rect::from_min_max(
            egui::pos2(c.x - 4.2, c.y - 0.3),
            egui::pos2(c.x + 4.2, c.y + 5.2),
        );
        let stroke = egui::Stroke::new(1.3_f32, color);
        if locked {
            painter.rect_filled(body, 1.4, color);
            painter.add(egui::Shape::line(
                vec![
                    egui::pos2(c.x - 2.5, c.y - 0.3),
                    egui::pos2(c.x - 2.5, c.y - 3.2),
                    egui::pos2(c.x - 1.4, c.y - 4.8),
                    egui::pos2(c.x + 1.4, c.y - 4.8),
                    egui::pos2(c.x + 2.5, c.y - 3.2),
                    egui::pos2(c.x + 2.5, c.y - 0.3),
                ],
                stroke,
            ));
        } else {
            painter.rect_stroke(body, 1.4, stroke, egui::StrokeKind::Inside);
            painter.add(egui::Shape::line(
                vec![
                    egui::pos2(c.x - 2.5, c.y - 0.3),
                    egui::pos2(c.x - 2.5, c.y - 4.0),
                    egui::pos2(c.x - 1.4, c.y - 5.5),
                    egui::pos2(c.x + 1.4, c.y - 5.5),
                    egui::pos2(c.x + 2.5, c.y - 4.0),
                    egui::pos2(c.x + 2.5, c.y - 2.6),
                ],
                stroke,
            ));
        }
    }
    response.clicked()
}

fn field_rank(key: &str) -> u8 {
    match key {
        "publisher" | "publicationTitle" | "bookTitle" => 0,
        "volume" | "issue" | "pages" => 1,
        "date" | "ISBN" | "DOI" | "archiveLocation" => 2,
        "abstractNote" => 4,
        _ => 3,
    }
}

pub(crate) fn draft_fields(
    kind: &str,
    non_empty: &BTreeSet<String>,
    visible_fields: &BTreeMap<String, BTreeSet<String>>,
) -> Vec<&'static str> {
    let title = title_field(&json!({"itemType": kind}));
    let mut keys = BTreeSet::new();
    let configured = visible_fields
        .get(kind)
        .cloned()
        .unwrap_or_else(|| default_fields_for_type(kind));
    for key in configured.iter().chain(non_empty.iter()) {
        if let Some(static_key) = canonical_field_key(key)
            && static_key != title
            && !matches!(
                static_key,
                "title" | "dateAdded" | "dateModified" | "key" | "itemType"
            )
        {
            keys.insert(static_key);
        }
    }
    let mut keys: Vec<_> = keys.into_iter().collect();
    keys.sort_by_key(|key| (field_rank(key), field_label(key).to_lowercase()));
    keys
}

fn ordered_fields<'a>(
    data: &'a Value,
    title: &str,
    visible: Option<&BTreeSet<String>>,
) -> Vec<&'a str> {
    let mut keys = BTreeSet::new();
    let has_value = |k: &str| {
        data.get(k)
            .and_then(Value::as_str)
            .is_some_and(|s| !s.is_empty())
    };
    if let Some(pinned) = visible {
        for key in pinned {
            if let Some(static_key) = canonical_field_key(key)
                && (!matches!(static_key, "dateAdded" | "dateModified") || has_value(static_key))
            {
                keys.insert(static_key);
            }
        }
    } else {
        if let Some(fields) = item_type(data).and_then(|t| t["fields"].as_array()) {
            keys.extend(fields.iter().filter_map(|f| f["field"].as_str()));
        }
        for key in ["dateAdded", "dateModified"] {
            if has_value(key) {
                keys.insert(key);
            }
        }
    }
    keys.extend(
        data.as_object()
            .into_iter()
            .flatten()
            .filter(|(k, v)| {
                !matches!(
                    k.as_str(),
                    "dateAdded" | "dateModified" | "key" | "itemType"
                ) && v.as_str().is_some_and(|s| !s.is_empty())
            })
            .map(|(k, _)| k.as_str()),
    );
    keys.retain(|k| *k != title && !matches!(*k, "key" | "itemType"));
    let mut keys: Vec<_> = keys.into_iter().collect();
    keys.sort_by_key(|key| {
        (
            data[*key].as_str().is_none_or(str::is_empty),
            field_rank(key),
            field_label(key).to_lowercase(),
        )
    });
    keys
}

fn field_editor(
    ui: &mut egui::Ui,
    lib: &Library,
    edit: &mut FieldEdit,
    action: &mut Option<Action>,
) {
    match edit.field.as_str() {
        "itemType" => {
            let mut kind = edit.value.as_str().unwrap_or_default().to_owned();
            choose_type(ui, &mut kind);
            edit.value = json!(kind);
            if edit.value != edit.base["itemType"] {
                ui.small("Pola i role spoza nowego typu zostaną opisane w polu Dodatkowe.");
            }
        }
        "tags" => tag_editor(ui, edit.value.as_array_mut().unwrap()),
        "creators" => creator_editor(ui, edit.value.as_array_mut().unwrap(), &edit.base),
        field => {
            let mut text = edit.value.as_str().unwrap_or("").to_owned();
            let multiline = matches!(field, "abstractNote" | "extra");
            let id = ui.make_persistent_id(("text-field", edit.base["key"].as_str(), field));
            let opening = std::mem::take(&mut edit.focus);
            if opening {
                ui.memory_mut(|m| m.request_focus(id));
            }
            let focused = ui.memory(|m| m.has_focus(id));
            let escaped = ui.memory(|m| m.had_focus_last_frame(id) && m.focused().is_none());
            let suggested = crate::field_suggestions::supports(field)
                .then(|| crate::field_suggestions::edit(ui, lib, field, id, &mut text, true));
            ui.input_mut(|input| {
                let shortcut = input.events.iter().enumerate().find_map(|(index, event)| {
                    let egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } = event
                    else {
                        return None;
                    };
                    if !modifiers.is_none() {
                        return None;
                    }
                    let command = match key {
                        egui::Key::Tab if focused => Action::Save { advance: true },
                        egui::Key::Enter if focused => Action::Save { advance: false },
                        egui::Key::Escape if focused || escaped => Action::Cancel,
                        _ => return None,
                    };
                    Some((index, command))
                });
                if let Some((index, command)) = shortcut {
                    input.events.remove(index);
                    *action = Some(command);
                }
            });
            let newline = multiline.then_some(egui::KeyboardShortcut::new(
                egui::Modifiers::SHIFT,
                egui::Key::Enter,
            ));
            let response = suggested.unwrap_or_else(|| {
                let input = if multiline {
                    egui::TextEdit::multiline(&mut text).desired_rows(5)
                } else {
                    egui::TextEdit::singleline(&mut text)
                };
                ui.add(
                    input
                        .id(id)
                        .return_key(newline)
                        .lock_focus(true)
                        .desired_width(f32::INFINITY),
                )
            });
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_label(field_label(field));
            });
            if opening {
                response.scroll_to_me(None);
            }
            if action.is_some() {
                response.surrender_focus();
            }
            if response.changed() {
                edit.value = json!(text);
            }
            return;
        }
    }
    ui.horizontal_wrapped(|ui| {
        let size = catalog::button_group_size(ui, &["Zapisz", "Anuluj"]);
        if ui
            .add(catalog::confirm_button("Zapisz").min_size(size))
            .clicked()
        {
            *action = Some(Action::Save { advance: false });
        }
        if ui.add(egui::Button::new("Anuluj").min_size(size)).clicked() {
            *action = Some(Action::Cancel);
        }
    });
}

fn tag_editor(ui: &mut egui::Ui, tags: &mut Vec<Value>) {
    let mut remove = None;
    for (index, tag) in tags.iter_mut().enumerate() {
        ui.push_id(index, |ui| {
            ui.horizontal(|ui| {
                let mut name = tag["tag"].as_str().unwrap_or("").to_owned();
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut name)
                            .desired_width((ui.available_width() - 35.).max(40.)),
                    )
                    .changed()
                {
                    tag["tag"] = json!(name);
                }
                if ui.small_button("×").on_hover_text("Usuń tag").clicked() {
                    remove = Some(index);
                }
            });
        });
    }
    if let Some(index) = remove {
        tags.remove(index);
    }
    if ui.small_button("Dodaj tag").clicked() {
        tags.push(json!({"tag":""}));
    }
}

const SWAP_CREATOR_BUTTON_WIDTH: f32 = 28.;
const SWAP_CREATOR_LABEL: &str = "Zamień podział imion i nazwiska";

#[derive(Clone, Default, PartialEq, Eq)]
struct ReversedCreatorSplit {
    first: String,
    last: String,
}

pub(crate) fn creator_editor(ui: &mut egui::Ui, creators: &mut Vec<Value>, data: &Value) {
    let roles = item_type(data).and_then(|t| t["creatorTypes"].as_array());
    let mut remove = None;
    for (index, person) in creators.iter_mut().enumerate() {
        ui.push_id(index, |ui| {
            let mut role = person["creatorType"]
                .as_str()
                .unwrap_or("author")
                .to_owned();
            ui.small("Rola");
            egui::ComboBox::from_id_salt("role")
                .selected_text(pl("creatorTypes", &role))
                .show_ui(ui, |ui| {
                    for candidate in roles
                        .into_iter()
                        .flatten()
                        .filter_map(|v| v["creatorType"].as_str())
                    {
                        ui.selectable_value(
                            &mut role,
                            candidate.into(),
                            pl("creatorTypes", candidate),
                        );
                    }
                });
            person["creatorType"] = json!(role);
            let swap_id = ui.id().with("creator-swap-state");
            if person.get("name").is_some() {
                creator_field(ui, person, "name", "Nazwa");
                if ui.small_button("Rozdziel na imiona i nazwisko").clicked() {
                    split_creator_name(person);
                    ui.data_mut(|d| d.remove_temp::<ReversedCreatorSplit>(swap_id));
                }
            } else {
                let first = person["firstName"].as_str().unwrap_or("");
                let last = person["lastName"].as_str().unwrap_or("");
                let reversed = ui
                    .data(|d| d.get_temp::<ReversedCreatorSplit>(swap_id))
                    .is_some_and(|s| s.first == first && s.last == last);
                let can_swap = can_swap_creator_name(person);
                let swapped = if ui.available_width() >= 265. {
                    let gap = ui.spacing().item_spacing.x;
                    let field_w = ((ui.available_width() - SWAP_CREATOR_BUTTON_WIDTH - 2. * gap)
                        / 2.)
                        .max(60.);
                    ui.horizontal_top(|ui| {
                        let first_rect = ui
                            .allocate_ui_with_layout(
                                egui::vec2(field_w, 0.),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| creator_field(ui, person, "firstName", "Imiona"),
                            )
                            .inner;
                        let clicked = ui
                            .allocate_ui_with_layout(
                                egui::vec2(SWAP_CREATOR_BUTTON_WIDTH, 0.),
                                egui::Layout::top_down(egui::Align::Center),
                                |ui| {
                                    let offset = (first_rect.top() - ui.cursor().top()).max(0.);
                                    ui.spacing_mut().item_spacing.y = 0.;
                                    ui.add_space(offset);
                                    swap_creator_button(
                                        ui,
                                        egui::vec2(SWAP_CREATOR_BUTTON_WIDTH, first_rect.height()),
                                        can_swap,
                                        reversed,
                                    )
                                    .clicked()
                                },
                            )
                            .inner;
                        ui.allocate_ui_with_layout(
                            egui::vec2(field_w, 0.),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| creator_field(ui, person, "lastName", "Nazwisko"),
                        );
                        clicked
                    })
                    .inner
                } else {
                    let first_rect = creator_field(ui, person, "firstName", "Imiona");
                    let clicked = swap_creator_button(
                        ui,
                        egui::vec2(SWAP_CREATOR_BUTTON_WIDTH, first_rect.height()),
                        can_swap,
                        reversed,
                    )
                    .clicked();
                    creator_field(ui, person, "lastName", "Nazwisko");
                    clicked
                };
                if swapped {
                    let now_reversed = swap_creator_name(person, reversed);
                    ui.data_mut(|d| {
                        if now_reversed {
                            d.insert_temp(
                                swap_id,
                                ReversedCreatorSplit {
                                    first: person["firstName"].as_str().unwrap_or("").to_owned(),
                                    last: person["lastName"].as_str().unwrap_or("").to_owned(),
                                },
                            );
                        } else {
                            d.remove_temp::<ReversedCreatorSplit>(swap_id);
                        }
                    });
                }
            }
            if ui.small_button("Usuń twórcę").clicked() {
                remove = Some(index);
            }
            ui.separator();
        });
    }
    if let Some(index) = remove {
        creators.remove(index);
    }
    let role = roles
        .into_iter()
        .flatten()
        .find_map(|r| r["creatorType"].as_str())
        .unwrap_or("author");
    if ui.small_button("Dodaj osobę").clicked() {
        creators.push(json!({"creatorType":role,"firstName":"","lastName":""}));
    }
    if ui.small_button("Dodaj instytucję").clicked() {
        creators.push(json!({"creatorType":role,"name":""}));
    }
}

fn split_creator_tokens(tokens: &[&str], first_as_surname: bool) -> (String, String) {
    match tokens {
        [] => (String::new(), String::new()),
        [single] => (String::new(), (*single).to_owned()),
        [first, rest @ ..] if first_as_surname => (rest.join(" "), (*first).to_owned()),
        [rest @ .., last] => (rest.join(" "), (*last).to_owned()),
    }
}

fn split_creator_name(person: &mut Value) {
    if let Some(name) = person.as_object_mut().and_then(|p| p.remove("name")) {
        let tokens: Vec<&str> = name.as_str().unwrap_or("").split_whitespace().collect();
        let (first, last) = split_creator_tokens(&tokens, false);
        person["firstName"] = json!(first);
        person["lastName"] = json!(last);
    }
}

fn can_swap_creator_name(person: &Value) -> bool {
    let first = person["firstName"].as_str().unwrap_or("");
    let last = person["lastName"].as_str().unwrap_or("");
    let count = first.split_whitespace().count() + last.split_whitespace().count();
    count >= 2 || (count == 1 && !first.trim().is_empty())
}

fn swap_creator_name(person: &mut Value, was_first_as_surname: bool) -> bool {
    let first = person["firstName"].as_str().unwrap_or("");
    let last = person["lastName"].as_str().unwrap_or("");
    let tokens: Vec<&str> = if was_first_as_surname {
        last.split_whitespace()
            .chain(first.split_whitespace())
            .collect()
    } else {
        first
            .split_whitespace()
            .chain(last.split_whitespace())
            .collect()
    };
    let next_first_as_surname = !was_first_as_surname;
    let has_multiple = tokens.len() >= 2;
    let (new_first, new_last) = split_creator_tokens(&tokens, next_first_as_surname);
    person["firstName"] = json!(new_first);
    person["lastName"] = json!(new_last);
    has_multiple && next_first_as_surname
}

fn swap_creator_button(
    ui: &mut egui::Ui,
    size: egui::Vec2,
    enabled: bool,
    reversed: bool,
) -> egui::Response {
    let response = ui
        .add_enabled(enabled, egui::Button::new("").min_size(size))
        .on_hover_text(if reversed {
            "Odwróć podział: ostatni człon jako nazwisko"
        } else {
            "Odwróć podział: pierwszy człon jako nazwisko"
        });
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_label(SWAP_CREATOR_LABEL);
    });
    if ui.is_rect_visible(response.rect) {
        let color = if enabled {
            ui.style().interact(&response).fg_stroke.color
        } else {
            ui.visuals().weak_text_color()
        };
        let stroke = egui::Stroke::new(1.5_f32, color);
        let c = response.rect.center();
        let painter = ui.painter();
        let top_y = c.y - 3.5;
        painter.line_segment(
            [egui::pos2(c.x - 6.0, top_y), egui::pos2(c.x + 6.0, top_y)],
            stroke,
        );
        painter.line_segment(
            [
                egui::pos2(c.x + 3.0, top_y - 2.5),
                egui::pos2(c.x + 6.0, top_y),
            ],
            stroke,
        );
        painter.line_segment(
            [
                egui::pos2(c.x + 3.0, top_y + 2.5),
                egui::pos2(c.x + 6.0, top_y),
            ],
            stroke,
        );
        let bot_y = c.y + 3.5;
        painter.line_segment(
            [egui::pos2(c.x + 6.0, bot_y), egui::pos2(c.x - 6.0, bot_y)],
            stroke,
        );
        painter.line_segment(
            [
                egui::pos2(c.x - 3.0, bot_y - 2.5),
                egui::pos2(c.x - 6.0, bot_y),
            ],
            stroke,
        );
        painter.line_segment(
            [
                egui::pos2(c.x - 3.0, bot_y + 2.5),
                egui::pos2(c.x - 6.0, bot_y),
            ],
            stroke,
        );
    }
    response
}

fn creator_field(ui: &mut egui::Ui, person: &mut Value, key: &str, label: &str) -> egui::Rect {
    ui.small(label);
    let top = ui.cursor().top();
    let mut text = person[key].as_str().unwrap_or("").to_owned();
    let response = ui.add(
        egui::TextEdit::singleline(&mut text)
            .id_salt(key)
            .desired_width(f32::INFINITY),
    );
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_label(label);
    });
    if response.changed() {
        person[key] = json!(text);
    }
    egui::Rect::from_min_max(
        egui::pos2(response.rect.left(), top),
        egui::pos2(response.rect.right(), ui.min_rect().bottom()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isbn_buttons_open_worldcat_to_the_right_of_bn() {
        let ctx = egui::Context::default();
        let frame = |events| {
            ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        assert!(!isbn_actions(ui, "9788382321005", true));
                    });
                },
            )
        };
        frame(vec![]);
        let out = frame(vec![]);
        let pos = |label| {
            out.shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.text() == label => {
                        Some(t.pos + egui::vec2(4., 4.))
                    }
                    _ => None,
                })
                .unwrap()
        };
        let left = pos("Pobierz opis z BN");
        let right = pos("Szukaj w WorldCat");
        assert!(right.x > left.x && (right.y - left.y).abs() < 1.);
        let click = |pressed| {
            vec![
                egui::Event::PointerMoved(right),
                egui::Event::PointerButton {
                    pos: right,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ]
        };
        frame(click(true));
        let out = frame(click(false));
        assert!(out.platform_output.commands.iter().any(|op| matches!(op, egui::OutputCommand::OpenUrl(url) if url.url == "https://search.worldcat.org/search?q=bn%3A9788382321005")));
    }

    #[test]
    fn new_publication_buttons_keep_the_same_size_when_save_becomes_available() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let lib = Library::open(&dir.path().join("buttons.sqlite"), false)?;
        let mut editor = Editor::default();
        editor.begin_create(&lib, &Scope::All, None);
        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        let buttons = |editor: &mut Editor| {
            let output = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| editor.show(ui, &lib));
            });
            ["Zapisz", "Anuluj"].map(|label| {
                let center = output
                    .shapes
                    .iter()
                    .find_map(|s| match &s.shape {
                        egui::Shape::Text(t) if t.galley.text() == label => {
                            Some(t.visual_bounding_rect().center())
                        }
                        _ => None,
                    })
                    .expect(label);
                output
                    .shapes
                    .iter()
                    .rev()
                    .find_map(|s| match &s.shape {
                        egui::Shape::Rect(r) if r.rect.contains(center) => Some(r.rect),
                        _ => None,
                    })
                    .expect(label)
            })
        };
        let [save, cancel] = buttons(&mut editor);
        assert_eq!(save.size(), cancel.size());
        assert_eq!(save.top(), cancel.top());
        assert!(save.right() < cancel.left());
        let form = editor.create.as_mut().unwrap();
        form.kind = "book".into();
        form.title = "Atlas".into();
        assert_eq!(buttons(&mut editor), [save, cancel]);
        Ok(())
    }

    #[test]
    fn batch_field_waits_for_a_second_enter() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("batch-keys.sqlite");
        let lib = Library::open(&path, true)?;
        let ids = BTreeSet::from(["A".to_owned(), "B".to_owned()]);
        let db = changes::database(&path)?;
        let old = changes::data(&db, "A")?;
        let item = lib.publications.iter().find(|p| p.id == "A").unwrap();
        let ctx = egui::Context::default();
        let mut editor = Editor::default();
        let mut draft = FieldEdit::begin(&old, "title");
        draft.value = json!("Nowy wspólny tytuł");
        editor.field = Some(draft);
        let frame = |editor: &mut Editor, events| {
            let _ = ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        editor.inspect(
                            ui,
                            &lib,
                            item,
                            &ids,
                            &mut Default::default(),
                            &mut default_visible_fields(),
                        );
                    });
                },
            );
        };
        let enter = |pressed, repeat| egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed,
            repeat,
            modifiers: Default::default(),
        };
        frame(&mut editor, vec![]);
        frame(&mut editor, vec![enter(true, false)]);
        assert!(editor.batch.is_some());
        frame(&mut editor, vec![]);
        frame(&mut editor, vec![enter(true, true)]);
        assert!(editor.batch.is_some());
        assert_eq!(changes::data(&db, "A")?["title"], old["title"]);
        frame(&mut editor, vec![enter(false, false)]);
        frame(&mut editor, vec![enter(true, false)]);
        assert!(editor.batch.is_none());
        for id in ids {
            assert_eq!(changes::data(&db, &id)?["title"], "Nowy wspólny tytuł");
        }
        Ok(())
    }

    #[test]
    fn batch_review_counts_changes_and_rolls_back_stale_edits() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("batch.sqlite");
        let lib = Library::open(&path, false)?;
        let a = changes::create(&path, "book", "A", None, 1, false, &lib.materials.files)?;
        let b = changes::create(&path, "book", "B", None, 2, false, &lib.materials.files)?;
        let ids = BTreeSet::from([a.clone(), b.clone()]);
        let db = changes::database(&path)?;
        let active = changes::data(&db, &a)?;
        let draft = FieldEdit::begin(&active, "title");
        let plan = BatchReview::prepare(
            &lib,
            &ids,
            &active,
            &Action::Save { advance: false },
            Some(&draft),
        )?;
        assert_eq!(plan.rows.len(), 1);
        assert_eq!(changes::data(&db, &b)?["title"], "B");
        plan.commit(&path)?;
        assert_eq!(changes::data(&db, &b)?["title"], "A");
        let add = Action::AddTag("Historia".into());
        let plan = BatchReview::prepare(&lib, &ids, &active, &add, None)?;
        let last = ids.last().unwrap();
        let stale = changes::data(&db, last)?;
        let mut newer = stale.clone();
        newer["date"] = json!("2000");
        changes::save(&path, &stale, newer)?;
        assert!(plan.commit(&path).is_err());
        for id in &ids {
            assert_eq!(changes::data(&db, id)?["tags"], json!([]));
        }
        Ok(())
    }
    #[test]
    fn edit_extra_as_fields_and_preserve_unmapped_lines() -> Result<()> {
        let doc = json!({"itemType":"document","extra":"ISBN: 9780198269861\nStrony: 8–23\nMoja uwaga: A:B\nDrugi wiersz","title":"Rozdział"});
        let mut isbn = FieldEdit::begin(&doc, "ISBN");
        assert_eq!(isbn.value, "9780198269861");
        assert_eq!(isbn.result()?, doc);
        isbn.value = json!("9780203262887");
        let saved = isbn.result()?;
        assert!(saved.get("ISBN").is_none());
        let view = crate::extra_fields::view(&saved);
        assert_eq!(view["ISBN"], "9780203262887");
        assert_eq!(view["pages"], "8–23");
        assert_eq!(view["extra"], "Moja uwaga: A:B\nDrugi wiersz");
        let mut edit = FieldEdit::begin(&saved, "extra");
        edit.value = json!("Moja nowa notatka");
        let saved = edit.result()?;
        let mut remove = FieldEdit::begin(&saved, "ISBN");
        remove.value = json!("");
        assert!(
            crate::extra_fields::view(&remove.result()?)
                .get("ISBN")
                .is_none()
        );
        let book = changes::convert_type(&saved, "book")?;
        assert_eq!(book["ISBN"], "9780203262887");
        assert!(!book["extra"].as_str().unwrap().contains("ISBN:"));
        let doc = changes::convert_type(&book, "document")?;
        assert_eq!(crate::extra_fields::view(&doc)["ISBN"], "9780203262887");
        let conflict = json!({"itemType":"book","ISBN":"first","extra":"ISBN: second\nMy note"});
        assert_eq!(crate::extra_fields::view(&conflict), conflict);
        Ok(())
    }

    #[test]
    fn all_bibliographic_types_round_trip() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("all.db");
        let lib = Library::open(&path, false)?;
        let db = changes::database(&path)?;
        let mut count = 0;
        for ty in record::schema()["itemTypes"].as_array().unwrap() {
            let kind = ty["itemType"].as_str().unwrap();
            if matches!(kind, "annotation" | "attachment" | "note") {
                continue;
            }
            count += 1;
            let id = changes::create(
                &path,
                kind,
                "Tytuł",
                None,
                count,
                false,
                &lib.materials.files,
            )?;
            let old = changes::data(&db, &id)?;
            let mut data = old.clone();
            let title = title_field(&old);
            let visible = ordered_fields(&old, title, None);
            for f in ty["fields"].as_array().unwrap() {
                let key = f["field"].as_str().unwrap();
                assert!(key == title || visible.contains(&key), "{kind}.{key}");
                data[key] = if key == title {
                    json!("Po edycji")
                } else if key == "date" || f["baseField"] == "date" {
                    json!("2025")
                } else if Some(key) == changes::catalog_field(kind) {
                    old[key].clone()
                } else {
                    json!(format!("pole {key}"))
                };
            }
            data["creators"] = json!(
                ty["creatorTypes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|r| json!({"creatorType":r["creatorType"],"name":"Twórca"}))
                    .collect::<Vec<_>>()
            );
            changes::save(&path, &old, data.clone())?;
            let persisted = changes::data(&db, &id)?;
            for f in ty["fields"].as_array().unwrap() {
                let k = f["field"].as_str().unwrap();
                assert_eq!(persisted[k], data[k]);
            }
            assert_eq!(persisted["creators"], data["creators"]);
            let lib = Library::open(&path, false)?;
            let p = lib.publications.iter().find(|p| p.id == id).unwrap();
            assert_eq!(p.title, "Po edycji");
            assert_eq!(p.year, "2025");
        }
        assert_eq!(count, 37);
        Ok(())
    }

    #[test]
    fn change_type_keeps_material_fields_and_creators() -> Result<()> {
        let old = json!({"itemType":"book","archiveLocation":"0042","title":"Rozdział","extra":"Uwagi","publisher":"OUP","numPages":"210","abstractNote":"Treść","creators":[{"creatorType":"seriesEditor","name":"A"}]});
        let chapter = changes::convert_type(&old, "bookSection")?;
        assert_eq!(chapter["title"], old["title"]);
        assert_eq!(chapter["publisher"], "OUP");
        assert!(chapter["extra"].as_str().unwrap().contains("numPages: 210"));
        let mail = changes::convert_type(&chapter, "email")?;
        assert_eq!(mail["subject"], "Rozdział");
        assert_eq!(mail["abstractNote"], "0042\nTreść");
        assert_eq!(mail["creators"][0]["creatorType"], "contributor");
        assert!(mail.get("title").is_none());
        Ok(())
    }

    #[test]
    fn delete_shortcut_leaves_text_fields_and_dialogs_alone() {
        let ctx = egui::Context::default();
        let mut text = "abc".to_string();
        let mut draw = |editing: bool, dialog: bool, events| {
            let mut fired = false;
            let _ = ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let input = ui.text_edit_singleline(&mut text);
                        if editing {
                            input.request_focus();
                        } else {
                            input.surrender_focus();
                        }
                    });
                    if dialog {
                        egui::Window::new("Nowa publikacja").show(ctx, |ui| {
                            ui.label("Tytuł");
                        });
                    }
                    fired = delete_shortcut(ctx);
                },
            );
            fired
        };
        let key = || egui::Event::Key {
            key: egui::Key::Delete,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };
        draw(true, false, vec![]);
        assert!(!draw(true, false, vec![key()]));
        draw(false, true, vec![]);
        assert!(!draw(false, true, vec![key()]));
    }
    use std::collections::BTreeMap;

    #[test]
    fn editing_preserves_tag_type_and_distinct_creator_roles() -> Result<()> {
        let doc = json!({"key":"TESTAAAA","itemType":"book","title":"Warsztat","tags":[{"tag":"historia","type":1},{"tag":"metody"}],
                          "creators":[{"creatorType":"author","firstName":"Ewa","lastName":"Maj"},{"creatorType":"editor","name":"Instytut"}]});
        let mut edit = FieldEdit::begin(&doc, "tags");
        edit.value[0]["tag"] = json!("źródła");
        let edited = edit.result()?;
        assert_eq!(edited["tags"][0], json!({"tag":"źródła","type":1}));
        assert_eq!(edited["creators"], doc["creators"]);
        edit.value[1]["tag"] = json!("źródła");
        assert!(edit.result().is_err());
        let mut author = FieldEdit::begin(&doc, "creators");
        author.value[0]["lastName"] = json!("Nowak");
        let edited = author.result()?;
        assert_eq!(edited["creators"][1], doc["creators"][1]);
        split_creator_name(&mut author.value[1]);
        assert_eq!(author.value[1]["lastName"], "Instytut");
        author.value[1]["firstName"] = json!("Jan Adam");
        author.value[1]["lastName"] = json!("van der Meer");
        author.value[1]["creatorType"] = json!("translator");
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("tworcy.db");
        Library::open(&path, false)?;
        let mut saved = author.result()?;
        saved["collections"] = json!([]);
        changes::save(&path, &Value::Null, saved)?;
        let after = changes::data(&changes::database(&path)?, "TESTAAAA")?;
        assert_eq!(
            after["creators"][0],
            json!({"creatorType":"author","firstName":"Ewa","lastName":"Nowak"})
        );
        assert_eq!(
            after["creators"][1],
            json!({"creatorType":"translator","firstName":"Jan Adam","lastName":"van der Meer"})
        );
        Ok(())
    }

    #[test]
    fn series_suggestions_navigate_without_saving_until_confirmed() -> Result<()> {
        check_suggestion("series", ["Studia A", "Studia B"], "stu")
    }

    #[test]
    fn place_suggestions_navigate_without_saving_until_confirmed() -> Result<()> {
        check_suggestion("place", ["Warszawa", "Warszawa-Wesoła"], "wars")
    }

    #[test]
    fn publisher_suggestions_navigate_without_saving_until_confirmed() -> Result<()> {
        check_suggestion("publisher", ["Oficyna A", "Oficyna B"], "ficyn")
    }

    #[test]
    fn language_suggestions_navigate_without_saving_until_confirmed() -> Result<()> {
        check_suggestion("language", ["angielski", "polski"], "SKI")
    }

    fn check_suggestion(field: &str, values: [&str; 2], query: &str) -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut lib = Library::open(&dir.path().join("demo.db"), true)?;
        for (index, title) in values.iter().enumerate() {
            lib.publications[index].read_column_values(&json!({(field): title}));
        }
        let ctx = egui::Context::default();
        let mut edit = FieldEdit::begin(&json!({"key":"A"}), field);
        let mut frame = |events| {
            let mut action = None;
            let _ = ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        field_editor(ui, &lib, &mut edit, &mut action);
                    });
                },
            );
            (edit.value.clone(), action)
        };
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };
        frame(vec![]);
        frame(vec![egui::Event::Text(query.into())]);
        for k in [
            egui::Key::ArrowDown,
            egui::Key::ArrowDown,
            egui::Key::ArrowUp,
        ] {
            assert!(frame(vec![key(k)]).1.is_none());
        }
        let (value, action) = frame(vec![key(egui::Key::Enter)]);
        assert_eq!(value, values[0]);
        assert!(action.is_none());
        assert!(matches!(
            frame(vec![key(egui::Key::Enter)]).1,
            Some(Action::Save { advance: false })
        ));
        Ok(())
    }

    #[test]
    fn inspector_click_save_and_reload_updates_one_field() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("library.sqlite");
        let empty = Library::open(&path, false)?;
        changes::create(
            &path,
            "book",
            "Pierwotny tytuł",
            None,
            1,
            false,
            &empty.materials.files,
        )?;
        let lib = Library::open(&path, false)?;
        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        let mut editor = Editor::default();
        let frame = |editor: &mut Editor, events: Vec<egui::Event>| {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(650., 2400.),
                )),
                events,
                ..Default::default()
            };
            let mut changed = false;
            let output = ctx.run(raw, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        changed = editor.inspect(
                            ui,
                            &lib,
                            &lib.publications[0],
                            &BTreeSet::new(),
                            &mut Default::default(),
                            &mut default_visible_fields(),
                        );
                    });
                });
            });
            let texts: BTreeMap<_, _> = output
                .shapes
                .into_iter()
                .filter_map(|s| match s.shape {
                    egui::Shape::Text(t) if s.clip_rect.contains(t.pos) => {
                        Some((t.galley.text().to_owned(), t.pos + egui::vec2(3., 4.)))
                    }
                    _ => None,
                })
                .collect();
            (changed, texts)
        };
        let click = |e: &mut Editor, pos| {
            let mut changed = false;
            for pressed in [true, false] {
                changed |= frame(
                    e,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                )
                .0;
            }
            changed
        };
        frame(&mut editor, vec![]);
        let (_, first) = frame(&mut editor, vec![]);
        assert!(!click(&mut editor, first["Pierwotny tytuł"]));
        assert_eq!(editor.field.as_ref().unwrap().field, "title");
        frame(&mut editor, vec![]);
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };
        let suffix = " po edycji";
        frame(&mut editor, vec![egui::Event::Text(suffix.into())]);
        let expected = editor
            .field
            .as_ref()
            .unwrap()
            .value
            .as_str()
            .unwrap()
            .to_owned();
        assert!(expected.contains(suffix));
        assert!(frame(&mut editor, vec![key(egui::Key::Tab)]).0);
        frame(&mut editor, vec![]);
        let next = editor.field.as_ref().unwrap().field.clone();
        assert_ne!(next, "title");
        frame(&mut editor, vec![egui::Event::Text("2".into())]);
        let value = editor.field.as_ref().unwrap().value.clone();
        assert!(frame(&mut editor, vec![key(egui::Key::Enter)]).0);
        assert!(editor.field.is_none());
        let reopened = Library::open(&path, false)?;
        assert_eq!(reopened.publications[0].title, expected);
        assert_eq!(
            changes::data(&changes::database(&path)?, &reopened.publications[0].id)?[next],
            value
        );
        assert_eq!(
            changes::history(&changes::database(&path)?, &reopened.publications[0].id)?[1]["title"],
            "Pierwotny tytuł"
        );
        let (_, inspector) = frame(&mut editor, vec![]);
        click(&mut editor, inspector["Dodaj pole…"]);
        frame(&mut editor, vec![]);
        let (_, matches) = frame(&mut editor, vec![egui::Event::Text("T".into())]);
        let options: Vec<_> = matches
            .keys()
            .filter(|s| {
                s.ends_with(')')
                    && s.contains(" (")
                    && s.rsplit_once(" (").is_some_and(|(_, key)| {
                        crate::extra_fields::names().contains(key.trim_end_matches(')'))
                    })
            })
            .collect();
        assert!(!options.is_empty());
        assert!(options.iter().all(|s| s.to_lowercase().starts_with('t')));
        let (_, absent) = frame(&mut editor, vec![egui::Event::Text("xxx".into())]);
        assert!(absent.contains_key("Brak pasujących pól."));
        frame(&mut editor, vec![key(egui::Key::Escape)]);
        frame(&mut editor, vec![]);
        click(&mut editor, inspector["Dodaj pole…"]);
        let (_, reopened_menu) = frame(&mut editor, vec![]);
        assert!(editor.field_prefix.is_empty());
        let (label, pos) = reopened_menu
            .iter()
            .find(|(s, _)| {
                s.rsplit_once(" (").is_some_and(|(_, key)| {
                    crate::extra_fields::names().contains(key.trim_end_matches(')'))
                })
            })
            .unwrap();
        click(&mut editor, *pos);
        assert_eq!(
            editor.field.as_ref().unwrap().field,
            label.rsplit_once(" (").unwrap().1.trim_end_matches(')')
        );
        let db = changes::database(&path)?;
        let id = &reopened.publications[0].id;
        let data = changes::data(&db, id)?;
        editor.field = Some(FieldEdit::begin(&data, "title"));
        editor.field.as_mut().unwrap().value = json!("");
        frame(&mut editor, vec![]);
        assert!(!frame(&mut editor, vec![key(egui::Key::Tab)]).0);
        assert!(editor.error.take().is_some());
        assert_eq!(editor.field.as_ref().unwrap().value, "");
        assert!(editor.next_field.is_none());
        let keys = ordered_fields(&data, title_field(&data), None);
        let last = keys
            .into_iter()
            .rev()
            .find(|k| !matches!(*k, "dateAdded" | "dateModified"))
            .unwrap();
        editor.field = Some(FieldEdit::begin(&data, last));
        frame(&mut editor, vec![]);
        assert!(frame(&mut editor, vec![key(egui::Key::Tab)]).0);
        assert!(editor.next_field.is_none());
        assert_eq!(changes::history(&db, id)?.len(), 2);
        editor.field = Some(FieldEdit::begin(&data, "abstractNote"));
        frame(&mut editor, vec![]);
        let mut newline = key(egui::Key::Enter);
        if let egui::Event::Key { modifiers, .. } = &mut newline {
            *modifiers = egui::Modifiers::SHIFT;
        }
        frame(&mut editor, vec![newline]);
        assert_eq!(editor.field.as_ref().unwrap().value, "\n");
        frame(&mut editor, vec![key(egui::Key::Escape)]);
        assert!(editor.field.is_none());
        Ok(())
    }

    #[test]
    fn split_and_swap_creator_name_handles_all_token_counts() {
        let mut empty = json!({"creatorType":"author","name":"   "});
        split_creator_name(&mut empty);
        assert_eq!(empty["firstName"], "");
        assert_eq!(empty["lastName"], "");
        assert!(empty.get("name").is_none());
        assert!(!can_swap_creator_name(&empty));

        let mut single = json!({"creatorType":"author","name":"Instytut"});
        split_creator_name(&mut single);
        assert_eq!(single["firstName"], "");
        assert_eq!(single["lastName"], "Instytut");
        assert!(!can_swap_creator_name(&single));

        let mut two = json!({"creatorType":"author","name":"Jan Kowalski"});
        split_creator_name(&mut two);
        assert_eq!(two["firstName"], "Jan");
        assert_eq!(two["lastName"], "Kowalski");
        assert!(can_swap_creator_name(&two));
        let reversed = swap_creator_name(&mut two, false);
        assert!(reversed);
        assert_eq!(two["firstName"], "Kowalski");
        assert_eq!(two["lastName"], "Jan");
        let reversed = swap_creator_name(&mut two, reversed);
        assert!(!reversed);
        assert_eq!(two["firstName"], "Jan");
        assert_eq!(two["lastName"], "Kowalski");

        let mut three = json!({"creatorType":"author","name":"Kowalski Jan Adam"});
        split_creator_name(&mut three);
        assert_eq!(three["firstName"], "Kowalski Jan");
        assert_eq!(three["lastName"], "Adam");
        let reversed = swap_creator_name(&mut three, false);
        assert!(reversed);
        assert_eq!(three["firstName"], "Jan Adam");
        assert_eq!(three["lastName"], "Kowalski");
        let reversed = swap_creator_name(&mut three, reversed);
        assert!(!reversed);
        assert_eq!(three["firstName"], "Kowalski Jan");
        assert_eq!(three["lastName"], "Adam");

        let mut four = json!({"creatorType":"author","name":"  Jan   Adam   Maria   Kowalski  "});
        split_creator_name(&mut four);
        assert_eq!(four["firstName"], "Jan Adam Maria");
        assert_eq!(four["lastName"], "Kowalski");
        let reversed = swap_creator_name(&mut four, false);
        assert!(reversed);
        assert_eq!(four["firstName"], "Adam Maria Kowalski");
        assert_eq!(four["lastName"], "Jan");
        let reversed = swap_creator_name(&mut four, reversed);
        assert!(!reversed);
        assert_eq!(four["firstName"], "Jan Adam Maria");
        assert_eq!(four["lastName"], "Kowalski");

        let mut first_only = json!({"creatorType":"author","firstName":"Platon","lastName":""});
        assert!(can_swap_creator_name(&first_only));
        assert!(!swap_creator_name(&mut first_only, false));
        assert_eq!(first_only["firstName"], "");
        assert_eq!(first_only["lastName"], "Platon");
        assert!(!can_swap_creator_name(&first_only));
    }

    #[test]
    fn creator_editor_split_and_swap_button_works_in_wide_and_narrow_layouts() {
        use egui::accesskit::Role;

        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        ctx.enable_accesskit();
        let data = json!({"itemType":"book"});
        let mut creators = vec![json!({"creatorType":"author","name":"Kowalski Jan Adam"})];

        let run_frame = |width: f32, creators: &mut Vec<Value>, events: Vec<egui::Event>| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(width, 400.),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        creator_editor(ui, creators, &data);
                    });
                },
            )
        };
        let click = |width: f32, creators: &mut Vec<Value>, pos: egui::Pos2| {
            for pressed in [true, false] {
                run_frame(
                    width,
                    creators,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
        };
        let node_rect = |out: &egui::FullOutput, role: Role, label: &str| {
            let update = out.platform_output.accesskit_update.as_ref().unwrap();
            let node = update
                .nodes
                .iter()
                .find_map(|(_, n)| (n.role() == role && n.label() == Some(label)).then_some(n))
                .unwrap_or_else(|| panic!("brak węzła {role:?} '{label}'"));
            let b = node.bounds().unwrap();
            egui::Rect::from_min_max(
                egui::pos2(b.x0 as f32, b.y0 as f32),
                egui::pos2(b.x1 as f32, b.y1 as f32),
            )
        };

        run_frame(360., &mut creators, vec![]);
        let out = run_frame(360., &mut creators, vec![]);
        let split_rect = node_rect(&out, Role::Button, "Rozdziel na imiona i nazwisko");
        click(360., &mut creators, split_rect.center());
        assert!(creators[0].get("name").is_none());
        assert_eq!(creators[0]["firstName"], "Kowalski Jan");
        assert_eq!(creators[0]["lastName"], "Adam");

        run_frame(360., &mut creators, vec![]);
        let wide = run_frame(360., &mut creators, vec![]);
        let first_rect = node_rect(&wide, Role::TextInput, "Imiona");
        let swap_rect = node_rect(&wide, Role::Button, SWAP_CREATOR_LABEL);
        let last_rect = node_rect(&wide, Role::TextInput, "Nazwisko");
        let remove_rect = node_rect(&wide, Role::Button, "Usuń twórcę");
        assert!(first_rect.right() < swap_rect.left());
        assert!(swap_rect.right() < last_rect.left());
        assert!(
            (swap_rect.top() - first_rect.top()).abs() < 1.,
            "swap={swap_rect:?}, first={first_rect:?}, last={last_rect:?}"
        );
        assert!((swap_rect.bottom() - first_rect.bottom()).abs() < 1.);
        assert!((first_rect.top() - last_rect.top()).abs() < 1.);
        assert!(swap_rect.bottom() < remove_rect.top());

        click(360., &mut creators, swap_rect.center());
        assert_eq!(creators[0]["firstName"], "Jan Adam");
        assert_eq!(creators[0]["lastName"], "Kowalski");

        click(360., &mut creators, swap_rect.center());
        assert_eq!(creators[0]["firstName"], "Kowalski Jan");
        assert_eq!(creators[0]["lastName"], "Adam");

        run_frame(220., &mut creators, vec![]);
        let narrow = run_frame(220., &mut creators, vec![]);
        let narrow_first = node_rect(&narrow, Role::TextInput, "Imiona");
        let narrow_swap = node_rect(&narrow, Role::Button, SWAP_CREATOR_LABEL);
        let narrow_last = node_rect(&narrow, Role::TextInput, "Nazwisko");
        assert!(narrow_first.bottom() < narrow_swap.top());
        assert!(narrow_swap.bottom() < narrow_last.top());

        click(220., &mut creators, narrow_swap.center());
        assert_eq!(creators[0]["firstName"], "Jan Adam");
        assert_eq!(creators[0]["lastName"], "Kowalski");
    }

    #[test]
    fn add_field_menu_navigates_with_arrows_and_starts_editing_on_enter() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("library.sqlite");
        let empty = Library::open(&path, false)?;
        changes::create(
            &path,
            "book",
            "Pierwotny tytuł",
            None,
            1,
            false,
            &empty.materials.files,
        )?;
        let mut lib = Library::open(&path, false)?;
        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        let mut editor = Editor::default();
        let frame = |editor: &mut Editor, lib: &Library, events: Vec<egui::Event>| {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(650., 2400.),
                )),
                events,
                ..Default::default()
            };
            let mut changed = false;
            let out = ctx.run(raw, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        changed = editor.inspect(
                            ui,
                            lib,
                            &lib.publications[0],
                            &BTreeSet::new(),
                            &mut Default::default(),
                            &mut default_visible_fields(),
                        );
                    });
                });
            });
            let mut texts = BTreeMap::new();
            for clipped in out.shapes {
                if let egui::Shape::Text(ref text) = clipped.shape {
                    texts.insert(
                        text.galley.text().to_owned(),
                        clipped.shape.visual_bounding_rect().center(),
                    );
                }
            }
            (changed, texts)
        };
        let click = |editor: &mut Editor, lib: &Library, pos: egui::Pos2| {
            for pressed in [true, false] {
                frame(
                    editor,
                    lib,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
        };
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };

        let db = changes::database(&path)?;
        let data = changes::data(&db, &lib.publications[0].id)?;
        let existing = ordered_fields(&data, title_field(&data), None);
        let mut expected_t: Vec<_> = crate::extra_fields::names()
            .iter()
            .copied()
            .filter(|k| *k != title_field(&data) && !existing.contains(k))
            .filter(|k| field_label(k).to_lowercase().starts_with('t'))
            .collect();
        expected_t.sort_by_cached_key(|k| (field_label(k).to_lowercase(), *k));
        assert!(expected_t.len() >= 3);

        frame(&mut editor, &lib, vec![]);
        let (_, inspector) = frame(&mut editor, &lib, vec![]);
        click(&mut editor, &lib, inspector["Dodaj pole…"]);
        frame(&mut editor, &lib, vec![]);
        frame(&mut editor, &lib, vec![egui::Event::Text("t".into())]);
        assert_eq!(editor.field_choice, Some(0));

        frame(&mut editor, &lib, vec![key(egui::Key::ArrowDown)]);
        assert_eq!(editor.field_choice, Some(1));
        frame(&mut editor, &lib, vec![key(egui::Key::ArrowDown)]);
        assert_eq!(editor.field_choice, Some(2));
        frame(&mut editor, &lib, vec![key(egui::Key::ArrowUp)]);
        assert_eq!(editor.field_choice, Some(1));

        let (_, empty_menu) = frame(&mut editor, &lib, vec![egui::Event::Text("xxx".into())]);
        assert!(empty_menu.contains_key("Brak pasujących pól."));
        assert_eq!(editor.field_choice, None);
        for k in [egui::Key::ArrowDown, egui::Key::ArrowUp, egui::Key::Enter] {
            let (_, still_open) = frame(&mut editor, &lib, vec![key(k)]);
            assert!(still_open.contains_key("Brak pasujących pól."));
            assert!(editor.field.is_none());
        }

        frame(&mut editor, &lib, vec![key(egui::Key::Escape)]);
        frame(&mut editor, &lib, vec![]);
        click(&mut editor, &lib, inspector["Dodaj pole…"]);
        frame(&mut editor, &lib, vec![]);
        frame(&mut editor, &lib, vec![egui::Event::Text("t".into())]);
        frame(&mut editor, &lib, vec![key(egui::Key::ArrowDown)]);
        frame(&mut editor, &lib, vec![key(egui::Key::Enter)]);
        assert_eq!(editor.field.as_ref().unwrap().field, expected_t[1]);

        frame(&mut editor, &lib, vec![]);
        frame(
            &mut editor,
            &lib,
            vec![egui::Event::Text("Wartość z klawiatury".into())],
        );
        assert_eq!(editor.field.as_ref().unwrap().value, "Wartość z klawiatury");
        assert!(frame(&mut editor, &lib, vec![key(egui::Key::Enter)]).0);
        assert!(editor.field.is_none());

        lib = Library::open(&path, false)?;
        let reloaded = crate::extra_fields::view(&changes::data(
            &changes::database(&path)?,
            &lib.publications[0].id,
        )?);
        assert_eq!(reloaded[expected_t[1]], "Wartość z klawiatury");

        let (_, after) = frame(&mut editor, &lib, vec![]);
        click(&mut editor, &lib, after["Dodaj pole…"]);
        frame(&mut editor, &lib, vec![]);
        frame(&mut editor, &lib, vec![egui::Event::Text("t".into())]);
        frame(&mut editor, &lib, vec![key(egui::Key::Enter)]);
        assert_eq!(editor.field.as_ref().unwrap().field, expected_t[0]);
        Ok(())
    }

    #[test]
    fn field_padlock_pins_added_fields_and_hides_unlocked_fields_per_type() -> Result<()> {
        use egui::accesskit::Role;

        let dir = tempfile::tempdir()?;
        let db_path = dir.path().join("library.sqlite");
        let settings_path = dir.path().join("settings.json");
        let empty = Library::open(&db_path, false)?;
        let book1_id = changes::create(
            &db_path,
            "book",
            "Pierwsza książka",
            None,
            1,
            false,
            &empty.materials.files,
        )?;
        let book2_id = changes::create(
            &db_path,
            "book",
            "Druga książka",
            None,
            2,
            false,
            &empty.materials.files,
        )?;
        let article_id = changes::create(
            &db_path,
            "journalArticle",
            "Artykuł",
            None,
            3,
            false,
            &empty.materials.files,
        )?;
        let mut lib = Library::open(&db_path, false)?;
        let mut layout = crate::settings::Layout::load(settings_path.clone());
        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        ctx.enable_accesskit();
        let mut editor = Editor::default();

        let render = |editor: &mut Editor,
                      lib: &Library,
                      layout: &mut crate::settings::Layout,
                      id: &str,
                      events: Vec<egui::Event>| {
            let item = lib.publications.iter().find(|p| p.id == id).unwrap();
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(650., 2800.),
                )),
                events,
                ..Default::default()
            };
            let out = ctx.run(raw, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        editor.inspect(
                            ui,
                            lib,
                            item,
                            &BTreeSet::new(),
                            &mut Default::default(),
                            &mut layout.value.visible_fields,
                        );
                    });
                });
            });
            let mut texts = BTreeMap::new();
            for clipped in &out.shapes {
                if let egui::Shape::Text(ref text) = clipped.shape {
                    texts.insert(
                        text.galley.text().to_owned(),
                        clipped.shape.visual_bounding_rect(),
                    );
                }
            }
            let mut buttons = BTreeMap::new();
            if let Some(update) = &out.platform_output.accesskit_update {
                for (_, node) in &update.nodes {
                    if node.role() == Role::Button
                        && let (Some(label), Some(b)) = (node.label(), node.bounds())
                    {
                        buttons.insert(
                            label.to_owned(),
                            egui::Rect::from_min_max(
                                egui::pos2(b.x0 as f32, b.y0 as f32),
                                egui::pos2(b.x1 as f32, b.y1 as f32),
                            ),
                        );
                    }
                }
            }
            (texts, buttons)
        };
        let click = |editor: &mut Editor,
                     lib: &Library,
                     layout: &mut crate::settings::Layout,
                     id: &str,
                     pos: egui::Pos2| {
            for pressed in [true, false] {
                render(
                    editor,
                    lib,
                    layout,
                    id,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
        };
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };

        render(&mut editor, &lib, &mut layout, &book1_id, vec![]);
        let (texts, buttons) = render(&mut editor, &lib, &mut layout, &book1_id, vec![]);
        let place_lock = buttons["Odepnij pole: Miejsce"];
        let place_label = texts["Miejsce"];
        assert!(place_lock.right() <= place_label.left());
        assert!((place_lock.center().y - place_label.center().y).abs() < 4.);
        assert!(!buttons.contains_key("Przypnij pole: PMID"));
        assert!(!buttons.contains_key("Odepnij pole: PMID"));

        // Add PMID to book1 without closing the padlock: stays temporary for book1 only.
        click(
            &mut editor,
            &lib,
            &mut layout,
            &book1_id,
            texts["Dodaj pole…"].center(),
        );
        render(&mut editor, &lib, &mut layout, &book1_id, vec![]);
        render(
            &mut editor,
            &lib,
            &mut layout,
            &book1_id,
            vec![egui::Event::Text("pmid".into())],
        );
        render(
            &mut editor,
            &lib,
            &mut layout,
            &book1_id,
            vec![key(egui::Key::Enter)],
        );
        let (_, editing_buttons) = render(&mut editor, &lib, &mut layout, &book1_id, vec![]);
        assert!(editing_buttons.contains_key("Przypnij pole: PMID"));
        assert!(!layout.value.visible_fields["book"].contains("PMID"));
        render(
            &mut editor,
            &lib,
            &mut layout,
            &book1_id,
            vec![egui::Event::Text("12345678".into())],
        );
        render(
            &mut editor,
            &lib,
            &mut layout,
            &book1_id,
            vec![key(egui::Key::Enter)],
        );
        lib = Library::open(&db_path, false)?;
        let (_, book1_after) = render(&mut editor, &lib, &mut layout, &book1_id, vec![]);
        assert!(book1_after.contains_key("Przypnij pole: PMID"));

        // Second book does not show temporary PMID until it is pinned.
        render(&mut editor, &lib, &mut layout, &book2_id, vec![]);
        let (_, book2_before) = render(&mut editor, &lib, &mut layout, &book2_id, vec![]);
        assert!(!book2_before.contains_key("Odepnij pole: PMID"));
        assert!(!book2_before.contains_key("Przypnij pole: PMID"));

        // Close padlock on book1's PMID -> permanently pinned for all books.
        render(&mut editor, &lib, &mut layout, &book1_id, vec![]);
        let (_, book1_btns) = render(&mut editor, &lib, &mut layout, &book1_id, vec![]);
        click(
            &mut editor,
            &lib,
            &mut layout,
            &book1_id,
            book1_btns["Przypnij pole: PMID"].center(),
        );
        assert!(layout.value.visible_fields["book"].contains("PMID"));
        let (_, book1_pinned) = render(&mut editor, &lib, &mut layout, &book1_id, vec![]);
        assert!(book1_pinned.contains_key("Odepnij pole: PMID"));

        render(&mut editor, &lib, &mut layout, &book2_id, vec![]);
        let (_, book2_after_pin) = render(&mut editor, &lib, &mut layout, &book2_id, vec![]);
        assert!(book2_after_pin.contains_key("Odepnij pole: PMID"));

        // Unlock default empty field (Miejsce) and system timestamp (Data dodania) on book2 -> hidden on books.
        click(
            &mut editor,
            &lib,
            &mut layout,
            &book2_id,
            book2_after_pin["Odepnij pole: Miejsce"].center(),
        );
        let (_, book2_no_place) = render(&mut editor, &lib, &mut layout, &book2_id, vec![]);
        assert!(!layout.value.visible_fields["book"].contains("place"));
        assert!(!book2_no_place.contains_key("Odepnij pole: Miejsce"));

        click(
            &mut editor,
            &lib,
            &mut layout,
            &book2_id,
            book2_no_place["Odepnij pole: Data dodania"].center(),
        );
        let (book2_texts, book2_no_added) =
            render(&mut editor, &lib, &mut layout, &book2_id, vec![]);
        assert!(!layout.value.visible_fields["book"].contains("dateAdded"));
        assert!(!book2_no_added.contains_key("Odepnij pole: Data dodania"));

        // Re-add hidden Data dodania via "Dodaj pole…".
        click(
            &mut editor,
            &lib,
            &mut layout,
            &book2_id,
            book2_texts["Dodaj pole…"].center(),
        );
        render(&mut editor, &lib, &mut layout, &book2_id, vec![]);
        render(
            &mut editor,
            &lib,
            &mut layout,
            &book2_id,
            vec![egui::Event::Text("data dod".into())],
        );
        render(
            &mut editor,
            &lib,
            &mut layout,
            &book2_id,
            vec![key(egui::Key::Enter)],
        );
        assert!(layout.value.visible_fields["book"].contains("dateAdded"));
        let (_, book2_restored_added) = render(&mut editor, &lib, &mut layout, &book2_id, vec![]);
        assert!(book2_restored_added.contains_key("Odepnij pole: Data dodania"));

        // Other document types keep their own field visibility.
        render(&mut editor, &lib, &mut layout, &article_id, vec![]);
        let (_, article_btns) = render(&mut editor, &lib, &mut layout, &article_id, vec![]);
        assert!(article_btns.contains_key("Odepnij pole: PMID"));
        assert!(article_btns.contains_key("Odepnij pole: Data dodania"));

        layout.save();
        let reloaded = crate::settings::Layout::load(settings_path);
        assert!(reloaded.value.visible_fields["book"].contains("PMID"));
        assert!(reloaded.value.visible_fields["book"].contains("dateAdded"));
        assert!(!reloaded.value.visible_fields["book"].contains("place"));
        Ok(())
    }
}
