use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OptionalExtension};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq, Eq)]
pub enum Number {
    Missing,
    Invalid(String),
    Valid(u16),
}

fn four_digits(s: &str) -> Option<u16> {
    (s.len() == 4 && s.bytes().all(|c| c.is_ascii_digit()))
        .then(|| s.parse::<u16>().ok())
        .flatten()
        .filter(|n| *n != 0)
}

pub fn catalog_number(archive: &str, abstract_text: &str) -> Number {
    if !archive.is_empty() {
        return four_digits(archive)
            .map(Number::Valid)
            .unwrap_or_else(|| Number::Invalid(archive.into()));
    }
    abstract_text
        .get(..4)
        .and_then(four_digits)
        .map(Number::Valid)
        .unwrap_or(Number::Missing)
}

pub(crate) fn material_number(path: &Path, is_dir: bool) -> Option<u16> {
    let name = path.file_name()?.to_str()?;
    if is_dir {
        return four_digits(name);
    }
    let (stem, ext) = name.rsplit_once('.')?;
    if ext.is_empty() {
        return None;
    }
    if stem.len() == 5 && !stem.as_bytes()[4].is_ascii_alphabetic() {
        return None;
    }
    if !(4..=5).contains(&stem.len()) {
        return None;
    }
    four_digits(stem.get(..4)?)
}

/// Normalize valid ISBN-10 and ISBN-13 values to the ISBN-13 of the edition.
pub(crate) fn isbn_key(raw: &str) -> Option<String> {
    let value: String = raw
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let bytes = value.as_bytes();
    if bytes.len() == 13
        && (value.starts_with("978") || value.starts_with("979"))
        && bytes.iter().all(u8::is_ascii_digit)
    {
        let sum: u32 = bytes
            .iter()
            .enumerate()
            .map(|(i, b)| u32::from(*b - b'0') * if i % 2 == 0 { 1 } else { 3 })
            .sum();
        return sum.is_multiple_of(10).then_some(value);
    }
    if bytes.len() == 10
        && bytes[..9].iter().all(u8::is_ascii_digit)
        && (bytes[9].is_ascii_digit() || bytes[9] == b'X')
    {
        let sum: usize = bytes
            .iter()
            .enumerate()
            .map(|(i, b)| {
                (10 - i)
                    * if *b == b'X' {
                        10
                    } else {
                        usize::from(*b - b'0')
                    }
            })
            .sum();
        return sum.is_multiple_of(11).then(|| {
            let prefix = format!("978{}", &value[..9]);
            let sum: u32 = prefix
                .bytes()
                .enumerate()
                .map(|(i, b)| u32::from(b - b'0') * if i % 2 == 0 { 1 } else { 3 })
                .sum();
            format!("{prefix}{}", (10 - sum % 10) % 10)
        });
    }
    None
}

pub(crate) fn isbn_keys(text: &str) -> Vec<String> {
    text.split([',', ';', '\n', '/'])
        .flat_map(|part| {
            isbn_key(part)
                .into_iter()
                .chain(part.split_whitespace().filter_map(isbn_key))
        })
        .collect()
}

pub(crate) fn extra_isbns(extra: &str) -> Vec<String> {
    let mut keys: Vec<_> = extra
        .lines()
        .filter_map(|line| line.split_once(':'))
        .filter(|(k, _)| k.trim().eq_ignore_ascii_case("ISBN"))
        .flat_map(|(_, v)| isbn_keys(v))
        .collect();
    keys.sort();
    keys.dedup();
    keys
}

#[derive(Default)]
pub struct Materials {
    pub root: Option<PathBuf>,
    pub incoming: Vec<PathBuf>,
    pub files: BTreeMap<u16, Vec<PathBuf>>,
    pub numbers: HashMap<String, Number>,
    pub owners: BTreeMap<u16, Vec<String>>,
    pub shared: std::collections::BTreeSet<(u16, String, String)>,
    pub problems: BTreeMap<String, String>,
    journal_volumes: HashMap<String, (String, String)>,
    isbns: HashMap<String, Vec<String>>,
    book_links: crate::chapters::Links,
    trashed: HashSet<String>,
    pub error: Option<String>,
}

impl Materials {
    pub fn load(db: &Connection) -> rusqlite::Result<Self> {
        let root: Option<String> = db
            .query_row("SELECT path FROM material_root WHERE id=1", [], |r| {
                r.get(0)
            })
            .optional()?;
        let mut m = Self {
            root: root.map(PathBuf::from),
            book_links: crate::chapters::load_links(db)?,
            ..Default::default()
        };
        let mut stmt=db.prepare("SELECT p.id,coalesce(json_extract(z.body,'$.data.archiveLocation'),''),coalesce(json_extract(z.body,'$.data.abstractNote'),''),t.item IS NOT NULL,coalesce(json_extract(z.body,'$.data.ISBN'),''),coalesce(json_extract(z.body,'$.data.extra'),''), CASE WHEN json_extract(z.body,'$.data.itemType')='journalArticle' THEN json_extract(z.body,'$.data.publicationTitle') END, json_extract(z.body,'$.data.volume') FROM publication p LEFT JOIN zotero_record z ON z.id=p.id LEFT JOIN trash t ON t.item=p.id")?;

        for entry in stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, bool>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, Option<String>>(6)?,
                r.get::<_, Option<String>>(7)?,
            ))
        })? {
            let (id, archive, abstract_text, in_trash, isbn, extra, journal, volume) = entry?;
            if let (Some(journal), Some(volume)) = (journal, volume) {
                let title = journal
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .to_lowercase();
                if !title.is_empty() && !volume.trim().is_empty() {
                    m.journal_volumes
                        .insert(id.clone(), (title, volume.trim().to_owned()));
                }
            }
            let mut keys = isbn_keys(&isbn);
            if keys.is_empty() {
                keys = extra_isbns(&extra);
            }
            if !keys.is_empty() {
                m.isbns.insert(id.clone(), keys);
            }
            if in_trash {
                m.trashed.insert(id.clone());
            }
            let number = catalog_number(&archive, &abstract_text);
            match &number {
                Number::Valid(n) => m.owners.entry(*n).or_default().push(id.clone()),
                Number::Invalid(s) if !in_trash => {
                    m.problems.insert(
                        id.clone(),
                        format!("Nieprawidłowe pole „Miejsce w archiwum”: {s}"),
                    );
                }
                _ => {}
            }
            m.numbers.insert(id, number);
        }
        m.shared = db
            .prepare("SELECT number,a,b FROM shared_material_pair")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<rusqlite::Result<_>>()?;
        m.refresh();
        Ok(m)
    }

    pub fn shared_publication_file(&self, a: &str, b: &str) -> bool {
        let Some(Number::Valid(n)) = self.numbers.get(a) else {
            return false;
        };
        if self.numbers.get(a) != self.numbers.get(b) {
            return false;
        }
        let parent_a = self.book_links.get(a).map(|(book, _)| book.as_str());
        let parent_b = self.book_links.get(b).map(|(book, _)| book.as_str());
        if parent_a == Some(b)
            || parent_b == Some(a)
            || parent_a.is_some_and(|book| parent_b == Some(book) && !self.trashed.contains(book))
        {
            return true;
        }
        (self
            .journal_volumes
            .get(a)
            .is_some_and(|v| self.journal_volumes.get(b) == Some(v))
            || self
                .isbns
                .get(a)
                .zip(self.isbns.get(b))
                .is_some_and(|(x, y)| x.iter().any(|k| y.contains(k))))
            && self
                .files
                .get(n)
                .is_some_and(|paths| paths.iter().any(|p| p.extension().is_some()))
    }

    fn update_collisions(&mut self) {
        self.problems
            .retain(|id, _| matches!(self.numbers.get(id), Some(Number::Invalid(_))));
        for (n, ids) in &self.owners {
            let active = ids.iter().filter(|id| !self.trashed.contains(*id));
            for id in active.clone() {
                if active
                    .clone()
                    .any(|other| other != id && !self.is_shared(*n, id, other))
                {
                    self.problems
                        .insert(id.clone(), format!("Powtórzony numer {n:04}"));
                }
            }
        }
    }

    pub fn is_shared(&self, n: u16, a: &str, b: &str) -> bool {
        self.shared_publication_file(a, b)
            || self
                .shared
                .contains(&(n, a.min(b).to_owned(), a.max(b).to_owned()))
    }

    fn scan(root: &Path, incoming: &mut Vec<PathBuf>) -> Result<BTreeMap<u16, Vec<PathBuf>>> {
        let mut files = BTreeMap::<_, Vec<_>>::new();
        for entry in root
            .read_dir()
            .with_context(|| format!("Nie można odczytać katalogu {}", root.display()))?
        {
            let entry = entry?;
            let ty = entry.file_type()?;
            if !ty.is_file() && !ty.is_dir() {
                continue;
            }
            if let Some(n) = material_number(&entry.path(), ty.is_dir()) {
                files.entry(n).or_default().push(entry.path());
            } else if ty.is_file() && crate::ai::is_pdf(&entry.path()) {
                incoming.push(entry.path());
            }
        }
        for paths in files.values_mut() {
            paths.sort();
        }
        incoming.sort();
        Ok(files)
    }

    pub fn configure(&mut self, db_path: &Path, root: &Path) -> Result<()> {
        ensure!(root.is_absolute(), "Wskaż pełną ścieżkę katalogu.");
        let mut incoming = Vec::new();
        let files = Self::scan(root, &mut incoming)?;
        Connection::open(db_path)?.execute("INSERT INTO material_root(id,path) VALUES(1,?) ON CONFLICT(id) DO UPDATE SET path=excluded.path",[root.to_str().context("Nieobsługiwana ścieżka katalogu.")?])?;
        self.root = Some(root.into());
        self.files = files;
        self.incoming = incoming;
        self.update_collisions();
        self.error = None;
        Ok(())
    }

    pub fn refresh(&mut self) {
        if let Some(root) = &self.root {
            self.incoming.clear();
            match Self::scan(root, &mut self.incoming) {
                Ok(files) => {
                    self.files = files;
                    self.error = None;
                }
                Err(e) => {
                    self.error = Some(format!("{e:#}"));
                    self.files.clear();
                    self.incoming.clear();
                }
            }
        }
        self.update_collisions();
    }

    pub fn orphans(&self) -> impl Iterator<Item = (&u16, &Vec<PathBuf>)> {
        self.files
            .iter()
            .filter(|(n, _)| !self.owners.contains_key(n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn archive_takes_precedence_and_zero_is_reserved() {
        assert_eq!(catalog_number("0012", "0042"), Number::Valid(12));
        assert_eq!(catalog_number("12", "0042"), Number::Invalid("12".into()));
        assert_eq!(catalog_number("", "0042 opis"), Number::Valid(42));
        for text in ["Nr 0001", "0000", "żółć"] {
            assert_eq!(catalog_number("", text), Number::Missing);
        }
    }
    #[test]
    fn flat_folder_and_manual_refresh() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().join("materiały");
        std::fs::create_dir_all(root.join("0001"))?;
        for name in [
            "0001.pdf",
            "0001a.docx",
            "1.pdf",
            "0001 aneks.docx",
            "0001/0001b.pdf",
        ] {
            std::fs::write(root.join(name), [])?;
        }
        let path = dir.path().join("library.db");
        let mut lib = crate::Library::open(&path, false)?;
        lib.materials.configure(&path, &root)?;
        assert_eq!(lib.materials.files[&1].len(), 3);
        std::fs::write(root.join("0004a.pdf"), [])?;
        assert_eq!(lib.materials.orphans().count(), 1);
        lib.materials.refresh();
        assert_eq!(lib.materials.orphans().count(), 2);
        let reopened = crate::Library::open(&path, false)?;
        assert_eq!(reopened.materials.root.as_deref(), Some(root.as_path()));
        Ok(())
    }
}
