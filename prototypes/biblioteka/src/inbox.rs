mod copies;
mod inspect;
pub(crate) use inspect::embedded_metadata;
pub(crate) use inspect::{editions, isbns};
pub(crate) mod storage;

use crate::{Library, ai, catalog, material_view, pdf};
use anyhow::{Context, Result, ensure};
use eframe::egui;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    sync::mpsc,
    time::{Duration, Instant},
};
use storage::Stamp;

pub(crate) fn file_error(error: &anyhow::Error, path: &Path) -> String {
    if let Some(io) = error.root_cause().downcast_ref::<std::io::Error>()
        && io.kind() == std::io::ErrorKind::NotFound
    {
        return if error.chain().count() > 1 {
            format!("{error} Nie znaleziono wymaganego pliku lub folderu.")
        } else {
            format!(
                "Nie znaleziono pliku lub folderu potrzebnego do obsługi {}.",
                path.display()
            )
        };
    }
    format!("{error:#}")
}

enum Event {
    Status(String),
    Metadata(Value),
    Numbers(BTreeSet<String>),
    Edition(Value),
    Saved(String),
    Attached(String),
    End(String),
}

enum Task {
    Inspect,
    Scan,
    Lookup(String),
    Save(PathBuf, Stamp, Value),
    Attach(PathBuf, Stamp, Value, storage::Placement),
}

/// A finished approval of an inbox row.
enum Finished {
    Imported(String),
    Attached(String),
}

/// Assigning the row's PDF to an existing description (UC-039).
enum AttachStep {
    Pick(crate::attach::Picker),
    Confirm(crate::attach::Prompt),
}

struct Row {
    kind: Option<String>,
    collection: Option<String>,
    path: PathBuf,
    stamp: Option<Stamp>,
    status: String,
    copy_notice: String,
    drafts: Vec<Value>,
    choice: usize,
    numbers: BTreeSet<String>,
    numbers_ready: bool,
    receiver: Option<mpsc::Receiver<Event>>,
    queued: bool,
    saving: bool,
    saved: bool,
    attach: Option<AttachStep>,
}

impl Row {
    fn new(path: PathBuf) -> Self {
        Self {
            kind: None,
            collection: None,
            path,
            stamp: None,
            status: "W kolejce".into(),
            copy_notice: String::new(),
            drafts: vec![],
            choice: 0,
            numbers: Default::default(),
            numbers_ready: false,
            receiver: None,
            queued: true,
            saving: false,
            saved: false,
            attach: None,
        }
    }
    fn start(&mut self, ctx: &egui::Context, task: Task) {
        self.queued = false;
        if matches!(task, Task::Inspect) {
            match Stamp::read(&self.path) {
                Ok(stamp) => self.stamp = Some(stamp),
                Err(e) => {
                    self.status = file_error(&e, &self.path);
                    return;
                }
            }
        }
        self.saving = matches!(task, Task::Save(..) | Task::Attach(..));
        self.status = match &task {
            Task::Inspect => "Odczyt metadanych PDF",
            Task::Scan => "Szukam ISBN w całym PDF-ie",
            Task::Lookup(_) => "Wyszukiwanie wydania",
            Task::Save(..) => "Zapis opisu i przenoszenie PDF-u",
            Task::Attach(..) => "Przypisywanie PDF-u do opisu",
        }
        .into();
        let (tx, rx) = mpsc::channel();
        self.receiver = Some(rx);
        let ctx = ctx.clone();
        let path = self.path.clone();
        std::thread::spawn(move || {
            let send = |e| {
                let ok = tx.send(e).is_ok();
                ctx.request_repaint();
                ok
            };
            let work = || -> Result<String> {
                let isbn = match task {
                    Task::Inspect => {
                        let (draft, mut numbers) = inspect::metadata(&path)?;
                        if !send(Event::Metadata(draft)) {
                            return Ok(String::new());
                        }
                        if numbers.is_empty() {
                            send(Event::Status("Szukam ISBN na pierwszych stronach".into()));
                            numbers = inspect::front(&path)?;
                        }
                        send(Event::Numbers(numbers.clone()));
                        if numbers.len() != 1 {
                            return Ok(if numbers.is_empty() {
                                "Szkic gotowy · brak ISBN"
                            } else {
                                "Znaleziono kilka ISBN · wybierz wydanie"
                            }
                            .into());
                        }
                        let isbn = numbers.into_iter().next().unwrap();
                        send(Event::Status(format!("Wyszukiwanie wydania · {isbn}")));
                        isbn
                    }
                    Task::Scan => {
                        let numbers = inspect::isbns(&pdf::plain_text(&path)?);
                        let count = numbers.len();
                        send(Event::Numbers(numbers.clone()));
                        if let Some(isbn) = numbers.into_iter().next().filter(|_| count == 1) {
                            isbn
                        } else {
                            return Ok(format!(
                                "Pełny tekst · znalezione numery: {count}. Sprawdź, którego wydania dotyczy numer."
                            ));
                        }
                    }
                    Task::Lookup(isbn) => isbn,
                    Task::Save(db, stamp, doc) => {
                        let (n, id) =
                            storage::accept(&db, &path, &stamp, doc, ai::names::Updates::empty())?;
                        send(Event::Saved(id));
                        return Ok(format!("Zaimportowano · {n:04}.pdf"));
                    }
                    Task::Attach(db, stamp, base, placement) => {
                        let to = storage::attach(&db, &path, &stamp, &base, &placement)?;
                        send(Event::Attached(
                            base["key"].as_str().unwrap_or_default().to_owned(),
                        ));
                        return Ok(format!("Przypisano · {}", material_view::filename(&to)));
                    }
                };
                let mut errors = Vec::new();
                let editions = inspect::editions(&isbn, |s| {
                    if s.contains(": ") {
                        errors.push(s.clone());
                    }
                    send(Event::Status(s))
                });
                let count = editions.len();
                for doc in editions {
                    send(Event::Edition(doc));
                }
                if count == 0 && !errors.is_empty() {
                    return Ok(format!("Brak wyniku · {}", errors.join(" · ")));
                }
                Ok(format!("ISBN {isbn} · znalezione wydania: {count}"))
            };
            send(Event::End(work().unwrap_or_else(|e| file_error(&e, &path))));
        });
    }

    fn poll(&mut self) -> Option<Finished> {
        let rx = self.receiver.as_ref()?;
        let mut saved = None;
        loop {
            match rx.try_recv() {
                Ok(Event::Status(s)) => self.status = s,
                Ok(Event::Metadata(d)) => self.drafts = vec![d],
                Ok(Event::Numbers(n)) => {
                    self.numbers_ready = true;
                    self.numbers.extend(n);
                    if self.numbers.len() == 1
                        && let Some(local) = self.drafts.first_mut()
                    {
                        local["extra"] = json!(format!("ISBN: {}", self.numbers.first().unwrap()));
                    }
                }
                Ok(Event::Edition(d)) => {
                    if !self.drafts.contains(&d) {
                        self.drafts.push(d)
                    }
                }
                Ok(Event::Saved(id)) => {
                    self.saved = true;
                    saved = Some(Finished::Imported(id));
                }
                Ok(Event::Attached(id)) => {
                    self.saved = true;
                    saved = Some(Finished::Attached(id));
                }
                Ok(Event::End(s)) => {
                    self.status = s;
                    break;
                }
                Err(mpsc::TryRecvError::Empty) => return saved,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.status = "Przerwano zadanie.".into();
                    break;
                }
            }
        }
        self.saving = false;
        self.receiver = None;
        saved
    }

    fn details(
        &mut self,
        ui: &mut egui::Ui,
        lib: &Library,
        visible_fields: &BTreeMap<String, BTreeSet<String>>,
    ) -> Option<ai::Panel> {
        if self.saved || self.saving {
            return None;
        }
        if let Some(step) = self.attach.take() {
            self.attach = self.attach_step(ui, lib, step);
            return None;
        }
        egui::ComboBox::from_label("Kolekcja docelowa")
            .selected_text(
                self.collection
                    .as_deref()
                    .map(|id| crate::collections::collection_path(lib, id))
                    .unwrap_or_else(|| "Bez kolekcji".into()),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.collection, None, "Bez kolekcji");
                let mut choices: Vec<_> = lib
                    .collections
                    .iter()
                    .map(|c| (crate::collections::collection_path(lib, &c.id), &c.id))
                    .collect();
                choices.sort();
                for (path, id) in choices {
                    ui.selectable_value(&mut self.collection, Some(id.clone()), path);
                }
            });
        if self.drafts.len() > 1 {
            ui.label("Źródło opisu");
            for (i, d) in self.drafts.iter().enumerate() {
                let source = d["libraryCatalog"].as_str().unwrap_or("Metadane PDF");
                ui.radio_value(
                    &mut self.choice,
                    i,
                    format!("{source} · {}", d["title"].as_str().unwrap_or("")),
                );
            }
        }
        let mut approve = false;
        let mut active_kind = None;
        if let Some(doc) = self.drafts.get_mut(self.choice) {
            ui.label("Typ opisu");
            let current = self
                .kind
                .as_deref()
                .or(doc["itemType"].as_str())
                .unwrap_or("document");
            let mut selected = current.to_owned();
            crate::editor::choose_type(ui, &mut selected);
            if selected != current {
                self.kind = Some(selected.clone());
            }
            active_kind = Some(selected);
            ui.label("Tytuł opisu");
            if let Value::String(title) = &mut doc["title"] {
                ui.text_edit_singleline(title);
            }
            let authors = doc["creators"]
                .as_array()
                .into_iter()
                .flatten()
                .map(crate::editor::creator_name)
                .collect::<Vec<_>>()
                .join(", ");
            if !authors.is_empty() {
                ui.label(authors);
            }
            approve = doc["title"].as_str().is_some_and(|s| !s.trim().is_empty())
                && lib.materials.root.is_some();
        }
        let numbers: Vec<_> = self.numbers.iter().cloned().collect();
        ui.horizontal_wrapped(|ui| {
            for n in numbers {
                if ui
                    .add_enabled(
                        self.receiver.is_none(),
                        egui::Button::new(format!("Szukaj {n}")),
                    )
                    .clicked()
                {
                    if let Some(doc) = self.drafts.first_mut() {
                        doc["extra"] = json!(format!("ISBN: {n}"));
                    }
                    self.start(ui.ctx(), Task::Lookup(n));
                }
            }
        });
        if lib.materials.root.is_none() {
            ui.weak("Przed zatwierdzeniem wskaż katalog materiałów w menu Materiały.");
        }
        let mut ai = None;
        let mut commit = false;
        ui.horizontal_wrapped(|ui| {
            let labels = [
                "Szukaj ISBN w całym PDF",
                "Opis z pliku…",
                "Przypisz do opisu…",
                "Zatwierdź i przenieś PDF",
            ];
            let w = catalog::button_group_width(ui, &labels, egui::TextStyle::Button);
            let btn = |s| egui::Button::new(s).min_size(egui::vec2(w, 26.));
            if ui
                .add_enabled(
                    self.receiver.is_none() && self.stamp.is_some(),
                    btn(labels[0]),
                )
                .clicked()
            {
                self.start(ui.ctx(), Task::Scan);
            }
            if ui
                .add_enabled(
                    self.stamp.is_some()
                        && (self.numbers_ready || self.receiver.is_none() && !self.queued),
                    btn(labels[1]),
                )
                .clicked()
                && let Some(s) = &self.stamp
            {
                match ai::Panel::inbox(
                    &self.path,
                    s.clone(),
                    self.collection.clone(),
                    self.kind.clone(),
                    self.drafts.get(self.choice),
                ) {
                    Ok(p) => ai = Some(p),
                    Err(e) => self.status = e.to_string(),
                }
            }
            if ui
                .add_enabled(
                    self.stamp.is_some()
                        && lib.materials.root.is_some()
                        && (self.numbers_ready || self.receiver.is_none()),
                    btn(labels[2]),
                )
                .clicked()
            {
                let query = self
                    .drafts
                    .get(self.choice)
                    .and_then(|d| d["title"].as_str())
                    .filter(|t| !t.trim().is_empty())
                    .map(str::to_owned)
                    .unwrap_or_else(|| {
                        self.path
                            .file_stem()
                            .map(|s| s.to_string_lossy().into_owned())
                            .unwrap_or_default()
                    });
                self.attach = Some(AttachStep::Pick(crate::attach::Picker::new(query)));
            }
            if ui
                .add_enabled(
                    approve,
                    catalog::confirm_button(labels[3]).min_size(egui::vec2(w, 26.)),
                )
                .clicked()
            {
                commit = true;
            }
        });
        if let (Some(kind), Some(doc)) = (active_kind.as_deref(), self.drafts.get_mut(self.choice))
        {
            let non_empty: BTreeSet<String> = doc
                .as_object()
                .into_iter()
                .flatten()
                .filter(|(_, v)| v.as_str().is_some_and(|s| !s.is_empty()))
                .map(|(k, _)| k.clone())
                .collect();
            let fields = crate::editor::draft_fields(kind, &non_empty, visible_fields);
            let show_field = |ui: &mut egui::Ui, doc: &mut Value, field: &str| {
                let label = crate::editor::field_label(field);
                ui.label(egui::RichText::new(label).size(12.).color(catalog::MUTED));
                let mut text = doc[field].as_str().unwrap_or("").to_owned();
                let id = ui.make_persistent_id(("inbox-field", &self.path, self.choice, field));
                let response = if crate::field_suggestions::supports(field) {
                    crate::field_suggestions::edit(ui, lib, field, id, &mut text, false)
                } else if matches!(field, "abstractNote" | "extra") {
                    ui.add(
                        egui::TextEdit::multiline(&mut text)
                            .id(id)
                            .desired_rows(2)
                            .desired_width(f32::INFINITY),
                    )
                } else {
                    ui.add(
                        egui::TextEdit::singleline(&mut text)
                            .id(id)
                            .desired_width(f32::INFINITY),
                    )
                };
                ui.ctx().accesskit_node_builder(response.id, |node| {
                    node.set_label(label);
                });
                if response.changed() {
                    if text.is_empty() {
                        if let Some(obj) = doc.as_object_mut() {
                            obj.remove(field);
                        }
                    } else {
                        doc[field] = json!(text);
                    }
                }
            };
            if ui.available_width() >= 480. {
                for pair in fields.chunks(2) {
                    ui.columns(2, |cols| {
                        show_field(&mut cols[0], doc, pair[0]);
                        if let Some(&second) = pair.get(1) {
                            show_field(&mut cols[1], doc, second);
                        }
                    });
                }
            } else {
                for field in fields {
                    show_field(ui, doc, field);
                }
            }
        }
        if commit && let Some(s) = &self.stamp {
            let mut record = self.drafts[self.choice].clone();
            if let Some(kind) = &self.kind {
                // A leading year in fresh PDF metadata is not an existing catalogue number.
                let abstract_note = record.as_object_mut().unwrap().remove("abstractNote");
                match crate::changes::convert_type(&record, kind) {
                    Ok(converted) => record = converted,
                    Err(error) => {
                        self.status = error.to_string();
                        return ai;
                    }
                }
                if let Some(note) = abstract_note {
                    record["abstractNote"] = note;
                }
            }
            record = crate::extra_fields::wire(record);
            record["collections"] = json!(self.collection.iter().collect::<Vec<_>>());
            self.start(ui.ctx(), Task::Save(lib.path.clone(), s.clone(), record));
        }
        ai
    }

    fn attach_step(
        &mut self,
        ui: &mut egui::Ui,
        lib: &Library,
        step: AttachStep,
    ) -> Option<AttachStep> {
        use crate::attach::{Decision, Pick, Prompt, Target};
        match step {
            AttachStep::Pick(mut picker) => match picker.show(ui, lib) {
                Some(Pick::Cancel) => None,
                Some(Pick::Chosen(id)) => {
                    let prompt =
                        self.stamp
                            .clone()
                            .context("Brak odczytu PDF-u.")
                            .and_then(|stamp| {
                                Ok(Prompt {
                                    source: self.path.clone(),
                                    stamp,
                                    target: Target::read(lib, &id)?,
                                })
                            });
                    match prompt {
                        Ok(prompt) => Some(AttachStep::Confirm(prompt)),
                        Err(e) => {
                            picker.error = Some(format!("{e:#}"));
                            Some(AttachStep::Pick(picker))
                        }
                    }
                }
                None => Some(AttachStep::Pick(picker)),
            },
            AttachStep::Confirm(prompt) => match prompt.show(ui) {
                Some(Decision::Cancel) => None,
                Some(Decision::Apply(placement)) => {
                    self.start(
                        ui.ctx(),
                        Task::Attach(
                            lib.path.clone(),
                            prompt.stamp,
                            prompt.target.base,
                            placement,
                        ),
                    );
                    None
                }
                None => Some(AttachStep::Confirm(prompt)),
            },
        }
    }
}

#[derive(Default)]
pub struct Inbox {
    pub imported: Option<(String, Option<String>)>,
    /// An existing description that received a PDF from the folder.
    pub attached: Option<String>,
    pub open: bool,
    rows: Vec<Row>,
    message: String,
    ai: Option<(usize, ai::Panel)>,
    folder: Option<PathBuf>,
    material_root: Option<PathBuf>,
    default_collection: Option<String>,
    scan: Option<mpsc::Receiver<Result<Scan, String>>>,
    next_refresh: Option<Instant>,
    failed_moves: std::collections::BTreeMap<PathBuf, String>,
}

struct Scan {
    rows: Vec<Row>,
    resumed: bool,
    failed_moves: std::collections::BTreeMap<PathBuf, String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_message_names_the_pdf() {
        let err = anyhow::Error::from(std::io::Error::from_raw_os_error(2));
        let message = file_error(&err, Path::new("Pomoce.pdf"));
        assert!(message.contains("Nie znaleziono") && message.contains("Pomoce.pdf"));
        assert!(!message.contains("os error"));
    }

    #[test]
    fn reopening_folder_preserves_in_progress_draft_and_discards_missing_file() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let lib = Library::open(&dir.path().join("db"), false)?;
        let path = dir.path().join("pozostaje.pdf");
        fs::write(&path, "pdf")?;
        let mut row = Row::new(path.clone());
        row.queued = false;
        row.stamp = Some(Stamp::read(&path)?);
        row.collection = Some("P".into());
        row.drafts = vec![json!({"title":"Poprawiony tytuł"})];
        let (_worker, rx) = mpsc::channel();
        row.receiver = Some(rx);
        let mut inbox = Inbox::default();
        inbox.rows = vec![row, Row::new(dir.path().join("przeniesiony.pdf"))];
        let ctx = egui::Context::default();
        inbox.start(&ctx, dir.path(), &lib, None);
        let start = std::time::Instant::now();
        while inbox.scan.is_some() {
            inbox.tick(&ctx);
            assert!(start.elapsed().as_secs() < 5);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(inbox.rows.len(), 1);
        assert_eq!(inbox.rows[0].path, path);
        assert_eq!(inbox.rows[0].collection.as_deref(), Some("P"));
        assert_eq!(inbox.rows[0].drafts[0]["title"], "Poprawiony tytuł");
        assert!(inbox.rows[0].receiver.is_some());
        fs::remove_file(&path)?;
        inbox.next_refresh = Some(Instant::now());
        while !inbox.rows.is_empty() {
            inbox.tick(&ctx);
            assert!(start.elapsed().as_secs() < 5);
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(inbox.message, "Liczba PDF-ów: 0");
        Ok(())
    }

    #[test]
    fn pending_moves_only_mark_files_present_in_the_folder() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let folder = dir.path().join("import");
        fs::create_dir(&folder)?;
        let present = folder.join("blokada.PDF");
        let external = dir.path().join("inny.pdf");
        fs::write(&present, "pdf")?;
        fs::write(&external, "pdf")?;
        let failed = [present.clone(), external, folder.join("brak.pdf")]
            .into_iter()
            .map(|path| (path, "Oczekujące przeniesienie".into()))
            .collect();
        let result = list_folder(&folder, failed)?;
        assert_eq!(result.rows.len(), 1);
        assert_eq!(result.rows[0].path, present);
        assert!(!result.rows[0].queued);
        assert_eq!(result.rows[0].status, "Oczekujące przeniesienie");
        Ok(())
    }

    #[test]
    fn inbox_and_file_draft_follow_visible_fields_from_settings() -> Result<()> {
        use egui::accesskit::Role;

        let dir = tempfile::tempdir()?;
        let db_path = dir.path().join("lib.db");
        let root = dir.path().join("katalog");
        let folder = dir.path().join("import");
        fs::create_dir(&root)?;
        fs::create_dir(&folder)?;
        let pdf_path = folder.join("Studium.pdf");
        fs::write(&pdf_path, pdf::tests::fixture())?;
        let mut lib = Library::open(&db_path, false)?;
        lib.materials.configure(&db_path, &root)?;

        let mut visible_fields = crate::editor::default_visible_fields();
        visible_fields.insert(
            "document".into(),
            BTreeSet::from(["publisher".into(), "dateAdded".into()]),
        );
        visible_fields.insert(
            "journalArticle".into(),
            BTreeSet::from(["ISBN".into(), "PMID".into()]),
        );

        let mut row = Row::new(pdf_path.clone());
        row.queued = false;
        row.numbers_ready = true;
        row.stamp = Some(Stamp::read(&pdf_path)?);
        row.drafts = vec![
            json!({"itemType":"document","title":"Studium","creators":[],"tags":[],"relations":{}}),
        ];
        let mut inbox = Inbox {
            open: true,
            rows: vec![row],
            folder: Some(folder.clone()),
            material_root: Some(root.clone()),
            ..Default::default()
        };

        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        ctx.enable_accesskit();

        let render = |inbox: &mut Inbox, events: Vec<egui::Event>| {
            let mut share = 0.42;
            let mut model = crate::ai::DEFAULT_MODEL.to_owned();
            let out = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(840., 900.),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        inbox.show(ui, &lib, &mut share, &mut model, &visible_fields);
                    });
                },
            );
            let mut texts = BTreeMap::new();
            for clipped in &out.shapes {
                if let egui::Shape::Text(ref t) = clipped.shape {
                    texts.insert(
                        t.galley.text().to_owned(),
                        clipped.shape.visual_bounding_rect(),
                    );
                }
            }
            let mut inputs = BTreeMap::new();
            if let Some(update) = &out.platform_output.accesskit_update {
                for (_, node) in &update.nodes {
                    if node.role() == Role::TextInput
                        && let (Some(label), Some(b)) = (node.label(), node.bounds())
                    {
                        inputs.insert(
                            label.to_owned(),
                            egui::Rect::from_min_max(
                                egui::pos2(b.x0 as f32, b.y0 as f32),
                                egui::pos2(b.x1 as f32, b.y1 as f32),
                            ),
                        );
                    }
                }
            }
            (texts, inputs)
        };
        let click = |inbox: &mut Inbox, pos: egui::Pos2| {
            for pressed in [true, false] {
                render(
                    inbox,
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

        render(&mut inbox, vec![]);
        let (texts, inputs) = render(&mut inbox, vec![]);
        assert!(inputs.contains_key("Wydawca"));
        assert!(!inputs.contains_key("Miejsce"));
        assert!(!inputs.contains_key("ISBN"));
        assert!(!inputs.contains_key("PMID"));
        assert!(!inputs.contains_key("Data dodania"));

        // Switch document type from Dokument to Artykuł w czasopiśmie: fields match journalArticle settings.
        click(&mut inbox, texts["Dokument"].center());
        let (menu, _) = render(&mut inbox, vec![]);
        click(&mut inbox, menu["Artykuł z czasopisma"].center());
        let (article_texts, article_inputs) = render(&mut inbox, vec![]);
        assert!(article_inputs.contains_key("ISBN"));
        assert!(article_inputs.contains_key("PMID"));
        assert!(!article_inputs.contains_key("Wydawca"));
        assert!(!article_inputs.contains_key("Miejsce"));

        // Open "Opis z pliku…" -> "Opis z metadanych" and verify the same visible_fields apply.
        click(&mut inbox, article_texts["Opis z pliku…"].center());
        let (ai_texts, _) = render(&mut inbox, vec![]);
        click(&mut inbox, ai_texts["Opis z metadanych"].center());
        let start = Instant::now();
        let ai_inputs = loop {
            let (t, inp) = render(&mut inbox, vec![]);
            if t.keys()
                .any(|k| k.contains("Przygotowano szkic z danych pliku."))
            {
                break inp;
            }
            assert!(start.elapsed().as_secs() < 10);
            std::thread::sleep(Duration::from_millis(10));
        };
        assert!(ai_inputs.contains_key("Tytuł"));
        assert!(ai_inputs.contains_key("ISBN"));
        assert!(ai_inputs.contains_key("PMID"));
        assert!(!ai_inputs.contains_key("Wydawca"));
        assert!(!ai_inputs.contains_key("Miejsce"));
        assert!(!ai_inputs.contains_key("Data dodania"));

        // Return to inbox, fill custom pinned ISBN (non-native for journalArticle) and PMID, and approve.
        let (ai_texts, _) = render(&mut inbox, vec![]);
        click(&mut inbox, ai_texts["Wróć"].center());
        let (back_texts, back_inputs) = render(&mut inbox, vec![]);
        click(&mut inbox, back_inputs["ISBN"].center());
        render(&mut inbox, vec![egui::Event::Text("9788382321005".into())]);
        click(&mut inbox, back_inputs["PMID"].center());
        render(&mut inbox, vec![egui::Event::Text("98765432".into())]);
        click(&mut inbox, back_texts["Zatwierdź i przenieś PDF"].center());
        let start = Instant::now();
        while !inbox.rows[0].saved {
            inbox.tick(&ctx);
            assert!(start.elapsed().as_secs() < 10, "{}", inbox.rows[0].status);
            std::thread::sleep(Duration::from_millis(10));
        }

        let reloaded = Library::open(&db_path, false)?;
        assert_eq!(reloaded.publications.len(), 1);
        let saved = crate::extra_fields::view(&crate::changes::data(
            &crate::changes::database(&db_path)?,
            &reloaded.publications[0].id,
        )?);
        assert_eq!(saved["itemType"], "journalArticle");
        assert_eq!(saved["ISBN"], "9788382321005");
        assert_eq!(saved["PMID"], "98765432");
        Ok(())
    }
}

fn scan(folder: &Path, db: &Path, root: Option<&Path>) -> Result<Scan> {
    if let Some(root) = root {
        ensure!(
            crate::file_jobs::identity(root)? != crate::file_jobs::identity(folder)?,
            "Wskaż osobny folder importowy."
        );
    }
    let (resumed, failed) = storage::resume(db)?;
    let mut snapshot = list_folder(folder, failed.into_iter().collect())?;
    copies::check(&mut snapshot.rows, root, &Default::default());
    snapshot.resumed = resumed;
    Ok(snapshot)
}

fn list_folder(
    folder: &Path,
    failed_moves: std::collections::BTreeMap<PathBuf, String>,
) -> Result<Scan> {
    let mut rows = vec![];
    for entry in fs::read_dir(folder).context("Nie można odczytać folderu importowego.")? {
        let e = entry?;
        if e.file_type()?.is_file() && material_view::is_pdf(&e.path()) {
            let mut row = Row::new(e.path());
            if let Some(message) = failed_moves.get(&row.path) {
                row.queued = false;
                row.status.clone_from(message);
            } else {
                row.stamp = Stamp::read(&row.path).ok();
            }
            rows.push(row);
        }
    }
    rows.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(Scan {
        rows,
        resumed: false,
        failed_moves,
    })
}

impl Inbox {
    pub fn start(
        &mut self,
        ctx: &egui::Context,
        folder: &Path,
        lib: &Library,
        collection: Option<&str>,
    ) {
        if self.default_collection.as_deref() != collection {
            self.default_collection = collection.map(str::to_owned);
            for row in &mut self.rows {
                row.collection.clone_from(&self.default_collection);
            }
        }
        self.open = true;
        self.folder = Some(folder.into());
        self.message = "Sprawdzanie folderu…".into();
        self.next_refresh = None;
        let folder = folder.to_owned();
        let db = lib.path.clone();
        let root = lib.materials.root.clone();
        self.material_root.clone_from(&root);
        self.read_async(ctx, move || scan(&folder, &db, root.as_deref()));
    }

    fn read_async(
        &mut self,
        ctx: &egui::Context,
        read: impl FnOnce() -> Result<Scan> + Send + 'static,
    ) {
        let ctx = ctx.clone();
        let (tx, rx) = mpsc::channel();
        self.scan = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(read().map_err(|e| format!("{e:#}")));
            ctx.request_repaint();
        });
    }

    pub fn tick(&mut self, ctx: &egui::Context) -> bool {
        let mut changed = false;
        let browsing = self.open && self.ai.is_none() && !self.rows.iter().any(|r| r.saving);
        if browsing
            && self.scan.is_none()
            && let Some(next) = self.next_refresh
        {
            if Instant::now() >= next
                && let Some(folder) = self.folder.clone()
            {
                let failed = self.failed_moves.clone();
                let root = self.material_root.clone();
                let previous = self
                    .rows
                    .iter()
                    .map(|r| (r.path.clone(), (r.stamp.clone(), r.copy_notice.clone())))
                    .collect();
                self.read_async(ctx, move || {
                    let mut scan = list_folder(&folder, failed)?;
                    copies::check(&mut scan.rows, root.as_deref(), &previous);
                    Ok(scan)
                });
            } else {
                ctx.request_repaint_after(next.saturating_duration_since(Instant::now()));
            }
        }
        if browsing && let Some(rx) = &self.scan {
            match rx.try_recv() {
                Ok(result) => {
                    self.scan = None;
                    match result {
                        Ok(scan) => {
                            let interval = Duration::from_secs(2);
                            self.next_refresh = Some(Instant::now() + interval);
                            ctx.request_repaint_after(interval);
                            self.failed_moves = scan.failed_moves;
                            self.message = format!("Liczba PDF-ów: {}", scan.rows.len());
                            let mut previous: std::collections::HashMap<_, _> =
                                self.rows.drain(..).map(|r| (r.path.clone(), r)).collect();
                            self.rows = scan
                                .rows
                                .into_iter()
                                .map(|mut fresh| {
                                    fresh.collection.clone_from(&self.default_collection);
                                    previous
                                        .remove(&fresh.path)
                                        .filter(|r| {
                                            !r.saved
                                                && fresh.queued
                                                && fresh.stamp.is_some()
                                                && fresh.stamp == r.stamp
                                        })
                                        .map(|mut row| {
                                            row.copy_notice =
                                                std::mem::take(&mut fresh.copy_notice);
                                            row
                                        })
                                        .unwrap_or(fresh)
                                })
                                .collect();
                            changed = scan.resumed;
                        }
                        Err(e) => {
                            self.rows.clear();
                            self.message = e;
                        }
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.scan = None;
                    self.message = "Przerwano odczyt folderu.".into();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        let mut workers = 0;
        for r in &mut self.rows {
            if let Some(done) = r.poll() {
                match done {
                    Finished::Imported(id) => self.imported = Some((id, r.collection.clone())),
                    Finished::Attached(id) => self.attached = Some(id),
                }
                self.open = false;
                changed = true;
            }
            workers += usize::from(r.receiver.is_some());
        }
        for r in self
            .rows
            .iter_mut()
            .filter(|r| r.queued && r.attach.is_none())
            .take(2usize.saturating_sub(workers))
        {
            r.start(ctx, Task::Inspect);
        }
        changed
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        lib: &Library,
        preview_share: &mut f32,
        ai_model: &mut String,
        visible_fields: &BTreeMap<String, BTreeSet<String>>,
    ) -> bool {
        if let Some((index, panel)) = &mut self.ai {
            let (keep, saved) = panel.show(ui, lib, preview_share, ai_model, visible_fields);
            if !keep {
                if saved {
                    let r = &mut self.rows[*index];
                    r.saved = true;
                    r.receiver = None;
                    self.imported = panel.imported.take().map(|id| (id, r.collection.clone()));
                    self.open = false;
                    r.status = "Zaimportowano opis z AI.".into();
                }
                self.ai = None;
            }
            return saved;
        }
        ui.horizontal_wrapped(|ui| {
            ui.heading("Import z folderu");
            if ui
                .add_enabled(
                    !self.rows.iter().any(|r| r.saving),
                    egui::Button::new("Wróć do biblioteki"),
                )
                .clicked()
            {
                self.open = false;
            }
        });
        if let Some(folder) = &self.folder {
            ui.label(folder.display().to_string());
        }
        ui.label(&self.message);
        if self.scan.is_some() && self.next_refresh.is_none() {
            ui.spinner();
            return false;
        }
        let saving = self.rows.iter().any(|r| r.saving);
        egui::ScrollArea::vertical()
            .id_salt("inbox_jobs")
            .drag_to_scroll(false)
            .show(ui, |ui| {
                for (i, r) in self.rows.iter_mut().enumerate() {
                    egui::CollapsingHeader::new(format!(
                        "{}  ·  {}{}{}",
                        material_view::filename(&r.path),
                        r.copy_notice,
                        if r.copy_notice.is_empty() {
                            ""
                        } else {
                            "  ·  "
                        },
                        r.status
                    ))
                    .id_salt(&r.path)
                    .default_open(i == 0)
                    .show(ui, |ui| {
                        let width = (ui.clip_rect().right() - ui.cursor().left()).max(120.);
                        ui.allocate_ui(egui::vec2(width, 0.), |ui| {
                            if !saving && let Some(ai) = r.details(ui, lib, visible_fields) {
                                self.ai = Some((i, ai));
                            }
                        });
                    });
                }
            });
        false
    }
}
