//! Lookup of bibliographic editions in one catalogue for a given ISBN.

use crate::materials::isbn_keys;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Source {
    NationalLibrary,
    K10plus,
    Crossref,
    OpenLibrary,
}
impl Source {
    pub(crate) const ALL: [Self; 4] = [
        Self::NationalLibrary,
        Self::K10plus,
        Self::OpenLibrary,
        Self::Crossref,
    ];
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::NationalLibrary => "Biblioteka Narodowa",
            Self::K10plus => "K10plus",
            Self::Crossref => "Crossref",
            Self::OpenLibrary => "Open Library",
        }
    }
}

pub(crate) fn fetch(isbn: &str, source: Source) -> Result<Vec<Value>> {
    ensure!(isbn_keys(isbn).iter().any(|k| k == isbn), "Błędny ISBN.");
    let client = reqwest::blocking::Client::builder()
        .user_agent("Librarian/1.0 (bibliographic edition lookup)")
        .timeout(Duration::from_secs(20))
        .build()?;
    if matches!(source, Source::NationalLibrary) {
        let xml = client
            .get("https://data.bn.org.pl/api/institutions/bibs.marcxml")
            .query(&[("isbnIssn", isbn), ("limit", "100")])
            .send()?
            .error_for_status()?
            .text()?;
        marc_books(&xml, isbn, source)
    } else if matches!(source, Source::K10plus) {
        let xml = client
            .get("https://sru.k10plus.de/opac-de-627")
            .query(&[
                ("version", "1.1"),
                ("operation", "searchRetrieve"),
                ("query", &format!("pica.isb={isbn}")),
                ("recordSchema", "marcxml"),
                ("maximumRecords", "25"),
            ])
            .send()?
            .error_for_status()?
            .text()?;
        marc_books(&xml, isbn, source)
    } else if matches!(source, Source::OpenLibrary) {
        let r = client
            .get(format!("https://openlibrary.org/isbn/{isbn}.json"))
            .send()?;
        if r.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(vec![]);
        }
        open_library(&r.error_for_status()?.json()?, isbn)
    } else {
        let filter =
            format!("isbn:{isbn},type:book,type:edited-book,type:monograph,type:reference-book");
        let v = client
            .get("https://api.crossref.org/works")
            .query(&[("filter", filter.as_str()), ("rows", "25")])
            .send()?
            .error_for_status()?
            .json()?;
        crossref(&v, isbn)
    }
}

fn strings(v: &Value) -> impl Iterator<Item = &str> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}
fn book(title: &str, subtitle: &str, isbn: &str, source: &str) -> Result<Value> {
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    ensure!(!title.is_empty(), "Wydanie nie ma tytułu.");
    let subtitle = subtitle.split_whitespace().collect::<Vec<_>>().join(" ");
    let title = if subtitle.is_empty() || title.ends_with(&subtitle) {
        title
    } else {
        format!("{}: {subtitle}", title.trim_end_matches(':'))
    };
    Ok(
        json!({"itemType":"book","title":title,"ISBN":isbn,"libraryCatalog":source,"creators":[],"tags":[],"relations":{},"collections":[]}),
    )
}
fn has_isbn(values: &Value, isbn: &str) -> bool {
    strings(values).flat_map(isbn_keys).any(|s| s == isbn)
}
fn crossref(v: &Value, isbn: &str) -> Result<Vec<Value>> {
    let mut books = Vec::new();
    for r in v["message"]["items"]
        .as_array()
        .context("Niepoprawna odpowiedź Crossref.")?
    {
        if !matches!(
            r["type"].as_str(),
            Some("book" | "edited-book" | "monograph" | "reference-book")
        ) || !has_isbn(&r["ISBN"], isbn)
        {
            continue;
        }
        let Some(title) = strings(&r["title"]).next() else {
            continue;
        };
        let mut b = book(
            title,
            strings(&r["subtitle"]).next().unwrap_or(""),
            isbn,
            "Crossref",
        )?;
        for (src, dst) in [
            ("publisher", "publisher"),
            ("DOI", "DOI"),
            ("edition-number", "edition"),
            ("publisher-location", "place"),
        ] {
            if let Some(s) = r[src].as_str() {
                b[dst] = json!(s.trim());
            }
        }
        if let Some(year) = ["published-print", "published", "issued"]
            .iter()
            .find_map(|k| r[*k].pointer("/date-parts/0/0").and_then(Value::as_i64))
        {
            b["date"] = json!(year.to_string());
        }
        for role in ["author", "editor"] {
            for p in r[role].as_array().into_iter().flatten() {
                let person = if let Some(last) = p["family"].as_str() {
                    json!({"creatorType":role,"lastName":last.trim().trim_end_matches(','),"firstName":p["given"].as_str().unwrap_or("").trim()})
                } else if let Some(name) = p["name"].as_str() {
                    json!({"creatorType":role,"name":name.trim()})
                } else {
                    continue;
                };
                b["creators"].as_array_mut().unwrap().push(person);
            }
        }
        books.push(b);
    }
    Ok(books)
}
fn open_library(r: &Value, isbn: &str) -> Result<Vec<Value>> {
    if !has_isbn(&r["isbn_10"], isbn) && !has_isbn(&r["isbn_13"], isbn) {
        return Ok(vec![]);
    }
    let mut b = book(
        r["title"].as_str().unwrap_or(""),
        r["subtitle"].as_str().unwrap_or(""),
        isbn,
        "Open Library",
    )?;
    for (from, to) in [
        ("publish_date", "date"),
        ("edition_name", "edition"),
        ("by_statement", "extra"),
    ] {
        if let Some(s) = r[from].as_str() {
            b[to] = json!(s.trim());
        }
    }
    for (from, to) in [("publish_places", "place"), ("publishers", "publisher")] {
        let text = strings(&r[from]).collect::<Vec<_>>().join("; ");
        if !text.is_empty() {
            b[to] = json!(text);
        }
    }
    if let Some(n) = r["number_of_pages"].as_u64() {
        b["numPages"] = json!(n.to_string());
    }
    b["url"] = json!(format!("https://openlibrary.org/isbn/{isbn}"));
    Ok(vec![b])
}
fn subfield<'a>(field: roxmltree::Node<'a, '_>, code: &str) -> Option<&'a str> {
    field
        .children()
        .find(|n| n.has_tag_name("subfield") && n.attribute("code") == Some(code))
        .and_then(|n| n.text())
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

pub(crate) const RELATED_CATALOG: &str = "K10plus · szkic z powiązanego wydania";

fn marc_books(xml: &str, isbn: &str, source: Source) -> Result<Vec<Value>> {
    let doc = roxmltree::Document::parse(xml)?;
    let bn = source == Source::NationalLibrary;
    if bn {
        ensure!(
            doc.root_element()
                .children()
                .any(|n| n.has_tag_name("collection")),
            "Niepoprawna odpowiedź katalogu BN."
        );
    }
    ensure!(
        !doc.descendants().any(|n| n.has_tag_name("diagnostic")),
        "Katalog odrzucił zapytanie SRU."
    );
    let mut books = Vec::new();
    for record in doc
        .descendants()
        .filter(|n| n.has_tag_name(("http://www.loc.gov/MARC21/slim", "record")))
    {
        let leader = record
            .children()
            .find(|n| n.has_tag_name("leader"))
            .and_then(|n| n.text())
            .unwrap_or("");
        if leader.as_bytes().get(7) != Some(&b'm')
            || !matches!(leader.as_bytes().get(6), Some(b'a' | b't'))
        {
            continue;
        }
        let fields = |tag: &'static str| {
            record
                .children()
                .filter(move |n| n.has_tag_name("datafield") && n.attribute("tag") == Some(tag))
        };
        let mut numbers = fields("020")
            .filter_map(|f| subfield(f, "a"))
            .flat_map(isbn_keys);
        let primary = numbers.next();
        if bn && primary.as_deref() != Some(isbn) && !numbers.any(|key| key == isbn) {
            continue;
        }
        let related = !bn && primary.as_deref() != Some(isbn);
        if related
            && !fields("776").any(|f| {
                f.children()
                    .filter(|n| n.has_tag_name("subfield") && n.attribute("code") == Some("z"))
                    .filter_map(|n| n.text())
                    .flat_map(isbn_keys)
                    .any(|key| key == isbn)
            })
        {
            continue;
        }
        let Some(t) = fields("245").next() else {
            continue;
        };
        let Some(title) = subfield(t, "a") else {
            continue;
        };
        let mut b = book(
            title.trim_end_matches([' ', ':', '/']),
            subfield(t, "b").unwrap_or("").trim_end_matches([' ', '/']),
            isbn,
            if related {
                RELATED_CATALOG
            } else {
                source.label()
            },
        )?;
        if bn {
            for part in t
                .children()
                .filter(|n| {
                    n.has_tag_name("subfield") && matches!(n.attribute("code"), Some("n" | "p"))
                })
                .filter_map(|n| n.text())
            {
                b["title"] = json!(format!(
                    "{} {}",
                    b["title"].as_str().unwrap(),
                    part.trim_end_matches([' ', '/'])
                ));
            }
        }
        if related {
            let origin = primary.as_deref().unwrap_or("brak głównego ISBN");
            b["extra"] = json!(format!(
                "Szkic na podstawie powiązanego wydania ({origin})."
            ));
        } else {
            if let Some(notes) = subfield(t, "c") {
                b["extra"] = json!(notes);
            }
            if let Some(pubinfo) = fields("264")
                .find(|n| n.attribute("ind2") == Some("1"))
                .or_else(|| fields("260").next())
            {
                for (code, key) in [("a", "place"), ("b", "publisher"), ("c", "date")] {
                    if let Some(v) = subfield(pubinfo, code) {
                        b[key] = json!(v.trim_end_matches([' ', ':', ',', ';']));
                    }
                }
            }
            if let Some(series) = fields("490").find_map(|f| subfield(f, "a")) {
                b["series"] = json!(series);
            }
        }
        for f in fields("100").chain(fields("700")) {
            if subfield(f, "t").is_some() {
                continue;
            }
            let role = match subfield(f, "4") {
                Some("trl") => "translator",
                Some("edt") => "editor",
                Some("aut") => "author",
                _ if bn && subfield(f, "e") == Some("Autor") => "author",
                _ if bn && subfield(f, "e") == Some("Tłumaczenie") => "translator",
                _ if bn && subfield(f, "e") == Some("Redakcja") => "editor",
                _ if f.attribute("tag") == Some("100") => "author",
                _ if subfield(f, "e").is_some_and(|s| s.starts_with("Übers")) => "translator",
                _ => continue,
            };
            let Some(name) = subfield(f, "a") else {
                continue;
            };
            let person = if let Some((last, first)) = name.split_once(',') {
                json!({"creatorType":role,"lastName":last.trim(),"firstName":first.trim().trim_end_matches(',')})
            } else {
                let full = [Some(name), subfield(f, "c")]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" ");
                json!({"creatorType":role,"lastName":full,"firstName":""})
            };
            let people = b["creators"].as_array_mut().unwrap();
            if !people.contains(&person) {
                people.push(person);
            }
        }
        if let Some(ppn) = record
            .children()
            .find(|n| n.has_tag_name("controlfield") && n.attribute("tag") == Some("001"))
            .and_then(|n| n.text())
        {
            let url = if bn {
                reqwest::Url::parse_with_params(
                    "https://data.bn.org.pl/api/institutions/bibs.json",
                    &[("id", ppn)],
                )?
                .to_string()
            } else {
                format!("https://uri.gbv.de/document/k10plus:ppn:{ppn}")
            };
            if related {
                b["extra"] = json!(format!("{} {}", b["extra"].as_str().unwrap_or(""), url));
            } else {
                b["url"] = json!(url);
            }
        }
        books.push(b);
    }
    Ok(books)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isbn_catalogues_start_with_bn() {
        assert_eq!(
            Source::ALL.map(Source::label),
            ["Biblioteka Narodowa", "K10plus", "Open Library", "Crossref"]
        );
    }

    #[test]
    #[ignore = "Wymaga połączenia z katalogiem Biblioteki Narodowej"]
    fn bn_imports_control_edition() -> Result<()> {
        let rows = fetch("9788365646156", Source::NationalLibrary)?;
        assert!(rows.iter().any(|b| {
            b["title"]
                .as_str()
                .is_some_and(|s| s.contains("Venus in furs"))
                && b["libraryCatalog"] == "Biblioteka Narodowa"
                && b["publisher"]
                    .as_str()
                    .is_some_and(|s| s.contains("Ze Słownikiem"))
        }));
        Ok(())
    }

    #[test]
    #[ignore = "Wymaga połączenia z katalogiem K10plus"]
    fn k10plus_finds_zonaras_2009() -> Result<()> {
        let results = fetch("9780415299091", Source::K10plus)?;
        assert!(results.iter().any(|b| b["date"] == "2009"
            && b["title"].as_str().unwrap().contains("Zonaras")
            && b["publisher"] == "Routledge"));
        assert!(!results.iter().any(|b| b["date"] == "2012"));
        Ok(())
    }

    #[test]
    #[ignore = "Wymaga połączenia z katalogiem K10plus"]
    fn k10plus_finds_cambridge_iran() -> Result<()> {
        let books = fetch("9780511467745", Source::K10plus)?;
        assert!(books.iter().any(|b| b["libraryCatalog"] == RELATED_CATALOG
            && b["title"].as_str().unwrap().contains("Seleucid")
            && b["ISBN"] == "9780511467745"
            && b["extra"].as_str().unwrap().contains("9781139054942")
            && b["date"].is_null()
            && b["publisher"].is_null()));
        Ok(())
    }

    #[test]
    fn catalogue_checks_primary_isbn_and_record_type() -> Result<()> {
        let xml = r#"<record xmlns="http://www.loc.gov/MARC21/slim"><leader>00000nam</leader><datafield tag="020"><subfield code="a">0-415-29909-8</subfield></datafield><datafield tag="020"><subfield code="a">9780415694322</subfield></datafield><datafield tag="245"><subfield code="a">Test :</subfield><subfield code="b">subtitle /</subfield></datafield></record>"#;
        assert_eq!(
            marc_books(xml, "9780415299091", Source::K10plus)?[0]["title"],
            "Test: subtitle"
        );
        assert!(marc_books(xml, "9780415694322", Source::K10plus)?.is_empty());
        assert!(
            marc_books(
                &xml.replace("00000nam", "00000nas"),
                "9780415299091",
                Source::K10plus
            )?
            .is_empty()
        );
        Ok(())
    }

    #[test]
    fn edition_sources_require_exact_isbn_and_normalize_roles() -> Result<()> {
        const ISBN: &str = "9780198269861";
        let item = json!({"type":"book","ISBN":[ISBN],"title":[" Apologetics   in the Roman Empire "],"subtitle":["Pagans, Jews, and Christians"],"editor":[{"family":"Goodman,","given":" Martin "}],"published-print":{"date-parts":[[1999]]},"publisher":"Oxford University Press"});
        let mut wrong = item.clone();
        wrong["ISBN"] = json!(["9780199265268"]);
        let mut chapter = item.clone();
        chapter["type"] = json!("book-chapter");
        let choices = crossref(&json!({"message":{"items":[wrong,chapter,item]}}), ISBN)?;
        assert_eq!(choices.len(), 1);
        let b = &choices[0];
        assert_eq!(
            b["title"],
            "Apologetics in the Roman Empire: Pagans, Jews, and Christians"
        );
        assert_eq!(b["date"], "1999");
        assert_eq!(
            b["creators"][0],
            json!({"creatorType":"editor","firstName":"Martin","lastName":"Goodman"})
        );
        let ol = json!({"title":"Apologetics","isbn_10":["0198269862"],"by_statement":"edited by M.J. Edwards","publishers":["Clarendon Press"],"number_of_pages":320});
        assert!(open_library(&ol, "9780199265268")?.is_empty());
        assert_eq!(open_library(&ol, ISBN)?[0]["numPages"], "320");
        Ok(())
    }
}
