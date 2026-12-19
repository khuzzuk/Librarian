use super::{Draft, Field};
use crate::{inbox, materials::isbn_keys};
use eframe::egui;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::mpsc,
};

pub(super) fn keys(value: &str) -> BTreeSet<String> {
    let mut keys = inbox::isbns(value);
    keys.extend(isbn_keys(value));
    keys
}

pub(super) fn choices(field: &Field) -> BTreeSet<String> {
    let mut numbers = keys(&field.value);
    numbers.extend(field.candidates.keys().cloned());
    numbers
}

pub(super) fn collect(out: &mut BTreeMap<String, String>, text: &str, source: &str) {
    for section in text.split("\n\n") {
        let heading = section
            .trim_start()
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .to_lowercase();
        if matches!(
            heading.trim_end_matches(':'),
            "bibliografia" | "bibliography" | "references" | "literatura cytowana"
        ) {
            break;
        }
        for number in inbox::isbns(section) {
            let evidence = section
                .lines()
                .find(|line| inbox::isbns(line).contains(&number))
                .map(|s| s.trim().chars().take(180).collect::<String>())
                .unwrap_or_else(|| number.clone());
            out.entry(number)
                .or_insert_with(|| format!("{source} · {evidence}"));
        }
    }
}

pub(super) fn recover(draft: &mut Draft, candidates: BTreeMap<String, String>) {
    if candidates.is_empty() {
        return;
    }
    let field = draft.fields.entry("ISBN".into()).or_default();
    field.candidates.extend(candidates);
    if !keys(&field.value)
        .iter()
        .any(|key| field.candidates.contains_key(key))
    {
        field.value = field
            .candidates
            .keys()
            .cloned()
            .collect::<Vec<_>>()
            .join("; ");
        field.source = field
            .candidates
            .values()
            .cloned()
            .collect::<Vec<_>>()
            .join("\n");
        field.read_value = field.value.clone();
        field.snippet.clear();
        field.unverified_text.clear();
        field.region = None;
        field.scan = None;
        field.texture = None;
    }
}

enum Event {
    Status(String),
    Finished(Vec<Value>),
}

#[derive(Default)]
pub(super) struct Lookup {
    isbn: String,
    pending: Option<mpsc::Receiver<Event>>,
    status: String,
    records: Vec<Value>,
}

impl Lookup {
    pub(super) fn start(&mut self, ctx: &egui::Context, isbn: String) {
        let (tx, rx) = mpsc::channel();
        *self = Self {
            isbn: isbn.clone(),
            pending: Some(rx),
            status: format!("Szukanie wydania {isbn}…"),
            records: vec![],
        };
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let records = inbox::editions(&isbn, |status| {
                let active = tx.send(Event::Status(status)).is_ok();
                ctx.request_repaint();
                active
            });
            let _ = tx.send(Event::Finished(records));
            ctx.request_repaint();
        });
    }
    pub(super) fn show(&mut self, ui: &mut egui::Ui, draft: &mut Draft) {
        let Some(field) = draft.fields.get_mut("ISBN") else {
            return;
        };
        let numbers = choices(field);
        if !self.isbn.is_empty() && !numbers.contains(&self.isbn) {
            *self = Self::default();
        }
        if numbers.is_empty() {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            for number in &numbers {
                if ui
                    .add_enabled(
                        self.pending.is_none() || number != &self.isbn,
                        egui::Button::new(format!("Szukaj ISBN {number}")),
                    )
                    .clicked()
                {
                    if numbers.len() > 1 {
                        field.value = number.clone();
                        if let Some(source) = field.candidates.get(number) {
                            field.source = source.clone();
                        }
                    }
                    self.start(ui.ctx(), number.clone());
                }
                crate::chapters::worldcat_link(ui, number);
            }
        });
        if let Some(rx) = &self.pending {
            while let Ok(event) = rx.try_recv() {
                match event {
                    Event::Status(s) => self.status = s,
                    Event::Finished(rows) => {
                        if rows.is_empty() {
                            self.status = format!(
                                "Brak potwierdzonego wydania dla {}. {}",
                                self.isbn, self.status
                            );
                        } else {
                            self.status = format!("Znalezione wydania dla ISBN {}", self.isbn);
                        }
                        self.records = rows;
                        self.pending = None;
                        break;
                    }
                }
            }
        }
        if !self.status.is_empty() {
            ui.label(&self.status);
        }
        for (i, record) in self.records.iter().enumerate() {
            ui.push_id(i, |ui| {
                ui.label(format!(
                    "{} · {} · {}",
                    record["libraryCatalog"].as_str().unwrap_or(""),
                    record["title"].as_str().unwrap_or(""),
                    record["date"].as_str().unwrap_or("")
                ));
                if ui
                    .add_enabled(
                        draft
                            .fields
                            .get("ISBN")
                            .is_some_and(|f| keys(&f.value).contains(&self.isbn)),
                        egui::Button::new("Uzupełnij puste pola"),
                    )
                    .clicked()
                {
                    fill(draft, record);
                }
            });
        }
    }
}

fn fill(draft: &mut Draft, record: &Value) {
    let source = record["libraryCatalog"].as_str().unwrap_or("Katalog");
    let book = matches!(draft.kind.as_str(), "book" | "document");
    for &(key, _) in super::FIELDS {
        let from = if key == "bookTitle" && draft.kind == "bookSection" {
            "title"
        } else {
            key
        };
        if !book && !matches!(key, "ISBN" | "publisher" | "place" | "bookTitle") {
            continue;
        }
        if let Some(value) = record[from].as_str().filter(|s| !s.trim().is_empty())
            && draft
                .fields
                .get(key)
                .is_none_or(|f| f.value.trim().is_empty())
        {
            let value = match key {
                "date" => super::normalize::year_only(value),
                "edition" => super::normalize::edition_number(value),
                _ => value.into(),
            };
            if value.is_empty() {
                continue;
            }
            draft.fields.insert(
                key.into(),
                Field {
                    value,
                    source: source.into(),
                    ..Default::default()
                },
            );
        }
    }
    if book
        && draft.creators.is_empty()
        && let Some(people) = record["creators"].as_array()
    {
        draft.creators = people.clone();
        draft.creator_source = source.into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn chapter() -> Draft {
        serde_json::from_value(json!({"kind":"bookSection","fields":{"title":{"value":"Rozdział pierwszy","source":"AI"}},"creators":[],"creator_source":""})).unwrap()
    }

    #[test]
    fn recover_missing_isbn_and_compare_editions_without_replacing_chapter() {
        let mut candidates = BTreeMap::new();
        collect(
            &mut candidates,
            "ISBN-10: 0-306-40615-2\nISBN 978–0–306–40615–7\nISBN 978-0-13-110362-7\nISBN 9780306406156\n\nReferences\nISBN 9780198269861",
            "PDF · strona 2",
        );
        let mut draft = chapter();
        recover(&mut draft, candidates);
        assert_eq!(
            choices(&draft.fields["ISBN"]),
            BTreeSet::from(["9780306406157".into(), "9780131103627".into()])
        );
        assert!(draft.fields["ISBN"].source.contains("strona 2"));
        fill(
            &mut draft,
            &json!({"ISBN":"9780131103627","title":"Książka","publisher":"Wydawca","creators":[{"name":"Autor książki"}],"libraryCatalog":"K10plus"}),
        );
        assert_eq!(draft.fields["title"].value, "Rozdział pierwszy");
        assert_eq!(draft.fields["bookTitle"].value, "Książka");
        assert_eq!(draft.fields["publisher"].source, "K10plus");
        assert!(draft.creators.is_empty());
    }

    #[test]
    #[ignore = "Wymaga lokalnego modelu, Popplera i dostępu do katalogów ISBN"]
    fn real_scan_and_catalogue() -> anyhow::Result<()> {
        use super::super::Inference;
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("isbn.pdf");
        let old = "Ala testowa) Tj 0 -45 Td (Ala druga";
        let line = format!("{:<width$}", "ISBN 978-0-13-110362-7", width = old.len());
        std::fs::write(&path, crate::pdf::tests::fixture().replace(old, &line))?;
        let spec = super::super::ModelSpec::resolve(
            &std::env::var("LIBRARIAN_TEST_MODEL").unwrap_or_default(),
        );
        let engine = Inference::start(
            std::path::Path::new(&std::env::var("LIBRARIAN_TEST_INSTALL")?),
            spec,
        )?;
        let mut draft = chapter();
        let image = crate::pdf::page_png(&path, 0)?;
        let content = json!([{"type":"image_url","image_url":{"url":format!("data:image/png;base64,{}",base64::Engine::encode(&base64::engine::general_purpose::STANDARD,&image))}}]);
        engine.scan_isbn(&mut draft, content.as_array().unwrap(), &[(1, image)]);
        assert_eq!(
            choices(&draft.fields["ISBN"]),
            BTreeSet::from(["9780131103627".into()])
        );
        let mut panel = super::super::Panel::file(&path)?;
        let lib = crate::Library::open(&dir.path().join("test.db"), true)?;
        let (tx, rx) = mpsc::channel();
        panel.pending = Some(rx);
        tx.send(Ok(super::super::Done::Draft(draft))).unwrap();
        let ctx = egui::Context::default();
        let start = std::time::Instant::now();
        let mut share = 0.5;
        let mut model = spec.id.to_owned();
        loop {
            let _ = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    panel.show(
                        ui,
                        &lib,
                        &mut share,
                        &mut model,
                        &crate::editor::default_visible_fields(),
                    )
                });
            });
            assert!(panel.draft.is_some());
            if panel.lookup.pending.is_none() {
                break;
            }
            assert!(start.elapsed().as_secs() < 75, "{}", panel.lookup.status);
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        let editions = &panel.lookup.records;
        assert!(
            editions.iter().any(|r| r["ISBN"] == "9780131103627"
                && r["title"].as_str().is_some_and(|t| !t.is_empty()))
        );
        Ok(())
    }
}
