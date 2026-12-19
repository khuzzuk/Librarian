use anyhow::{Context, Result, anyhow, ensure};
use rusqlite::{Transaction, params};
use serde_json::Value;
use std::collections::HashSet;

fn string<'a>(value: &'a Value, field: &str) -> Result<&'a str> {
    value[field]
        .as_str()
        .ok_or_else(|| anyhow!("Brak lub błędna wartość pola {field}."))
}

fn label<'a>(locale: &'a Value, group: &str, key: &'a str) -> &'a str {
    locale[group][key].as_str().unwrap_or(key)
}

struct Item<'a> {
    id: &'a str,
    kind: &'a str,
    title: &'a str,
    added: &'a str,
    year: &'a str,
    collections: HashSet<&'a str>,
    details: Vec<(String, String)>,
}

pub(crate) fn year_from_date(date: &str) -> Option<&str> {
    date.split(|c: char| !c.is_ascii_digit())
        .find(|s| s.len() == 4)
}

fn parse_item<'a>(raw: &'a Value, known: &HashSet<&str>, schema: &'a Value) -> Result<Item<'a>> {
    let locale = &schema["locales"]["pl-PL"];
    let data = &raw["data"];
    let id = string(raw, "key")?;
    ensure!(
        !id.is_empty() && data.get("key").is_none_or(|k| k.as_str() == Some(id)),
        "Niespójny klucz opisu."
    );
    let kind = string(data, "itemType")?;
    ensure!(!kind.is_empty(), "Brak typu publikacji.");
    let added = string(data, "dateAdded")?;
    let base_key = |base: &str| {
        schema["itemTypes"]
            .as_array()?
            .iter()
            .find(|t| t["itemType"] == kind)?["fields"]
            .as_array()?
            .iter()
            .find(|f| f["baseField"] == base)?
            .get("field")?
            .as_str()
    };
    let title = data
        .get(base_key("title").unwrap_or("title"))
        .or_else(|| data.get("title"))
        .map(Value::as_str)
        .unwrap_or(Some(""))
        .context("Błędny tytuł.")?;
    let mut collections = HashSet::new();
    for c in data["collections"]
        .as_array()
        .context("Błędna lista kolekcji.")?
    {
        let key = c.as_str().context("Błędny klucz kolekcji.")?;
        ensure!(known.contains(key), "Nieznana kolekcja {key}.");
        collections.insert(key);
    }
    let fields_view = crate::extra_fields::view(data);
    let mut details = Vec::new();
    if let Some(fields) = schema["itemTypes"]
        .as_array()
        .and_then(|types| types.iter().find(|t| t["itemType"] == kind))
        .and_then(|t| t["fields"].as_array())
    {
        for field in fields.iter().filter_map(|f| f["field"].as_str()) {
            if let Some(value) = fields_view.get(field) {
                ensure!(value.is_string(), "Błędna wartość pola {field}.");
            } else if field != "title" {
                details.push((label(locale, "fields", field).into(), String::new()));
            }
        }
    }
    for (field, val) in fields_view.as_object().context("Brak danych publikacji.")? {
        if matches!(
            field.as_str(),
            "itemType"
                | "key"
                | "title"
                | "dateAdded"
                | "version"
                | "tags"
                | "creators"
                | "collections"
                | "relations"
        ) {
            continue;
        }
        if let Some(text) = val.as_str() {
            details.push((label(locale, "fields", field).into(), text.into()));
        }
    }
    for c in data["creators"]
        .as_array()
        .context("Błędna lista twórców.")?
    {
        let role = string(c, "creatorType")?;
        let name = if let Some(n) = c.get("name") {
            n.as_str().context("Błędna nazwa twórcy.")?.to_owned()
        } else {
            format!("{} {}", string(c, "firstName")?, string(c, "lastName")?)
                .trim()
                .to_owned()
        };
        details.push((label(locale, "creatorTypes", role).into(), name));
    }
    for t in data["tags"].as_array().context("Błędna lista tagów.")? {
        details.push(("Tag".into(), string(t, "tag")?.into()));
    }
    let date = raw
        .pointer("/meta/parsedDate")
        .and_then(Value::as_str)
        .or_else(|| data[base_key("date").unwrap_or("date")].as_str())
        .unwrap_or("");
    let year = year_from_date(date).unwrap_or("");
    Ok(Item {
        id,
        kind: label(locale, "itemTypes", kind),
        title,
        added,
        year,
        collections,
        details,
    })
}

pub(crate) fn number(data: &Value) -> Option<u16> {
    match crate::materials::catalog_number(
        data["archiveLocation"].as_str().unwrap_or_default(),
        data["abstractNote"].as_str().unwrap_or_default(),
    ) {
        crate::materials::Number::Valid(n) => Some(n),
        _ => None,
    }
}

pub fn schema() -> &'static Value {
    static SCHEMA: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| {
        serde_json::from_str(include_str!("schema-pl.json")).expect("bundled bibliographic schema")
    });
    &SCHEMA
}

pub fn store_data(tx: &Transaction, data: &Value) -> Result<()> {
    let raw = serde_json::json!({"key":data["key"],"version":data["version"],"data":data});
    let ids = tx
        .prepare("SELECT id FROM collection")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let known = ids.iter().map(String::as_str).collect();
    let item = parse_item(&raw, &known, schema())?;
    write_item(tx, item, &raw)
}

fn write_item(tx: &Transaction, item: Item, raw: &Value) -> Result<()> {
    tx.execute("DELETE FROM membership WHERE publication=?", [item.id])?;
    tx.execute("DELETE FROM detail WHERE publication=?", [item.id])?;
    tx.execute(
        "INSERT INTO publication VALUES(?,?,?,?,?) ON CONFLICT(id) DO UPDATE SET title=excluded.title,year=excluded.year,kind=excluded.kind,added=excluded.added",
        params![item.id, item.title, item.year, item.kind, item.added],
    )?;
    tx.execute(
        "INSERT INTO zotero_record VALUES(?,?) ON CONFLICT(id) DO UPDATE SET body=excluded.body",
        params![item.id, raw.to_string()],
    )?;
    for c in item.collections {
        tx.execute("INSERT INTO membership VALUES(?,?)", params![item.id, c])?;
    }
    for (i, (field, v)) in item.details.iter().enumerate() {
        tx.execute(
            "INSERT INTO detail VALUES(?,?,?,?)",
            params![item.id, i64::try_from(i)?, field, v],
        )?;
    }
    Ok(())
}
