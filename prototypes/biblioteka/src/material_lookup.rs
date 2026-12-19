use crate::{
    Library, changes,
    library::Publication,
    material_view::{MaterialView, is_pdf},
    materials::{Number, material_number},
    pdf,
    query::fold,
    record,
};
use anyhow::{Context, Result, ensure};
use eframe::egui;
use rusqlite::TransactionBehavior;
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};

fn issue_pages(fields: &[(String, String)]) -> Option<&str> {
    fields
        .iter()
        .find(|(k, v)| k == "Strony" && !v.trim().is_empty())
        .map(|(_, v)| v.trim())
        .or_else(|| {
            fields
                .iter()
                .filter(|(k, _)| k == "Dodatkowe")
                .flat_map(|(_, v)| v.lines())
                .filter_map(|line| line.split_once(':'))
                .find_map(|(k, v)| {
                    let k = k.trim();
                    let v = v.trim();
                    ((k.eq_ignore_ascii_case("Pages") || k.eq_ignore_ascii_case("Strony"))
                        && !v.is_empty())
                    .then_some(v)
                })
        })
}

pub fn book_label(lib: &Library, id: &str, title: &str) -> String {
    let mut label = match lib.materials.numbers.get(id) {
        Some(Number::Valid(n)) => format!("Nr {n:04} · {title}"),
        _ => title.to_owned(),
    };
    if let Some(fields) = lib.details.get(id) {
        let count = fields
            .iter()
            .find(|(k, v)| k == "Liczba stron" && !v.trim().is_empty())
            .map(|(_, v)| v.trim());
        if let Some(count) = count {
            label.push_str(&format!(" · {count} s."));
        } else if let Some(range) = issue_pages(fields) {
            label.push_str(&format!(" · s. {range}"));
        }
    }
    label
}

pub fn issue_title(
    ui: &mut egui::Ui,
    lib: &Library,
    materials: &mut MaterialView,
    id: &str,
    title: &str,
) -> bool {
    let pages = lib.details.get(id).and_then(|fields| issue_pages(fields));
    ui.horizontal_wrapped(|ui| {
        if let Some(Number::Valid(n)) = lib.materials.numbers.get(id) {
            let paths = lib
                .materials
                .files
                .get(n)
                .map(Vec::as_slice)
                .unwrap_or_default();
            if paths.is_empty() {
                ui.label(format!("Nr {n:04}"))
                    .on_hover_text("Numer materiału w opisie publikacji");
            }
            for path in paths {
                if ui
                    .link(crate::material_view::filename(path))
                    .on_hover_text(path.display().to_string())
                    .clicked()
                {
                    materials.open(path);
                }
            }
        }
        let label = match pages {
            Some(p) => format!("{title} · s. {p}"),
            None => title.to_owned(),
        };
        ui.link(label).clicked()
    })
    .inner
}

pub fn issue_groups<'a>(
    lib: &Library,
    rows: &[&'a Publication],
) -> Vec<(Option<u16>, Vec<&'a Publication>)> {
    let mut groups = BTreeMap::<u16, Vec<_>>::new();
    let mut single = Vec::new();
    for &p in rows {
        if !lib.trash.contains_key(&p.id)
            && let Some(Number::Valid(n)) = lib.materials.numbers.get(&p.id)
        {
            groups.entry(*n).or_default().push(p);
        } else {
            single.push((None, vec![p]));
        }
    }
    let mut out = Vec::new();
    for (n, items) in groups {
        for (i, &item) in items.iter().enumerate() {
            let mut shown = false;
            for (j, &other) in items.iter().enumerate() {
                if i != j && !lib.materials.is_shared(n, &item.id, &other.id) {
                    shown = true;
                    if i < j {
                        out.push((Some(n), vec![item, other]));
                    }
                }
            }
            if !shown {
                single.push((None, vec![item]));
            }
        }
    }
    out.extend(single);
    out
}

fn normalized(s: &str) -> String {
    fold(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Debug)]
struct Hit {
    path: PathBuf,
    number: Option<u16>,
    source: &'static str,
}
enum Event {
    Hit(Hit),
    Progress(usize),
    Done {
        checked: usize,
        errors: usize,
        empty: usize,
    },
}
fn scan(root: &Path, phrase: &str, cancel: &AtomicBool, mut emit: impl FnMut(Event)) {
    let mut dirs = vec![(root.to_owned(), None)];
    let mut checked = 0;
    let mut errors = 0;
    let mut empty = 0;
    while let Some((dir, parent_number)) = dirs.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(it) => it,
            Err(_) => {
                errors += 1;
                continue;
            }
        };
        for entry in entries {
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            let Ok(entry) = entry else {
                errors += 1;
                continue;
            };
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                errors += 1;
                continue;
            };
            if meta.file_attributes() & 0x400 != 0 {
                continue;
            }
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if dir == root && name.eq_ignore_ascii_case("bin") {
                continue;
            }
            let number = if dir == root {
                material_number(&path, meta.is_dir())
            } else {
                parent_number
            };
            if meta.is_dir() {
                dirs.push((path.clone(), number));
            } else if !meta.is_file() {
                continue;
            }
            checked += 1;
            let source = if normalized(&name).contains(phrase) {
                Some("Nazwa")
            } else if meta.is_file() && is_pdf(&path) {
                if pdf::document_title(&path).is_ok_and(|t| normalized(&t).contains(phrase)) {
                    Some("Tytuł PDF")
                } else {
                    match pdf::plain_text(&path) {
                        Ok(t) if t.trim().is_empty() => {
                            empty += 1;
                            None
                        }
                        Ok(t) if normalized(&t).contains(phrase) => Some("Tekst PDF"),
                        Ok(_) => None,
                        Err(_) => {
                            errors += 1;
                            None
                        }
                    }
                }
            } else if meta.is_file()
                && path
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("txt"))
            {
                match fs::read_to_string(&path) {
                    Ok(t) if normalized(&t).contains(phrase) => Some("Tekst TXT"),
                    Ok(_) => None,
                    Err(_) => {
                        errors += 1;
                        None
                    }
                }
            } else {
                None
            };
            if let Some(source) = source {
                emit(Event::Hit(Hit {
                    path,
                    number,
                    source,
                }));
            }
            if checked % 16 == 0 {
                emit(Event::Progress(checked));
            }
        }
    }
    emit(Event::Done {
        checked,
        errors,
        empty,
    });
}

struct Session {
    title: String,
    base: Value,
    root: PathBuf,
    query: String,
    hits: Vec<Hit>,
    status: String,
    cancel: Arc<AtomicBool>,
    worker: Option<mpsc::Receiver<Event>>,
}
impl Drop for Session {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
impl Session {
    fn start(&mut self, ctx: &egui::Context) {
        let phrase = normalized(&self.query);
        if phrase.is_empty() {
            return;
        }
        self.cancel.store(true, Ordering::Relaxed);
        self.cancel = Arc::new(AtomicBool::new(false));
        let cancel = self.cancel.clone();
        let root = self.root.clone();
        let ctx = ctx.clone();
        let (send, recv) = mpsc::channel();
        self.worker = Some(recv);
        self.hits.clear();
        self.status = "Przeszukiwanie archiwum…".into();
        thread::spawn(move || {
            scan(&root, &phrase, &cancel, |event| {
                let _ = send.send(event);
                ctx.request_repaint();
            })
        });
    }
    fn poll(&mut self) {
        while let Some(rx) = &self.worker {
            match rx.try_recv() {
                Ok(Event::Hit(h)) => self.hits.push(h),
                Ok(Event::Progress(n)) => self.status = format!("Sprawdzono: {n}"),
                Ok(Event::Done {
                    checked,
                    errors,
                    empty,
                }) => {
                    self.status = format!(
                        "Znaleziono: {} · Sprawdzono: {checked} · Błędy odczytu: {errors} · PDF bez tekstu: {empty}",
                        self.hits.len()
                    );
                    self.worker = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.worker = None;
                    self.status = "Wyszukiwanie przerwane.".into();
                }
                Err(mpsc::TryRecvError::Empty) => break,
            }
        }
    }
}

fn assign(lib: &Library, base: &Value, root: &Path, hit: &Hit) -> Result<()> {
    let n = hit.number.context("Materiał nie ma rozpoznanego numeru.")?;
    let id = base["key"].as_str().context("Brak klucza opisu.")?;
    let mut db = changes::database(&lib.path)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    ensure!(
        !tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM reserved_number WHERE number=?)",
            [n],
            |r| r.get::<_, bool>(0)
        )?,
        "Numer został zarezerwowany po trwałym usunięciu publikacji."
    );
    let current_root: String =
        tx.query_row("SELECT path FROM material_root WHERE id=1", [], |r| {
            r.get(0)
        })?;
    let relative = hit.path.strip_prefix(root)?;
    let first = relative
        .components()
        .next()
        .context("Brak nazwy materiału.")?;
    let entry = root.join(first.as_os_str());
    ensure!(
        Path::new(&current_root) == root
            && hit.path.canonicalize()?.starts_with(root.canonicalize()?)
            && material_number(&entry, entry.is_dir()) == Some(n),
        "Katalog lub materiał uległ zmianie. Powtórz wyszukiwanie."
    );
    ensure!(
        changes::data(&tx, id)? == *base && base["deleted"] != 1,
        "Opis zmienił się. Otwórz wyszukiwanie ponownie."
    );
    let mut new = base.clone();
    changes::set_catalog_number(&mut new, n, base)?;
    changes::edit(&tx, base, new)?;
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn issue_row_shows_files_before_title_and_pages_last() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("b.db");
        let mut lib = Library::open(&path, true)?;
        let draw = |lib: &Library| {
            let ctx = egui::Context::default();
            let output = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    issue_title(ui, lib, &mut MaterialView::default(), "A", "Tytuł");
                });
            });
            output
                .shapes
                .into_iter()
                .filter_map(|s| match s.shape {
                    egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        lib.details.remove("A");
        assert_eq!(draw(&lib), ["Tytuł"]);
        assert_eq!(book_label(&lib, "A", "Tom"), "Tom");
        lib.materials.numbers.insert("A".into(), Number::Valid(42));
        lib.materials
            .files
            .insert(42, vec!["0042.pdf".into(), "0042a.pdf".into()]);
        lib.details.insert(
            "A".into(),
            vec![
                ("Dodatkowe".into(), "ISBN: 123\nPages: xi–xv".into()),
                ("Strony".into(), "".into()),
            ],
        );
        assert_eq!(draw(&lib), ["0042.pdf", "0042a.pdf", "Tytuł · s. xi–xv"]);
        lib.details.get_mut("A").unwrap()[1].1 = "21–29".into();
        assert_eq!(draw(&lib).last().unwrap(), "Tytuł · s. 21–29");
        lib.materials.files.clear();
        assert_eq!(draw(&lib), ["Nr 0042", "Tytuł · s. 21–29"]);
        assert_eq!(book_label(&lib, "A", "Tom"), "Nr 0042 · Tom · s. 21–29");
        lib.details
            .get_mut("A")
            .unwrap()
            .push(("Liczba stron".into(), "352".into()));
        assert_eq!(book_label(&lib, "A", "Tom"), "Nr 0042 · Tom · 352 s.");
        Ok(())
    }

    #[test]
    fn shared_number_is_pairwise_and_reversible() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("b.db");
        Library::open(&path, true)?;
        let db = changes::database(&path)?;
        for id in ["A", "B", "C"] {
            let old = changes::data(&db, id)?;
            let mut new = old.clone();
            changes::set_catalog_number(&mut new, 42, &old)?;
            changes::save(&path, &old, new)?;
        }
        let count = || -> Result<usize> {
            let lib = Library::open(&path, true)?;
            let rows = lib.rows(&crate::library::Scope::Problems);
            Ok(issue_groups(&lib, &rows).len())
        };
        assert_eq!(count()?, 3);
        assert!(changes::accept_shared(&path, 43, "B", "A").is_err());
        for ((a, b), expected) in [(("B", "A"), 2), (("A", "C"), 1), (("C", "B"), 0)] {
            changes::accept_shared(&path, 42, a, b)?;
            assert_eq!(count()?, expected);
        }
        db.execute("DELETE FROM distinct_pair WHERE a='A' AND b='B'", [])?;
        assert_eq!(count()?, 1);
        Ok(())
    }

    #[test]
    fn scan_archive_then_correct_one_of_two_records() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("demo.db");
        let root = dir.path().join("archive");
        fs::create_dir_all(root.join("0043/teksty"))?;
        fs::create_dir(root.join("bin"))?;
        let text = root.join("0043/teksty/opis.txt");
        fs::write(&text, "Ala\ntestowa")?;
        fs::write(root.join("bin/0045.txt"), "Ala testowa")?;
        fs::write(root.join("Ala – testowa.jpg"), "nazwa")?;
        let pdf = root.join("0042a.pdf");
        fs::write(&pdf, pdf::tests::fixture())?;
        let mut lib = Library::open(&path, true)?;
        lib.materials.configure(&path, &root)?;
        let db = changes::database(&path)?;
        for id in ["A", "B"] {
            let old = changes::data(&db, id)?;
            let mut new = old.clone();
            changes::set_catalog_number(&mut new, 42, &old)?;
            changes::save(&path, &old, new)?;
        }
        let lib = Library::open(&path, true)?;
        let rows = lib.rows(&crate::library::Scope::Problems);
        let groups = issue_groups(&lib, &rows);
        assert_eq!(groups.len(), 1);
        assert_eq!((groups[0].0, groups[0].1.len()), (Some(42), 2));
        let mut hits = Vec::new();
        scan(&root, "ala testowa", &AtomicBool::new(false), |e| {
            if let Event::Hit(h) = e {
                hits.push(h)
            }
        });
        assert_eq!(hits.len(), 3);
        assert!(
            hits.iter()
                .any(|h| h.path == pdf && h.source == "Tekst PDF" && h.number == Some(42))
        );
        assert!(
            hits.iter()
                .any(|h| h.source == "Nazwa" && h.number.is_none())
        );
        let candidate = hits.iter().find(|h| h.path == text).unwrap();
        assert_eq!(candidate.number, Some(43));
        let old = changes::data(&db, "A")?;
        assign(&lib, &old, &root, candidate)?;
        assert!(assign(&lib, &old, &root, candidate).is_err());
        assert_eq!(changes::data(&db, "A")?["archiveLocation"], "0043");
        assert_eq!(changes::data(&db, "B")?["archiveLocation"], "0042");
        assert_eq!(changes::history(&db, "A")?[0], old);
        assert!(
            Library::open(&path, true)?
                .rows(&crate::library::Scope::Problems)
                .is_empty()
        );
        assert_eq!(fs::read_to_string(text)?, "Ala\ntestowa");
        Ok(())
    }
}

#[derive(Default)]
pub struct Lookup {
    session: Option<Session>,
    error: Option<String>,
}
impl Lookup {
    pub fn open(&mut self, lib: &Library, item: &Publication, ctx: &egui::Context) {
        self.session = None;
        self.error = None;
        let result = (|| -> Result<Session> {
            let root = lib
                .materials
                .root
                .clone()
                .context("Wskaż katalog w menu Materiały.")?;
            ensure!(root.is_dir(), "Katalog materiałów jest niedostępny.");
            let base = changes::data(&changes::database(&lib.path)?, &item.id)?;
            Ok(Session {
                title: item.title.clone(),
                root,
                base,
                query: item.title.clone(),
                hits: vec![],
                status: String::new(),
                worker: None,
                cancel: Default::default(),
            })
        })();
        match result {
            Ok(mut s) => {
                s.start(ctx);
                self.session = Some(s);
            }
            Err(e) => self.error = Some(e.to_string()),
        }
    }
    pub fn form_open(&self) -> bool {
        self.session.is_some() || self.error.is_some()
    }
    pub fn show(&mut self, ui: &mut egui::Ui, lib: &Library, materials: &mut MaterialView) -> bool {
        if self.session.is_none() && self.error.is_none() {
            return false;
        }
        let mut open = true;
        let mut changed = false;
        crate::catalog::form(ui, "Szukaj materiału po tytule", &mut open, |ui| {
            if let Some(e) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, e);
            }
            let Some(s) = self.session.as_mut() else {
                return;
            };
            s.poll();
            ui.strong(&s.title);
            ui.label("Tytuł lub fragment tytułu");
            let field =
                ui.add(egui::TextEdit::singleline(&mut s.query).desired_width(f32::INFINITY));
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        !normalized(&s.query).is_empty(),
                        egui::Button::new("Szukaj"),
                    )
                    .clicked()
                    || (field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                {
                    s.start(ui.ctx());
                }
                if s.worker.is_some() && ui.button("Zatrzymaj").clicked() {
                    s.cancel.store(true, Ordering::Relaxed);
                    s.worker = None;
                    s.status = "Wyszukiwanie zatrzymane.".into();
                }
            });
            ui.label(&s.status);
            egui::ScrollArea::vertical()
                .auto_shrink([false, true])
                .max_height(380.)
                .show(ui, |ui| {
                    for hit in &s.hits {
                        let rel = hit.path.strip_prefix(&s.root).unwrap_or(&hit.path);
                        ui.push_id(&hit.path, |ui| {
                            if ui.link(rel.display().to_string()).clicked() {
                                materials.open(&hit.path);
                            }
                            ui.small(hit.source);
                            if let Some(n) = hit.number {
                                for owner in lib.materials.owners.get(&n).into_iter().flatten() {
                                    if let Some(p) =
                                        lib.publications.iter().find(|p| p.id == *owner)
                                    {
                                        ui.label(format!("{n:04} · {}", p.title));
                                    }
                                }
                                if record::number(&s.base) != Some(n)
                                    && s.base["deleted"] != 1
                                    && ui.button(format!("Ustaw numer {n:04} w opisie")).clicked()
                                {
                                    match assign(lib, &s.base, &s.root, hit) {
                                        Ok(()) => changed = true,
                                        Err(e) => self.error = Some(format!("{e:#}")),
                                    }
                                }
                            }
                            ui.separator();
                        });
                    }
                });
        });
        if !open || changed {
            self.session = None;
            self.error = None;
        }
        changed
    }
}
