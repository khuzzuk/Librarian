use crate::{COLUMN_KEYS, COLUMNS, Publication, extra_fields, record};
use std::{collections::HashMap, sync::LazyLock};

pub struct Column {
    pub key: String,
    pub label: String,
}

pub static ALL: LazyLock<Vec<Column>> = LazyLock::new(|| {
    let locale = &record::schema()["locales"]["pl-PL"];
    let mut list: Vec<_> = COLUMN_KEYS
        .iter()
        .zip(COLUMNS)
        .map(|(key, label)| Column {
            key: (*key).into(),
            label: label.into(),
        })
        .collect();
    for &key in extra_fields::names()
        .iter()
        .chain(std::iter::once(&"dateModified"))
    {
        if matches!(key, "title" | "publisher" | "DOI") {
            continue;
        }
        list.push(Column {
            key: format!("field:{key}"),
            label: locale["fields"][key].as_str().unwrap_or(key).into(),
        });
    }
    for (role, label) in locale["creatorTypes"].as_object().unwrap() {
        if role != "author" {
            list.push(Column {
                key: format!("creator:{role}"),
                label: label.as_str().unwrap_or(role).into(),
            });
        }
    }
    for (key, label) in [
        ("catalogNumber", "Numer katalogowy (sygnatura)"),
        ("collections", "Kolekcje"),
        ("creators", "Wszyscy twórcy"),
    ] {
        list.push(Column {
            key: key.into(),
            label: label.into(),
        });
    }
    let mut counts = HashMap::new();
    for col in &list {
        *counts.entry(col.label.clone()).or_insert(0) += 1;
    }
    for col in &mut list[COLUMNS.len()..] {
        if counts[&col.label] > 1 {
            col.label = format!(
                "{} ({})",
                col.label,
                col.key.split(':').next_back().unwrap()
            );
        }
    }
    list[COLUMNS.len()..].sort_by_cached_key(|c| c.label.to_lowercase());
    list
});

pub fn defaults() -> Vec<bool> {
    (0..ALL.len()).map(|i| i < 4).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_schema_field_has_a_column_and_record_values_follow_the_editor() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("demo.db");
        let _lib = crate::Library::open(&path, true).unwrap();
        let db = crate::changes::database(&path).unwrap();
        let old = crate::changes::data(&db, "A").unwrap();
        let mut doc = old.clone();
        doc["extra"] = serde_json::json!("journalAbbreviation: Test J.");
        doc["creators"].as_array_mut().unwrap().push(
            serde_json::json!({"creatorType":"translator","firstName":"Anna","lastName":"Kot"}),
        );
        doc["archiveLocation"] = serde_json::json!("0042");
        crate::changes::save(&path, &old, doc).unwrap();
        let lib = crate::Library::open(&path, true).unwrap();
        let p = lib.publications.iter().find(|p| p.id == "A").unwrap();
        for field in extra_fields::names() {
            let key = match *field {
                "title" | "publisher" => field.to_string(),
                "DOI" => "doi".into(),
                key => format!("field:{key}"),
            };
            assert!(ALL.iter().any(|c| c.key == key), "{key}");
        }
        for (key, expected) in [
            ("field:journalAbbreviation", "Test J."),
            ("creator:translator", "Anna Kot"),
            ("catalogNumber", "0042"),
            ("field:ISBN", ""),
        ] {
            assert_eq!(
                p.cell(ALL.iter().position(|c| c.key == key).unwrap()),
                expected
            );
        }
    }
}

impl Publication {
    pub fn cell(&self, index: usize) -> &str {
        if index < COLUMNS.len() {
            crate::cells(self)[index]
        } else {
            self.column_values
                .get(&ALL[index].key)
                .map(String::as_str)
                .unwrap_or("")
        }
    }

    pub fn read_column_values(&mut self, data: &serde_json::Value) {
        let view = extra_fields::view(data);
        if let Some(fields) = view.as_object() {
            for (key, value) in fields {
                if let Some(text) = value.as_str().filter(|s| !s.is_empty()) {
                    match key.as_str() {
                        "publisher" => self.extra[1] = text.into(),
                        "DOI" => self.extra[3] = text.into(),
                        "dateModified" => {
                            self.column_values
                                .insert("field:dateModified".into(), text.into());
                        }
                        k if extra_fields::names().contains(k) && k != "title" => {
                            self.column_values.insert(format!("field:{k}"), text.into());
                        }
                        _ => {}
                    }
                }
            }
        }
        let mut roles: HashMap<&str, Vec<String>> = HashMap::new();
        let mut people = Vec::new();
        for person in data["creators"].as_array().into_iter().flatten() {
            let name = crate::editor::creator_name(person);
            if !name.is_empty() {
                people.push(name.clone());
                if let Some(role) = person["creatorType"].as_str() {
                    roles.entry(role).or_default().push(name);
                }
            }
        }
        if !people.is_empty() {
            self.column_values
                .insert("creators".into(), people.join(", "));
        }
        for (role, names) in roles {
            if role == "author" {
                self.extra[0] = names.join(", ");
            } else {
                self.column_values
                    .insert(format!("creator:{role}"), names.join(", "));
            }
        }
        if let crate::materials::Number::Valid(n) = crate::materials::catalog_number(
            data["archiveLocation"].as_str().unwrap_or(""),
            data["abstractNote"].as_str().unwrap_or(""),
        ) {
            self.column_values
                .insert("catalogNumber".into(), format!("{n:04}"));
        }
    }
}
