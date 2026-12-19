use super::{Done, Draft, Field};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{collections::BTreeSet, path::Path};

pub(super) fn after_analysis(
    result: Result<Draft>,
    path: Option<&Path>,
    kind: String,
) -> Result<Done> {
    match (result, path) {
        (Err(error), Some(path)) => read(
            path,
            kind,
            Some(format!("Analiza AI nie powiodła się: {error:#}")),
        ),
        (Ok(draft), Some(path))
            if draft.fields.values().all(|f| f.value.trim().is_empty())
                && draft.creators.is_empty() =>
        {
            read(path, kind, Some("AI nie znalazło danych opisowych.".into()))
        }
        (other, _) => other.map(Done::Draft),
    }
}

pub(super) fn read(path: &Path, kind: String, reason: Option<String>) -> Result<Done> {
    ensure!(
        path.is_file(),
        "Wybrany plik PDF jest niedostępny: {}",
        path.display()
    );
    let mut message = reason.unwrap_or_default();
    let (record, numbers) = match crate::inbox::embedded_metadata(path) {
        Ok(data) => data,
        Err(error) => {
            message.push_str(&format!(" Nie udało się odczytać metadanych: {error:#}."));
            (Value::Null, BTreeSet::new())
        }
    };
    let draft = from_record(path, kind, &record, &numbers)?;
    message.push_str(" Przygotowano szkic z danych pliku.");
    Ok(Done::FileDraft(draft, message.trim().into()))
}

fn from_record(
    path: &Path,
    kind: String,
    record: &Value,
    numbers: &BTreeSet<String>,
) -> Result<Draft> {
    let field = |value: &str, source: &str| Field {
        value: value.trim().into(),
        source: source.into(),
        ..Default::default()
    };
    let mut fields = std::collections::BTreeMap::new();
    if let Some(obj) = record.as_object() {
        for (key, value) in obj {
            if crate::extra_fields::names().contains(key.as_str())
                && let Some(value) = value.as_str().filter(|s| !s.trim().is_empty())
            {
                fields.insert(key.clone(), field(value, "Metadane PDF"));
            }
        }
    }
    if !fields.contains_key("title") {
        let name = path
            .file_stem()
            .context("Brak nazwy pliku PDF.")?
            .to_string_lossy();
        fields.insert("title".into(), field(&name, "Nazwa pliku"));
    }
    if let Some(isbn) = numbers.first().filter(|_| numbers.len() == 1) {
        fields.insert("ISBN".into(), field(isbn, "Metadane PDF"));
    }
    let creators = record["creators"].as_array().cloned().unwrap_or_default();
    Ok(Draft {
        kind,
        fields,
        book_source: None,
        creator_source: if creators.is_empty() {
            String::new()
        } else {
            "Metadane PDF".into()
        },
        creators,
        tags: record["tags"].as_array().cloned().unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn embedded_title_wins_and_empty_title_uses_file_stem() -> Result<()> {
        let path = Path::new("Studium.II.pdf");
        let record = json!({"title":"Tytuł osadzony","creators":[{"name":"Anna Lis","creatorType":"author"}],"language":"pl","tags":[{"tag":"historia"}]});
        let draft = from_record(path, "document".into(), &record, &Default::default())?;
        let saved = draft.record()?;
        for key in ["title", "creators", "language", "tags"] {
            assert_eq!(saved[key], record[key]);
        }
        let draft = from_record(
            path,
            "document".into(),
            &json!({"title":"  "}),
            &Default::default(),
        )?;
        assert_eq!(draft.fields["title"].value, "Studium.II");
        assert_eq!(draft.fields["title"].source, "Nazwa pliku");
        Ok(())
    }

    #[test]
    fn failed_analysis_returns_reviewable_file_draft() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("Materiał.pdf");
        std::fs::write(
            &path,
            crate::pdf::tests::fixture_with_info(2, "<< /Title (Studium) /Author (Anna Lis) >>"),
        )?;
        let Done::FileDraft(draft, message) = after_analysis(
            Err(anyhow::anyhow!("awaria modelu")),
            Some(&path),
            "book".into(),
        )?
        else {
            panic!("brak szkicu pliku");
        };
        assert!(message.contains("awaria modelu"));
        let record = draft.record()?;
        assert_eq!(record["title"], "Studium");
        assert_eq!(record["creators"][0]["name"], "Anna Lis");
        let db = dir.path().join("library.db");
        let mut library = crate::Library::open(&db, false)?;
        library.materials.configure(&db, dir.path())?;
        let mut panel = crate::ai::Panel::file(&path)?;
        panel.draft = Some(draft);
        assert!(library.publications.is_empty() && path.is_file());
        panel
            .draft
            .as_mut()
            .unwrap()
            .fields
            .get_mut("title")
            .unwrap()
            .value = "Studium II".into();
        panel.save(&library, crate::ai::SaveAs::Book)?;
        let saved = crate::Library::open(&db, false)?;
        assert_eq!(saved.publications[0].title, "Studium II");
        assert!(dir.path().join("0001.pdf").is_file());
        Ok(())
    }
}
