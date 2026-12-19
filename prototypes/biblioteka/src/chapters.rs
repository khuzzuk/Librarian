mod batch;
use crate::{
    Library, changes,
    edition_lookup::{self, Source},
    materials::{extra_isbns, isbn_keys},
};
use anyhow::{Context, Result, ensure};
use eframe::egui;
use rusqlite::{Connection, TransactionBehavior};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    sync::mpsc,
    time::Duration,
};

#[derive(Clone)]
struct Entry {
    id: String,
    title: String,
    kind: String,
}

pub type Links = BTreeMap<String, (String, String)>;

#[derive(Default)]
pub struct Index {
    pub links: Links,
    all_books: Vec<Entry>,
    pub(crate) groups: BTreeMap<String, Vec<String>>,
    books: BTreeMap<String, Vec<Entry>>,
    labels: BTreeMap<String, (String, String)>,
    documents: std::collections::BTreeSet<String>,
}
pub(crate) fn load_links(db: &Connection) -> rusqlite::Result<Links> {
    db.prepare("SELECT t.text_id,t.book_id,t.role FROM book_text t JOIN zotero_record z ON z.id=t.book_id JOIN zotero_record c ON c.id=t.text_id WHERE json_extract(c.body,'$.data.itemType') <> 'book' AND json_extract(z.body,'$.data.itemType')='book'")?.query_map([],|r|Ok((r.get(0)?,(r.get(1)?,r.get(2)?))))?.collect::<rusqlite::Result<_>>()
}

impl Index {
    pub fn book_choices(&self) -> impl Iterator<Item = (&str, &str)> {
        self.all_books
            .iter()
            .map(|b| (b.id.as_str(), b.title.as_str()))
    }

    pub fn load(db: &Connection) -> rusqlite::Result<Self> {
        let mut idx = Self {
            links: load_links(db)?,
            ..Default::default()
        };
        let mut stmt=db.prepare("SELECT p.id, p.title, p.kind, json_extract(z.body,'$.data.itemType') AS kind_key,
                coalesce(json_extract(z.body,'$.data.ISBN'),''), coalesce(json_extract(z.body,'$.data.extra'),'')
            FROM publication p JOIN zotero_record z ON z.id=p.id
            WHERE NOT EXISTS(SELECT 1 FROM trash WHERE item=p.id)
                AND kind_key IN ('book','bookSection','document','journalArticle','newspaperArticle')
            ORDER BY p.title COLLATE NOCASE,p.id")?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let item = Entry {
                id: row.get(0)?,
                title: row.get(1)?,
                kind: row.get(2)?,
            };
            let kind: String = row.get(3)?;
            if idx.links.contains_key(&item.id) {
                continue;
            }
            let extra: String = row.get(5)?;
            let mut keys = extra_isbns(&extra);
            if matches!(kind.as_str(), "book" | "bookSection") {
                let dedicated: String = row.get(4)?;
                let direct = isbn_keys(&dedicated);
                if !direct.is_empty() {
                    keys = direct;
                }
                keys.sort();
                keys.dedup();
            }
            if kind == "book" {
                idx.all_books.push(item.clone());
                for isbn in keys {
                    idx.books.entry(isbn).or_default().push(item.clone());
                }
            } else if !keys.is_empty() {
                if kind == "document" {
                    idx.documents.insert(item.id.clone());
                }
                for isbn in keys {
                    idx.groups.entry(isbn).or_default().push(item.id.clone());
                }
                idx.labels.insert(item.id, (item.title, item.kind));
            }
        }
        Ok(idx)
    }
}

fn migrate_document(path: &Path, id: &str, isbn: &str) -> Result<()> {
    let mut db = changes::database(path)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let index = Index::load(&tx)?;
    ensure!(
        index.documents.contains(id)
            && index
                .groups
                .get(isbn)
                .is_some_and(|ids| ids.iter().any(|key| key == id)),
        "Propozycja jest już nieaktualna. Odśwież listę."
    );
    let old = changes::data(&tx, id)?;
    let mut book = changes::convert_type(&old, "book")?;
    let extra = book["extra"].as_str().unwrap_or_default().to_owned();
    let mut retained = Vec::new();
    for line in extra.lines() {
        if let Some((key, value)) = line.split_once(':') {
            let value = value.trim();
            let field = match key.trim().to_ascii_lowercase().as_str() {
                "isbn" if !isbn_keys(value).is_empty() => Some("ISBN"),
                "pages" | "strony" if value.parse::<u32>().is_ok_and(|n| n > 0) => Some("numPages"),
                "place" => Some("place"),
                "series" => Some("series"),
                _ => None,
            };
            if let Some(field) = field
                && !value.is_empty()
            {
                let existing = book[field].as_str().unwrap_or_default().trim();
                if existing.is_empty() || existing == value {
                    book[field] = json!(value);
                    continue;
                }
            }
        }
        retained.push(line);
    }
    book["extra"] = json!(retained.join("\n"));
    changes::edit(&tx, &old, book)?;
    tx.commit()?;
    Ok(())
}

pub fn restore_chapter_links(tx: &rusqlite::Transaction) -> rusqlite::Result<()> {
    let idx = Index::load(tx)?;
    let mut query=tx.prepare("SELECT id,json_extract(body,'$.data.bookTitle'),json_extract(body,'$.data.ISBN') FROM zotero_record WHERE json_extract(body,'$.data.itemType')='bookSection' AND json_type(body,'$.data.bookTitle')='text' AND json_type(body,'$.data.ISBN')='text'")?;
    for row in query.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
        ))
    })? {
        let (id, title, isbn) = row?;
        let parents: std::collections::BTreeSet<_> = isbn_keys(&isbn)
            .iter()
            .filter_map(|k| idx.books.get(k))
            .flatten()
            .filter(|b| !title.trim().is_empty() && b.title.trim() == title.trim())
            .map(|b| &b.id)
            .collect();
        if parents.len() == 1 {
            tx.execute(
                "INSERT INTO book_text VALUES(?,?,'chapter')",
                rusqlite::params![id, parents.first()],
            )?;
        }
    }
    Ok(())
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Chapter,
    Historical,
}
enum Choice {
    Local(Value),
    Import(Value),
}
enum Target<'a> {
    One(&'a Value),
    Group(&'a [String]),
}

fn collection_ids(record: &Value) -> impl Iterator<Item = &str> {
    record["collections"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty())
}

fn apply(path: &Path, target: Target<'_>, isbn: &str, choice: &Choice, role: Role) -> Result<()> {
    apply_edition(
        path,
        target,
        (isbn, isbn),
        choice,
        role,
        crate::ai::names::Updates::empty(),
    )
}
fn apply_edition(
    path: &Path,
    target: Target,
    isbns: (&str, &str),
    choice: &Choice,
    role: Role,
    updates: crate::ai::names::Updates<'_>,
) -> Result<()> {
    let (group_isbn, isbn) = isbns;
    let mut db = changes::database(path)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;

    let idx = Index::load(&tx)?;
    let current = idx
        .groups
        .get(group_isbn)
        .context("Propozycja jest już nieaktualna.")?;
    let records = match target {
        Target::One(old) => {
            ensure!(
                current.iter().any(|id| old["key"] == *id),
                "Propozycja jest już nieaktualna."
            );
            vec![old.clone()]
        }
        Target::Group(ids) => {
            ensure!(
                current == ids && !ids.is_empty(),
                "Lista rozdziałów uległa zmianie. Odśwież propozycje."
            );
            ids.iter()
                .map(|id| changes::data(&tx, id))
                .collect::<Result<Vec<_>>>()?
        }
    };
    let locals = idx.books.get(isbn);
    let (b, book_id) = match choice {
        Choice::Local(b) => {
            let key = b["key"].as_str().context("Brak klucza książki.")?;
            ensure!(
                locals.is_some_and(|books| books.iter().any(|p| p.id == key))
                    && changes::data(&tx, key)? == *b,
                "Opis książki uległ zmianie. Otwórz propozycję ponownie."
            );
            (b, key.to_owned())
        }
        Choice::Import(b) => {
            ensure!(
                locals.is_none(),
                "Książka jest już w bibliotece. Wybierz lokalny opis."
            );
            ensure!(
                b["itemType"] == "book" && b["ISBN"] == isbn,
                "Niezgodne wydanie."
            );
            let mut new = b.clone();
            let key = changes::new_key(&tx)?;
            new["key"] = json!(key);
            new["version"] = json!(0);
            let collections: std::collections::BTreeSet<_> =
                records.iter().flat_map(collection_ids).collect();
            new["collections"] = json!(collections);
            let mut tags = BTreeMap::new();
            for record in std::iter::once(b).chain(records.iter()) {
                for tag in record["tags"].as_array().into_iter().flatten() {
                    if let Some(name) = tag["tag"].as_str().filter(|s| !s.trim().is_empty()) {
                        if tag["type"].as_i64() == Some(1) {
                            tags.entry(name).or_insert(tag);
                        } else {
                            tags.insert(name, tag);
                        }
                    }
                }
            }
            new["tags"] = json!(tags.into_values().collect::<Vec<_>>());
            let mut numbers = records.iter().filter_map(crate::record::number);
            if let Some(number) = numbers.next() {
                ensure!(
                    numbers.all(|other| other == number),
                    "Teksty mają różne sygnatury. Dodaj książkę przy tekście, którego sygnaturę chcesz przejąć."
                );
                changes::set_catalog_number(&mut new, number, &Value::Null)?;
            }
            changes::edit(&tx, &Value::Null, new)?;
            (b, key)
        }
    };
    for old in &records {
        link_text(&tx, old, b, &book_id, isbn, role)?;
    }
    updates.apply(&tx)?;
    tx.commit()?;
    Ok(())
}
fn link_text(
    tx: &rusqlite::Transaction,
    old: &Value,
    b: &Value,
    book_id: &str,
    isbn: &str,
    role: Role,
) -> Result<()> {
    let id = old["key"].as_str().context("Brak klucza tekstu.")?;
    ensure!(changes::data(tx, id)? == *old, "Opis tekstu uległ zmianie.");
    let relation = match role {
        Role::Chapter => {
            save_chapter(tx, old, b, isbn)?;
            "chapter"
        }
        Role::Historical => "historical",
    };
    tx.execute("INSERT INTO book_text(text_id,book_id,role) VALUES(?,?,?) ON CONFLICT(text_id) DO UPDATE SET book_id=excluded.book_id,role=excluded.role",rusqlite::params![id,book_id,relation])?;
    Ok(())
}
fn save_chapter(tx: &rusqlite::Transaction, old: &Value, b: &Value, isbn: &str) -> Result<()> {
    let title = b["title"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .context("Brak tytułu książki.")?;
    let mut chapter = changes::convert_type(old, "bookSection")?;
    // A previous container title may have been mapped during type conversion.
    if let Some(previous) = chapter["bookTitle"]
        .as_str()
        .filter(|s| !s.is_empty() && *s != title)
    {
        let extra = format!(
            "{}\nPoprzedni tytuł publikacji: {previous}",
            chapter["extra"].as_str().unwrap_or("")
        );
        chapter["extra"] = json!(extra.trim_start_matches('\n'));
    }
    chapter["bookTitle"] = json!(title);
    for key in ["publisher", "place", "edition", "date"] {
        if chapter[key].as_str().is_none_or(|v| v.trim().is_empty())
            && let Some(v) = b[key].as_str().filter(|v| !v.trim().is_empty())
        {
            chapter[key] = json!(v);
        }
    }
    let mut identifiers = isbn_keys(chapter["ISBN"].as_str().unwrap_or(""));
    if !isbn.is_empty() && !identifiers.iter().any(|k| k == isbn) {
        identifiers.push(isbn.to_owned());
        chapter["ISBN"] = json!(identifiers.join(" "));
    }
    changes::edit(tx, old, chapter)
}

#[derive(Default)]
pub struct Review {
    batch: Option<batch::Batch>,
    pub picked: Option<String>,
    ai: Option<crate::ai::Panel>,
    session: Option<Session>,
    manual: Option<Manual>,
    error: Option<String>,
}
struct Manual {
    old: Value,
    original: Option<(String, String)>,
    book: Option<String>,
    role: Option<Role>,
    query: String,
    error: String,
}
fn same_material(lib: &Library, source: &str, book: &str) -> bool {
    let number = lib.materials.numbers.get(source);
    matches!(number, Some(crate::materials::Number::Valid(_)))
        && number == lib.materials.numbers.get(book)
}

fn picker_books<'a>(lib: &'a Library, source: &str, query: &str) -> Vec<&'a Entry> {
    let query = query.trim().to_lowercase();
    let (mut shared, others): (Vec<_>, Vec<_>) = lib
        .chapters
        .all_books
        .iter()
        .filter(|book| query.is_empty() || book.title.to_lowercase().contains(&query))
        .partition(|book| same_material(lib, source, &book.id));
    shared.extend(others);
    shared
}

fn picker_label(lib: &Library, id: &str, title: &str) -> String {
    let label = crate::material_lookup::book_label(lib, id, title);
    match lib.materials.numbers.get(id) {
        Some(crate::materials::Number::Valid(_)) => label,
        Some(crate::materials::Number::Invalid(raw)) => {
            format!("Nieprawidłowy numer {raw} · {label}")
        }
        _ => format!("Bez numeru · {label}"),
    }
}

impl Manual {
    fn save(&self, path: &Path) -> Result<()> {
        let mut db = changes::database(path)?;
        let tx = db.transaction()?;
        let id = self.old["key"].as_str().context("Brak klucza tekstu.")?;
        let parent = self.book.as_deref().context("Wybierz książkę.")?;
        let index = Index::load(&tx)?;
        ensure!(
            index.links.get(id) == self.original.as_ref(),
            "Powiązanie zmieniono. Otwórz ponownie wybór książki."
        );
        ensure!(
            index.all_books.iter().any(|b| b.id == parent),
            "Książka jest niedostępna."
        );
        let active: bool = tx.query_row(
            "SELECT NOT EXISTS(SELECT 1 FROM trash WHERE item=?1)",
            [id],
            |r| r.get(0),
        )?;
        ensure!(
            active && self.old["itemType"] != "book",
            "Tekst jest niedostępny."
        );
        let b = changes::data(&tx, parent)?;
        let isbn = isbn_keys(b["ISBN"].as_str().unwrap_or(""))
            .into_iter()
            .next()
            .unwrap_or_default();
        link_text(
            &tx,
            &self.old,
            &b,
            parent,
            &isbn,
            self.role.context("Wybierz rodzaj tekstu.")?,
        )?;
        tx.commit()?;
        Ok(())
    }
}
struct Session {
    catalog_index: Option<usize>,
    old: Value,
    isbn: String,
    choice: Option<Choice>,
    role: Option<Role>,
    results: Vec<Value>,
    states: Vec<(Source, CatalogueState)>,
    pending: Option<mpsc::Receiver<(Source, Result<Vec<Value>>)>>,
    status: String,
}

enum CatalogueState {
    Waiting,
    Found(usize),
    Failed(String),
}
impl CatalogueState {
    fn indicator(&self, ui: &mut egui::Ui) {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(19., 18.), egui::Sense::hover());
        let waiting = matches!(self, Self::Waiting);
        let color = match self {
            Self::Found(0) => crate::catalog::MUTED,
            Self::Failed(_) => ui.visuals().error_fg_color,
            _ => crate::catalog::TEAL,
        };
        let time = if waiting {
            ui.ctx().request_repaint_after(Duration::from_millis(80));
            ui.input(|i| i.time) as f32
        } else {
            0.
        };
        for (i, h) in [8., 11., 9.].into_iter().enumerate() {
            let lift = if waiting {
                (time * 4. - i as f32).sin().max(0.) * 3.
            } else {
                0.
            };
            let base = rect.left_bottom() + egui::vec2(1. + i as f32 * 5., -2. - lift);
            ui.painter().rect_filled(
                egui::Rect::from_min_size(base - egui::vec2(0., h), egui::vec2(4., h)),
                1.,
                color,
            );
        }
    }
}

impl Session {
    fn search(&mut self, ctx: &egui::Context) {
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        self.results.clear();
        self.choice = None;
        self.catalog_index = None;
        self.status.clear();
        self.states = Source::ALL
            .into_iter()
            .map(|s| (s, CatalogueState::Waiting))
            .collect();
        for source in Source::ALL {
            let isbn = self.isbn.clone();
            let tx = tx.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let result = std::panic::catch_unwind(|| edition_lookup::fetch(&isbn, source))
                    .unwrap_or_else(|_| Err(anyhow::anyhow!("Przerwano pobieranie.")));
                let _ = tx.send((source, result));
                ctx.request_repaint();
            });
        }
    }

    fn receive_catalogues(&mut self) {
        let Some(rx) = &self.pending else {
            return;
        };
        for (source, result) in rx.try_iter() {
            if let Some((_, state)) = self.states.iter_mut().find(|(s, _)| *s == source) {
                *state = match result {
                    Ok(books) => {
                        let n = books.len();
                        self.results.extend(books);
                        CatalogueState::Found(n)
                    }
                    Err(e) => CatalogueState::Failed(format!("{e:#}")),
                };
            }
        }
        if self
            .states
            .iter()
            .all(|(_, state)| !matches!(state, CatalogueState::Waiting))
        {
            self.pending = None;
        }
    }
}
pub(crate) fn attach_draft(
    path: &Path,
    old: &Value,
    isbn: &str,
    book: Value,
    historical: bool,
    updates: crate::ai::names::Updates<'_>,
) -> Result<()> {
    let edition = book["ISBN"]
        .as_str()
        .context("Brak ISBN wydania.")?
        .to_owned();
    apply_edition(
        path,
        Target::One(old),
        (isbn, &edition),
        &Choice::Import(book),
        if historical {
            Role::Historical
        } else {
            Role::Chapter
        },
        updates,
    )
}
const ADD_BOOK: &str = "Dodaj książkę z AI…";
const ASSIGN_BOOK: &str = "Przypisz do książki z biblioteki…";
const CONVERT_BOOK: &str = "Zamień na książkę";

pub(crate) fn worldcat_url(isbn: &str) -> String {
    format!("https://search.worldcat.org/search?q=bn%3A{isbn}")
}

pub(crate) fn worldcat_link(ui: &mut egui::Ui, isbn: &str) {
    ui.hyperlink_to(format!("Szukaj w WorldCat · {isbn}"), worldcat_url(isbn));
}

fn proposal_button_width(ui: &egui::Ui) -> f32 {
    crate::catalog::button_group_width(
        ui,
        &[ADD_BOOK, ASSIGN_BOOK, CONVERT_BOOK],
        egui::TextStyle::Body,
    )
}
fn proposal_button(label: &str, width: f32) -> egui::Button<'_> {
    egui::Button::new(label)
        .small()
        .wrap_mode(egui::TextWrapMode::Extend)
        .min_size(egui::vec2(width, 0.))
}

impl Review {
    pub fn model_setup(&mut self) {
        self.ai = Some(crate::ai::Panel::setup());
    }
    pub fn open_pdf(&mut self, path: &Path) {
        match crate::ai::Panel::file(path) {
            Ok(p) => {
                self.ai = Some(p);
                self.error = None;
            }
            Err(e) => self.error = Some(e.to_string()),
        }
    }
    pub fn card(&mut self, ui: &mut egui::Ui, lib: &Library, id: &str) {
        if lib.trash.contains_key(id) || lib.chapters.all_books.iter().any(|b| b.id == id) {
            return;
        }
        for (isbn, ids) in &lib.chapters.groups {
            if ids.iter().any(|key| key == id)
                && ui
                    .small_button(format!("Szukaj książki · ISBN {isbn}…"))
                    .clicked()
            {
                match changes::database(&lib.path).and_then(|db| changes::data(&db, id)) {
                    Ok(old) => {
                        self.error = None;
                        self.session = Some(Session {
                            catalog_index: None,
                            old,
                            isbn: isbn.clone(),
                            choice: None,
                            role: None,
                            results: vec![],
                            states: Vec::new(),
                            pending: None,
                            status: String::new(),
                        });
                    }
                    Err(e) => self.error = Some(e.to_string()),
                }
            }
        }
        let link = lib.chapters.links.get(id);
        if let Some((parent, role)) = link
            && let Some(p) = lib.publications.iter().find(|p| &p.id == parent)
        {
            ui.label(format!(
                "{} · {}",
                if role == "chapter" {
                    "Rozdział w książce"
                } else {
                    "Tekst historyczny"
                },
                p.title
            ));
        }
        if ui
            .button(if link.is_some() {
                "Zmień powiązanie z książką…"
            } else {
                "Przypisz do książki…"
            })
            .clicked()
        {
            self.pick_local(lib, id);
        }
        if let Some(msg) = &self.error {
            ui.label(msg);
        }
    }
    fn pick_local(&mut self, lib: &Library, id: &str) {
        let link = lib.chapters.links.get(id);
        match changes::database(&lib.path).and_then(|db| changes::data(&db, id)) {
            Ok(old) => {
                self.session = None;
                self.error = None;
                let title = old["title"].as_str().unwrap_or("").trim();
                let query = if link.is_none()
                    && !lib
                        .chapters
                        .all_books
                        .iter()
                        .any(|b| same_material(lib, id, &b.id))
                    && lib
                        .chapters
                        .all_books
                        .iter()
                        .any(|b| b.title.trim().eq_ignore_ascii_case(title))
                {
                    title.to_owned()
                } else {
                    String::new()
                };
                self.manual = Some(Manual {
                    old,
                    original: link.cloned(),
                    book: link.map(|l| l.0.clone()),
                    role: link.map(|l| {
                        if l.1 == "chapter" {
                            Role::Chapter
                        } else {
                            Role::Historical
                        }
                    }),
                    query,
                    error: String::new(),
                });
            }
            Err(e) => self.error = Some(e.to_string()),
        }
    }
    fn manual_window(&mut self, ui: &mut egui::Ui, lib: &Library) -> bool {
        let Some(m) = &mut self.manual else {
            return false;
        };
        let mut open = true;
        let mut saved = false;
        crate::catalog::form_header(ui, "Książka główna", &mut open);
        if open {
            let source = m.old["key"].as_str().unwrap_or("");
            ui.heading(picker_label(
                lib,
                source,
                m.old["title"].as_str().unwrap_or(""),
            ));
            ui.add(egui::TextEdit::singleline(&mut m.query).hint_text("Szukaj książki po tytule"));
            if let Some(book) = lib
                .chapters
                .all_books
                .iter()
                .find(|b| Some(&b.id) == m.book.as_ref())
            {
                ui.label(format!(
                    "Wybrana książka: {}",
                    picker_label(lib, &book.id, &book.title)
                ));
            }
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut m.role, Some(Role::Historical), "Tekst historyczny");
                ui.selectable_value(&mut m.role, Some(Role::Chapter), "Rozdział w książce");
            });
            if ui
                .add_enabled(
                    m.book.is_some() && m.role.is_some(),
                    crate::catalog::confirm_button("Zapisz powiązanie"),
                )
                .clicked()
            {
                match m.save(&lib.path) {
                    Ok(()) => saved = true,
                    Err(e) => m.error = e.to_string(),
                }
            }
            if !m.error.is_empty() {
                ui.label(&m.error);
            }
            let books = picker_books(lib, source, &m.query);
            egui::ScrollArea::vertical()
                .id_salt("manual-book-results")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if books.is_empty() {
                        ui.label("Brak pasujących książek.");
                    }
                    for b in books {
                        let label = picker_label(lib, &b.id, &b.title);
                        if ui
                            .selectable_label(m.book.as_ref() == Some(&b.id), label)
                            .clicked()
                        {
                            m.book = Some(b.id.clone());
                        }
                    }
                });
        }
        if saved || !open {
            self.manual = None;
        }
        saved
    }
    pub fn list(
        &mut self,
        ui: &mut egui::Ui,
        lib: &Library,
        materials: &mut crate::material_view::MaterialView,
    ) -> bool {
        let mut saved = false;
        if let Some(msg) = &self.error {
            ui.label(msg);
        }
        if lib.chapters.groups.is_empty() {
            return false;
        }
        egui::CollapsingHeader::new(format!(
            "Propozycje tekstów do książek ({})",
            lib.chapters.labels.len()
        ))
        .id_salt("chapter-proposals")
        .show(ui, |ui| {
            let button_width = proposal_button_width(ui);
            for (isbn, ids) in &lib.chapters.groups {
                let name = lib
                    .chapters
                    .books
                    .get(isbn)
                    .and_then(|b| b.first())
                    .map(|b| crate::material_lookup::book_label(lib, &b.id, &b.title))
                    .unwrap_or_else(|| "Wyszukaj książkę".into());
                egui::CollapsingHeader::new(format!("{name} · ISBN {isbn} ({})", ids.len()))
                    .id_salt(("chapter-edition", isbn))
                    .default_open(true)
                    .show(ui, |ui| {
                        for b in lib.chapters.books.get(isbn).into_iter().flatten() {
                            if ui
                                .button(format!(
                                    "Zapisz wszystkie ({}) jako rozdziały: {}",
                                    ids.len(),
                                    crate::material_lookup::book_label(lib, &b.id, &b.title)
                                ))
                                .clicked()
                            {
                                let result = changes::database(&lib.path)
                                    .and_then(|db| changes::data(&db, &b.id))
                                    .and_then(|book| {
                                        ensure!(
                                            book["title"] == b.title,
                                            "Tytuł książki uległ zmianie."
                                        );
                                        apply(
                                            &lib.path,
                                            Target::Group(ids),
                                            isbn,
                                            &Choice::Local(book),
                                            Role::Chapter,
                                        )
                                    });
                                match result {
                                    Ok(()) => {
                                        saved = true;
                                        self.error = None;
                                        self.session = None;
                                    }
                                    Err(e) => self.error = Some(e.to_string()),
                                }
                            }
                        }
                        for id in ids {
                            let (title, kind) = &lib.chapters.labels[id];
                            if crate::material_lookup::issue_title(
                                ui,
                                lib,
                                materials,
                                id,
                                &format!("{title} · {kind}"),
                            ) {
                                self.picked = Some(id.clone());
                            }
                            let document = lib.chapters.documents.contains(id);
                            ui.horizontal_wrapped(|ui| {
                                if ui.add(proposal_button(ADD_BOOK, button_width))
                                    .on_hover_text("Przygotuj opis książki z PDF lub tekstu i wybierz, jak przypisać ten rekord.")
                                    .clicked()
                                {
                                    match changes::database(&lib.path).and_then(|db| changes::data(&db, id)) {
                                        Ok(old) => {
                                            self.ai = Some(crate::ai::Panel::existing(lib, old, isbn.clone()));
                                            self.session = None;
                                            self.manual = None;
                                            self.error = None;
                                        }
                                        Err(e) => self.error = Some(e.to_string()),
                                    }
                                }
                                if ui.add(proposal_button(ASSIGN_BOOK, button_width)).clicked() {
                                    self.pick_local(lib,id);
                                }
                                if document
                                    && ui.add(proposal_button(CONVERT_BOOK, button_width))
                                        .on_hover_text("Zmień typ tego dokumentu i przenieś dane wydania z pola Dodatkowe.")
                                        .clicked()
                                {
                                    match migrate_document(&lib.path, id, isbn) {
                                        Ok(()) => {
                                            saved = true;
                                            self.session = None;
                                            self.error = None;
                                        }
                                        Err(e) => self.error = Some(e.to_string()),
                                    }
                                }
                            });
                        }
                    });
            }
        });
        saved
    }

    pub fn show_ai(
        &mut self,
        ui: &mut egui::Ui,
        lib: &Library,
        preview_share: &mut f32,
        ai_model: &mut String,
        visible_fields: &BTreeMap<String, BTreeSet<String>>,
    ) -> Option<bool> {
        let (open, saved) =
            self.ai
                .as_mut()?
                .show(ui, lib, preview_share, ai_model, visible_fields);
        if !open {
            self.ai = None;
        }
        if saved {
            self.session = None;
        }
        Some(saved)
    }

    pub fn form_open(&self) -> bool {
        self.batch.is_some() || self.ai.is_some() || self.manual.is_some() || self.session.is_some()
    }
    pub fn show(&mut self, ui: &mut egui::Ui, lib: &Library) -> bool {
        if let Some(batch) = &mut self.batch {
            let (open, saved) = batch.show(ui, lib);
            if !open || saved {
                self.batch = None;
            }
            return saved;
        }
        if self.ai.is_some() {
            return false;
        }
        if self.manual.is_some() {
            return self.manual_window(ui, lib);
        }
        let Some(s) = &mut self.session else {
            return false;
        };
        let mut open = true;
        let mut saved = false;
        let mut local = None;
        crate::catalog::form(ui, "Przypisz tekst do książki", &mut open, |ui| {
            ui.heading(s.old["title"].as_str().unwrap_or(""));
            if ui.button("Przypisz do książki z biblioteki…").clicked() {
                local = s.old["key"].as_str().map(str::to_owned);
                return;
            }
            if ui
                .button("Przygotuj opis z PDF lub tekstu (lokalne AI)")
                .clicked()
            {
                self.ai = Some(crate::ai::Panel::existing(
                    lib,
                    s.old.clone(),
                    s.isbn.clone(),
                ));
                return;
            }
            ui.horizontal_wrapped(|ui| {
                let kind = s.old["itemType"].as_str().unwrap_or("");
                ui.label(
                    crate::record::schema()["locales"]["pl-PL"]["itemTypes"][kind]
                        .as_str()
                        .unwrap_or(kind),
                );
                let (rect, _) = ui.allocate_exact_size(egui::vec2(16., 12.), egui::Sense::hover());
                ui.painter().arrow(
                    rect.left_center(),
                    egui::vec2(rect.width(), 0.),
                    egui::Stroke::new(1.5_f32, ui.visuals().text_color()),
                );
                ui.label(format!("Książka · ISBN {}", s.isbn));
            });
            s.receive_catalogues();
            if let Some(books) = lib.chapters.books.get(&s.isbn) {
                ui.strong("Książki w bibliotece");
                for b in books {
                    if ui
                        .link(crate::material_lookup::book_label(lib, &b.id, &b.title))
                        .on_hover_text(&b.id)
                        .clicked()
                    {
                        match changes::database(&lib.path).and_then(|db| changes::data(&db, &b.id))
                        {
                            Ok(doc) => {
                                s.catalog_index = None;
                                s.choice = Some(Choice::Local(doc));
                            }
                            Err(e) => s.status = e.to_string(),
                        }
                    }
                }
            } else {
                ui.label("Brak książki o tym ISBN w bibliotece.");
                ui.horizontal_wrapped(|ui| {
                    let labels = ["Pobierz opisy po ISBN", "Szukaj w WorldCat"];
                    let width =
                        crate::catalog::button_group_width(ui, &labels, egui::TextStyle::Button);
                    let button = |label| {
                        egui::Button::new(label)
                            .wrap_mode(egui::TextWrapMode::Extend)
                            .min_size(egui::vec2(width, 0.))
                    };
                    if ui
                        .add_enabled(s.pending.is_none(), button(labels[0]))
                        .clicked()
                    {
                        s.search(ui.ctx());
                    }
                    if ui.add(button(labels[1])).clicked() {
                        ui.ctx()
                            .open_url(egui::OpenUrl::new_tab(worldcat_url(&s.isbn)));
                    }
                });
                if !s.states.is_empty() {
                    egui::Grid::new("isbn-catalogues")
                        .min_col_width(0.)
                        .show(ui, |ui| {
                            for (source, state) in &s.states {
                                state.indicator(ui);
                                ui.label(source.label());
                                match state {
                                    CatalogueState::Waiting => {
                                        ui.weak("Oczekiwanie na odpowiedź…");
                                    }
                                    CatalogueState::Found(0) => {
                                        ui.weak("Brak opisu");
                                    }
                                    CatalogueState::Found(n) => {
                                        ui.label(format!("Znalezione opisy: {n}"));
                                    }
                                    CatalogueState::Failed(e) => {
                                        ui.label("Błąd pobierania").on_hover_text(e);
                                    }
                                }
                                ui.end_row();
                            }
                        });
                }
                // Keep catalogue indices stable when a later exact match precedes a related edition.
                let mut ordered: Vec<_> = s.results.iter().enumerate().collect();
                ordered.sort_by_key(|(_, b)| {
                    (
                        b["libraryCatalog"] != Source::NationalLibrary.label(),
                        b["libraryCatalog"] == edition_lookup::RELATED_CATALOG,
                    )
                });
                for (index, b) in ordered {
                    if ui
                        .link(format!(
                            "{} · {} · {} · {}",
                            b["libraryCatalog"].as_str().unwrap_or(""),
                            b["title"].as_str().unwrap_or(""),
                            b["publisher"].as_str().unwrap_or(""),
                            b["date"].as_str().unwrap_or("")
                        ))
                        .clicked()
                    {
                        s.choice = Some(Choice::Import(b.clone()));
                        s.catalog_index = Some(index);
                    }
                }
            }
            if !s.status.is_empty() {
                ui.label(&s.status);
            }
            if let Some(choice) = &mut s.choice {
                let b = match choice {
                    Choice::Local(b) | Choice::Import(b) => b,
                };
                ui.separator();
                ui.strong(b["title"].as_str().unwrap_or(""));
                for (field, label) in [
                    ("publisher", "Wydawca"),
                    ("place", "Miejsce"),
                    ("date", "Data"),
                    ("edition", "Wydanie"),
                    ("ISBN", "ISBN"),
                    ("DOI", "DOI"),
                    ("libraryCatalog", "Katalog"),
                    ("numPages", "Liczba stron"),
                    ("url", "Adres źródła"),
                    ("extra", "Dodatkowe"),
                ] {
                    if let Some(value) = b[field].as_str().filter(|v| !v.is_empty()) {
                        ui.label(format!("{label}: {value}"));
                    }
                }
                let mut valid_names = true;
                for (i, p) in b["creators"]
                    .as_array_mut()
                    .into_iter()
                    .flatten()
                    .enumerate()
                {
                    let role = p["creatorType"].as_str().unwrap_or("");
                    let label = crate::record::schema()["locales"]["pl-PL"]["creatorTypes"][role]
                        .as_str()
                        .unwrap_or(role);
                    let name = p["name"].as_str().map(str::to_owned).unwrap_or_else(|| {
                        format!(
                            "{} {}",
                            p["firstName"].as_str().unwrap_or(""),
                            p["lastName"].as_str().unwrap_or("")
                        )
                    });
                    ui.label(format!("{label}: {name}"));
                    if let Some(original) = s
                        .catalog_index
                        .and_then(|index| s.results.get(index))
                        .and_then(|r| r["creators"].get(i))
                        && p.get("name").is_none()
                    {
                        ui.push_id(i, |ui| {
                            ui.menu_button("Ujednolić zapis…", |ui| {
                                for (source, candidate) in std::iter::once(("Katalog", original))
                                    .chain(
                                        s.old["creators"]
                                            .as_array()
                                            .into_iter()
                                            .flatten()
                                            .filter(|c| {
                                                c["creatorType"] == original["creatorType"]
                                                    && c.get("name").is_none()
                                            })
                                            .map(|c| ("Bieżący tekst", c)),
                                    )
                                {
                                    let first = candidate["firstName"].as_str().unwrap_or("");
                                    let last = candidate["lastName"].as_str().unwrap_or("");
                                    if !last.trim().is_empty()
                                        && ui.button(format!("{source} · {first} {last}")).clicked()
                                    {
                                        p["firstName"] = json!(first);
                                        p["lastName"] = json!(last);
                                        ui.close_menu();
                                    }
                                }
                                ui.separator();
                                for (key, label) in
                                    [("firstName", "Imiona"), ("lastName", "Nazwisko")]
                                {
                                    ui.label(label);
                                    let mut value = p[key].as_str().unwrap_or("").to_owned();
                                    if ui.text_edit_singleline(&mut value).changed() {
                                        p[key] = json!(value);
                                    }
                                }
                            });
                        });
                        valid_names &= p["lastName"].as_str().is_some_and(|s| !s.trim().is_empty());
                    }
                }
                if !valid_names {
                    ui.label("Uzupełnij nazwisko przed dodaniem książki.");
                    return;
                }
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut s.role, Some(Role::Historical), "Tekst historyczny");
                    ui.selectable_value(&mut s.role, Some(Role::Chapter), "Rozdział w książce");
                });
                let Some(role) = s.role else {
                    return;
                };
                let button = if matches!(choice, Choice::Import(_)) {
                    "Dodaj książkę i przypisz tekst"
                } else {
                    "Przypisz tekst do tej książki"
                };
                let mut target = None;
                if ui.button(button).clicked() {
                    target = Some(Target::One(&s.old));
                }
                if let Some(ids) = lib.chapters.groups.get(&s.isbn)
                    && ids.len() > 1
                {
                    let text = match choice {
                        Choice::Import(_) => {
                            "Dodaj książkę i przypisz wszystkie jako wybrany rodzaj"
                        }
                        Choice::Local(_) => "Przypisz wszystkie jako wybrany rodzaj",
                    };
                    if ui.button(format!("{text} ({})", ids.len())).clicked() {
                        target = Some(Target::Group(ids));
                    }
                }
                if let Some(target) = target {
                    match apply(&lib.path, target, &s.isbn, choice, role) {
                        Ok(()) => saved = true,
                        Err(e) => s.status = e.to_string(),
                    }
                }
            }
        });
        if let Some(id) = local {
            self.pick_local(lib, &id);
        }
        if !open || saved {
            self.session = None;
        }
        saved
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ISBN: &str = "9780198269861";

    #[test]
    fn formatted_isbn_opens_the_worldcat_isbn_index() {
        let links: Vec<_> = crate::inbox::isbns("ISBN 978-83-8232-100-5")
            .iter()
            .map(|number| worldcat_url(number))
            .collect();
        assert_eq!(
            links,
            ["https://search.worldcat.org/search?q=bn%3A9788382321005"]
        );
    }

    fn sample_book(title: &str, source: &str) -> Value {
        json!({"itemType":"book","title":title,"ISBN":ISBN,"libraryCatalog":source,"creators":[],"tags":[],"relations":{},"collections":[]})
    }

    #[test]
    fn picker_viewport_grows_with_panel() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let lib = Library::open(&dir.path().join("test.db"), false)?;
        let mut review = Review {
            manual: Some(Manual {
                old: json!({"title":"Tekst"}),
                original: None,
                book: None,
                role: None,
                query: String::new(),
                error: String::new(),
            }),
            ..Default::default()
        };
        for height in [450., 900.] {
            let ctx = egui::Context::default();
            let out = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(640., height),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| review.show(ui, &lib));
                },
            );
            let clip = out
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.text() == "Brak pasujących książek." => {
                        Some(s.clip_rect)
                    }
                    _ => None,
                })
                .unwrap();
            assert!(clip.height() > height - 220.);
            assert!(clip.bottom() > height - 20.);
        }
        Ok(())
    }

    #[test]
    fn catalog_editor_spelling_can_be_chosen_before_import() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("test.db");
        let lib = Library::open(&path, false)?;
        let id = changes::create(
            &path,
            "document",
            "Tekst",
            None,
            1,
            false,
            &lib.materials.files,
        )?;
        let db = changes::database(&path)?;
        let old = changes::data(&db, &id)?;
        let local = json!({"creatorType":"editor","firstName":"Ehsan","lastName":"Yar-Shater"});
        let mut next = old.clone();
        next["extra"] = json!(format!("ISBN: {ISBN}"));
        next["creators"] = json!([local]);
        changes::save(&path, &old, next)?;
        let lib = Library::open(&path, false)?;
        let mut b = sample_book("Tom", "K10plus");
        b["creators"] = json!([{"creatorType":"editor","firstName":"Iḥsān","lastName":"Yāršātir"}]);
        let mut review = Review {
            session: Some(Session {
                catalog_index: Some(0),
                old: changes::data(&db, &id)?,
                isbn: ISBN.into(),
                choice: Some(Choice::Import(b.clone())),
                role: Some(Role::Historical),
                results: vec![b],
                states: Vec::new(),
                pending: None,
                status: String::new(),
            }),
            ..Default::default()
        };
        let ctx = egui::Context::default();
        crate::catalog::theme(&ctx);
        let mut frame = |events| {
            ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| review.show(ui, &lib));
                },
            )
        };
        frame(vec![]);
        ctx.fonts(|fonts| {
            assert!(
                "Iḥsān Yāršātir"
                    .chars()
                    .all(|c| fonts.has_glyph(&egui::FontId::proportional(14.), c))
            )
        });
        for label in [
            "Ujednolić zapis…",
            "Bieżący tekst · Ehsan Yar-Shater",
            "Dodaj książkę i przypisz tekst",
        ] {
            frame(vec![]);
            let out = frame(vec![]);
            let pos = out
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.text() == label => {
                        Some(t.pos + egui::vec2(4., 4.))
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Brak elementu {label}"));
            for pressed in [true, false] {
                frame(vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ]);
            }
        }
        let saved = Library::open(&path, false)?;
        let parent = &saved.chapters.links[&id].0;
        assert_eq!(changes::data(&db, parent)?["creators"], json!([local]));
        Ok(())
    }

    #[test]
    fn isbn_catalogues_show_independent_progress() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let lib = Library::open(&dir.path().join("test.db"), false)?;
        let (tx, rx) = mpsc::channel();
        let mut review = Review {
            session: Some(Session {
                catalog_index: None,
                old: json!({"title":"Tekst"}),
                isbn: ISBN.into(),
                choice: None,
                role: None,
                results: vec![],
                states: Source::ALL
                    .into_iter()
                    .map(|s| (s, CatalogueState::Waiting))
                    .collect(),
                pending: Some(rx),
                status: String::new(),
            }),
            ..Default::default()
        };
        let ctx = egui::Context::default();
        let mut labels = |events| {
            ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| review.show(ui, &lib));
                },
            )
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Text(t) => Some((t.galley.text().to_owned(), t.pos)),
                _ => None,
            })
            .collect::<Vec<_>>()
        };
        labels(vec![]);
        tx.send((Source::Crossref, Ok(vec![sample_book("Tom", "Crossref")])))?;
        let first = labels(vec![]);
        assert_eq!(
            first
                .iter()
                .filter(|(s, _)| s.contains("Oczekiwanie na odpowiedź"))
                .count(),
            3
        );
        let pos = first
            .iter()
            .find(|(s, _)| s.contains("Crossref · Tom"))
            .expect("częściowy wynik Crossref")
            .1
            + egui::vec2(4., 4.);
        for pressed in [true, false] {
            labels(vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ]);
        }
        assert!(labels(vec![]).iter().any(|(s, _)| s == "Tom"));
        tx.send((Source::OpenLibrary, Err(anyhow::anyhow!("timeout"))))?;
        tx.send((Source::K10plus, Ok(vec![])))?;
        tx.send((
            Source::NationalLibrary,
            Ok(vec![sample_book("Tom BN", Source::NationalLibrary.label())]),
        ))?;
        let last: Vec<_> = labels(vec![]).into_iter().map(|(s, _)| s).collect();
        let bn = last
            .iter()
            .position(|s| s.contains("Biblioteka Narodowa · Tom BN"))
            .unwrap();
        let crossref = last
            .iter()
            .position(|s| s.contains("Crossref · Tom"))
            .unwrap();
        assert!(bn < crossref);
        assert!(
            last.contains(&"Błąd pobierania".to_owned()) && last.contains(&"Brak opisu".to_owned())
        );
        assert!(!last.iter().any(|s| s.contains("Oczekiwanie na odpowiedź")));
        let session = review.session.unwrap();
        assert!(session.pending.is_none());
        assert_eq!(session.catalog_index, Some(0));
        Ok(())
    }

    #[test]
    fn worldcat_button_sits_beside_lookup_and_opens_the_current_isbn() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let lib = Library::open(&dir.path().join("test.db"), false)?;
        let mut review = Review {
            session: Some(Session {
                catalog_index: None,
                old: json!({"title":"Tekst","itemType":"document"}),
                isbn: ISBN.into(),
                choice: None,
                role: None,
                results: vec![],
                states: Vec::new(),
                pending: None,
                status: String::new(),
            }),
            ..Default::default()
        };
        let ctx = egui::Context::default();
        let mut frame = |events| {
            ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| review.show(ui, &lib));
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
        let left = pos("Pobierz opisy po ISBN");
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
        assert!(out.platform_output.commands.iter().any(|op|matches!(op,egui::OutputCommand::OpenUrl(url) if url.url==format!("https://search.worldcat.org/search?q=bn%3A{ISBN}"))));
        Ok(())
    }

    #[test]
    fn proposal_buttons_keep_their_width_when_the_panel_changes() {
        let ctx = egui::Context::default();
        let mut widths = Vec::new();
        for panel_width in [1000., 320.] {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(panel_width, 200.),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let width = proposal_button_width(ui);
                        let row = ui
                            .horizontal_wrapped(|ui| {
                                [ADD_BOOK, ASSIGN_BOOK, CONVERT_BOOK]
                                    .map(|label| ui.add(proposal_button(label, width)).rect)
                            })
                            .inner;
                        for button in row {
                            assert!((button.width() - width).abs() < 1.);
                        }
                        if panel_width > 500. {
                            assert_eq!(row[0].top(), row[2].top());
                        } else {
                            assert!(row[2].top() > row[0].top());
                        }
                        widths.push(width);
                    });
                },
            );
        }
        assert_eq!(widths.first(), widths.last());
    }

    #[test]
    fn open_proposals_survive_count_change() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut lib = Library::open(&dir.path().join("b.db"), false)?;
        let path = lib.path.clone();
        let db = changes::database(&path)?;
        let mut doc_id = String::new();
        for (n, title, kind) in [(1, "A", "document"), (2, "B", "journalArticle")] {
            let id = changes::create(&path, kind, title, None, n, false, &lib.materials.files)?;
            let old = changes::data(&db, &id)?;
            let mut item = old.clone();
            item["extra"] = json!(format!(
                "ISBN: {ISBN}\nPages: 317\nPlace: New York\nSeries: Routledge Classical Translations\nPages: 15–22\nPlace: London\nMoja uwaga"
            ));
            changes::save(&path, &old, item)?;
            if kind == "document" {
                doc_id = id;
            }
        }
        let before = changes::data(&db, &doc_id)?;
        lib = Library::open(&path, false)?;
        let ctx = egui::Context::default();
        ctx.style_mut(|s| s.animation_time = 0.);
        let mut review = Review::default();
        let opened_ai = std::cell::Cell::new(false);
        let mut materials = crate::material_view::MaterialView::default();
        let mut frame = |lib: &Library, events| {
            let raw = egui::RawInput {
                events,
                ..Default::default()
            };
            ctx.run(raw, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let mut model = String::new();
                    let visible = crate::editor::default_visible_fields();
                    if review
                        .show_ai(ui, lib, &mut 0.42, &mut model, &visible)
                        .is_none()
                    {
                        review.list(ui, lib, &mut materials);
                    }
                    opened_ai.set(review.ai.is_some());
                });
            })
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Text(t) => {
                    Some((t.galley.text().to_owned(), t.pos + egui::vec2(3., 4.)))
                }
                _ => None,
            })
            .collect::<BTreeMap<_, _>>()
        };
        let mut click = |lib: &Library, label: &str| {
            let pos = frame(lib, vec![])[label];
            for pressed in [true, false] {
                frame(
                    lib,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                );
            }
        };
        click(&lib, "Propozycje tekstów do książek (2)");
        click(&lib, "Dodaj książkę z AI…");
        assert!(opened_ai.get());
        click(&lib, "Wróć");
        assert!(!opened_ai.get());
        assert_eq!(changes::data(&db, &doc_id)?, before);
        click(&lib, "Zamień na książkę");
        lib = Library::open(&path, false)?;
        assert_eq!(lib.publications.len(), 2);
        let book = changes::data(&db, &doc_id)?;
        assert_eq!(book["itemType"], "book");
        assert_eq!(book["ISBN"], ISBN);
        assert_eq!(book["numPages"], "317");
        assert_eq!(book["place"], "New York");
        assert_eq!(book["series"], "Routledge Classical Translations");
        assert_eq!(book["extra"], "Pages: 15–22\nPlace: London\nMoja uwaga");
        assert_eq!(changes::history(&db, &doc_id)?[0], before);
        assert!(migrate_document(&path, &doc_id, ISBN).is_err());
        let visible = frame(&lib, vec![]);
        assert!(visible.contains_key("Propozycje tekstów do książek (1)"));
        assert!(visible.keys().any(|label| label.starts_with("B · ")));
        Ok(())
    }

    #[test]
    fn picker_prioritizes_assigned_number_before_matching_title() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("picker.db");
        let lib = Library::open(&path, false)?;
        let mut ids = Vec::new();
        for (i, (kind, title)) in [
            ("document", "Artykuł"),
            ("book", "Artykuł"),
            ("book", "Zbiór artykułów"),
            ("book", "Bez pliku"),
        ]
        .into_iter()
        .enumerate()
        {
            ids.push(changes::create(
                &path,
                kind,
                title,
                None,
                (i + 1) as u16,
                false,
                &lib.materials.files,
            )?);
        }
        let mut lib = Library::open(&path, false)?;
        lib.materials
            .numbers
            .insert(ids[2].clone(), crate::materials::Number::Valid(1));
        lib.materials.numbers.remove(&ids[3]);
        let mut review = Review::default();
        review.pick_local(&lib, &ids[0]);
        assert_eq!(review.manual.unwrap().query, "");
        let books = picker_books(&lib, &ids[0], "");
        assert_eq!(books[0].id, ids[2]);
        assert_eq!(books[1].id, ids[1]);
        assert_eq!(picker_books(&lib, &ids[0], "ARTYKUŁ").len(), 2);
        assert!(picker_label(&lib, &books[0].id, &books[0].title).starts_with("Nr 0001"));
        assert!(picker_label(&lib, &ids[3], "Bez pliku").starts_with("Bez numeru"));
        lib.materials.numbers.remove(&ids[0]);
        assert!(!same_material(&lib, &ids[0], &ids[3]));
        Ok(())
    }

    #[test]
    fn local_picker_accepts_same_title_without_parent_isbn() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("b.db");
        let lib = Library::open(&path, false)?;
        let title = "Gregory of Nazianzus";
        let doc = changes::create(
            &path,
            "document",
            title,
            None,
            1,
            false,
            &lib.materials.files,
        )?;
        let book = changes::create(&path, "book", title, None, 2, false, &lib.materials.files)?;
        let db = changes::database(&path)?;
        let old = changes::data(&db, &doc)?;
        let mut item = old.clone();
        item["extra"] = json!("ISBN: 9780203021972");
        changes::save(&path, &old, item)?;
        let lib = Library::open(&path, false)?;
        let mut review = Review::default();
        review.pick_local(&lib, &doc);
        let picker = review.manual.as_mut().unwrap();
        assert_eq!(picker.query, title);
        picker.book = Some(book.clone());
        picker.role = Some(Role::Historical);
        picker.save(&path)?;
        let index = Index::load(&db)?;
        assert!(!index.labels.contains_key(&doc));
        assert_eq!(index.links[&doc], (book, "historical".into()));
        assert_eq!(changes::data(&db, &doc)?["itemType"], "document");
        Ok(())
    }

    #[test]
    fn historical_text_keeps_its_record_and_links_to_its_book() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("library.db");
        let lib = Library::open(&path, false)?;
        let db = changes::database(&path)?;
        let doc = changes::create(
            &path,
            "document",
            "Dokument",
            None,
            1,
            false,
            &lib.materials.files,
        )?;
        let old = changes::data(&db, &doc)?;
        let mut new = old.clone();
        new["extra"] = json!(format!("ISBN: {ISBN}"));
        changes::save(&path, &old, new)?;
        let book = changes::create(&path, "book", "Tom", None, 2, false, &lib.materials.files)?;
        let old = changes::data(&db, &book)?;
        let mut new = old.clone();
        new["ISBN"] = json!(ISBN);
        changes::save(&path, &old, new)?;
        let before = changes::data(&db, &doc)?;
        let choice = Choice::Local(changes::data(&db, &book)?);
        apply(&path, Target::One(&before), ISBN, &choice, Role::Historical)?;
        let index = Library::open(&path, false)?.chapters;
        assert_eq!(
            index.links.get(&doc),
            Some(&(book.clone(), "historical".into()))
        );
        assert!(!index.labels.contains_key(&doc));
        assert_eq!(changes::data(&db, &doc)?, before);
        let another = changes::create(
            &path,
            "book",
            "Inny tom",
            None,
            3,
            false,
            &lib.materials.files,
        )?;
        let manual = Manual {
            old: before,
            original: index.links.get(&doc).cloned(),
            book: Some(another.clone()),
            role: Some(Role::Chapter),
            query: String::new(),
            error: String::new(),
        };
        manual.save(&path)?;
        assert!(manual.save(&path).is_err());
        let index = Library::open(&path, false)?.chapters;
        assert_eq!(index.links.get(&doc), Some(&(another, "chapter".into())));
        assert_eq!(changes::data(&db, &doc)?["bookTitle"], "Inny tom");
        Ok(())
    }

    #[test]
    fn ai_book_inherits_historical_document_number() -> Result<()> {
        for (prefix, expected) in [("1173\n", Some(1173)), ("", None)] {
            let dir = tempfile::tempdir()?;
            let path = dir.path().join("library.db");
            let lib = Library::open(&path, false)?;
            let db = changes::database(&path)?;
            let id = changes::create(
                &path,
                "document",
                "Dokument",
                None,
                1,
                false,
                &lib.materials.files,
            )?;
            let base = changes::data(&db, &id)?;
            let mut text = base.clone();
            text["archiveLocation"] = json!("");
            text["abstractNote"] = json!(format!("{prefix}Opis"));
            text["extra"] = json!(format!("ISBN: {ISBN}"));
            changes::save(&path, &base, text)?;
            let old = changes::data(&db, &id)?;
            let next = changes::next_number(&db, &lib.materials.files)?;
            attach_draft(
                &path,
                &old,
                ISBN,
                sample_book("Tom", "AI"),
                true,
                crate::ai::names::Updates::empty(),
            )?;
            let library = Library::open(&path, false)?;
            let parent = &library.chapters.links[&id].0;
            assert_eq!(
                crate::record::number(&changes::data(&db, parent)?),
                expected
            );
            assert_eq!(changes::data(&db, &id)?, old);
            assert_eq!(changes::next_number(&db, &lib.materials.files)?, next);
            assert!(!library.materials.problems.contains_key(parent));
        }
        Ok(())
    }

    #[test]
    fn whole_group_commits_or_rolls_back_together() -> Result<()> {
        for import in [true, false] {
            let dir = tempfile::tempdir()?;
            let path = dir.path().join("b.db");
            let lib = Library::open(&path, false)?;
            let db = changes::database(&path)?;
            let mut ids = Vec::new();
            for n in 1..=2 {
                let id = changes::create(
                    &path,
                    "document",
                    &format!("Rozdział {n}"),
                    None,
                    n,
                    false,
                    &lib.materials.files,
                )?;
                let base = changes::data(&db, &id)?;
                let mut item = base.clone();
                item["archiveLocation"] = json!("0001");
                item["extra"] = json!(format!("ISBN: {ISBN}"));
                item["tags"] = if n == 1 {
                    json!([{"tag":"A","type":1},{"tag":"C","type":1}])
                } else {
                    json!([{"tag":"B"},{"tag":"C"}])
                };
                changes::save(&path, &base, item)?;
                ids.push(id);
            }
            let choice = if import {
                Choice::Import(sample_book("Tom", "Crossref"))
            } else {
                let id =
                    changes::create(&path, "book", "Tom", None, 2, false, &lib.materials.files)?;
                let old = changes::data(&db, &id)?;
                let mut b = old.clone();
                b["ISBN"] = json!(ISBN);
                changes::save(&path, &old, b)?;
                Choice::Local(changes::data(&db, &id)?)
            };
            assert!(
                apply(
                    &path,
                    Target::Group(&ids[..1]),
                    ISBN,
                    &choice,
                    Role::Chapter
                )
                .is_err()
            );
            db.execute_batch("CREATE TRIGGER stop_second BEFORE INSERT ON publication WHEN NEW.title='Rozdział 2' BEGIN SELECT RAISE(ABORT,'test'); END;")?;
            assert!(apply(&path, Target::Group(&ids), ISBN, &choice, Role::Chapter).is_err());
            let index = Index::load(&db)?;
            assert_eq!(index.groups[ISBN], ids);
            assert_eq!(index.books.contains_key(ISBN), !import);
            db.execute_batch("DROP TRIGGER stop_second")?;
            if import {
                let old = changes::data(&db, &ids[1])?;
                let mut different = old.clone();
                different["archiveLocation"] = json!("1173");
                changes::save(&path, &old, different)?;
                assert!(
                    apply(&path, Target::Group(&ids), ISBN, &choice, Role::Chapter)
                        .unwrap_err()
                        .to_string()
                        .contains("różne sygnatury")
                );
                assert!(!Index::load(&db)?.books.contains_key(ISBN));
                changes::save(&path, &changes::data(&db, &ids[1])?, old)?;
            }
            apply(&path, Target::Group(&ids), ISBN, &choice, Role::Chapter)?;
            let index = Index::load(&db)?;
            assert!(index.groups.is_empty());
            assert_eq!(index.books[ISBN].len(), 1);
            let tags = &changes::data(&db, &index.books[ISBN][0].id)?["tags"];
            if import {
                assert_eq!(
                    changes::data(&db, &index.books[ISBN][0].id)?["archiveLocation"],
                    "0001"
                );
                assert_eq!(*tags, json!([{"tag":"A","type":1},{"tag":"B"},{"tag":"C"}]));
            } else {
                assert_eq!(*tags, json!([]));
            }
            for id in &ids {
                let record = changes::data(&db, id)?;
                assert_eq!(record["bookTitle"], "Tom");
                assert_eq!(record["itemType"], "bookSection");
                assert_eq!(changes::history(&db, id)?[0]["itemType"], "document");
            }
        }
        Ok(())
    }

    #[test]
    fn chapter_review_reuses_local_book_and_import_is_atomic() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("b.db");
        let lib = Library::open(&path, false)?;
        let db = changes::database(&path)?;
        let mut drafts = vec![];
        for n in 1..=2 {
            let id = changes::create(
                &path,
                "document",
                &format!("Rozdział {n}"),
                None,
                n,
                false,
                &lib.materials.files,
            )?;
            let base = changes::data(&db, &id)?;
            let mut item = base.clone();
            item["archiveLocation"] = json!("0001");
            item["extra"] = json!(format!("Uwagi\nISBN: {ISBN}"));
            item["creators"] = json!([{"creatorType":"author","name":"Autor rozdziału"}]);
            item["tags"] = json!([{"tag":format!("Tag {n}")}]);
            changes::save(&path, &base, item)?;
            drafts.push(changes::data(&db, &id)?);
        }
        let idx = Index::load(&db)?;
        assert_eq!(idx.groups[ISBN].len(), 2);
        assert!(!idx.books.contains_key(ISBN));
        let mut b = sample_book("Książka: Podtytuł", "Crossref");
        b["publisher"] = json!("OUP");
        let choice = Choice::Import(b);
        let mut stale = drafts[0].clone();
        stale["title"] = json!("Inna wersja");
        assert!(apply(&path, Target::One(&stale), ISBN, &choice, Role::Chapter).is_err());
        assert!(!Index::load(&db)?.books.contains_key(ISBN));
        apply(&path, Target::One(&drafts[0]), ISBN, &choice, Role::Chapter)?;
        assert!(apply(&path, Target::One(&drafts[1]), ISBN, &choice, Role::Chapter).is_err());
        let index = Index::load(&db)?;
        assert_eq!(index.books[ISBN].len(), 1);
        let local = changes::data(&db, &index.books[ISBN][0].id)?;
        assert_eq!(local["tags"], drafts[0]["tags"]);
        apply(
            &path,
            Target::One(&drafts[1]),
            ISBN,
            &Choice::Local(local),
            Role::Chapter,
        )?;
        let lib = Library::open(&path, false)?;
        assert_eq!(lib.publications.len(), 3);
        assert!(lib.chapters.groups.is_empty());
        for old in drafts {
            let id = old["key"].as_str().unwrap();
            let d = changes::data(&db, id)?;
            assert_eq!(d["itemType"], "bookSection");
            assert_eq!(d["bookTitle"], "Książka: Podtytuł");
            assert_eq!(d["ISBN"], ISBN);
            assert_eq!(d["publisher"], "OUP");
            assert_eq!(d["creators"], old["creators"]);
            assert_eq!(d["archiveLocation"], old["archiveLocation"]);
            assert_eq!(changes::history(&db, id)?[0], old);
        }
        Ok(())
    }
}
