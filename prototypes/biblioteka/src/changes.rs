use crate::{
    materials::{Number, catalog_number},
    record,
};
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, Transaction, TransactionBehavior, params};
use serde_json::{Value, json};
use std::path::Path;

pub fn database(path: &Path) -> Result<Connection> {
    let db = Connection::open(path)?;
    db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA busy_timeout=5000")?;
    Ok(db)
}

pub fn data(db: &Connection, id: &str) -> Result<Value> {
    let raw: String = db.query_row("SELECT body FROM zotero_record WHERE id=?", [id], |r| {
        r.get(0)
    })?;
    let raw: Value = serde_json::from_str(&raw)?;
    Ok(raw["data"].clone())
}

pub fn snapshot(tx: &Transaction, id: &str, old: &Value) -> Result<()> {
    tx.execute(
        "INSERT INTO history(item,data) VALUES(?,?)",
        params![id, old.to_string()],
    )?;
    tx.execute("DELETE FROM history WHERE item=?1 AND seq NOT IN (SELECT seq FROM history WHERE item=?1 ORDER BY seq DESC LIMIT 5)",[id])?;
    Ok(())
}

pub fn history(db: &Connection, id: &str) -> Result<Vec<Value>> {
    db.prepare("SELECT data FROM history WHERE item=? ORDER BY seq DESC")?
        .query_map([id], |r| r.get::<_, String>(0))?
        .map(|s| Ok(serde_json::from_str(&s?)?))
        .collect()
}

pub fn edit(tx: &Transaction, old: &Value, mut new: Value) -> Result<()> {
    if *old == new {
        return Ok(());
    }
    if old["deleted"] == 1 && new["deleted"] != 1 {
        new["deleted"] = json!(0);
    }
    let id = new["key"]
        .as_str()
        .context("Brak klucza opisu.")?
        .to_owned();
    ensure!(
        !tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM file_job_item WHERE item=?)",
            [&id],
            |r| r.get::<_, bool>(0)
        )?,
        "Najpierw wznów operację na materiałach."
    );
    tx.execute(
        "DELETE FROM merge_backup WHERE kept=?1 OR (removed=?1 AND ?2=0)",
        params![id, new["deleted"] == 1],
    )?;
    if !old.is_null() {
        ensure!(
            data(tx, &id)? == *old,
            "Opis zmienił się. Otwórz ponownie aktualną wersję."
        );
        snapshot(tx, &id, old)?;
        new["version"] = old["version"].clone();
    }
    let now: String = tx.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%SZ','now')", [], |r| {
        r.get(0)
    })?;
    new["dateModified"] = json!(now);
    if new["dateAdded"].is_null() {
        new["dateAdded"] = json!(now);
    }
    record::store_data(tx, &new)?;
    if new["deleted"] == 1 {
        tx.execute(
            "INSERT OR IGNORE INTO trash VALUES(?,'usunięto lokalnie')",
            [&id],
        )?;
    } else {
        tx.execute("DELETE FROM trash WHERE item=?", [&id])?;
    }
    Ok(())
}

pub fn accept_shared(path: &Path, n: u16, a: &str, b: &str) -> Result<()> {
    let mut db = database(path)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    ensure!(a != b, "Wybierz dwa różne opisy.");
    for id in [a, b] {
        let active: bool = tx.query_row(
            "SELECT NOT EXISTS(SELECT 1 FROM trash WHERE item=?)",
            [id],
            |r| r.get(0),
        )?;
        ensure!(
            active && record::number(&data(&tx, id)?) == Some(n),
            "Numer lub stan opisu zmienił się. Odśwież bibliotekę."
        );
    }
    tx.execute(
        "INSERT OR IGNORE INTO distinct_pair(a,b) VALUES(?,?)",
        [a.min(b), a.max(b)],
    )?;
    tx.execute(
        "INSERT OR IGNORE INTO shared_material_pair(number,a,b) VALUES(?,?,?)",
        params![n, a.min(b), a.max(b)],
    )?;
    tx.commit()?;
    Ok(())
}

pub fn assign_tag(path: &Path, id: &str, tag: &str) -> Result<bool> {
    let mut db = database(path)?;
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let old = data(&tx, id)?;
    ensure!(old["deleted"] != 1, "Opis jest w koszu.");
    let mut new = old.clone();
    if new["tags"].is_null() {
        new["tags"] = json!([]);
    }
    let tags = new["tags"].as_array_mut().context("Błędna lista tagów.")?;
    if tags.iter().any(|entry| entry["tag"] == tag) {
        return Ok(false);
    }
    tags.push(json!({"tag":tag}));
    edit(&tx, &old, new)?;
    tx.commit()?;
    Ok(true)
}

pub fn save(path: &Path, old: &Value, new: Value) -> Result<()> {
    let mut db = database(path)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    edit(&tx, old, new)?;
    tx.commit()?;
    Ok(())
}

pub fn membership(path: &Path, ids: &[String], collection: &str, add: bool) -> Result<()> {
    let mut db = database(path)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for id in ids {
        let old = data(&tx, id)?;
        let mut new = old.clone();
        let list = new["collections"]
            .as_array_mut()
            .context("Błędne przypisania kolekcji.")?;
        if add {
            if !list.iter().any(|v| v == collection) {
                list.push(json!(collection));
            }
        } else {
            list.retain(|v| v != collection);
        }
        edit(&tx, &old, new)?;
    }
    tx.commit()?;
    Ok(())
}

pub fn next_number(
    db: &Connection,
    files: &std::collections::BTreeMap<u16, Vec<std::path::PathBuf>>,
) -> Result<u16> {
    let reserved:Vec<u16>=db.prepare("SELECT number FROM reserved_number UNION SELECT CAST(coalesce(json_extract(body,'$.after[0].archiveLocation'),substr(json_extract(body,'$.after[0].abstractNote'),1,4)) AS INTEGER) FROM file_job WHERE json_extract(body,'$.kind')='Renumber'")?.query_map([],|r|r.get(0))?.collect::<rusqlite::Result<_>>()?;
    let mut highest = 0;
    for row in db.prepare("SELECT json_extract(body,'$.data.archiveLocation'),json_extract(body,'$.data.abstractNote') FROM zotero_record")?.query_map([],|r|Ok((r.get::<_,Option<String>>(0)?.unwrap_or_default(),r.get::<_,Option<String>>(1)?.unwrap_or_default())))?{
        let (archive,abstract_text)=row?;
        if let Number::Valid(n)=catalog_number(&archive,&abstract_text){highest=highest.max(n);}
    }
    ((highest + 1)..=9999)
        .find(|n| !files.contains_key(n) && !reserved.contains(n))
        .context("Brak wolnego numeru katalogowego.")
}

pub fn catalog_field(kind: &str) -> Option<&'static str> {
    if matches!(kind, "attachment" | "annotation" | "note") {
        return None;
    }
    let fields = record::schema()["itemTypes"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|ty| ty["itemType"] == kind)
        .and_then(|ty| ty["fields"].as_array())?;
    ["archiveLocation", "abstractNote"]
        .into_iter()
        .find(|name| fields.iter().any(|field| field["field"] == *name))
}

/// Convert a bibliographic item using Zotero's base-field equivalences.
pub fn convert_type(old: &Value, kind: &str) -> Result<Value> {
    let types = record::schema()["itemTypes"].as_array().unwrap();
    let source = types
        .iter()
        .find(|t| t["itemType"] == old["itemType"])
        .context("Nieznany typ opisu.")?;
    let target = types
        .iter()
        .find(|t| t["itemType"] == kind)
        .context("Nieznany typ docelowy.")?;
    let storage = catalog_field(kind).context("Wybierz typ bibliograficzny.")?;
    if old["itemType"] == kind {
        return Ok(old.clone());
    }
    let target_fields = target["fields"].as_array().unwrap();
    let mut new = old.clone();
    new["itemType"] = json!(kind);
    let mut extra = old["extra"].as_str().unwrap_or("").to_owned();
    let mut preserve = |key: &str, value: &str| {
        if !extra.is_empty() {
            extra.push('\n');
        }
        extra.push_str(&format!("{key}: {}", value.replace('\n', "\n\t")));
    };
    let number = record::number(old);
    for field in source["fields"].as_array().unwrap() {
        let name = field["field"].as_str().unwrap();
        if target_fields.iter().any(|f| f["field"] == name) {
            continue;
        }
        new.as_object_mut().unwrap().remove(name);
        let Some(value) = old[name].as_str().filter(|s| !s.is_empty()) else {
            continue;
        };
        if name == "archiveLocation" && number.is_some() {
            continue;
        }
        let base = field["baseField"].as_str().unwrap_or(name);
        let dest = target_fields
            .iter()
            .find(|f| f["field"] == base || f["baseField"] == base)
            .and_then(|f| f["field"].as_str());
        if let Some(key) = dest
            && new[key].as_str().is_none_or(str::is_empty)
        {
            new[key] = json!(value);
        } else {
            preserve(name, value);
        }
    }
    for person in new["creators"].as_array_mut().into_iter().flatten() {
        if !target["creatorTypes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["creatorType"] == person["creatorType"])
        {
            let label = person["name"]
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| {
                    format!(
                        "{} {}",
                        person["firstName"].as_str().unwrap_or(""),
                        person["lastName"].as_str().unwrap_or("")
                    )
                    .trim()
                    .to_owned()
                });
            preserve(person["creatorType"].as_str().unwrap_or("creator"), &label);
            person["creatorType"] = json!("contributor");
        }
    }
    if !extra.is_empty() {
        new["extra"] = json!(extra);
    }
    if let Some(n) = number
        && catalog_field(old["itemType"].as_str().unwrap_or("")) != Some(storage)
    {
        set_catalog_number(&mut new, n, old)?;
    }
    Ok(crate::extra_fields::promote_native(&new))
}

/// The abstract may come from a different item during a merge.
pub fn set_catalog_number(doc: &mut Value, number: u16, abstract_source: &Value) -> Result<()> {
    let body = abstract_source["abstractNote"].as_str().unwrap_or_default();
    let has_prefix = abstract_source["archiveLocation"]
        .as_str()
        .unwrap_or_default()
        .is_empty()
        && matches!(catalog_number("", body), Number::Valid(_));
    write_catalog_number(doc, number, body, has_prefix)
}

pub fn set_import_number(doc: &mut Value, number: u16) -> Result<()> {
    let body = doc["abstractNote"].as_str().unwrap_or_default().to_owned();
    write_catalog_number(doc, number, &body, false)
}

fn write_catalog_number(doc: &mut Value, number: u16, body: &str, has_prefix: bool) -> Result<()> {
    let field = catalog_field(doc["itemType"].as_str().unwrap_or_default())
        .context("Nieobsługiwany typ publikacji.")?;
    let prefix = format!("{number:04}");
    if field == "abstractNote" {
        let numbered = if has_prefix {
            format!("{prefix}{}", &body[4..])
        } else if body.is_empty() {
            prefix
        } else {
            format!("{prefix}\n{body}")
        };
        doc.as_object_mut()
            .context("Brak pól opisu.")?
            .remove("archiveLocation");
        doc[field] = json!(numbered);
    } else {
        doc[field] = json!(prefix);
    }
    Ok(())
}

pub(crate) fn new_key(tx: &Transaction) -> Result<String> {
    let id: String = tx.query_row(
        "SELECT replace(replace(upper(hex(randomblob(4))),'0','G'),'1','H')",
        [],
        |r| r.get(0),
    )?;
    ensure!(
        !tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM publication WHERE id=?)",
            [&id],
            |r| r.get::<_, bool>(0)
        )?,
        "Klucz jest zajęty, ponów zapis."
    );
    Ok(id)
}

pub fn create(
    path: &Path,
    kind: &str,
    title: &str,
    collection: Option<&str>,
    number: u16,
    orphan: bool,
    files: &std::collections::BTreeMap<u16, Vec<std::path::PathBuf>>,
) -> Result<String> {
    ensure!(
        !title.trim().is_empty() && !kind.is_empty(),
        "Wybierz typ i podaj tytuł."
    );
    let mut db = database(path)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    ensure!(
        (1..=9999).contains(&number),
        "Nieprawidłowy numer katalogowy."
    );
    if orphan {
        ensure!(
            files.contains_key(&number),
            "Materiał nie jest już dostępny."
        );
        let index = crate::materials::Materials::load(&tx)?;
        ensure!(
            index.files.contains_key(&number) && !index.owners.contains_key(&number),
            "Materiał lub jego opis zmienił się."
        );
        ensure!(
            !tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM reserved_number WHERE number=?)",
                [number],
                |r| r.get::<_, bool>(0)
            )?,
            "Numer został zarezerwowany."
        );
    } else {
        ensure!(
            next_number(&tx, &crate::materials::Materials::load(&tx)?.files)? == number,
            "Numer został zajęty. Otwórz ponownie formularz."
        );
    }
    let id = new_key(&tx)?;
    let mut doc = json!({"key":id,"version":0,"itemType":kind,"collections":collection.into_iter().collect::<Vec<_>>(),"creators":[],"tags":[],"relations":{}});
    set_catalog_number(&mut doc, number, &Value::Null)?;
    let title_field = crate::editor::title_field(&doc);
    doc[title_field] = json!(title.trim());
    edit(&tx, &Value::Null, doc)?;
    tx.commit()?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn renumber_preserves_abstract_and_merge_preserves_a_leading_year() -> Result<()> {
        let local = json!({"itemType":"patent","abstractNote":"0042\nŁącznik badawczy."});
        let mut chosen = local.clone();
        set_catalog_number(&mut chosen, 43, &local)?;
        assert_eq!(chosen["abstractNote"], "0043\nŁącznik badawczy.");
        let book = json!({"itemType":"book","archiveLocation":"0001","abstractNote":"2024 był rokiem badań."});
        set_catalog_number(&mut chosen, 43, &book)?;
        assert_eq!(chosen["abstractNote"], "0043\n2024 był rokiem badań.");
        assert!(chosen.get("archiveLocation").is_none());
        Ok(())
    }
    #[test]
    fn membership_is_idempotent_and_last_unlink_restores_unfiled() -> Result<()> {
        use crate::library::Scope;
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("demo.db");
        crate::Library::open(&path, true)?;
        let ids = vec!["B".to_owned(), "C".to_owned()];
        membership(&path, &ids, "P", true)?;
        membership(&path, &ids, "P", true)?;
        let lib = crate::Library::open(&path, true)?;
        assert_eq!(lib.rows(&Scope::Collection("P".into())).len(), 3);
        assert!(lib.rows(&Scope::Unfiled).is_empty());
        membership(&path, &ids, "P", false)?;
        let lib = crate::Library::open(&path, true)?;
        assert_eq!(lib.rows(&Scope::All).len(), 3);
        assert_eq!(lib.rows(&Scope::Unfiled)[0].id, "C");
        assert_eq!(lib.rows(&Scope::Collection("K".into())).len(), 2);
        Ok(())
    }

    #[test]
    fn offline_edit_restores_full_history_without_zotero_outbox() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("b.db");
        let lib = crate::Library::open(&path, false)?;
        let id = create(&path, "book", "v1", None, 1, false, &lib.materials.files)?;
        let db = database(&path)?;
        for version in 2..=7 {
            let old = data(&db, &id)?;
            let mut new = old.clone();
            new["title"] = json!(format!("v{version}"));
            new["tags"] = json!([{"tag":version.to_string()}]);
            save(&path, &old, new)?;
        }
        let h = history(&db, &id)?;
        assert_eq!(h.len(), 5);
        assert_eq!(h[4]["title"], "v2");
        save(&path, &data(&db, &id)?, h[4].clone())?;
        assert_eq!(data(&db, &id)?["tags"][0]["tag"], "2");
        assert_eq!(
            db.query_row("SELECT count(*) FROM outbox", [], |r| r.get::<_, i64>(0))?,
            0
        );
        assert!(
            crate::Library::open(&path, false)?
                .publications
                .iter()
                .any(|i| i.id == id && i.title == "v2")
        );
        Ok(())
    }
}
