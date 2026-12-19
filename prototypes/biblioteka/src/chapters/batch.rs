use super::*;
use std::collections::BTreeSet;

pub(super) struct Batch {
    number: u16,
    rows: Vec<(bool, Value)>,
    parent: Option<String>,
    query: String,
    create: bool,
    error: String,
}

impl Review {
    pub fn open_batch(&mut self, lib: &Library, number: u16) {
        let mut batch = Batch {
            number,
            rows: vec![],
            parent: None,
            query: String::new(),
            create: false,
            error: String::new(),
        };
        if let Err(e) = batch.load(lib) {
            batch.error = e.to_string();
            batch.rows.clear();
        }
        self.batch = Some(batch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn groups_documents_without_isbn_and_keeps_unchecked_records() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("batch.db");
        Library::open(&path, true)?;
        let db = changes::database(&path)?;
        for id in ["A", "B", "C"] {
            let old = changes::data(&db, id)?;
            let mut item = old.clone();
            item["itemType"] = json!("document");
            item["ISBN"] = json!("");
            changes::set_catalog_number(&mut item, 68, &old)?;
            changes::save(&path, &old, item)?;
        }
        let lib = Library::open(&path, false)?;
        let mut review = Review::default();
        review.open_batch(&lib, 68);
        let batch = review.batch.as_mut().unwrap();
        assert_eq!(batch.rows.len(), 3);
        for (on, item) in &mut batch.rows {
            *on = item["key"] != "C";
        }
        batch.create = true;
        batch.query = "The Court and Court Society in Ancient Monarchies".into();
        batch.save(&path)?;
        let lib = Library::open(&path, false)?;
        let parent = lib.chapters.links["A"].0.clone();
        assert_eq!(lib.chapters.links["B"].0, parent);
        assert!(!lib.chapters.links.contains_key("C"));
        assert_eq!(changes::data(&db, "A")?["itemType"], "bookSection");
        review.open_batch(&lib, 68);
        let batch = review.batch.as_mut().unwrap();
        assert_eq!(batch.rows.len(), 1);
        batch.parent = Some(parent);
        batch.save(&path)?;
        let lib = Library::open(&path, false)?;
        assert!(
            lib.materials.owners[&68]
                .iter()
                .all(|id| !lib.materials.problems.contains_key(id))
        );
        Ok(())
    }
}

impl Batch {
    fn load(&mut self, lib: &Library) -> Result<()> {
        let db = changes::database(&lib.path)?;
        for id in lib.materials.owners.get(&self.number).into_iter().flatten() {
            if lib.trash.contains_key(id) || lib.chapters.links.contains_key(id) {
                continue;
            }
            let data = changes::data(&db, id)?;
            if matches!(data["itemType"].as_str(), Some("document" | "bookSection")) {
                self.rows.push((true, data));
            }
        }
        self.rows
            .sort_by_key(|(_, r)| r["title"].as_str().unwrap_or("").to_lowercase());
        Ok(())
    }

    fn save(&self, path: &Path) -> Result<()> {
        let chosen: Vec<_> = self
            .rows
            .iter()
            .filter(|(on, _)| *on)
            .map(|(_, r)| r)
            .collect();
        ensure!(!chosen.is_empty(), "Wybierz rozdziały.");
        let mut db = changes::database(path)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let index = Index::load(&tx)?;
        for old in &chosen {
            let id = old["key"].as_str().context("Brak klucza tekstu.")?;
            ensure!(!tx.query_row("SELECT EXISTS(SELECT 1 FROM book_text WHERE text_id=?1 UNION ALL SELECT 1 FROM trash WHERE item=?1)",[id], |r|r.get::<_,bool>(0))? && crate::record::number(old)==Some(self.number), "Zmieniono stan rozdziału. Otwórz grupę ponownie.");
        }
        let parent = if self.create {
            let title = self.query.trim();
            ensure!(!title.is_empty(), "Podaj tytuł książki.");
            ensure!(
                !index
                    .all_books
                    .iter()
                    .any(|b| b.title.to_lowercase() == title.to_lowercase()),
                "Książka o tym tytule już istnieje. Wybierz ją z biblioteki."
            );
            let collections: BTreeSet<_> = chosen.iter().flat_map(|r| collection_ids(r)).collect();
            let mut tags = BTreeMap::new();
            for tag in chosen
                .iter()
                .flat_map(|r| r["tags"].as_array().into_iter().flatten())
            {
                if let Some(name) = tag["tag"].as_str() {
                    tags.entry(name).or_insert(tag);
                }
            }
            let mut book = json!({"key":changes::new_key(&tx)?,"version":0,"itemType":"book","title":title,"creators":[],"collections":collections,"tags":tags.values().collect::<Vec<_>>(),"relations":{}});
            changes::set_catalog_number(&mut book, self.number, &Value::Null)?;
            changes::edit(&tx, &Value::Null, book.clone())?;
            book
        } else {
            let key = self.parent.as_deref().context("Wybierz książkę.")?;
            ensure!(
                index.all_books.iter().any(|b| b.id == key),
                "Książka jest niedostępna."
            );
            changes::data(&tx, key)?
        };
        let isbn = isbn_keys(parent["ISBN"].as_str().unwrap_or(""))
            .into_iter()
            .next()
            .unwrap_or_default();
        for old in chosen {
            link_text(
                &tx,
                old,
                &parent,
                parent["key"].as_str().context("Brak klucza książki.")?,
                &isbn,
                Role::Chapter,
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui, lib: &Library) -> (bool, bool) {
        let mut open = true;
        let mut saved = false;
        crate::catalog::form(
            ui,
            &format!("Rozdziały · {:04}", self.number),
            &mut open,
            |ui| {
                if self.rows.is_empty() {
                    ui.label("Brak niepowiązanych dokumentów lub rozdziałów.");
                }
                for (on, old) in &mut self.rows {
                    ui.checkbox(on, old["title"].as_str().unwrap_or("Bez tytułu"));
                }
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut self.create, false, "Książka z biblioteki");
                    ui.selectable_value(&mut self.create, true, "Nowa książka");
                });
                let hint = if self.create {
                    "Tytuł nowej książki"
                } else {
                    "Szukaj książki po tytule"
                };
                ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .hint_text(hint)
                        .desired_width(f32::INFINITY),
                );
                if !self.create
                    && let Some((_, first)) = self.rows.first()
                {
                    egui::ScrollArea::vertical()
                        .id_salt("batch-books")
                        .max_height(210.)
                        .show(ui, |ui| {
                            for b in
                                picker_books(lib, first["key"].as_str().unwrap_or(""), &self.query)
                            {
                                if ui
                                    .selectable_label(
                                        self.parent.as_ref() == Some(&b.id),
                                        picker_label(lib, &b.id, &b.title),
                                    )
                                    .clicked()
                                {
                                    self.parent = Some(b.id.clone());
                                }
                            }
                        });
                }
                let n = self.rows.iter().filter(|(on, _)| *on).count();
                let ready = n > 0
                    && if self.create {
                        !self.query.trim().is_empty()
                    } else {
                        self.parent.is_some()
                    };
                if ui
                    .add_enabled(
                        ready,
                        crate::catalog::confirm_button(format!("Zapisz rozdziały ({n})")),
                    )
                    .clicked()
                {
                    match self.save(&lib.path) {
                        Ok(()) => saved = true,
                        Err(e) => self.error = e.to_string(),
                    }
                }
                if !self.error.is_empty() {
                    ui.label(&self.error);
                }
            },
        );
        (open, saved)
    }
}
