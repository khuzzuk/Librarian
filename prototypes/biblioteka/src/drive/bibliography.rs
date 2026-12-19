use crate::materials::{Materials, Number};
use anyhow::{Result, ensure};
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Publication {
    pub id: String,
    pub title: String,
    pub year: String,
    pub kind: String,
    pub added: String,
    pub zotero: Option<serde_json::Value>,
    #[serde(default)]
    pub collections: Vec<String>,
    #[serde(default)]
    pub book: Option<BookLink>,
    #[serde(default)]
    pub fields: Vec<(String, String)>,
    #[serde(default)]
    pub pdfs: Vec<String>,
    #[serde(default)]
    pub files: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct BookLink {
    pub id: String,
    pub role: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct CollectionEntry {
    pub id: String,
    pub name: String,
    pub parent: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct TagNodeEntry {
    pub name: String,
    pub parent: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct ColumnsState {
    #[serde(default)]
    pub order: Vec<String>,
    #[serde(default)]
    pub visibility: BTreeMap<String, bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct TrashedPublication {
    #[serde(flatten)]
    pub publication: Publication,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct SharedMaterialPair {
    pub number: u16,
    pub a: String,
    pub b: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct FullBibliography {
    pub version: u32,
    pub publications: Vec<Publication>,
    #[serde(default)]
    pub collections: Vec<CollectionEntry>,
    #[serde(default)]
    pub tag_tree: Vec<TagNodeEntry>,
    #[serde(default)]
    pub tag_colors: BTreeMap<String, usize>,
    #[serde(default)]
    pub columns: ColumnsState,
    #[serde(default)]
    pub trash: Vec<TrashedPublication>,
    #[serde(default)]
    pub shared_material_pairs: Vec<SharedMaterialPair>,
    #[serde(default)]
    pub distinct_pairs: Vec<(String, String)>,
    #[serde(default)]
    pub distinct_tags: Vec<(String, String)>,
    #[serde(default)]
    pub reserved_numbers: Vec<u16>,
    #[serde(default)]
    pub history: BTreeMap<String, Vec<serde_json::Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible_fields: Option<BTreeMap<String, BTreeSet<String>>>,
}

fn collect_files(path: &Path, root: &Path, files: &mut BTreeMap<String, String>) -> Result<()> {
    use std::os::windows::fs::MetadataExt;
    let meta = std::fs::symlink_metadata(path)?;
    if meta.file_attributes() & 0x400 != 0 {
        return Ok(());
    }
    if meta.is_dir() {
        for entry in std::fs::read_dir(path)? {
            collect_files(&entry?.path(), root, files)?;
        }
    } else if meta.is_file() {
        files.insert(
            path.strip_prefix(root)?
                .to_str()
                .ok_or_else(|| anyhow::anyhow!("Niepoprawna nazwa PDF"))?
                .replace('\\', "/"),
            String::new(),
        );
    }
    Ok(())
}

fn read_state(database: &Path, root: Option<&Path>) -> Result<FullBibliography> {
    let mut db = Connection::open_with_flags(database, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let tx = db.transaction()?;
    let materials = Materials::load(&tx)?;
    ensure!(
        materials.root.as_deref() == root,
        "Zmieniono Katalog. Ponów synchronizację."
    );
    if let Some(error) = materials.error {
        anyhow::bail!(error);
    }
    let mut fields = BTreeMap::<String, Vec<(String, String)>>::new();
    let mut query =
        tx.prepare("SELECT publication,label,value FROM detail ORDER BY publication,position")?;
    for row in query.query_map([], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?))))? {
        let (id, field) = row?;
        fields.entry(id).or_default().push(field);
    }
    let collections = tx
        .prepare("SELECT id,name,parent FROM collection ORDER BY id")?
        .query_map([], |r| {
            Ok(CollectionEntry {
                id: r.get(0)?,
                name: r.get(1)?,
                parent: r.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut memberships = BTreeMap::<String, Vec<String>>::new();
    let mut membership_query = tx
        .prepare("SELECT publication,collection FROM membership ORDER BY publication,collection")?;
    for pair in membership_query.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))? {
        let (id, collection) = pair?;
        memberships.entry(id).or_default().push(collection);
    }
    let mut publications = Vec::new();
    let mut trash = Vec::new();
    let mut query = tx.prepare(
        "SELECT p.id,p.title,p.year,p.kind,p.added,z.body,b.book_id,b.role,t.reason
        FROM publication p LEFT JOIN zotero_record z ON z.id=p.id
        LEFT JOIN book_text b ON b.text_id=p.id AND b.book_id NOT IN (SELECT item FROM trash)
        LEFT JOIN trash t ON t.item=p.id
        ORDER BY p.title,p.id",
    )?;
    let mut rows = query.query([])?;
    while let Some(row) = rows.next()? {
        let id: String = row.get(0)?;
        let trash_reason: Option<String> = row.get(8)?;
        let mut attachments = BTreeMap::new();
        if trash_reason.is_none()
            && let Some(root) = root
            && !materials.problems.contains_key(&id)
            && let Some(Number::Valid(n)) = materials.numbers.get(&id)
            && let Some(files) = materials.files.get(n)
        {
            for path in files {
                collect_files(path, root, &mut attachments)?;
            }
        }
        let publication = Publication {
            added: row.get(4)?,
            zotero: row
                .get::<_, Option<String>>(5)?
                .as_deref()
                .map(serde_json::from_str)
                .transpose()?,
            collections: memberships.remove(&id).unwrap_or_default(),
            book: match row.get::<_, Option<String>>(6)? {
                Some(book_id) => Some(BookLink {
                    id: book_id,
                    role: row.get(7)?,
                }),
                None => None,
            },
            fields: fields.remove(&id).unwrap_or_default(),
            id,
            title: row.get(1)?,
            year: row.get(2)?,
            kind: row.get(3)?,
            pdfs: attachments
                .keys()
                .filter(|p| crate::material_view::is_pdf(Path::new(p)))
                .cloned()
                .collect(),
            files: attachments,
        };
        if let Some(reason) = trash_reason {
            trash.push(TrashedPublication {
                publication,
                reason,
            });
        } else {
            publications.push(publication);
        }
    }
    let tag_tree = tx
        .prepare("SELECT name,parent FROM tag_node ORDER BY name")?
        .query_map([], |r| {
            Ok(TagNodeEntry {
                name: r.get(0)?,
                parent: r.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut tag_colors = BTreeMap::new();
    for row in tx
        .prepare("SELECT name,color FROM tag_color ORDER BY name")?
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?
    {
        let (name, color) = row?;
        if let Ok(color) = usize::try_from(color) {
            tag_colors.insert(name, color);
        }
    }
    let order = tx
        .prepare("SELECT name FROM column_order ORDER BY position")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut visibility = BTreeMap::new();
    for row in tx
        .prepare("SELECT name,visible FROM column_visibility ORDER BY name")?
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, bool>(1)?)))?
    {
        let (name, visible) = row?;
        visibility.insert(name, visible);
    }
    let shared_material_pairs = tx
        .prepare("SELECT number,a,b FROM shared_material_pair ORDER BY number,a,b")?
        .query_map([], |r| {
            Ok(SharedMaterialPair {
                number: r.get(0)?,
                a: r.get(1)?,
                b: r.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let distinct_pairs = tx
        .prepare("SELECT a,b FROM distinct_pair ORDER BY a,b")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let distinct_tags = tx
        .prepare("SELECT a,b FROM distinct_tag ORDER BY a,b")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let reserved_numbers = tx
        .prepare("SELECT number FROM reserved_number ORDER BY number")?
        .query_map([], |r| r.get::<_, u16>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut history = BTreeMap::<String, Vec<serde_json::Value>>::new();
    for row in tx
        .prepare("SELECT item,data FROM history ORDER BY item,seq ASC")?
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
    {
        let (item, raw) = row?;
        let value: serde_json::Value = serde_json::from_str(&raw)?;
        history.entry(item).or_default().push(value);
    }
    let visible_fields = std::fs::read(database.with_file_name("settings.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<crate::settings::Settings>(&bytes).ok())
        .map(|mut settings| {
            crate::editor::normalize_visible_fields(&mut settings.visible_fields);
            settings.visible_fields
        });
    Ok(FullBibliography {
        version: 1,
        publications,
        collections,
        tag_tree,
        tag_colors,
        columns: ColumnsState { order, visibility },
        trash,
        shared_material_pairs,
        distinct_pairs,
        distinct_tags,
        reserved_numbers,
        history,
        visible_fields,
    })
}

pub(crate) fn export(
    database: &Path,
    root: Option<&Path>,
    mut checksum: impl FnMut(&Path) -> Result<String>,
) -> Result<Vec<u8>> {
    let mut state = read_state(database, root)?;
    if let Some(root) = root {
        for record in &mut state.publications {
            for (relative, hash) in &mut record.files {
                *hash = checksum(&root.join(relative))?;
            }
        }
    }
    Ok(serde_json::to_vec(&state)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_json_preserves_source_fields_collections_links_and_legacy_rows() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("library.db");
        let _lib = crate::Library::open(&path, true)?;
        let db = Connection::open(&path)?;
        db.execute("UPDATE zotero_record SET body=json_set(body,'$.data.futureField',json('[false,42]')) WHERE id='A'", [])?;
        db.execute("DELETE FROM zotero_record WHERE id='B'", [])?;
        db.execute(
            "INSERT OR REPLACE INTO book_text VALUES ('C','A','chapter')",
            [],
        )?;
        let raw: String = db.query_row("SELECT body FROM zotero_record WHERE id='A'", [], |r| {
            r.get(0)
        })?;
        let value: serde_json::Value =
            serde_json::from_slice(&export(&path, None, |_| unreachable!())?)?;
        let rows = value["publications"].as_array().unwrap();
        let get = |id: &str| rows.iter().find(|r| r["id"] == id).unwrap();
        assert_eq!(
            get("A")["zotero"],
            serde_json::from_str::<serde_json::Value>(&raw)?
        );
        assert_eq!(get("A")["added"], "2026-10-12");
        assert_eq!(get("A")["collections"], serde_json::json!(["K", "P"]));
        assert!(
            value["collections"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["id"] == "P" && c["parent"] == "K")
        );
        assert_eq!(
            get("C")["book"],
            serde_json::json!({"id":"A","role":"chapter"})
        );
        assert!(get("B")["zotero"].is_null());
        assert!(!get("B")["fields"].as_array().unwrap().is_empty());
        assert_eq!(get("A")["pdfs"], serde_json::json!([]));
        Ok(())
    }

    #[test]
    fn exports_full_librarian_state_while_keeping_android_v1_shape() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("library.db");
        let mut lib = crate::Library::open(&path, true)?;
        lib.set_visible(2, false)?;
        lib.move_column(1, 0, false)?;
        let db = Connection::open(&path)?;
        db.execute("INSERT INTO tag_node VALUES('Historia', NULL)", [])?;
        db.execute("INSERT INTO tag_node VALUES('Rzym', 'Historia')", [])?;
        db.execute("INSERT INTO tag_color VALUES('Rzym', 3)", [])?;
        db.execute("INSERT INTO trash VALUES('C', 'usunięto lokalnie')", [])?;
        db.execute("INSERT INTO distinct_pair VALUES('A', 'B')", [])?;
        db.execute("INSERT INTO shared_material_pair VALUES(42, 'A', 'B')", [])?;
        db.execute("INSERT INTO distinct_tag VALUES('A', 'B')", [])?;
        db.execute("INSERT INTO reserved_number VALUES(77)", [])?;
        db.execute(
            "INSERT INTO history(item,data) VALUES('A', ?)",
            [r#"{"key":"A","title":"Starszy tytuł"}"#],
        )?;
        let mut settings = crate::settings::Layout::load(dir.path().join("settings.json"));
        settings
            .value
            .visible_fields
            .get_mut("book")
            .unwrap()
            .insert("PMID".into());
        settings.save();

        let bytes = export(&path, None, |_| unreachable!())?;
        let parsed: FullBibliography = serde_json::from_slice(&bytes)?;
        assert_eq!(parsed.version, 1);
        assert!(parsed.publications.iter().all(|p| p.id != "C"));
        assert_eq!(parsed.trash.len(), 1);
        assert_eq!(parsed.trash[0].publication.id, "C");
        assert_eq!(parsed.trash[0].reason, "usunięto lokalnie");
        assert_eq!(
            parsed.tag_tree,
            vec![
                TagNodeEntry {
                    name: "Historia".into(),
                    parent: None
                },
                TagNodeEntry {
                    name: "Rzym".into(),
                    parent: Some("Historia".into())
                }
            ]
        );
        assert_eq!(parsed.tag_colors.get("Rzym"), Some(&3));
        assert_eq!(parsed.columns.visibility.get("type"), Some(&false));
        assert_eq!(
            parsed.columns.order.first().map(String::as_str),
            Some("year")
        );
        assert_eq!(
            parsed.shared_material_pairs,
            vec![SharedMaterialPair {
                number: 42,
                a: "A".into(),
                b: "B".into()
            }]
        );
        assert_eq!(parsed.distinct_pairs, vec![("A".into(), "B".into())]);
        assert_eq!(parsed.distinct_tags, vec![("A".into(), "B".into())]);
        assert_eq!(parsed.reserved_numbers, vec![77]);
        assert_eq!(parsed.history["A"][0]["title"], "Starszy tytuł");
        assert!(
            parsed
                .visible_fields
                .as_ref()
                .unwrap()
                .get("book")
                .unwrap()
                .contains("PMID")
        );
        Ok(())
    }

    #[test]
    fn exports_active_descriptions_and_relative_pdf_names() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().join("Katalog");
        std::fs::create_dir(&root)?;
        std::fs::create_dir(root.join("0042"))?;
        std::fs::write(root.join("0042/materiał.PDF"), [])?;
        std::fs::write(root.join("0042/notatki.txt"), b"abc")?;
        let path = dir.path().join("library.db");
        let mut lib = crate::Library::open(&path, true)?;
        lib.materials.configure(&path, &root)?;
        let db = Connection::open(&path)?;
        db.execute("INSERT INTO trash(item,reason) VALUES ('C','test')", [])?;
        db.execute("UPDATE zotero_record SET body=json_set(body,'$.data.archiveLocation','0042') WHERE id='A'", [])?;
        let cache = super::super::checksums::Checksums::open(&path)?;
        let value: serde_json::Value = serde_json::from_slice(&export(&path, Some(&root), |p| {
            Ok(cache.get(p, &Default::default())?.0)
        })?)?;
        assert!(
            value["publications"]
                .as_array()
                .unwrap()
                .iter()
                .all(|p| p["id"] != "C")
        );
        let a = value["publications"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"] == "A")
            .unwrap();
        assert_eq!(a["pdfs"], serde_json::json!(["0042/materiał.PDF"]));
        assert_eq!(
            a["files"]["0042/materiał.PDF"],
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            a["files"]["0042/notatki.txt"],
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert!(!a["fields"].as_array().unwrap().is_empty());
        Ok(())
    }
}
