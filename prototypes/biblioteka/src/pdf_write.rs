use crate::{Library, catalog, changes};
use anyhow::{Context, Result, ensure};
use eframe::egui;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc,
    time::SystemTime,
};

pub(crate) fn description(ui: &mut egui::Ui, doc: &Value) {
    if let Some(title) = doc[crate::editor::title_field(doc)].as_str() {
        ui.heading(title);
    }
    for (key, value) in doc.as_object().into_iter().flatten() {
        if key == crate::editor::title_field(doc)
            || matches!(
                key.as_str(),
                "key" | "version" | "relations" | "collections" | "deleted"
            )
        {
            continue;
        }
        let text = crate::editor::display_value(key, value);
        if !text.trim().is_empty() && text != "—" {
            ui.strong(crate::editor::field_label(key));
            ui.label(text);
        }
    }
}

struct Entry {
    path: PathBuf,
    original: (u64, SystemTime),
    title: String,
    proposal: Value,
}

#[derive(Default)]
pub struct Batch {
    entries: Vec<Entry>,
    notes: Vec<String>,
    job: Option<mpsc::Receiver<Vec<String>>>,
    finished: bool,
}

impl Batch {
    pub fn open(lib: &Library, ids: &BTreeSet<String>) -> Result<Self> {
        let db = changes::database(&lib.path)?;
        let mut batch = Self::default();
        let mut files = BTreeMap::<PathBuf, BTreeSet<&str>>::new();
        for id in ids {
            let source = lib
                .chapters
                .links
                .get(id)
                .map_or(id.as_str(), |(parent, _)| parent.as_str());
            let mut found = false;
            if let Some(crate::materials::Number::Valid(number)) = lib.materials.numbers.get(id) {
                for path in lib
                    .materials
                    .files
                    .get(number)
                    .into_iter()
                    .flatten()
                    .filter(|p| crate::ai::is_pdf(p))
                {
                    files.entry(path.clone()).or_default().insert(source);
                    found = true;
                }
            }
            if !found {
                let name = lib
                    .publications
                    .iter()
                    .find(|p| &p.id == id)
                    .map_or(id.as_str(), |p| p.title.as_str());
                batch
                    .notes
                    .push(format!("{name} — brak powiązanego PDF-u."));
            }
        }
        for (path, sources) in files {
            if sources.len() != 1 {
                batch.notes.push(format!(
                    "{} — pominięto, wskazano różne opisy dla jednego pliku.",
                    path.display()
                ));
                continue;
            }
            let entry = (|| -> Result<Entry> {
                let doc = changes::data(&db, sources.first().unwrap())?;
                Ok(Entry {
                    original: stamp(&path)?,
                    title: doc[crate::editor::title_field(&doc)]
                        .as_str()
                        .unwrap_or("")
                        .into(),
                    proposal: proposed(&doc),
                    path: path.clone(),
                })
            })();
            match entry {
                Ok(entry) => batch.entries.push(entry),
                Err(e) => batch.notes.push(format!("{} — {e:#}", path.display())),
            }
        }
        Ok(batch)
    }

    pub fn show(&mut self, ui: &mut egui::Ui) -> (bool, bool) {
        ui.heading("Zbiorczy zapis metadanych do PDF");
        if let Some(rx) = &self.job {
            match rx.try_recv() {
                Err(mpsc::TryRecvError::Empty) => {
                    ui.spinner();
                    ui.label("Zapisywanie i sprawdzanie plików…");
                    return (false, false);
                }
                Ok(lines) => self.notes.extend(lines),
                Err(_) => self.notes.push("Przerwano zapis grupy.".into()),
            }
            self.job = None;
            self.finished = true;
        }
        for note in &self.notes {
            ui.label(note);
        }
        if self.finished {
            return (ui.button("Zamknij").clicked(), true);
        }
        for entry in &self.entries {
            ui.collapsing(
                format!("{} · {}", entry.path.display(), entry.title),
                |ui| {
                    if let Ok(doc) = serde_json::from_str(
                        entry.proposal["XMP-librarian:Record"]
                            .as_str()
                            .unwrap_or(""),
                    ) {
                        description(ui, &doc);
                    }
                },
            );
        }
        let mut close = false;
        ui.horizontal_wrapped(|ui| {
            let labels = ["Zapisz do PDF", "Anuluj"];
            let size = catalog::button_group_size(ui, &labels);
            if ui
                .add_enabled(
                    !self.entries.is_empty(),
                    catalog::confirm_button(labels[0]).min_size(size),
                )
                .clicked()
            {
                let entries = std::mem::take(&mut self.entries);
                let (tx, rx) = mpsc::channel();
                self.job = Some(rx);
                let ctx = ui.ctx().clone();
                std::thread::spawn(move || {
                    let mut lines = Vec::new();
                    for entry in entries {
                        let result = read(&entry.path).and_then(|before| {
                            if entry
                                .proposal
                                .as_object()
                                .unwrap()
                                .iter()
                                .all(|(k, v)| before[k] == *v)
                            {
                                return Ok("Bez zmian");
                            }
                            write(&entry.path, entry.original, &entry.proposal)?;
                            Ok("Zapisano")
                        });
                        lines.push(format!(
                            "{} — {}",
                            entry.path.display(),
                            result
                                .map(str::to_owned)
                                .unwrap_or_else(|e| format!("Błąd: {e:#}"))
                        ));
                    }
                    let _ = tx.send(lines);
                    ctx.request_repaint();
                });
            }
            close = ui
                .add(egui::Button::new(labels[1]).min_size(size))
                .clicked();
        });
        (close, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_verified_unicode_info_and_xmp_and_rejects_stale_preview() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("Zażółć książkę.pdf");
        fs::write(&path, crate::pdf::tests::fixture())?;
        let doc = json!({"title":"Źródła Łodzi","abstractNote":"Pierwsza linia.\nDruga linia.","creators":[{"creatorType":"author","firstName":"Łukasz","lastName":"Żak"},{"creatorType":"author","name":"Koło Źródeł"},{"creatorType":"editor","name":"Redakcja"}],"tags":[{"tag":"historia"},{"tag":"Łódź"}]});
        let mut doc = doc;
        doc["itemType"] = json!("book");
        doc["ISBN"] = json!("978-83-8232-035-0");
        doc["DOI"] = json!("10.1234/xyz");
        doc["language"] = json!("pl");
        doc["publisher"] = json!("Wydawnictwo Łódzkie");
        doc["seriesNumber"] = json!("XVII");
        let proposal = proposed(&doc);
        assert_eq!(
            proposal["XMP-dc:Creator"],
            json!(["Łukasz Żak", "Koło Źródeł"])
        );
        write(&path, stamp(&path)?, &proposal)?;
        assert_eq!(crate::pdf::page_count(&path)?, 2);
        let saved = read(&path)?;
        assert_eq!(
            crate::pdf::embedded_description(&path)?.as_ref(),
            doc.as_object()
        );
        assert_eq!(
            serde_json::from_str::<Value>(saved["XMP-librarian:Record"].as_str().unwrap())?,
            doc
        );
        assert_eq!(saved["XMP-dc:Type"], json!(["book"]));
        assert_eq!(saved["XMP-dc:Subject"], json!(["historia", "Łódź"]));
        assert_eq!(saved["PDF:Title"], "Źródła Łodzi");
        let second = proposed(&json!({"title":"Drugi tytuł"}));
        write(&path, stamp(&path)?, &second)?;
        assert_eq!(read(&path)?["PDF:Author"], "Łukasz Żak; Koło Źródeł");
        let stale = stamp(&path)?;
        let original = crate::pdf::tests::fixture();
        fs::write(&path, &original)?;
        assert!(crate::pdf::embedded_description(&path)?.is_none());
        assert!(write(&path, stale, &proposal).is_err());
        assert_eq!(fs::read_to_string(&path)?, original);
        Ok(())
    }
}

const TAGS: [(&str, &str, &str); 4] = [
    ("Tytuł", "PDF:Title", "XMP-dc:Title"),
    ("Autorzy", "PDF:Author", "XMP-dc:Creator"),
    ("Temat", "PDF:Subject", "XMP-dc:Description"),
    ("Słowa kluczowe", "PDF:Keywords", "XMP-dc:Subject"),
];

fn proposed(doc: &Value) -> Value {
    let authors: Vec<_> = doc["creators"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|person| person["creatorType"] == "author")
        .map(crate::editor::creator_name)
        .filter(|name| !name.trim().is_empty())
        .collect();
    let tags: Vec<_> = doc["tags"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| t["tag"].as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let mut result = json!({});
    for (field, pdf, xmp) in [
        (crate::editor::title_field(doc), "PDF:Title", "XMP-dc:Title"),
        ("abstractNote", "PDF:Subject", "XMP-dc:Description"),
    ] {
        if let Some(value) = doc[field].as_str().map(str::trim).filter(|s| !s.is_empty()) {
            result[pdf] = json!(value);
            result[xmp] = json!(value);
        }
    }
    if !authors.is_empty() {
        result["PDF:Author"] = json!(authors.join("; "));
        result["XMP-dc:Creator"] = json!(authors);
    }
    if !tags.is_empty() {
        result["PDF:Keywords"] = json!(tags.join("; "));
        result["XMP-dc:Subject"] = json!(tags);
    }
    for (field, tag) in [
        ("itemType", "XMP-dc:Type"),
        ("language", "XMP-dc:Language"),
        ("publisher", "XMP-dc:Publisher"),
    ] {
        if let Some(s) = doc[field].as_str().filter(|s| !s.trim().is_empty()) {
            result[tag] = json!([s]);
        }
    }
    for (field, tag) in [("DOI", "XMP-prism:DOI"), ("ISBN", "XMP-dc:Identifier")] {
        if let Some(s) = doc[field].as_str().filter(|s| !s.trim().is_empty()) {
            result[tag] = json!(s);
        }
    }
    result["XMP-librarian:Record"] = json!(doc.to_string());
    result
}

fn tool(dir: &Path, args: &[&OsStr]) -> Result<Vec<u8>> {
    let bundled = crate::ai::install_dir()?.join("Runtime/ExifTool/exiftool.exe");
    let exe = if bundled.is_file() {
        bundled
    } else {
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
            .filter(|d| d.is_absolute())
            .map(|d| d.join("exiftool.exe"))
            .find(|p| p.is_file())
            .context("Brak programu Runtime/ExifTool/exiftool.exe.")?
    };
    let mut cmd = Command::new(exe);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    use std::{io::Write, process::Stdio};
    let mut config = tempfile::NamedTempFile::new()?;
    config.write_all(include_bytes!("pdf_metadata.config"))?;
    config.flush()?;
    let mut child = cmd
        .current_dir(dir)
        .env("LC_ALL", "C")
        .arg("-config")
        .arg(config.path())
        .args(["-charset", "filename=UTF8", "-@", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut input = child.stdin.take().context("Brak wejścia ExifTool.")?;
    for arg in args {
        writeln!(
            input,
            "{}",
            arg.to_str().context("Nieprawidłowa nazwa pliku.")?
        )?;
    }
    drop(input);
    let output = child.wait_with_output()?;
    ensure!(
        output.status.success(),
        "ExifTool: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(output.stdout)
}

pub(crate) fn read(path: &Path) -> Result<Value> {
    let args: Vec<_> = TAGS
        .iter()
        .flat_map(|(_, p, x)| [format!("-{p}"), format!("-{x}")])
        .collect();
    let mut options = vec![
        OsStr::new("-j"),
        OsStr::new("-G1"),
        OsStr::new("-struct"),
        OsStr::new("-api"),
        OsStr::new("structformat=JSONQ"),
        OsStr::new("-PDF:EncryptFilter"),
        OsStr::new("-PDF:PageCount"),
        OsStr::new("-ISBN"),
        OsStr::new("-Identifier"),
        OsStr::new("-DOI"),
        OsStr::new("-XMP-dc:Publisher"),
        OsStr::new("-XMP-dc:Language"),
        OsStr::new("-XMP-dc:Type"),
        OsStr::new("-XMP-librarian:Record"),
    ];
    options.extend(args.iter().map(OsStr::new));
    let filename = Path::new(".").join(path.file_name().context("Brak nazwy pliku PDF.")?);
    options.push(filename.as_os_str());
    let result: Vec<Value> = serde_json::from_slice(&tool(
        path.parent().context("Brak katalogu PDF.")?,
        &options,
    )?)?;
    let fields = result
        .into_iter()
        .next()
        .context("Brak danych pliku PDF.")?;
    ensure!(
        fields["PDF:EncryptFilter"].is_null(),
        "Ten PDF jest zaszyfrowany."
    );
    Ok(fields)
}

fn stamp(path: &Path) -> Result<(u64, SystemTime)> {
    let info = path.metadata()?;
    Ok((info.len(), info.modified()?))
}

fn display(value: &Value) -> String {
    if let Some(items) = value.as_array() {
        items
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join("; ")
    } else {
        value.as_str().unwrap_or("").into()
    }
}

fn write(path: &Path, original: (u64, SystemTime), proposal: &Value) -> Result<()> {
    let unchanged = || -> Result<()> {
        ensure!(
            stamp(path)? == original,
            "PDF zmienił się. Otwórz podgląd ponownie."
        );
        Ok(())
    };
    unchanged()?;
    let dir = path.parent().context("Brak katalogu PDF.")?;
    let temp = tempfile::Builder::new()
        .prefix("librarian-")
        .suffix(".pdf")
        .tempfile_in(dir)?
        .into_temp_path();
    fs::copy(path, &temp)?;
    let json_file = tempfile::Builder::new()
        .prefix("librarian-")
        .suffix(".json")
        .tempfile_in(dir)?;
    let mut record = proposal.clone();
    record["SourceFile"] = json!("*");
    // A language-qualified write preserves other XMP translations.
    for tag in ["XMP-dc:Title", "XMP-dc:Description"] {
        if let Some(value) = record.as_object_mut().unwrap().remove(tag) {
            record[format!("{tag}-x-default")] = value;
        }
    }
    serde_json::to_writer(json_file.as_file(), &[record])?;
    let import = format!(
        "-j={}",
        json_file.path().file_name().unwrap().to_string_lossy()
    );
    tool(
        dir,
        &[
            "-overwrite_original".as_ref(),
            import.as_ref(),
            temp.file_name().unwrap(),
        ],
    )?;
    let written = read(&temp)?;
    for (key, value) in proposal.as_object().context("Brak pól do zapisu.")? {
        ensure!(
            if key.starts_with("XMP-") {
                &written[key] == value
            } else {
                display(&written[key]) == display(value)
            },
            "Weryfikacja pola {key} nie powiodła się."
        );
    }
    fs::OpenOptions::new().write(true).open(&temp)?.sync_all()?;
    unchanged()?;
    temp.persist(path)?;
    Ok(())
}

pub struct Form {
    path: PathBuf,
    original: (u64, SystemTime),
    before: Value,
    item: String,
    source: Option<String>,
    choose_source: bool,
    book_search: String,
    proposal: Value,
    shared: usize,
    error: String,
    job: Option<mpsc::Receiver<Result<(), String>>>,
}

impl Form {
    pub fn open(lib: &Library, path: PathBuf, item: &str) -> Result<Self> {
        let parent = lib.chapters.links.get(item).map(|(id, _)| id.as_str());
        let id = parent.unwrap_or(item);
        let doc = changes::data(&changes::database(&lib.path)?, id)?;
        let choose_source = parent.is_none()
            && matches!(doc["itemType"].as_str(), Some("document" | "bookSection"));
        let original = stamp(&path)?;
        let before = read(&path)?;
        ensure!(
            original == stamp(&path)?,
            "PDF zmienił się podczas odczytu."
        );
        let shared = match lib.materials.numbers.get(item) {
            Some(crate::materials::Number::Valid(n)) => {
                lib.materials.owners.get(n).map_or(0, Vec::len)
            }
            _ => 0,
        };
        Ok(Self {
            path,
            original,
            before,
            item: item.into(),
            source: (!choose_source).then(|| id.into()),
            choose_source,
            book_search: String::new(),
            proposal: proposed(&doc),
            shared,
            error: String::new(),
            job: None,
        })
    }

    fn select(&mut self, lib: &Library, id: &str) {
        match changes::database(&lib.path).and_then(|db| changes::data(&db, id)) {
            Ok(doc) => {
                self.proposal = proposed(&doc);
                self.source = Some(id.into());
                self.error.clear();
            }
            Err(error) => {
                self.source = None;
                self.error = error.to_string();
            }
        }
    }

    // Returns whether the form closed and whether the file changed.
    pub fn show(&mut self, ui: &mut egui::Ui, lib: &Library) -> (bool, bool) {
        ui.heading("Zapis metadanych do PDF");
        ui.label(self.path.display().to_string());
        if self.shared > 1 {
            ui.strong(format!(
                "Liczba opisów korzystających z tego pliku: {}",
                self.shared
            ));
        }
        if let Some(job) = &self.job {
            match job.try_recv() {
                Ok(Ok(())) => return (true, true),
                Err(mpsc::TryRecvError::Empty) => {
                    ui.label("Zapisywanie i sprawdzanie PDF…");
                    return (false, false);
                }
                Ok(Err(message)) => self.error = message,
                Err(mpsc::TryRecvError::Disconnected) => self.error = "Przerwano zapis PDF.".into(),
            }
            self.job = None;
        }
        let title = |id: &str| {
            lib.publications
                .iter()
                .find(|p| p.id == id)
                .map_or(id.to_owned(), |p| p.title.clone())
        };
        if self.choose_source {
            ui.strong("Co zawiera ten PDF?");
            if ui
                .radio(
                    self.source.as_ref() == Some(&self.item),
                    format!("Wybrany tekst · {}", title(&self.item)),
                )
                .clicked()
            {
                self.select(lib, &self.item.clone());
            }
            egui::ComboBox::from_id_salt("pdf_source_book")
                .selected_text("Wybierz książkę z biblioteki…")
                .show_ui(ui, |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.book_search)
                            .hint_text("Szukaj tytułu książki"),
                    );
                    let query = self.book_search.trim().to_lowercase();
                    for (id, name) in lib
                        .chapters
                        .book_choices()
                        .filter(|(_, name)| name.to_lowercase().contains(&query))
                    {
                        if ui
                            .selectable_label(
                                self.source.as_deref() == Some(id),
                                format!("{name} · {id}"),
                            )
                            .clicked()
                        {
                            self.select(lib, id);
                            ui.close_menu();
                        }
                    }
                });
        }
        let mut changed = false;
        if let Some(source) = &self.source {
            ui.strong(format!("Źródło: {}", title(source)));
            for (label, pdf, xmp) in TAGS {
                let new = &self.proposal[xmp];
                if new.is_null() {
                    continue;
                }
                let old_pdf = display(&self.before[pdf]);
                let old_xmp = display(&self.before[xmp]);
                if old_pdf == display(&self.proposal[pdf]) && self.before[xmp] == *new {
                    continue;
                }
                changed = true;
                ui.separator();
                ui.strong(label);
                ui.label(format!(
                    "PDF: {}",
                    if old_pdf.is_empty() { "—" } else { &old_pdf }
                ));
                if old_xmp != old_pdf {
                    ui.label(format!(
                        "XMP: {}",
                        if old_xmp.is_empty() { "—" } else { &old_xmp }
                    ));
                }
                ui.label(format!("Po zapisie: {}", display(new)));
            }
            if self
                .proposal
                .as_object()
                .unwrap()
                .iter()
                .any(|(key, value)| self.before[key] != *value)
            {
                changed = true;
                ui.collapsing("Pełny opis bibliograficzny", |ui| {
                    if let Some(record) = self.proposal["XMP-librarian:Record"]
                        .as_str()
                        .and_then(|s| serde_json::from_str::<Value>(s).ok())
                    {
                        description(ui, &record);
                        ui.collapsing("Wszystkie pola rekordu", |ui| {
                            ui.monospace(serde_json::to_string_pretty(&record).unwrap_or_default());
                        });
                    }
                });
            }
            if !changed {
                ui.weak("Brak zmian do zapisania.");
            }
        }
        if !self.error.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &self.error);
        }
        let mut close = false;
        ui.horizontal_wrapped(|ui| {
            let labels = ["Zapisz do PDF", "Anuluj"];
            let width = catalog::button_group_width(ui, &labels, egui::TextStyle::Button);
            let button = |label| egui::Button::new(label).min_size(egui::vec2(width, 26.));
            if ui
                .add_enabled(
                    changed,
                    catalog::confirm_button(labels[0]).min_size(egui::vec2(width, 26.)),
                )
                .clicked()
            {
                let (tx, rx) = mpsc::channel();
                self.job = Some(rx);
                let path = self.path.clone();
                let original = self.original;
                let proposal = self.proposal.clone();
                let ctx = ui.ctx().clone();
                std::thread::spawn(move || {
                    let _ =
                        tx.send(write(&path, original, &proposal).map_err(|e| format!("{e:#}")));
                    ctx.request_repaint();
                });
            }
            close = ui.add(button(labels[1])).clicked();
        });
        (close, false)
    }
}
