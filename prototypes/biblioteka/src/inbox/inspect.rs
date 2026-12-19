use crate::{
    edition_lookup::{self, Source},
    materials::isbn_key,
    pdf, pdf_write,
};
use anyhow::Result;
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::Path};

pub fn isbns(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let chars: Vec<_> = text.chars().collect();
    let mut consumed = 0;
    for (i, &c) in chars.iter().enumerate() {
        if i < consumed || !c.is_ascii_digit() || (i > 0 && chars[i - 1].is_ascii_digit()) {
            continue;
        }
        let mut candidate = String::new();
        let mut matched = None;
        for (offset, &c) in chars[i..].iter().take(36).enumerate() {
            if c.is_ascii_digit() || matches!(c, 'x' | 'X') {
                candidate.push(c);
            } else if c.is_whitespace() || matches!(c, '-' | '‐' | '‑' | '–' | '—' | '\u{ad}')
            {
                continue;
            } else {
                break;
            }
            let len = candidate.len();
            if len == 10 || len == 13 {
                let end = i + offset + 1;
                let boundary = chars.get(end).is_none_or(|c| !c.is_alphanumeric());
                let labeled = || {
                    chars[i.saturating_sub(18)..i]
                        .iter()
                        .collect::<String>()
                        .to_ascii_uppercase()
                        .contains("ISBN")
                };
                if boundary
                    && (len == 13 || labeled())
                    && let Some(n) = isbn_key(&candidate)
                {
                    matched = Some((n, end));
                }
            }
            if len == 13 {
                break;
            }
        }
        if let Some((n, end)) = matched {
            found.insert(n);
            consumed = end;
        }
    }
    found
}

fn strings(v: &Value) -> Vec<&str> {
    if let Some(s) = v.as_str() {
        vec![s]
    } else {
        v.as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect()
    }
}
pub fn metadata(path: &Path) -> Result<(Value, BTreeSet<String>)> {
    let (mut record, numbers) = embedded_metadata(path)?;
    if record["title"].as_str().unwrap_or("").trim().is_empty() {
        record["title"] = json!(path.file_stem().unwrap_or_default().to_string_lossy());
    }
    Ok((record, numbers))
}

pub(crate) fn embedded_metadata(path: &Path) -> Result<(Value, BTreeSet<String>)> {
    let raw = pdf_write::read(path).or_else(|_| -> Result<Value> {
        let mut raw = json!({});
        for (label, value) in pdf::metadata(path)? {
            let key = match label {
                "Tytuł" => "PDF:Title",
                "Autor" => "PDF:Author",
                "Temat" => "PDF:Subject",
                "Słowa kluczowe" => "PDF:Keywords",
                "Liczba stron" => "PDF:PageCount",
                _ => continue,
            };
            raw[key] = json!(value);
        }
        Ok(raw)
    })?;
    let first = |keys: &[&str]| {
        keys.iter()
            .flat_map(|k| strings(&raw[k]))
            .find(|s| !s.trim().is_empty())
    };
    let authors = if raw["XMP-dc:Creator"].is_null() {
        strings(&raw["PDF:Author"])
            .into_iter()
            .flat_map(|s| s.split(';'))
            .collect()
    } else {
        strings(&raw["XMP-dc:Creator"])
    };
    let tags = if raw["XMP-dc:Subject"].is_null() {
        strings(&raw["PDF:Keywords"])
            .into_iter()
            .flat_map(|s| s.split(';'))
            .collect()
    } else {
        strings(&raw["XMP-dc:Subject"])
    };
    let mut record = json!({"itemType":"document","title":first(&["XMP-dc:Title","PDF:Title"]).unwrap_or(""),
        "abstractNote":first(&["XMP-dc:Description","PDF:Subject"]).unwrap_or(""),
        "creators":authors.into_iter().map(str::trim).filter(|s|!s.is_empty()).map(|name|json!({"creatorType":"author","name":name})).collect::<Vec<_>>(),
        "tags":tags.into_iter().map(str::trim).filter(|s|!s.is_empty()).map(|t|json!({"tag":t})).collect::<Vec<_>>(),"relations":{},"collections":[]});
    for (field, keys) in [
        ("language", &["XMP-dc:Language"][..]),
        ("publisher", &["XMP-dc:Publisher"][..]),
        ("DOI", &["XMP-prism:DOI", "PDF:DOI"][..]),
    ] {
        if let Some(s) = first(keys) {
            record[field] = json!(s);
        }
    }
    let mut numbers = BTreeSet::new();
    if let Some(count) = raw["PDF:PageCount"]
        .as_u64()
        .map(|n| n.to_string())
        .or_else(|| raw["PDF:PageCount"].as_str().map(str::to_owned))
    {
        record["numPages"] = json!(count);
    }
    for (key, value) in raw
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(k, _)| k.as_str() != "SourceFile")
    {
        for s in strings(value) {
            numbers.extend(isbns(&format!("{key}: {s}")));
        }
    }
    Ok((record, numbers))
}

pub(crate) fn editions(isbn: &str, status: impl FnMut(String) -> bool) -> Vec<Value> {
    first_matching_editions(isbn, Source::ALL, status, edition_lookup::fetch)
}

fn first_matching_editions(
    isbn: &str,
    sources: impl IntoIterator<Item = Source>,
    mut status: impl FnMut(String) -> bool,
    mut fetch: impl FnMut(&str, Source) -> Result<Vec<Value>>,
) -> Vec<Value> {
    let mut results = Vec::new();
    for source in sources {
        if !status(format!("ISBN {isbn} · {}", source.label())) {
            break;
        }
        match fetch(isbn, source) {
            Ok(rows) => results.extend(rows.into_iter().filter(|v| {
                v["libraryCatalog"].as_str() == Some(source.label())
                    && v["ISBN"].as_str().and_then(isbn_key).as_deref() == Some(isbn)
            })),
            Err(e) => {
                status(format!("{}: {e}", source.label()));
            }
        }
        if !results.is_empty() {
            break;
        }
    }
    results
}

pub fn front(path: &Path) -> Result<BTreeSet<String>> {
    let pages = pdf::page_count(path)?;
    Ok(isbns(&pdf::page_texts(path, 1, pages.min(6))?.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_lookup_stops_at_first_catalogue_with_exact_editions() {
        let isbn = "9780306406157";
        let mut queried = Vec::new();
        let expected = vec![
            json!({"ISBN":"0-306-40615-2","libraryCatalog":"Open Library","title":"A"}),
            json!({"ISBN":isbn,"libraryCatalog":"Open Library","title":"B"}),
        ];
        let results = first_matching_editions(
            isbn,
            Source::ALL,
            |_| true,
            |query, source| {
                assert_eq!(query, isbn);
                queried.push(source.label());
                match source {
                    Source::K10plus => Ok(vec![
                        json!({"ISBN":isbn,"libraryCatalog":edition_lookup::RELATED_CATALOG}),
                        json!({"ISBN":"9780198269861","libraryCatalog":"K10plus"}),
                    ]),
                    Source::OpenLibrary => Ok(expected.clone()),
                    Source::NationalLibrary => Ok(vec![]),
                    Source::Crossref => {
                        panic!("unexpected lookup")
                    }
                }
            },
        );
        assert_eq!(queried, ["Biblioteka Narodowa", "K10plus", "Open Library"]);
        assert_eq!(results, expected);
    }

    #[test]
    fn folder_lookup_continues_after_an_error_and_an_empty_result() {
        let isbn = "9780306406157";
        let mut status = Vec::new();
        let results = first_matching_editions(
            isbn,
            Source::ALL,
            |s| {
                status.push(s);
                true
            },
            |_, source| match source {
                Source::K10plus => anyhow::bail!("timeout"),
                Source::NationalLibrary => Ok(vec![]),
                Source::OpenLibrary => Ok(vec![]),
                Source::Crossref => Ok(vec![json!({"ISBN":isbn,"libraryCatalog":"Crossref"})]),
            },
        );
        assert_eq!(
            status,
            [
                format!("ISBN {isbn} · Biblioteka Narodowa"),
                format!("ISBN {isbn} · K10plus"),
                "K10plus: timeout".into(),
                format!("ISBN {isbn} · Open Library"),
                format!("ISBN {isbn} · Crossref"),
            ]
        );
        assert_eq!(results, [json!({"ISBN":isbn,"libraryCatalog":"Crossref"})]);
    }

    #[test]
    fn isbn_candidates_validate_checksum_and_deduplicate_editions() {
        let text = "ISBN-10: 0-306-40615-2; ISBN 978–0–306–40615–7.\nISBN 0-8044-2957-X.\nBłędny: 9780306406156";
        assert_eq!(
            isbns(text),
            BTreeSet::from(["9780306406157".into(), "9780804429573".into()])
        );
    }

    #[test]
    #[ignore = "korzysta z publicznych katalogów ISBN"]
    fn online_edition_for_verified_isbn() {
        use crate::inbox::{Row, Task};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.pdf");
        std::fs::write(&path,pdf::tests::fixture_with_info(2,"<< /Title (Local title) /Author (Test Author) /Keywords (ISBN 978-0-13-110362-7) >>")).unwrap();
        let mut row = Row::new(path);
        row.start(&eframe::egui::Context::default(), Task::Inspect);
        let start = std::time::Instant::now();
        while row.receiver.is_some() {
            row.poll();
            assert!(start.elapsed().as_secs() < 75, "{}", row.status);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert_eq!(row.drafts[0]["title"], "Local title");
        assert_eq!(row.drafts[0]["creators"][0]["name"], "Test Author");
        assert!(
            row.drafts
                .iter()
                .skip(1)
                .any(|r| r["ISBN"] == "9780131103627"
                    && r["title"].as_str().is_some_and(|s| !s.is_empty())),
            "{}",
            row.status
        );
    }
}
