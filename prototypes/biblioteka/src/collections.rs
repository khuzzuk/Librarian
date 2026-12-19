use crate::changes;
use crate::library::{Library, Scope};
use anyhow::{Result, ensure};
use eframe::egui;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use std::collections::HashSet;
use std::path::Path;

#[derive(Clone, PartialEq, Debug)]
struct Position {
    name: String,
    parent: Option<String>,
}

fn local(db: &Connection, id: &str) -> Result<Option<Position>> {
    Ok(db
        .query_row("SELECT name,parent FROM collection WHERE id=?", [id], |r| {
            Ok(Position {
                name: r.get(0)?,
                parent: r.get(1)?,
            })
        })
        .optional()?)
}

fn upsert(tx: &Transaction, id: &str, pos: &Position) -> Result<()> {
    if let Some(parent) = &pos.parent {
        let cycle:bool=tx.query_row("WITH RECURSIVE ancestors(id) AS (SELECT ?1 UNION SELECT c.parent FROM collection AS c JOIN ancestors AS a ON c.id=a.id WHERE c.parent IS NOT NULL) SELECT EXISTS(SELECT 1 FROM ancestors WHERE id=?2)",params![parent,id],|r|r.get(0))?;
        ensure!(
            !cycle,
            "Kolekcja nie może zostać przeniesiona do siebie ani swojej podkolekcji."
        );
    }
    tx.execute("INSERT INTO collection(id,name,parent) VALUES(?,?,?) ON CONFLICT(id) DO UPDATE SET name=excluded.name,parent=excluded.parent",params![id,pos.name,pos.parent])?;
    Ok(())
}

fn edit(path: &Path, id: Option<&str>, before: Option<&Position>, after: &Position) -> Result<()> {
    ensure!(!after.name.trim().is_empty(), "Podaj nazwę kolekcji.");
    let mut db = changes::database(path)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let id = match id {
        Some(id) => id.to_owned(),
        None => tx.query_row(
            "SELECT replace(replace(upper(hex(randomblob(4))),'0','G'),'1','H')",
            [],
            |r| r.get::<_, String>(0),
        )?,
    };
    let current = local(&tx, &id)?;
    ensure!(
        current.as_ref() == before,
        "Kolekcja zmieniła się od otwarcia formularza."
    );
    if current.as_ref() == Some(after) {
        return Ok(());
    }
    if let Some(parent) = &after.parent {
        ensure!(
            local(&tx, parent)?.is_some(),
            "Kolekcja nadrzędna nie istnieje."
        );
    }
    upsert(&tx, &id, after)?;
    tx.commit()?;
    Ok(())
}

struct Form {
    id: Option<String>,
    before: Option<Position>,
    draft: Position,
}

#[derive(Default)]
pub struct CollectionEditor {
    form: Option<Form>,
    error: Option<String>,
}

impl CollectionEditor {
    pub fn begin_create(&mut self, parent: Option<String>) {
        self.error = None;
        self.form = Some(Form {
            id: None,
            before: None,
            draft: Position {
                name: String::new(),
                parent,
            },
        });
    }

    pub fn toolbar(&mut self, ui: &mut egui::Ui, lib: &Library, scope: &Scope) {
        let current = if let Scope::Collection(id) = scope {
            lib.collections.iter().find(|c| c.id == *id)
        } else {
            None
        };
        ui.menu_button("Kolekcje", |ui| {
            if ui.button("Utwórz kolekcję").clicked() {
                self.begin_create(current.map(|c| c.id.clone()));
                ui.close_menu();
            }
            if let Some(c) = current
                && ui.button("Zmień nazwę lub przenieś").clicked()
            {
                let pos = Position {
                    name: c.name.clone(),
                    parent: c.parent.clone(),
                };
                self.error = None;
                self.form = Some(Form {
                    id: Some(c.id.clone()),
                    before: Some(pos.clone()),
                    draft: pos,
                });
                ui.close_menu();
            }
        });
        if let Some(e) = &self.error {
            ui.colored_label(egui::Color32::DARK_RED, e);
        }
    }

    pub fn form_open(&self) -> bool {
        self.form.is_some()
    }

    pub fn show(&mut self, ui: &mut egui::Ui, lib: &Library) -> bool {
        let Some(form) = self.form.as_mut() else {
            return false;
        };
        let title = if form.id.is_some() {
            "Edycja kolekcji"
        } else {
            "Nowa kolekcja"
        };
        let mut open = true;
        let mut cancel = false;
        let mut save = false;
        crate::catalog::form(ui, title, &mut open, |ui| {
            ui.label("Nazwa");
            ui.text_edit_singleline(&mut form.draft.name);
            ui.label("Kolekcja nadrzędna");
            egui::ComboBox::from_id_salt("collection-parent")
                .selected_text(parent_name(lib, &form.draft.parent))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut form.draft.parent, None, "Poziom główny");
                    for c in &lib.collections {
                        if form
                            .id
                            .as_deref()
                            .is_none_or(|id| !descends_from(lib, &c.id, id))
                        {
                            ui.selectable_value(
                                &mut form.draft.parent,
                                Some(c.id.clone()),
                                collection_path(lib, &c.id),
                            );
                        }
                    }
                });
            ui.horizontal_wrapped(|ui| {
                let size = crate::catalog::button_group_size(ui, &["Zapisz", "Anuluj"]);
                save = ui
                    .add_enabled(
                        !form.draft.name.trim().is_empty(),
                        crate::catalog::confirm_button("Zapisz").min_size(size),
                    )
                    .clicked();
                cancel = ui.add(egui::Button::new("Anuluj").min_size(size)).clicked();
            });
        });
        if !open || cancel {
            self.form = None;
            return false;
        }
        if !save {
            return false;
        }
        form.draft.name = form.draft.name.trim().to_owned();
        match edit(
            &lib.path,
            form.id.as_deref(),
            form.before.as_ref(),
            &form.draft,
        ) {
            Ok(()) => {
                self.form = None;
                self.error = None;
                true
            }
            Err(e) => {
                self.error = Some(format!("{e:#}"));
                false
            }
        }
    }
}

pub(crate) fn ancestors<'a>(lib: &'a Library, id: &'a str) -> Vec<&'a crate::library::Collection> {
    let mut seen = HashSet::new();
    let mut chain = Vec::new();
    let mut current = Some(id);
    while let Some(key) = current {
        if !seen.insert(key) {
            break;
        }
        let Some(c) = lib.collections.iter().find(|c| c.id == key) else {
            break;
        };
        chain.push(c);
        current = c.parent.as_deref();
    }
    chain
}

fn descends_from(lib: &Library, id: &str, ancestor: &str) -> bool {
    ancestors(lib, id).iter().any(|c| c.id == ancestor)
}

pub(crate) fn collection_path(lib: &Library, id: &str) -> String {
    ancestors(lib, id)
        .into_iter()
        .rev()
        .map(|c| c.name.as_str())
        .collect::<Vec<_>>()
        .join(" / ")
}

fn parent_name(lib: &Library, parent: &Option<String>) -> String {
    parent
        .as_deref()
        .map(|id| collection_path(lib, id))
        .unwrap_or_else(|| "Poziom główny".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Result<(tempfile::TempDir, std::path::PathBuf, Connection)> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("collections.db");
        let db = changes::database(&path)?;
        db.execute_batch(include_str!("schema.sql"))?;
        db.execute_batch(include_str!("import.sql"))?;
        db.execute_batch(include_str!("collections.sql"))?;
        Ok((dir, path, db))
    }

    fn pos(name: &str, parent: Option<&str>) -> Position {
        Position {
            name: name.into(),
            parent: parent.map(str::to_owned),
        }
    }

    #[test]
    fn move_preserves_membership_and_rejects_cycles() -> Result<()> {
        let (_dir, path, mut db) = fixture()?;
        let tx = db.transaction()?;
        for (id, name, parent) in [
            ("A", "Root", None),
            ("B", "Branch", Some("A")),
            ("C", "Leaf", Some("B")),
        ] {
            upsert(&tx, id, &pos(name, parent))?;
        }
        tx.execute("INSERT INTO publication VALUES('P','t','','','')", [])?;
        tx.execute("INSERT INTO membership VALUES('P','B')", [])?;
        tx.commit()?;
        assert!(
            edit(
                &path,
                Some("A"),
                Some(&pos("Root", None)),
                &pos("Root", Some("C"))
            )
            .is_err()
        );
        edit(
            &path,
            Some("B"),
            Some(&pos("Branch", Some("A"))),
            &pos("Nowa", None),
        )?;
        assert_eq!(local(&db, "C")?.unwrap().parent.as_deref(), Some("B"));
        assert_eq!(
            db.query_row(
                "SELECT collection FROM membership WHERE publication='P'",
                [],
                |r| r.get::<_, String>(0)
            )?,
            "B"
        );
        assert_eq!(
            db.query_row("SELECT count(*) FROM collection_outbox", [], |r| r
                .get::<_, i64>(0))?,
            0
        );
        Ok(())
    }
}
