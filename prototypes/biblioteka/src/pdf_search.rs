use crate::library::{Library, Publication};
use crate::pdf;
use crate::query::Query;
use crate::search_view::SearchView;
use anyhow::Result;
use eframe::egui;
use rusqlite::{Connection, params};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, Ordering},
    mpsc,
};
use std::time::{Duration, Instant};

struct Source {
    path: PathBuf,
    owners: Vec<String>,
}

struct Snippet {
    page: usize,
    word: usize,
    before: String,
    matched: String,
    after: String,
}

struct FileHits {
    path: PathBuf,
    snippets: Vec<Snippet>,
}

#[derive(Default)]
struct Matches {
    files: Vec<FileHits>,
    owners: HashMap<String, Vec<usize>>,
}

enum Event {
    Progress(usize, usize),
    Indexed(usize),
    Result(u64, Matches, HashMap<String, Vec<String>>),
    Failed(String),
}

struct Worker {
    requests: mpsc::Sender<(u64, String)>,
    events: mpsc::Receiver<Event>,
    serial: Arc<AtomicU64>,
    stop: Arc<AtomicBool>,
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Worker {
    fn new(ctx: &egui::Context, sources: Vec<Source>) -> Self {
        let (requests, receiver) = mpsc::channel::<(u64, String)>();
        let (sender, events) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let serial = Arc::new(AtomicU64::new(0));
        let alive = stop.clone();
        let newest = serial.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let publish = |event| {
                let _ = sender.send(event);
                ctx.request_repaint();
            };
            let work = || -> Result<()> {
                // SQLite's empty filename creates a private, temporary database.
                // All page text is disk-backed and is discarded with the worker.
                let mut db = Connection::open("")?;
                db.execute_batch("CREATE TABLE page(file INTEGER NOT NULL, page INTEGER NOT NULL, words TEXT NOT NULL, PRIMARY KEY(file,page))")?;
                let mut skipped = 0;
                let mut last_update = Instant::now();
                for (file, source) in sources.iter().enumerate() {
                    if alive.load(Ordering::Relaxed) {
                        return Ok(());
                    }
                    match pdf::text_pages(&source.path) {
                        Ok(pages) => {
                            let tx = db.transaction()?;
                            {
                                let mut insert = tx.prepare("INSERT INTO page VALUES(?,?,?)")?;
                                for (i, p) in pages.into_iter().enumerate() {
                                    if p.words.is_empty() {
                                        continue;
                                    }
                                    // U+001F cannot occur in XML 1.0 word contents.
                                    let text = p
                                        .words
                                        .iter()
                                        .map(|w| w.text.as_str())
                                        .collect::<Vec<_>>()
                                        .join("\x1f");
                                    insert.execute(params![
                                        i64::try_from(file)?,
                                        i64::try_from(i)?,
                                        text
                                    ])?;
                                }
                            }
                            tx.commit()?;
                        }
                        Err(_) => skipped += 1,
                    }
                    if last_update.elapsed() >= Duration::from_millis(250) {
                        publish(Event::Progress(file + 1, sources.len()));
                        last_update = Instant::now();
                    }
                }
                publish(Event::Indexed(skipped));
                while let Ok((mut id, mut input)) = receiver.recv() {
                    for (n, q) in receiver.try_iter() {
                        id = n;
                        input = q;
                    }
                    let cancelled =
                        || alive.load(Ordering::Relaxed) || newest.load(Ordering::Relaxed) != id;
                    if cancelled() {
                        continue;
                    }
                    if let Some((matches, fields)) =
                        search_index(&db, &sources, &Query::new(&input), cancelled)?
                    {
                        publish(Event::Result(id, matches, fields));
                    }
                }
                Ok(())
            };
            if let Err(e) = work() {
                publish(Event::Failed(format!(
                    "Nie można przeszukać plików PDF: {e:#}"
                )));
            }
        });
        Self {
            requests,
            events,
            serial,
            stop,
        }
    }
}

fn last_chars(s: &str, n: usize) -> &str {
    s.char_indices()
        .rev()
        .nth(n - 1)
        .map_or(s, |(i, _)| &s[i..])
}
fn first_chars(s: &str, n: usize) -> &str {
    s.char_indices().nth(n).map_or(s, |(i, _)| &s[..i])
}

fn page_hits(
    query: &Query,
    page: usize,
    words: &str,
    fields: &mut BTreeSet<String>,
    hits: &mut Vec<Snippet>,
) {
    let line = words.replace('\x1f', " ");
    let occurrences = query.occurrences(&line);
    if occurrences.is_empty() {
        return;
    }
    let mut starts = vec![0];
    starts.extend(words.match_indices('\x1f').map(|(i, _)| i + 1));
    for span in occurrences {
        let word = starts.partition_point(|i| *i <= span.start) - 1;
        let last = starts.partition_point(|i| *i < span.end) - 1;
        let end = starts.get(last + 1).map_or(line.len(), |i| i - 1);
        // Keep complete PDF words for the AND predicate. A prefix alone could
        // incorrectly satisfy a second, quoted exact-word condition.
        fields.insert(line[starts[word]..end].into());
        hits.push(Snippet {
            page,
            word,
            before: last_chars(&line[..span.start], 42).into(),
            matched: line[span.clone()].into(),
            after: first_chars(&line[span.end..], 56).into(),
        });
    }
}

type PdfFields = HashMap<String, Vec<String>>;

fn search_index(
    db: &Connection,
    sources: &[Source],
    query: &Query,
    cancelled: impl Fn() -> bool,
) -> Result<Option<(Matches, PdfFields)>> {
    let mut matches = Matches::default();
    let mut fields = PdfFields::new();
    let mut stmt = db.prepare("SELECT page,words FROM page WHERE file=? ORDER BY page")?;
    for (i, source) in sources.iter().enumerate() {
        if cancelled() {
            return Ok(None);
        }
        if !source.path.is_file() {
            continue;
        }
        let mut file = FileHits {
            path: source.path.clone(),
            snippets: vec![],
        };
        let mut found_fields = BTreeSet::new();
        let mut rows = stmt.query([i64::try_from(i)?])?;
        while let Some(r) = rows.next()? {
            if cancelled() {
                return Ok(None);
            }
            let page = usize::try_from(r.get::<_, i64>(0)?)?;
            let words = r.get_ref(1)?.as_str()?;
            page_hits(query, page, words, &mut found_fields, &mut file.snippets);
        }
        if file.snippets.is_empty() {
            continue;
        }
        for owner in &source.owners {
            matches
                .owners
                .entry(owner.clone())
                .or_default()
                .push(matches.files.len());
            fields
                .entry(owner.clone())
                .or_default()
                .extend(found_fields.iter().cloned());
        }
        matches.files.push(file);
    }
    Ok(Some((matches, fields)))
}

struct Group {
    row: usize,
    file: usize,
    first: usize,
}

#[derive(Default)]
pub struct PdfSearch {
    root: Option<PathBuf>,
    worker: Option<Worker>,
    requested: Option<String>,
    clear: bool,
    pending: bool,
    progress: Option<(usize, usize)>,
    skipped: usize,
    error: Option<String>,
    matches: Matches,
    displayed: Vec<String>,
    groups: Vec<Group>,
    total: usize,
}

impl PdfSearch {
    pub fn invalidate(&mut self) {
        *self = Self {
            clear: true,
            ..Default::default()
        };
    }

    fn empty_hits(&mut self) {
        self.matches = Matches::default();
        self.displayed.clear();
        self.groups.clear();
        self.total = 0;
    }

    pub fn update(&mut self, ctx: &egui::Context, lib: &Library, search: &mut SearchView) {
        if self.root != lib.materials.root {
            self.invalidate();
            self.root = lib.materials.root.clone();
        }
        if self.clear {
            search.set_pdf_text(HashMap::new());
            self.clear = false;
        }
        let Some(query) = search.extended_query() else {
            return;
        };
        if self.root.is_none() {
            return;
        }
        if self.worker.is_none() {
            let mut sources = vec![];
            for (n, files) in &lib.materials.files {
                let Some(owners) = lib.materials.owners.get(n) else {
                    continue;
                };
                for path in files.iter().filter(|p| is_pdf(p)) {
                    sources.push(Source {
                        path: path.clone(),
                        owners: owners.clone(),
                    });
                }
            }
            self.progress = Some((0, sources.len()));
            self.worker = Some(Worker::new(ctx, sources));
        }
        if self.requested.as_deref() != Some(query) {
            let query = query.to_owned();
            self.empty_hits();
            search.set_pdf_text(HashMap::new());
            let worker = self.worker.as_ref().unwrap();
            let id = worker.serial.fetch_add(1, Ordering::Relaxed) + 1;
            self.pending = worker.requests.send((id, query.clone())).is_ok();
            self.requested = Some(query);
        }
        let worker = self.worker.as_ref().unwrap();
        for event in worker.events.try_iter() {
            match event {
                Event::Progress(n, total) => self.progress = Some((n, total)),
                Event::Indexed(skipped) => {
                    self.progress = None;
                    self.skipped = skipped;
                }
                Event::Result(id, matches, fields)
                    if id == worker.serial.load(Ordering::Relaxed) =>
                {
                    self.pending = false;
                    self.matches = matches;
                    self.displayed.clear();
                    self.groups.clear();
                    self.total = 0;
                    search.set_pdf_text(fields);
                }
                Event::Result(..) => {}
                Event::Failed(s) => {
                    self.error = Some(s);
                    self.pending = false;
                    self.progress = None;
                }
            }
        }
    }

    fn group_rows(&mut self, rows: &[&Publication]) {
        if self.displayed.len() == rows.len()
            && self.displayed.iter().zip(rows).all(|(id, p)| id == &p.id)
        {
            return;
        }
        self.displayed = rows.iter().map(|p| p.id.clone()).collect();
        self.groups.clear();
        self.total = 0;
        for (row, item) in rows.iter().enumerate() {
            if let Some(files) = self.matches.owners.get(&item.id) {
                for &file in files {
                    self.groups.push(Group {
                        row,
                        file,
                        first: self.total,
                    });
                    self.total += self.matches.files[file].snippets.len();
                }
            }
        }
    }

    pub fn hits(
        &mut self,
        ui: &mut egui::Ui,
        rows: &[&Publication],
        query: &str,
    ) -> Option<(PathBuf, usize, usize)> {
        if query.is_empty() || self.requested.as_deref() != Some(query) {
            return None;
        }
        if let Some(error) = &self.error {
            ui.label(error);
        }
        if let Some((done, total)) = self.progress {
            ui.label(format!("Indeksowanie PDF: {done} z {total} plików."));
        } else if self.pending {
            ui.label("Wyszukiwanie w PDF-ach…");
        }
        if self.skipped > 0 {
            ui.label(format!(
                "Pominięte niedostępne lub nieczytelne PDF-y: {}.",
                self.skipped
            ));
        }
        self.group_rows(rows);
        if self.total == 0 {
            return None;
        }
        let mut open = None;
        ui.strong(format!("Trafienia w PDF-ach ({})", self.total));
        egui::ScrollArea::vertical()
            .auto_shrink([false, true])
            .id_salt(("pdf-hits", query))
            .max_height(165.)
            .show_rows(ui, 46., self.total, |ui, range| {
                for n in range {
                    let g = &self.groups[self.groups.partition_point(|g| g.first <= n) - 1];
                    let file = &self.matches.files[g.file];
                    let hit = &file.snippets[n - g.first];
                    let name = file
                        .path
                        .file_name()
                        .unwrap_or(file.path.as_os_str())
                        .to_string_lossy();
                    let (rect, response) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 46.),
                        egui::Sense::click(),
                    );
                    if response.hovered() {
                        ui.painter().rect_filled(
                            rect,
                            3.,
                            ui.visuals().widgets.hovered.weak_bg_fill,
                        );
                    }
                    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
                    painter.text(
                        rect.left_top(),
                        egui::Align2::LEFT_TOP,
                        format!("{} · {name}, s. {}", rows[g.row].title, hit.page + 1),
                        egui::FontId::proportional(12.),
                        ui.visuals().weak_text_color(),
                    );
                    let font = egui::FontId::proportional(14.);
                    let color = ui.visuals().text_color();
                    let format = egui::TextFormat {
                        font_id: font.clone(),
                        color,
                        ..Default::default()
                    };
                    let mut line = egui::text::LayoutJob::default();
                    line.append(&hit.before, 0., format.clone());
                    line.append(
                        &hit.matched,
                        0.,
                        egui::TextFormat {
                            background: egui::Color32::from_rgb(248, 216, 135),
                            color: egui::Color32::BLACK,
                            ..format.clone()
                        },
                    );
                    line.append(&hit.after, 0., format);
                    line.wrap.max_rows = 1;
                    // Keep the matched expression visible when context needs more
                    // space than the panel has; the full excerpt is in the tooltip.
                    let layout = ui.fonts(|f| f.layout_job(line));
                    let prefix =
                        ui.fonts(|f| f.layout_no_wrap(hit.before.clone(), font, color).size().x);
                    let shift = (prefix - rect.width() * 0.4).max(0.);
                    painter.galley(rect.left_top() + egui::vec2(-shift, 19.), layout, color);
                    if response
                        .on_hover_text(format!("{}{}{}", hit.before, hit.matched, hit.after))
                        .clicked()
                    {
                        open = Some((file.path.clone(), hit.page, hit.word));
                    }
                }
            });
        open
    }
}
fn is_pdf(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_occurrences_keep_exact_page_word_and_original_spelling() {
        let mut hits = vec![];
        let mut fields = BTreeSet::new();
        page_hits(
            &Query::new("lodz \"historia Warszawy\" mapa"),
            3,
            "Łódzka\x1fi\x1fhistoria\x1fWarszawy\x1fi\x1fŁódź",
            &mut fields,
            &mut hits,
        );
        assert_eq!(
            hits.iter()
                .map(|h| (h.page, h.word, h.matched.as_str()))
                .collect::<Vec<_>>(),
            [(3, 0, "Łódz"), (3, 2, "historia Warszawy"), (3, 5, "Łódź")]
        );
        let mut fragments = fields.iter().map(String::as_str).collect::<Vec<_>>();
        let query = Query::new("lodz \"historia Warszawy\" mapa");
        assert!(!query.matches(&fragments));
        fragments.push("Mapa publikacji");
        assert!(query.matches(&fragments));
    }

    #[test]
    fn truncated_prefix_cannot_satisfy_an_exact_condition() {
        let query = Query::new("historia \"historia\"");
        let mut hits = vec![];
        let mut fields = BTreeSet::new();
        page_hits(&query, 0, "historiami", &mut fields, &mut hits);
        assert_eq!(hits.len(), 1);
        assert!(!query.matches(&fields.iter().map(String::as_str).collect::<Vec<_>>()));
    }

    #[test]
    fn only_available_owned_files_contribute_and_cancel_stops_scan() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("0001.pdf");
        std::fs::write(&path, [])?;
        let sources = vec![
            Source {
                path: path.clone(),
                owners: vec!["A".into(), "B".into()],
            },
            Source {
                path: dir.path().join("0002.pdf"),
                owners: vec!["C".into()],
            },
        ];
        let db = Connection::open_in_memory()?;
        db.execute_batch("CREATE TABLE page(file INTEGER,page INTEGER,words TEXT); INSERT INTO page VALUES(0,0,'mapa'),(1,0,'mapa');")?;
        let (result, fields) = search_index(&db, &sources, &Query::new("map"), || false)?.unwrap();
        assert_eq!(result.files.len(), 1);
        assert_eq!(result.files[0].path, path);
        assert_eq!(fields.len(), 2);
        assert!(!fields.contains_key("C"));
        assert!(search_index(&db, &sources, &Query::new("map"), || true)?.is_none());
        Ok(())
    }
}
