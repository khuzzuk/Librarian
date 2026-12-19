use crate::columns;
use rusqlite::{Connection, Result};
use std::collections::{HashMap, HashSet};
use std::path::Path;

pub struct Collection {
    pub id: String,
    pub name: String,
    pub parent: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClientFile {
    pub rel_path: String,
    pub sha256: String,
}

pub struct Publication {
    pub column_values: HashMap<String, String>,
    pub extra: [String; 4],
    pub id: String,
    pub title: String,
    pub year: String,
    pub kind: String,
    pub added: String,
}

pub struct Library {
    observer: Option<Connection>,
    data_version: Option<i64>,
    next_check: std::time::Instant,
    pub tag_tree: crate::tag_tree::Tree,
    pub tag_colors: HashMap<String, usize>,
    pub chapters: crate::chapters::Index,
    pub undoable: HashSet<String>,
    pub trash: HashMap<String, String>,
    pub materials: crate::materials::Materials,
    pub client_files: HashMap<String, Vec<ClientFile>>,
    pub visible: Vec<bool>,
    pub column_order: Vec<usize>,
    pub path: std::path::PathBuf,
    pub collections: Vec<Collection>,
    pub publications: Vec<Publication>,
    memberships: HashMap<String, HashSet<String>>,
    pub details: HashMap<String, Vec<(String, String)>>,
}

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Scope {
    Trash,
    Duplicates,
    Problems,
    All,
    Unfiled,
    Collection(String),
}

impl Library {
    pub fn selected_collections<'a>(
        &self,
        selection: impl Iterator<Item = &'a str>,
    ) -> HashSet<String> {
        selection
            .filter_map(|id| self.memberships.get(id))
            .flatten()
            .cloned()
            .collect()
    }

    pub fn open(path: &Path, demo: bool) -> Result<Self> {
        let mut db = Connection::open(path)?;
        db.execute_batch("PRAGMA foreign_keys=ON;")?;
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let version: i64 = tx.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        match version {
            0 => {
                tx.execute_batch(include_str!("schema.sql"))?;
                if demo {
                    tx.execute_batch(include_str!("demo.sql"))?;
                }
            }
            1..=13 => {}
            _ => return Err(rusqlite::Error::InvalidQuery),
        }
        if version < 2 {
            tx.execute_batch(include_str!("import.sql"))?;
        }
        if version < 3 {
            tx.execute_batch("CREATE TABLE column_visibility (name TEXT PRIMARY KEY NOT NULL, visible INTEGER NOT NULL CHECK(visible IN (0,1))); PRAGMA user_version=3;")?;
        }
        if version < 4 {
            tx.execute_batch("CREATE TABLE material_root(id INTEGER PRIMARY KEY CHECK(id=1),path TEXT NOT NULL); PRAGMA user_version=4;")?;
        }
        if version < 5 {
            tx.execute_batch(include_str!("changes.sql"))?;
        }
        if version < 6 {
            tx.execute_batch(include_str!("collections.sql"))?;
            tx.execute_batch("PRAGMA user_version=6")?;
        }
        if version < 7 {
            tx.execute_batch("CREATE TABLE shared_material_pair(number INTEGER NOT NULL, a TEXT NOT NULL, b TEXT NOT NULL, PRIMARY KEY(number,a,b), FOREIGN KEY(a,b) REFERENCES distinct_pair(a,b) ON DELETE CASCADE); PRAGMA user_version=7")?;
        }
        if demo && version < 6 {
            tx.execute_batch(include_str!("demo_records.sql"))?;
        }
        if version < 8 {
            tx.execute_batch("UPDATE publication SET title=json_extract(z.body,'$.data.subject')
                FROM zotero_record z WHERE publication.id=z.id AND publication.title=''
                AND json_extract(z.body,'$.data.itemType')='email' AND json_type(z.body,'$.data.subject')='text';")?;
            let mut query=tx.prepare("SELECT p.id, coalesce(json_extract(body,'$.data.dateDecided'),json_extract(body,'$.data.issueDate'),json_extract(body,'$.data.dateEnacted'))
                FROM publication p JOIN zotero_record z ON z.id=p.id WHERE p.year='' AND json_extract(body,'$.data.itemType') IN ('case','patent','statute')")?;
            for row in query.query_map([], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))
            })? {
                let (id, date) = row?;
                if let Some(year) = date.as_deref().and_then(crate::record::year_from_date) {
                    tx.execute("UPDATE publication SET year=? WHERE id=?", [year, &id])?;
                }
            }
            tx.execute_batch("PRAGMA user_version=8")?;
        }
        if version < 9 {
            tx.execute_batch("CREATE TABLE book_text(text_id TEXT PRIMARY KEY NOT NULL REFERENCES publication(id) ON DELETE CASCADE, book_id TEXT NOT NULL REFERENCES publication(id) ON DELETE CASCADE, role TEXT NOT NULL CHECK(role IN ('chapter','historical')), CHECK(book_id<>text_id)); CREATE INDEX book_text_parent ON book_text(book_id); PRAGMA user_version=9;")?;
            crate::chapters::restore_chapter_links(&tx)?;
        }
        if version < 10 {
            tx.execute_batch("CREATE TABLE tag_color(name TEXT PRIMARY KEY, color INTEGER NOT NULL); PRAGMA user_version=10;")?;
        }
        if version < 11 {
            tx.execute_batch("CREATE TABLE tag_node(name TEXT PRIMARY KEY NOT NULL,parent TEXT); PRAGMA user_version=11;")?;
        }
        if version < 12 {
            tx.execute_batch("CREATE TABLE inbox_move(source TEXT PRIMARY KEY COLLATE NOCASE, body TEXT NOT NULL); PRAGMA user_version=12;")?;
        }
        if version < 13 {
            tx.execute_batch("CREATE TABLE column_order(name TEXT PRIMARY KEY NOT NULL, position INTEGER NOT NULL UNIQUE); PRAGMA user_version=13;")?;
        }
        tx.commit()?;
        let mut column_order = Vec::new();
        for key in db
            .prepare("SELECT name FROM column_order ORDER BY position")?
            .query_map([], |r| r.get::<_, String>(0))?
        {
            let key = key?;
            if let Some(i) = columns::ALL.iter().position(|c| c.key == key) {
                column_order.push(i);
            }
        }
        for i in 0..columns::ALL.len() {
            if !column_order.contains(&i) {
                column_order.push(i);
            }
        }
        let mut visible = columns::defaults();
        let mut settings = db.prepare("SELECT name,visible FROM column_visibility")?;
        for row in settings.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, bool>(1)?)))? {
            let (name, value) = row?;
            if let Some(i) = columns::ALL.iter().position(|col| col.key == name) {
                visible[i] = value;
            }
        }
        if !visible.contains(&true) {
            visible = columns::defaults();
        }
        let collections: Vec<_> = db
            .prepare("SELECT id,name,parent FROM collection ORDER BY name,id")?
            .query_map([], |r| {
                Ok(Collection {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    parent: r.get(2)?,
                })
            })?
            .collect::<Result<_>>()?;
        let mut publications: Vec<Publication> = db
            .prepare("SELECT id,title,year,kind,added FROM publication ORDER BY added DESC,id")?
            .query_map([], |r| {
                Ok(Publication {
                    column_values: Default::default(),
                    extra: Default::default(),
                    id: r.get(0)?,
                    title: r.get(1)?,
                    year: r.get(2)?,
                    kind: r.get(3)?,
                    added: r.get(4)?,
                })
            })?
            .collect::<Result<_>>()?;
        let mut memberships = HashMap::<_, HashSet<_>>::new();
        let mut stmt = db.prepare("SELECT publication,collection FROM membership")?;
        for entry in stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
            let (publication, collection) = entry?;
            memberships
                .entry(publication)
                .or_default()
                .insert(collection);
        }
        let mut details = HashMap::<_, Vec<_>>::new();
        let mut stmt =
            db.prepare("SELECT publication,label,value FROM detail ORDER BY publication,position")?;
        for entry in stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })? {
            let (publication, label, value) = entry?;
            details.entry(publication).or_default().push((label, value));
        }
        for publication in &mut publications {
            if let Some(fields) = details.get(&publication.id) {
                for (key, value) in fields {
                    let index = match key.as_str() {
                        "Autor" | "Autorka" | "Autorzy" => 0,
                        "Wydawca" | "Wydawnictwo" => 1,
                        "Tag" | "Tagi" => 2,
                        "DOI" => 3,
                        _ => continue,
                    };
                    if value.is_empty() {
                        continue;
                    }
                    let cell = &mut publication.extra[index];
                    if !cell.is_empty() {
                        cell.push_str(", ");
                    }
                    cell.push_str(value);
                }
            }
        }
        let mut by_id: HashMap<_, _> = publications
            .iter()
            .enumerate()
            .map(|(i, p)| (p.id.clone(), i))
            .collect();
        let mut records = db.prepare("SELECT id,body FROM zotero_record")?;
        let mut records = records.query([])?;
        while let Some(row) = records.next()? {
            let id = row.get_ref(0)?.as_str()?;
            if let Some(i) = by_id.remove(id) {
                let raw: serde_json::Value = serde_json::from_slice(row.get_ref(1)?.as_bytes()?)
                    .map_err(|e| {
                        rusqlite::Error::FromSqlConversionFailure(
                            1,
                            rusqlite::types::Type::Text,
                            Box::new(e),
                        )
                    })?;
                publications[i].read_column_values(&raw["data"]);
            }
        }
        let legacy_columns: HashMap<_, _> = columns::ALL
            .iter()
            .filter(|c| c.key.starts_with("field:") || c.key.starts_with("creator:"))
            .map(|c| (c.label.as_str(), c.key.as_str()))
            .collect();
        for (id, i) in by_id {
            for (label, text) in details.get(&id).into_iter().flatten() {
                if let Some(&key) = legacy_columns.get(label.as_str())
                    && !text.is_empty()
                {
                    let cell = publications[i].column_values.entry(key.into()).or_default();
                    if !cell.is_empty() {
                        cell.push_str(", ");
                    }
                    cell.push_str(text);
                }
            }
        }
        let collection_names: HashMap<_, _> = collections
            .iter()
            .map(|c| (&c.id, c.name.as_str()))
            .collect();
        for publication in &mut publications {
            if let Some(members) = memberships.get(&publication.id) {
                let mut names: Vec<_> = members
                    .iter()
                    .filter_map(|k| collection_names.get(k).copied())
                    .collect();
                names.sort_unstable();
                publication
                    .column_values
                    .insert("collections".into(), names.join(", "));
            }
        }
        let materials = crate::materials::Materials::load(&db)?;
        let mut client_files = HashMap::<String, Vec<ClientFile>>::new();
        let has_client_files: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='client_file')",
            [],
            |r| r.get(0),
        )?;
        if has_client_files {
            let mut stmt = db.prepare(
                "SELECT publication,rel_path,sha256 FROM client_file ORDER BY publication,rel_path",
            )?;
            for entry in stmt.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    ClientFile {
                        rel_path: r.get(1)?,
                        sha256: r.get(2)?,
                    },
                ))
            })? {
                let (publication, file) = entry?;
                client_files.entry(publication).or_default().push(file);
            }
        }
        Ok(Self {
            observer: None,
            data_version: None,
            next_check: std::time::Instant::now(),
            tag_tree: crate::tag_tree::Tree::load(&db)?,
            tag_colors: db
                .prepare("SELECT name,color FROM tag_color")?
                .query_map([], |r| Ok((r.get(0)?, r.get::<_, u16>(1)? as usize)))?
                .collect::<Result<_>>()?,
            chapters: crate::chapters::Index::load(&db)?,
            undoable: db
                .prepare("SELECT removed FROM merge_backup")?
                .query_map([], |r| r.get(0))?
                .collect::<Result<_>>()?,
            trash: db
                .prepare("SELECT item,reason FROM trash")?
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<Result<_>>()?,
            materials,
            client_files,
            visible,
            column_order,
            path: path.into(),
            collections,
            publications,
            memberships,
            details,
        })
    }

    pub fn unfiled_changed(&mut self, ctx: &eframe::egui::Context) -> Result<bool> {
        let now = std::time::Instant::now();
        if now < self.next_check {
            ctx.request_repaint_after(self.next_check - now);
            return Ok(false);
        }
        let interval = std::time::Duration::from_secs(2);
        self.next_check = now + interval;
        ctx.request_repaint_after(interval);
        if self.observer.is_none() {
            self.observer = Some(Connection::open_with_flags(
                &self.path,
                rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
            )?);
        }
        let observer = self.observer.as_ref().unwrap();
        let version: i64 = observer.query_row("PRAGMA data_version", [], |r| r.get(0))?;
        if Some(version) == self.data_version {
            return Ok(false);
        }
        let ids = observer
            .prepare(
                "SELECT p.id FROM publication p
            WHERE NOT EXISTS (SELECT 1 FROM membership m WHERE m.publication=p.id)
            AND NOT EXISTS (SELECT 1 FROM trash t WHERE t.item=p.id)",
            )?
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<Result<HashSet<_>>>()?;
        self.data_version = Some(version);
        let cached = self.rows(&Scope::Unfiled);
        Ok(cached.len() != ids.len() || cached.iter().any(|p| !ids.contains(&p.id)))
    }

    pub fn rows(&self, scope: &Scope) -> Vec<&Publication> {
        let mut branch = HashSet::new();
        if let Scope::Collection(root) = scope {
            let mut pending = vec![root.as_str()];
            while let Some(id) = pending.pop() {
                if branch.insert(id) {
                    pending.extend(
                        self.collections
                            .iter()
                            .filter(|c| c.parent.as_deref() == Some(id))
                            .map(|c| c.id.as_str()),
                    );
                }
            }
        }
        self.publications
            .iter()
            .filter(|item| matches!(scope, Scope::Trash) == self.trash.contains_key(&item.id))
            .filter(|item| match scope {
                Scope::Problems => self.materials.problems.contains_key(&item.id),
                Scope::Trash => true,
                Scope::Duplicates => false,
                Scope::All => true,
                Scope::Unfiled => !self.memberships.contains_key(&item.id),
                Scope::Collection(_) => self
                    .memberships
                    .get(&item.id)
                    .is_some_and(|ids| ids.iter().any(|id| branch.contains(id.as_str()))),
            })
            .collect()
    }

    pub fn set_visible(&mut self, index: usize, enabled: bool) -> Result<()> {
        let db = Connection::open(&self.path)?;
        db.execute("INSERT INTO column_visibility(name,visible) VALUES(?1,?2) ON CONFLICT(name) DO UPDATE SET visible=excluded.visible",rusqlite::params![columns::ALL[index].key,enabled])?;
        self.visible[index] = enabled;
        Ok(())
    }

    pub fn move_column(&mut self, from: usize, to: usize, after: bool) -> Result<()> {
        if from == to {
            return Ok(());
        }
        let mut order = self.column_order.clone();
        order.retain(|&i| i != from);
        let target = order
            .iter()
            .position(|&i| i == to)
            .ok_or(rusqlite::Error::InvalidQuery)?;
        order.insert(target + usize::from(after), from);
        if order == self.column_order {
            return Ok(());
        }
        let mut db = Connection::open(&self.path)?;
        let tx = db.transaction()?;
        tx.execute("DELETE FROM column_order", [])?;
        {
            let mut insert = tx.prepare("INSERT INTO column_order(name,position) VALUES(?1,?2)")?;
            for (position, &index) in order.iter().enumerate() {
                insert.execute(rusqlite::params![columns::ALL[index].key, position as i64])?;
            }
        }
        tx.commit()?;
        self.column_order = order;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn column_choice_survives_reopen_and_collection_changes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.sqlite");
        let db = Connection::open(&path).unwrap();
        db.execute_batch(include_str!("schema.sql")).unwrap();
        db.execute_batch(include_str!("demo.sql")).unwrap();
        db.execute_batch(include_str!("import.sql")).unwrap();
        drop(db);
        let mut library = Library::open(&path, false).unwrap();
        assert_eq!(library.visible, columns::defaults());
        library.set_visible(4, true).unwrap();
        drop(library);
        let mut library = Library::open(&path, false).unwrap();
        assert!(library.visible[4]);
        for scope in [Scope::All, Scope::Collection("P".into())] {
            let rows = library.rows(&scope);
            let item = rows.iter().find(|p| p.id == "A").unwrap();
            assert_eq!(crate::cells(item)[4], "Ewa Maj");
            assert_eq!(crate::cells(item)[5], "Oficyna Próbna");
        }
        library.set_visible(4, false).unwrap();
        assert_eq!(
            Library::open(&path, false).unwrap().visible,
            columns::defaults()
        );
    }
    #[test]
    fn offline_reopen_preserves_fixture_and_empty_library() {
        let dir = std::env::temp_dir().join(format!("librarian-test-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        for demo in [false, true] {
            let path = dir.join(format!("{demo}.sqlite"));
            Library::open(&path, demo).unwrap();
            let library = Library::open(&path, false).unwrap();
            let ids = |scope| {
                library
                    .rows(&scope)
                    .into_iter()
                    .map(|p| p.id.as_str())
                    .collect::<Vec<_>>()
            };
            if demo {
                assert_eq!(ids(Scope::All), ["B", "A", "C"]);
                assert_eq!(ids(Scope::Collection("K".into())), ["B", "A"]);
                assert_eq!(ids(Scope::Collection("P".into())), ["A"]);
                assert_eq!(ids(Scope::Unfiled), ["C"]);
                assert!(
                    library
                        .collections
                        .iter()
                        .any(|c| c.id == "E" && c.parent.as_deref() == Some("K"))
                );
                assert!(ids(Scope::Collection("E".into())).is_empty());
                assert!(
                    library.details["A"].contains(&("Tagi".into(), "bibliografia, metody".into()))
                );
            } else {
                assert!(ids(Scope::All).is_empty());
                assert!(library.collections.is_empty());
            }
            std::fs::remove_file(path).unwrap();
        }
        std::fs::remove_dir(dir).unwrap();
    }
}
