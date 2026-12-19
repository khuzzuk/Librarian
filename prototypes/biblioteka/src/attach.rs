//! Assigning an inbox PDF to an existing description (F-001 UC-039).

use crate::{
    Library, catalog, changes, file_jobs,
    inbox::storage::{self, Placement, Stamp},
    material_view::{filename, is_pdf},
    materials::Number,
    query::fold,
};
use anyhow::{Context, Result, bail, ensure};
use eframe::egui;
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::mpsc,
};

const RESULTS: usize = 30;

/// The description chosen for an inbox PDF and the names it would use.
pub struct Target {
    pub title: String,
    pub base: Value,
    pub number: Option<u16>,
    /// Number the description receives when it has none yet.
    pub assigned: Option<u16>,
    pub pdfs: Vec<PathBuf>,
    pub next: PathBuf,
    pub shared: usize,
}

impl Target {
    pub fn read(lib: &Library, id: &str) -> Result<Self> {
        ensure!(!lib.trash.contains_key(id), "Opis jest w koszu.");
        if let Some(problem) = lib.materials.problems.get(id) {
            bail!("{problem}. Najpierw popraw numer opisu.");
        }
        let root = lib
            .materials
            .root
            .as_ref()
            .context("Najpierw wskaż katalog materiałów w menu Materiały.")?;
        if let Some(error) = &lib.materials.error {
            bail!("{error}");
        }
        let db = changes::database(&lib.path)?;
        let base = changes::data(&db, id)?;
        let (number, assigned, next) = match lib.materials.numbers.get(id) {
            Some(Number::Valid(n)) => (
                Some(*n),
                None,
                file_jobs::next_variant(root, *n, Path::new("nowy.pdf"), &mut Default::default())?,
            ),
            Some(Number::Invalid(s)) => bail!("Nieprawidłowe pole „Miejsce w archiwum”: {s}"),
            _ => {
                let n = changes::next_number(&db, &lib.materials.files)?;
                (None, Some(n), root.join(format!("{n:04}.pdf")))
            }
        };
        let pdfs = number
            .and_then(|n| lib.materials.files.get(&n))
            .into_iter()
            .flatten()
            .filter(|p| p.is_file() && is_pdf(p))
            .cloned()
            .collect();
        let shared = number
            .and_then(|n| lib.materials.owners.get(&n))
            .map_or(0, |owners| {
                owners
                    .iter()
                    .filter(|o| *o != id && !lib.trash.contains_key(*o))
                    .count()
            });
        let title = lib
            .publications
            .iter()
            .find(|p| p.id == id)
            .map(|p| p.title.clone())
            .unwrap_or_else(|| id.to_owned());
        Ok(Self {
            title,
            base,
            number,
            assigned,
            pdfs,
            next,
            shared,
        })
    }
}

/// Active descriptions ranked by the words of `query` found in their label.
pub fn candidates(lib: &Library, query: &str) -> Vec<(String, String)> {
    let words: Vec<String> = fold(query)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| {
            w.chars().count() >= 3 || (!w.is_empty() && w.chars().all(|c| c.is_ascii_digit()))
        })
        .map(str::to_owned)
        .collect();
    let mut ranked: Vec<_> = lib
        .publications
        .iter()
        .filter(|p| !lib.trash.contains_key(&p.id))
        .filter_map(|p| {
            let number = match lib.materials.numbers.get(&p.id) {
                Some(Number::Valid(n)) => format!("{n:04}"),
                _ => "bez sygn.".into(),
            };
            let label = [number.as_str(), &p.title, &p.extra[0], &p.year]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
            let haystack = fold(&label);
            let score = words
                .iter()
                .filter(|w| haystack.contains(w.as_str()))
                .count();
            (words.is_empty() || score > 0).then(|| (score, fold(&p.title), p.id.clone(), label))
        })
        .collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    ranked
        .into_iter()
        .take(RESULTS)
        .map(|(_, _, id, label)| (id, label))
        .collect()
}

pub enum Pick {
    Cancel,
    Chosen(String),
}

/// Search field with matching descriptions.
pub struct Picker {
    pub query: String,
    pub error: Option<String>,
}

impl Picker {
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            error: None,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, lib: &Library) -> Option<Pick> {
        let mut pick = None;
        ui.strong("Przypisz PDF do istniejącego opisu");
        ui.label("Szukaj opisu po tytule, autorze lub numerze");
        ui.add(egui::TextEdit::singleline(&mut self.query).desired_width(f32::INFINITY));
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        let found = candidates(lib, &self.query);
        if found.is_empty() {
            ui.weak("Brak pasujących opisów.");
        }
        egui::ScrollArea::vertical()
            .id_salt("attach_candidates")
            .max_height(260.)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for (id, label) in found {
                    if ui.selectable_label(false, label).clicked() {
                        pick = Some(Pick::Chosen(id));
                    }
                }
            });
        if ui.button("Anuluj").clicked() {
            pick = Some(Pick::Cancel);
        }
        pick
    }
}

pub enum Decision {
    Cancel,
    Apply(Placement),
}

/// The confirmation listing the possible placements of the PDF.
pub struct Prompt {
    pub source: PathBuf,
    pub stamp: Stamp,
    pub target: Target,
}

impl Prompt {
    pub fn options(&self) -> Vec<(String, Option<Placement>)> {
        let next = filename(&self.target.next);
        let mut options = vec![(
            if self.target.pdfs.is_empty() {
                format!("Przypisz jako {next}")
            } else {
                format!("Dodaj jako {next}")
            },
            Some(Placement::Next),
        )];
        for pdf in &self.target.pdfs {
            options.push((
                format!("Zastąp {}", filename(pdf)),
                Some(Placement::Replace(pdf.clone())),
            ));
        }
        options.push(("Anuluj".into(), None));
        options
    }

    pub fn show(&self, ui: &mut egui::Ui) -> Option<Decision> {
        let t = &self.target;
        ui.strong("Przypisanie PDF-u do opisu");
        ui.label(format!("PDF: {}", filename(&self.source)));
        ui.label(match t.number {
            Some(n) => format!("Opis: {n:04} · {}", t.title),
            None => format!("Opis: {}", t.title),
        });
        if let Some(n) = t.assigned {
            ui.label(format!(
                "Opis nie ma sygnatury. Otrzyma numer {n:04}, a plik nazwę {}.",
                filename(&t.next)
            ));
        }
        if t.pdfs.is_empty() {
            ui.label("Opis nie ma jeszcze PDF-u.");
        } else {
            ui.label(format!(
                "Dotychczasowe PDF-y: {}.",
                t.pdfs
                    .iter()
                    .map(|p| filename(p))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
            ui.label(
                "Dodaj plik jako kolejny albo zastąp istniejący. Zastąpiony plik trafi do folderu bin w Katalogu.",
            );
        }
        if t.shared > 0 {
            ui.label(format!(
                "Z plików tego numeru korzystają też inne opisy: {}.",
                t.shared
            ));
        }
        let options = self.options();
        let labels: Vec<&str> = options.iter().map(|(l, _)| l.as_str()).collect();
        let width = catalog::button_group_width(ui, &labels, egui::TextStyle::Button);
        let mut decision = None;
        ui.horizontal_wrapped(|ui| {
            for (i, (label, placement)) in options.iter().enumerate() {
                let button = if i == 0 {
                    catalog::confirm_button(label.as_str())
                } else {
                    egui::Button::new(label.as_str())
                };
                if ui.add(button.min_size(egui::vec2(width, 26.))).clicked() {
                    decision = Some(match placement {
                        Some(p) => Decision::Apply(p.clone()),
                        None => Decision::Cancel,
                    });
                }
            }
        });
        decision
    }
}

pub fn folder_pdfs(folder: &Path) -> Result<Vec<PathBuf>> {
    let mut pdfs = vec![];
    for entry in fs::read_dir(folder).context("Nie można odczytać folderu importowego.")? {
        let entry = entry?;
        if entry.file_type()?.is_file() && is_pdf(&entry.path()) {
            pdfs.push(entry.path());
        }
    }
    pdfs.sort();
    Ok(pdfs)
}

/// The library form: a PDF from the import folder for the selected description.
#[derive(Default)]
pub struct Form {
    id: Option<String>,
    folder: PathBuf,
    files: Vec<PathBuf>,
    prompt: Option<Prompt>,
    worker: Option<mpsc::Receiver<Result<PathBuf, String>>>,
    error: Option<String>,
    pub notice: Option<String>,
}

impl Form {
    pub fn open(&mut self, lib: &Library, id: &str, folder: &Path) {
        *self = Self {
            id: Some(id.to_owned()),
            folder: folder.to_owned(),
            ..Default::default()
        };
        match Target::read(lib, id) {
            Ok(_) => self.list(),
            Err(e) => self.error = Some(format!("{e:#}")),
        }
    }

    fn list(&mut self) {
        match folder_pdfs(&self.folder) {
            Ok(files) => self.files = files,
            Err(e) => self.error = Some(format!("{e:#}")),
        }
    }

    pub fn form_open(&self) -> bool {
        self.id.is_some()
    }

    /// Returns true after a finished attempt, which may have changed the library.
    pub fn show(&mut self, ui: &mut egui::Ui, lib: &Library) -> bool {
        let Some(id) = self.id.clone() else {
            return false;
        };
        if let Some(rx) = &self.worker {
            match rx.try_recv() {
                Ok(result) => {
                    self.worker = None;
                    match result {
                        Ok(destination) => {
                            self.notice =
                                Some(format!("Przypisano PDF jako {}.", filename(&destination)));
                            self.id = None;
                            self.prompt = None;
                        }
                        Err(e) => {
                            self.error = Some(e);
                            self.prompt = None;
                            self.list();
                        }
                    }
                    return true;
                }
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.worker = None;
                    self.error = Some("Przerwano przypisanie PDF-u.".into());
                    return true;
                }
            }
        }
        let mut open = true;
        let mut chosen = None;
        let mut decision = None;
        catalog::form(ui, "Dołącz PDF z folderu importowego", &mut open, |ui| {
            if let Some(title) = lib.publications.iter().find(|p| p.id == id) {
                ui.strong(&title.title);
            }
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            if self.worker.is_some() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Przenoszenie PDF-u…");
                });
                return;
            }
            if let Some(prompt) = &self.prompt {
                decision = prompt.show(ui);
                return;
            }
            if self.files.is_empty() {
                if self.error.is_none() {
                    ui.label("Folder importowy nie zawiera PDF-ów.");
                }
            } else {
                ui.label("Wybierz PDF");
            }
            for path in &self.files {
                if ui.link(filename(path)).clicked() {
                    chosen = Some(path.clone());
                }
            }
        });
        if !open {
            if self.worker.is_none() {
                *self = Self::default();
            }
            return false;
        }
        if let Some(path) = chosen {
            self.error = None;
            match Stamp::read(&path).and_then(|stamp| {
                Ok(Prompt {
                    source: path.clone(),
                    stamp,
                    target: Target::read(lib, &id)?,
                })
            }) {
                Ok(prompt) => self.prompt = Some(prompt),
                Err(e) => self.error = Some(crate::inbox::file_error(&e, &path)),
            }
        }
        match decision {
            Some(Decision::Cancel) => self.prompt = None,
            Some(Decision::Apply(placement)) => {
                if let Some(prompt) = self.prompt.take() {
                    let (tx, rx) = mpsc::channel();
                    let ctx = ui.ctx().clone();
                    let db = lib.path.clone();
                    std::thread::spawn(move || {
                        let result = storage::attach(
                            &db,
                            &prompt.source,
                            &prompt.stamp,
                            &prompt.target.base,
                            &placement,
                        )
                        .map_err(|e| crate::inbox::file_error(&e, &prompt.source));
                        let _ = tx.send(result);
                        ctx.request_repaint();
                    });
                    self.worker = Some(rx);
                }
            }
            None => {}
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_lists_next_letter_shared_count_and_rejects_trash() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let db = dir.path().join("db");
        let root = dir.path().join("materials");
        let inbox = dir.path().join("import");
        fs::create_dir(&root)?;
        fs::create_dir(&inbox)?;
        let mut lib = Library::open(&db, true)?;
        lib.materials.configure(&db, &root)?;
        let conn = changes::database(&db)?;
        let mut a = changes::data(&conn, "A")?;
        a["archiveLocation"] = serde_json::json!("0007");
        changes::save(&db, &changes::data(&conn, "A")?, a)?;
        let mut b = changes::data(&conn, "B")?;
        b["archiveLocation"] = serde_json::json!("0007");
        changes::save(&db, &changes::data(&conn, "B")?, b)?;
        fs::write(root.join("0007.pdf"), "p1")?;
        fs::write(root.join("0007a.pdf"), "p2")?;
        let mut c = changes::data(&conn, "C")?;
        c["deleted"] = serde_json::json!(1);
        changes::save(&db, &changes::data(&conn, "C")?, c)?;

        // Duplicate number before accepting shared ownership is blocked.
        let lib = Library::open(&db, true)?;
        assert!(Target::read(&lib, "A").is_err());
        assert!(Target::read(&lib, "C").is_err());

        changes::accept_shared(&db, 7, "A", "B")?;
        let lib = Library::open(&db, true)?;
        let target = Target::read(&lib, "A")?;
        assert_eq!(target.number, Some(7));
        assert_eq!(target.shared, 1);
        assert_eq!(target.next, root.join("0007b.pdf"));
        let source = inbox.join("nowy.pdf");
        fs::write(&source, "p3")?;
        let prompt = Prompt {
            stamp: Stamp::read(&source)?,
            source,
            target,
        };
        let labels: Vec<_> = prompt.options().into_iter().map(|(l, _)| l).collect();
        assert_eq!(
            labels,
            vec![
                "Dodaj jako 0007b.pdf",
                "Zastąp 0007.pdf",
                "Zastąp 0007a.pdf",
                "Anuluj",
            ]
        );
        Ok(())
    }
}
