use crate::library::Library;
use crate::query::fold;
use eframe::egui;
use rusqlite::{Connection, params};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap, HashSet};

fn normalized_words(text: &str) -> String {
    fold(text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn normalized_doi(value: &str) -> Option<String> {
    let folded = value.trim().to_ascii_lowercase();
    let id = folded
        .strip_prefix("https://doi.org/")
        .or_else(|| folded.strip_prefix("doi:"))
        .unwrap_or(&folded)
        .trim();
    let (registry, suffix) = id.strip_prefix("10.")?.split_once('/')?;
    if registry.is_empty()
        || !registry.bytes().all(|c| c.is_ascii_digit())
        || suffix.is_empty()
        || suffix.chars().any(char::is_whitespace)
    {
        return None;
    }
    Some(id.to_owned())
}

enum Author {
    Person { surname: String, first: String },
    Institution(String),
}

impl Author {
    fn matches(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Person {
                    surname: a,
                    first: x,
                },
                Self::Person {
                    surname: b,
                    first: y,
                },
            ) => {
                a == b
                    && (x == y
                        || (x.chars().count() == 1 && y.starts_with(x))
                        || (y.chars().count() == 1 && x.starts_with(y)))
            }
            (Self::Institution(a), Self::Institution(b)) => a == b,
            _ => false,
        }
    }
}

fn first_author(creators: &Value) -> (String, Option<Author>) {
    let Some(c) = creators
        .as_array()
        .and_then(|cs| cs.iter().find(|c| c["creatorType"] == "author"))
    else {
        return (String::new(), None);
    };
    if let Some(name) = c["name"].as_str() {
        let normalized = normalized_words(name);
        return (
            name.to_owned(),
            (!normalized.is_empty()).then_some(Author::Institution(normalized)),
        );
    }
    let given = c["firstName"].as_str().unwrap_or("").trim();
    let family = c["lastName"].as_str().unwrap_or("").trim();
    let label = format!("{given} {family}").trim().to_owned();
    let surname = normalized_words(family);
    let first = normalized_words(given)
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_owned();
    let author =
        (!surname.is_empty() && !first.is_empty()).then_some(Author::Person { surname, first });
    (label, author)
}

struct Record {
    id: String,
    title: String,
    normalized_title: String,
    year: String,
    volume: String,
    doi: String,
    doi_key: Option<String>,
    author_label: String,
    author: Option<Author>,
}
#[derive(Debug, PartialEq, Eq)]
enum Reason {
    Doi,
    Metadata,
}
fn reason(a: &Record, b: &Record) -> Option<Reason> {
    let (x, y) = (a.volume.trim(), b.volume.trim());
    if !x.is_empty() && !y.is_empty() && x != y {
        return None;
    }
    if a.doi_key.is_some() && a.doi_key == b.doi_key {
        return Some(Reason::Doi);
    }
    (!a.normalized_title.is_empty()
        && a.normalized_title == b.normalized_title
        && (a.year.is_empty() || b.year.is_empty() || a.year == b.year)
        && a.author
            .as_ref()
            .zip(b.author.as_ref())
            .is_some_and(|(x, y)| x.matches(y)))
    .then_some(Reason::Metadata)
}
type Pair = (usize, usize);
struct Candidates {
    records: Vec<Record>,
    suggested: Vec<(Pair, Reason)>,
    excluded: Vec<Pair>,
}
fn title_order(title: &str) -> Vec<(char, u8)> {
    title
        .trim()
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'ą' => ('a', 1),
            'ć' => ('c', 1),
            'ę' => ('e', 1),
            'ł' => ('l', 1),
            'ń' => ('n', 1),
            'ó' => ('o', 1),
            'ś' => ('s', 1),
            'ź' => ('z', 1),
            'ż' => ('z', 2),
            other => (other, 0),
        })
        .collect()
}
impl Candidates {
    fn read(db: &Connection, materials: &crate::materials::Materials) -> rusqlite::Result<Self> {
        let snapshot = db.unchecked_transaction()?;
        let mut stmt = snapshot.prepare(
            "SELECT p.id,p.title,p.year,
                    coalesce(json_extract(z.body,'$.data.volume'),''),
                    coalesce(json_extract(z.body,'$.data.DOI'),''),
                    coalesce(json_extract(z.body,'$.data.creators'),'[]')
             FROM publication p LEFT JOIN zotero_record z ON z.id=p.id
             WHERE NOT EXISTS(SELECT 1 FROM trash t WHERE t.item=p.id)
             ORDER BY p.id",
        )?;
        let mut records = stmt
            .query_map([], |r| {
                let title: String = r.get(1)?;
                let doi: String = r.get(4)?;
                let creators: String = r.get(5)?;
                let creators = serde_json::from_str(&creators).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        5,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })?;
                let (author_label, author) = first_author(&creators);
                Ok(Record {
                    id: r.get(0)?,
                    normalized_title: normalized_words(&title),
                    title,
                    year: r.get(2)?,
                    volume: r.get(3)?,
                    doi_key: normalized_doi(&doi),
                    doi,
                    author_label,
                    author,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        drop(stmt);
        records.sort_by_cached_key(|r| (title_order(&r.title), r.id.clone()));
        let indices: HashMap<_, _> = records
            .iter()
            .enumerate()
            .map(|(i, r)| (r.id.as_str(), i))
            .collect();
        let mut excluded = BTreeSet::new();
        let mut stmt = snapshot.prepare("SELECT a,b FROM distinct_pair")?;
        for pair in stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
            let (a, b) = pair?;
            if let (Some(&left), Some(&right)) = (indices.get(a.as_str()), indices.get(b.as_str()))
            {
                excluded.insert((left.min(right), left.max(right)));
            }
        }
        drop(stmt);
        snapshot.commit()?;
        // A pair can qualify by two independent keys. Evaluate it exactly once.
        let mut doi_groups: HashMap<&str, Vec<usize>> = HashMap::new();
        let mut title_groups: HashMap<&str, Vec<usize>> = HashMap::new();
        let mut suggested = Vec::new();
        for (right, r) in records.iter().enumerate() {
            let mut possible = HashSet::new();
            if let Some(doi) = r.doi_key.as_deref() {
                let group = doi_groups.entry(doi).or_default();
                possible.extend(group.iter().copied());
                group.push(right);
            }
            if !r.normalized_title.is_empty() && r.author.is_some() {
                let group = title_groups.entry(&r.normalized_title).or_default();
                possible.extend(group.iter().copied());
                group.push(right);
            }
            for left in possible {
                let pair = (left, right);
                if !excluded.contains(&pair)
                    && !materials.shared_publication_file(&records[left].id, &r.id)
                    && let Some(reason) = reason(&records[left], r)
                {
                    suggested.push((pair, reason));
                }
            }
        }
        suggested.sort_unstable_by_key(|(pair, _)| *pair);
        Ok(Self {
            records,
            suggested,
            excluded: excluded.into_iter().collect(),
        })
    }
}
fn mark_distinct(db: &Connection, a: &str, b: &str, exclude: bool) -> rusqlite::Result<()> {
    let keys = params![a.min(b), a.max(b)];
    if exclude {
        db.execute(
            "INSERT INTO distinct_pair(a,b) VALUES(?1,?2) ON CONFLICT(a,b) DO NOTHING",
            keys,
        )?;
    } else {
        db.execute("DELETE FROM distinct_pair WHERE a=?1 AND b=?2", keys)?;
    }
    Ok(())
}
#[derive(Default)]
pub struct DuplicateView {
    cached: Option<Candidates>,
    selected: usize,
    show_excluded: bool,
    error: Option<String>,
}
fn present(text: &str) -> &str {
    if text.is_empty() { "—" } else { text }
}
impl DuplicateView {
    pub fn invalidate(&mut self) {
        self.cached = None;
        self.selected = 0;
        self.error = None;
    }
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        lib: &Library,
        dirty: &mut bool,
    ) -> Option<(String, String)> {
        if self.cached.is_none() && self.error.is_none() {
            match Connection::open(&lib.path).and_then(|db| Candidates::read(&db, &lib.materials)) {
                Ok(c) => self.cached = Some(c),
                Err(e) => self.error = Some(format!("Nie można odczytać par ({e}).")),
            }
        }
        if let Some(error) = &self.error {
            ui.label(error);
            if ui.button("Spróbuj ponownie").clicked() {
                self.invalidate();
            }
            return None;
        }
        let c = self.cached.as_ref()?;
        ui.horizontal_wrapped(|ui| {
            if ui
                .selectable_value(
                    &mut self.show_excluded,
                    false,
                    format!("Do oceny ({})", c.suggested.len()),
                )
                .changed()
            {
                self.selected = 0;
            }
            if ui
                .selectable_value(
                    &mut self.show_excluded,
                    true,
                    format!("Różne publikacje ({})", c.excluded.len()),
                )
                .changed()
            {
                self.selected = 0;
            }
        });
        let len = if self.show_excluded {
            c.excluded.len()
        } else {
            c.suggested.len()
        };
        if len == 0 {
            ui.label(if self.show_excluded {
                "Brak oznaczonych par."
            } else {
                "Brak par do oceny."
            });
            return None;
        }
        let pair_at = |index: usize| {
            if self.show_excluded {
                c.excluded[index]
            } else {
                c.suggested[index].0
            }
        };
        egui::ScrollArea::vertical()
            .auto_shrink([false, true])
            .id_salt(("duplicate-pairs", self.show_excluded))
            .max_height(ui.available_height() * 0.32)
            .show_rows(ui, 27., len, |ui, range| {
                for i in range {
                    let (a, b) = pair_at(i);
                    let titles = [present(&c.records[a].title), present(&c.records[b].title)];
                    if crate::catalog::list_row(ui, self.selected == i, &titles)
                        .on_hover_text(titles.join("\n"))
                        .clicked()
                    {
                        self.selected = i;
                    }
                }
            });
        let (a, b) = pair_at(self.selected.min(len - 1));
        if !self.show_excluded {
            let why = match c.suggested[self.selected].1 {
                Reason::Doi => "Wspólny DOI",
                Reason::Metadata => "Zgodne metadane",
            };
            ui.label(why);
        }
        let (a, b) = (&c.records[a], &c.records[b]);
        let mut merge = None;
        let mut toggle = false;
        ui.horizontal_wrapped(|ui| {
            if !self.show_excluded && ui.button("Scal opisy").clicked() {
                merge = Some((a.id.clone(), b.id.clone()));
            }
            toggle = ui
                .button(if self.show_excluded {
                    "Cofnij oznaczenie"
                } else {
                    "To różne publikacje"
                })
                .clicked();
        });
        ui.separator();
        egui::ScrollArea::vertical()
            .auto_shrink([false, true])
            .id_salt(("duplicate-comparison", &a.id, &b.id))
            .show(ui, |ui| {
                ui.columns(2, |columns| {
                    for (col, r) in columns.iter_mut().zip([a, b]) {
                        col.strong(present(&r.title));
                        for (field, val) in [
                            ("Pierwszy autor", &r.author_label),
                            ("DOI", &r.doi),
                            ("Rok", &r.year),
                            ("Tom", &r.volume),
                        ] {
                            col.label(format!("{field}: {}", present(val)));
                        }
                        col.push_id(&r.id, |ui| {
                            ui.collapsing("Pełny opis", |ui| {
                                if let Some(fields) = lib.details.get(&r.id) {
                                    for (name, value) in fields {
                                        ui.label(format!("{name}: {}", present(value)));
                                    }
                                }
                            })
                        });
                    }
                });
            });
        if toggle {
            let result = crate::changes::database(&lib.path)
                .and_then(|db| Ok(mark_distinct(&db, &a.id, &b.id, !self.show_excluded)?));
            match result {
                Ok(()) => {
                    self.invalidate();
                    *dirty = true;
                }
                Err(e) => self.error = Some(format!("Nie można zapisać oznaczenia ({e}).")),
            }
        }
        merge
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn author(first: &str, last: &str) -> Value {
        json!({"creatorType":"author","firstName":first,"lastName":last})
    }

    fn record(title: &str, doi: &str, year: &str, volume: &str, creators: Value) -> Record {
        let (author_label, author) = first_author(&creators);
        Record {
            id: String::new(),
            title: title.into(),
            normalized_title: normalized_words(title),
            doi: doi.into(),
            doi_key: normalized_doi(doi),
            year: year.into(),
            volume: volume.into(),
            author_label,
            author,
        }
    }

    #[test]
    fn pair_row_fills_panel_and_keeps_both_titles_visible() {
        let long = "Długi tytuł ".repeat(30);
        for width in [320., 760.] {
            let frame = egui::Context::default().run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(width, 200.),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let available = ui.available_width();
                        for title in ["A", long.as_str()] {
                            let r = crate::catalog::list_row(ui, true, &[title, "Drugi tytuł"]);
                            assert!((r.rect.width() - available).abs() < 1.);
                        }
                    });
                },
            );
            let clips: Vec<_> = frame
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::epaint::Shape::Text(t) => Some((t.galley.text(), s.clip_rect)),
                    _ => None,
                })
                .collect();
            for pair in clips.as_chunks::<2>().0 {
                assert_eq!(pair[1].0, "Drugi tytuł");
                assert!(pair[0].1.right() <= pair[1].1.left());
            }
            assert_eq!(clips.len(), 4);
        }
    }

    #[test]
    fn doi_prefixes_and_nontransitive_volume_rules() {
        let a = record("Atlas", "  DOI: 10.1/AB ", "2020", "02", json!([]));
        for variant in ["10.1/ab", "DOI:10.1/ab", "HTTPS://DOI.ORG/10.1/AB"] {
            for volume in ["", " 02 "] {
                assert_eq!(
                    reason(&a, &record("Mapa", variant, "2021", volume, json!([]))),
                    Some(Reason::Doi)
                );
            }
            for volume in ["2", "II"] {
                assert_eq!(
                    reason(&a, &record("Atlas", variant, "2020", volume, json!([]))),
                    None
                );
            }
        }
        for value in [
            "",
            "doi:",
            " https://doi.org/ ",
            "10.ab/x",
            "10./x",
            "10.123/",
            "10.123",
        ] {
            assert!(normalized_doi(value).is_none());
        }
    }

    #[test]
    fn first_author_title_year_and_institutions() {
        let a = record(
            "Historia Łodzi — atlas 2",
            "10.1/a",
            "2020",
            "",
            json!([author("Jan", "Żółć")]),
        );
        let check =
            |title, year, creators| reason(&a, &record(title, "10.2/b", year, "1", creators));
        let equivalent = " HISTORIA   lodzi: atlas 2! ";
        for creators in [
            json!([author("J.", "ZOLC")]),
            json!([{"creatorType":"editor","name":"Muzeum"},author("Jan Piotr","Żółć")]),
        ] {
            assert_eq!(
                check(equivalent, "", creators.clone()),
                Some(Reason::Metadata)
            );
            assert_eq!(
                check(equivalent, "2020", creators.clone()),
                Some(Reason::Metadata)
            );
            assert_eq!(check(equivalent, "2021", creators.clone()), None);
            assert_eq!(check("historia lodzi 2", "2020", creators.clone()), None);
            assert_eq!(check("historia lodzi atlas 1", "2020", creators), None);
        }
        for creators in [
            json!([]),
            json!([author("Jerzy", "Żółć")]),
            json!([author("", "Żółć")]),
            json!([author("Anna", "Kot"), author("Jan", "Żółć")]),
        ] {
            assert_eq!(check(equivalent, "2020", creators), None);
        }
        let institution = |name| {
            record(
                "Atlas",
                "",
                "",
                "",
                json!([{"creatorType":"author","name":name}]),
            )
        };
        assert_eq!(
            reason(&institution("Muzeum Łodzi"), &institution("muzeum: LODZI")),
            Some(Reason::Metadata)
        );
        assert_eq!(
            reason(&institution("Muzeum Łodzi"), &institution("Muzeum")),
            None
        );
        assert_eq!(reason(&institution(""), &institution("")), None);
    }

    #[test]
    fn linked_book_and_text_resolve_only_their_common_number() -> anyhow::Result<()> {
        use crate::{changes, library::Scope, material_lookup};
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("test.db");
        Library::open(&path, true)?;
        let db = changes::database(&path)?;
        for (id, kind, n) in [
            ("A", "book", 47),
            ("B", "document", 47),
            ("C", "document", 48),
        ] {
            let old = changes::data(&db, id)?;
            let mut item = old.clone();
            item["itemType"] = json!(kind);
            item["ISBN"] = json!("");
            item["extra"] = json!("");
            changes::set_catalog_number(&mut item, n, &old)?;
            changes::save(&path, &old, item)?;
        }
        for role in ["historical", "chapter"] {
            db.execute("INSERT OR REPLACE INTO book_text VALUES('B','A',?)", [role])?;
            let lib = Library::open(&path, false)?;
            assert!(lib.materials.shared_publication_file("B", "A"));
            assert!(!lib.materials.problems.contains_key("B"));
            assert!(!lib.materials.problems.contains_key("A"));
        }
        let old = changes::data(&db, "C")?;
        let mut item = old.clone();
        changes::set_catalog_number(&mut item, 47, &old)?;
        changes::save(&path, &old, item)?;
        let lib = Library::open(&path, false)?;
        let groups = material_lookup::issue_groups(&lib, &lib.rows(&Scope::Problems));
        let pairs: Vec<_> = groups.iter().filter(|(n, _)| *n == Some(47)).collect();
        assert_eq!(pairs.len(), 2);
        assert!(
            pairs
                .iter()
                .all(|(_, items)| items.iter().any(|p| p.id == "C"))
        );
        db.execute("INSERT INTO book_text VALUES('C','A','chapter')", [])?;
        let lib = Library::open(&path, false)?;
        assert!(lib.materials.is_shared(47, "B", "C"));
        assert!(
            material_lookup::issue_groups(&lib, &lib.rows(&Scope::Problems))
                .iter()
                .all(|(n, _)| *n != Some(47))
        );
        db.execute("DELETE FROM book_text WHERE text_id='B'", [])?;
        let lib = Library::open(&path, false)?;
        assert!(!lib.materials.is_shared(47, "A", "B"));
        assert!(!lib.materials.is_shared(47, "B", "C"));
        Ok(())
    }

    #[test]
    fn journal_volume_shares_a_file_in_both_reviews() -> anyhow::Result<()> {
        use crate::{changes, library::Scope, material_lookup};
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("test.db");
        Library::open(&path, true)?;
        let db = changes::database(&path)?;
        for (id, journal, issue) in [
            ("A", "Test Journal", "1"),
            ("B", " TEST  JOURNAL ", "2"),
            ("C", "Other Journal", "1"),
        ] {
            let old = changes::data(&db, id)?;
            let mut item = old.clone();
            for (key, value) in [
                ("itemType", "journalArticle"),
                ("publicationTitle", journal),
                ("volume", "12"),
                ("issue", issue),
                ("DOI", "10.1/test"),
                ("ISBN", ""),
                ("extra", ""),
            ] {
                item[key] = json!(value);
            }
            changes::set_catalog_number(&mut item, 42, &old)?;
            changes::save(&path, &old, item)?;
        }
        let mut lib = Library::open(&path, true)?;
        lib.materials.configure(&path, dir.path())?;
        let check = |lib: &Library, count| -> anyhow::Result<()> {
            assert_eq!(
                Candidates::read(&db, &lib.materials)?.suggested.len(),
                count
            );
            assert_eq!(
                material_lookup::issue_groups(lib, &lib.rows(&Scope::Problems)).len(),
                count
            );
            Ok(())
        };
        check(&lib, 3)?;
        std::fs::write(dir.path().join("0042.pdf"), b"")?;
        lib.materials.refresh();
        check(&lib, 2)?;
        assert!(lib.materials.shared_publication_file("A", "B"));
        for (key, value) in [
            ("volume", "13"),
            ("volume", ""),
            ("publicationTitle", ""),
            ("itemType", "document"),
        ] {
            let old = changes::data(&db, "B")?;
            let mut next = old.clone();
            next["volume"] = json!("12");
            next["publicationTitle"] = json!("Test Journal");
            next[key] = json!(value);
            changes::save(&path, &old, next)?;
            let lib = Library::open(&path, true)?;
            assert!(!lib.materials.shared_publication_file("A", "B"));
            assert_eq!(
                material_lookup::issue_groups(&lib, &lib.rows(&Scope::Problems)).len(),
                3
            );
        }
        Ok(())
    }

    #[test]
    fn shared_isbn_file_filters_only_matching_pairs() -> anyhow::Result<()> {
        use crate::{changes, library::Scope, material_lookup};
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("test.db");
        Library::open(&path, true)?;
        let db = changes::database(&path)?;
        for (id, isbn) in [("A", "0-19-826986-2"), ("B", ""), ("C", "")] {
            let old = changes::data(&db, id)?;
            let mut new = old.clone();
            new["ISBN"] = json!(isbn);
            new["extra"] = json!(match id {
                "B" => "Inne dane\nISBN: 9780198269861",
                "C" => "Uwaga: 9780198269861",
                _ => "",
            });
            new["DOI"] = json!("10.1/test");
            new["volume"] = json!("");
            changes::set_catalog_number(&mut new, 42, &old)?;
            changes::save(&path, &old, new)?;
        }
        let check = |lib: &Library, expected: usize| -> anyhow::Result<()> {
            let c = Candidates::read(&db, &lib.materials)?;
            assert_eq!(c.suggested.len(), expected);
            assert!(c.excluded.is_empty());
            let rows = lib.rows(&Scope::Problems);
            let issues = material_lookup::issue_groups(lib, &rows);
            assert_eq!(issues.len(), expected);
            if expected == 2 {
                assert!(
                    issues
                        .iter()
                        .all(|(_, items)| items.iter().any(|p| p.id == "C"))
                );
                assert!(
                    c.suggested
                        .iter()
                        .all(|((a, b), _)| c.records[*a].id == "C" || c.records[*b].id == "C")
                );
            }
            Ok(())
        };
        let mut lib = Library::open(&path, true)?;
        lib.materials.configure(&path, dir.path())?;
        check(&lib, 3)?;
        let file = dir.path().join("0042.pdf");
        std::fs::write(&file, b"")?;
        lib.materials.refresh();
        check(&lib, 2)?;
        let old = changes::data(&db, "C")?;
        let mut new = old.clone();
        new["ISBN"] = json!("9780199265268");
        new["extra"] = json!("isbn: 9780198269861");
        changes::save(&path, &old, new)?;
        lib = Library::open(&path, true)?;
        check(&lib, 2)?;
        let old = changes::data(&db, "C")?;
        let mut new = old.clone();
        new["ISBN"] = json!("");
        changes::save(&path, &old, new)?;
        lib = Library::open(&path, true)?;
        check(&lib, 0)?;
        let old = changes::data(&db, "C")?;
        let mut new = old.clone();
        changes::set_catalog_number(&mut new, 43, &old)?;
        changes::save(&path, &old, new)?;
        lib = Library::open(&path, true)?;
        assert_eq!(Candidates::read(&db, &lib.materials)?.suggested.len(), 2);
        assert!(lib.rows(&Scope::Problems).is_empty());
        std::fs::remove_file(file)?;
        lib.materials.refresh();
        assert_eq!(Candidates::read(&db, &lib.materials)?.suggested.len(), 3);
        assert_eq!(lib.rows(&Scope::Problems).len(), 2);
        Ok(())
    }

    #[test]
    fn persistent_exclusions_leave_other_pairs_and_respect_trash() -> rusqlite::Result<()> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.db");
        let db = Connection::open(&path)?;
        db.execute_batch(
            "CREATE TABLE publication(id TEXT PRIMARY KEY,title TEXT,year TEXT);
            CREATE TABLE zotero_record(id TEXT PRIMARY KEY,body TEXT);
            CREATE TABLE trash(item TEXT PRIMARY KEY);
            CREATE TABLE distinct_pair(a TEXT,b TEXT,PRIMARY KEY(a,b));",
        )?;
        for (id, volume) in [("A", "1"), ("B", ""), ("C", "2")] {
            db.execute("INSERT INTO publication VALUES(?, 'Atlas','2020')", [id])?;
            db.execute(
                "INSERT INTO zotero_record VALUES(?,?)",
                params![
                    id,
                    json!({"data":{"volume":volume,"DOI":"10.1/atlas"}}).to_string()
                ],
            )?;
        }
        let c = Candidates::read(&db, &Default::default())?;
        assert_eq!(
            c.suggested,
            vec![((0, 1), Reason::Doi), ((1, 2), Reason::Doi)]
        );
        mark_distinct(&db, "B", "A", true)?;
        drop(db);
        let db = Connection::open(&path)?;
        let c = Candidates::read(&db, &Default::default())?;
        assert_eq!(c.suggested, vec![((1, 2), Reason::Doi)]);
        assert_eq!(c.excluded, vec![(0, 1)]);
        mark_distinct(&db, "A", "B", false)?;
        assert_eq!(
            Candidates::read(&db, &Default::default())?.suggested.len(),
            2
        );
        db.execute("INSERT INTO trash VALUES('B')", [])?;
        assert!(
            Candidates::read(&db, &Default::default())?
                .suggested
                .is_empty()
        );
        db.execute("DELETE FROM trash WHERE item='B'", [])?;
        mark_distinct(&db, "A", "B", true)?;
        db.execute(
            "UPDATE zotero_record SET body=json_set(body,'$.data.volume','2') WHERE id='B'",
            [],
        )?;
        assert_eq!(
            Candidates::read(&db, &Default::default())?.excluded.len(),
            1
        );
        mark_distinct(&db, "A", "B", false)?;
        assert_eq!(
            Candidates::read(&db, &Default::default())?.suggested,
            vec![((1, 2), Reason::Doi)]
        );
        db.execute("UPDATE publication SET title=CASE id WHEN 'A' THEN 'Żaba' WHEN 'B' THEN 'atlas' ELSE 'Zamek' END",[])?;
        let c = Candidates::read(&db, &Default::default())?;
        assert_eq!(
            c.records.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
            ["B", "C", "A"]
        );
        assert_eq!(c.suggested, vec![((0, 1), Reason::Doi)]);
        Ok(())
    }
}
