use crate::{
    material_view,
    materials::{Materials, Number},
    pdf,
};
use eframe::egui;
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, TryRecvError},
};

type Record = serde_json::Map<String, serde_json::Value>;
struct FileMetadata {
    properties: anyhow::Result<Vec<(&'static str, String)>>,
    record: anyhow::Result<Option<Record>>,
}
type Fields = Result<FileMetadata, String>;

#[derive(Default)]
pub struct Metadata {
    pub write_request: Option<PathBuf>,
    pub message: String,
    publication: Option<String>,
    file: Option<PathBuf>,
    result: Option<Fields>,
    worker: Option<(PathBuf, Receiver<Fields>)>,
}

impl Metadata {
    pub fn refresh(&mut self) {
        self.worker = None;
        self.result = None;
        self.message.clear();
    }

    pub fn show(&mut self, ui: &mut egui::Ui, selected: Option<&str>, materials: &Materials) {
        if self.publication.as_deref() != selected {
            self.publication = selected.map(str::to_owned);
            self.file = None;
            self.result = None;
            self.message.clear();
        }
        let Some(id) = selected else {
            ui.weak("Zaznacz publikację, aby zobaczyć metadane PDF.");
            return;
        };
        if let Some(reason) = materials.problems.get(id) {
            ui.weak(reason);
            return;
        }
        let files = match materials.numbers.get(id) {
            Some(Number::Valid(n)) => materials.files.get(n),
            _ => None,
        };
        let mut files = files
            .into_iter()
            .flatten()
            .filter(|p| material_view::is_pdf(p));
        let Some(first) = files.next() else {
            ui.weak("Brak powiązanego pliku PDF.");
            return;
        };
        let mut path = self
            .file
            .as_ref()
            .filter(|p| *p == first || files.clone().any(|f| f == *p))
            .unwrap_or(first)
            .clone();
        ui.horizontal_wrapped(|ui| {
            if files.clone().next().is_some() {
                egui::ComboBox::from_id_salt("metadata_pdf")
                    .selected_text(material_view::filename(&path))
                    .show_ui(ui, |ui| {
                        for file in std::iter::once(first).chain(files) {
                            ui.selectable_value(
                                &mut path,
                                file.clone(),
                                material_view::filename(file),
                            );
                        }
                    });
            } else {
                ui.strong(material_view::filename(&path));
            }
            if ui.small_button("Zapisz dane z opisu…").clicked() {
                self.write_request = Some(path.clone());
            }
        });
        if self.file.as_ref() != Some(&path) {
            self.message.clear();
            self.file = Some(path.clone());
            self.result = None;
        }
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
        if let Some((source, job)) = &self.worker {
            let result = match job.try_recv() {
                Ok(result) => Some(result),
                Err(TryRecvError::Disconnected) => Some(Err("Odczyt PDF został przerwany.".into())),
                Err(TryRecvError::Empty) => None,
            };
            if let Some(result) = result {
                if *source == path {
                    self.result = Some(result);
                }
                self.worker = None;
            }
        }
        match &self.result {
            Some(Ok(data)) => {
                match &data.record {
                    Ok(Some(record)) => show_record(ui, record),
                    Err(error) => {
                        ui.weak(format!("Nie udało się odczytać opisu XMP: {error}"));
                    }
                    Ok(None) => {}
                }
                match &data.properties {
                    Ok(fields) => show_fields(ui, fields),
                    Err(error) => {
                        ui.weak(format!("Nie udało się odczytać właściwości PDF: {error}"));
                    }
                }
            }
            Some(Err(error)) => {
                ui.weak(error);
            }
            None => {
                ui.weak("Odczytywanie metadanych PDF…");
                if self.worker.is_none() {
                    let (tx, rx) = mpsc::channel();
                    self.worker = Some((path.clone(), rx));
                    let ctx = ui.ctx().clone();
                    std::thread::spawn(move || {
                        let _ = tx.send(Ok(FileMetadata {
                            properties: pdf::metadata(&path),
                            record: pdf::embedded_description(&path),
                        }));
                        ctx.request_repaint();
                    });
                }
            }
        }
    }
}

fn show_record(ui: &mut egui::Ui, record: &Record) {
    ui.strong("Opis zapisany w PDF");
    let priority = [
        "title",
        "subject",
        "caseName",
        "itemType",
        "creators",
        "date",
        "ISBN",
        "DOI",
        "publisher",
        "language",
        "tags",
    ];
    let mut entries: Vec<_> = record
        .iter()
        .filter(|(_, v)| match v {
            serde_json::Value::Null => false,
            serde_json::Value::String(s) => !s.trim().is_empty(),
            serde_json::Value::Array(a) => !a.is_empty(),
            serde_json::Value::Object(o) => !o.is_empty(),
            _ => true,
        })
        .collect();
    entries.sort_by_key(|(k, _)| {
        priority
            .iter()
            .position(|p| p == k)
            .unwrap_or(priority.len())
    });
    let count = ((ui.available_width() / 230.) as usize).clamp(1, 6);
    for row in entries.chunks(count) {
        ui.columns(count, |columns| {
            for (ui, (key, value)) in columns.iter_mut().zip(row) {
                ui.weak(crate::editor::field_label(key));
                ui.add(egui::Label::new(crate::editor::display_value(key, value)).wrap());
            }
        });
    }
    ui.collapsing("Pełny rekord XMP", |ui| {
        if let Ok(raw) = serde_json::to_string_pretty(record) {
            ui.add(egui::Label::new(egui::RichText::new(raw).monospace()).wrap());
        }
    });
    ui.separator();
}

fn show_fields(ui: &mut egui::Ui, fields: &[(&str, String)]) {
    let sections: [(&str, &[&str]); 6] = [
        ("Dokument", &["Tytuł", "Autor"]),
        ("Tematyka", &["Temat", "Słowa kluczowe"]),
        ("Strony", &["Liczba stron", "Format strony"]),
        ("Plik", &["Rozmiar pliku", "Wersja PDF"]),
        ("Daty pliku", &["Utworzono", "Zmieniono"]),
        ("Oprogramowanie", &["Aplikacja", "Producent PDF"]),
    ];
    let sections: Vec<_> = sections
        .into_iter()
        .filter(|(_, labels)| fields.iter().any(|(label, _)| labels.contains(label)))
        .collect();
    let section = |ui: &mut egui::Ui, title: &str, labels: &[&str]| {
        ui.label(
            egui::RichText::new(title)
                .strong()
                .color(crate::catalog::TEAL),
        );
        ui.separator();
        let width = ui.available_width();
        egui::Grid::new(("pdf_fields", title))
            .num_columns(2)
            .max_col_width((width - 100.).max(60.))
            .spacing([8., 3.])
            .show(ui, |ui| {
                for label in labels {
                    if let Some((_, value)) = fields.iter().find(|(key, _)| key == label) {
                        ui.weak(*label);
                        ui.add(egui::Label::new(value).wrap());
                        ui.end_row();
                    }
                }
            });
    };
    let gap = ui.spacing().item_spacing.x;
    let count = (((ui.available_width() + gap) / (235. + gap)) as usize)
        .min(sections.len())
        .max(1);
    for row in sections.chunks(count) {
        ui.columns(count, |columns| {
            for (column, (title, labels)) in columns.iter_mut().zip(row) {
                section(column, title, labels);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_reflow_from_one_to_six_columns() {
        let fields = [
            "Tytuł",
            "Temat",
            "Format strony",
            "Rozmiar pliku",
            "Utworzono",
            "Aplikacja",
        ]
        .map(|k| (k, "wartość".to_owned()));
        for (width, expected) in [
            (400., 1),
            (600., 2),
            (840., 3),
            (1080., 4),
            (1280., 5),
            (1600., 6),
        ] {
            let ctx = egui::Context::default();
            let frame = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(width, 600.),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| show_fields(ui, &fields));
                },
            );
            let headings: Vec<_> = frame
                .shapes
                .into_iter()
                .filter_map(|s| match s.shape {
                    egui::Shape::Text(t)
                        if [
                            "Dokument",
                            "Tematyka",
                            "Strony",
                            "Plik",
                            "Daty pliku",
                            "Oprogramowanie",
                        ]
                        .contains(&t.galley.text()) =>
                    {
                        Some(t.pos)
                    }
                    _ => None,
                })
                .collect();
            assert_eq!(headings.len(), 6);
            assert_eq!(
                headings
                    .iter()
                    .filter(|p| (p.y - headings[0].y).abs() < 1.)
                    .count(),
                expected,
                "width={width}"
            );
        }
    }
}
