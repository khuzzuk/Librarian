use crate::{catalog, library::Library, query::fold, search_view};
use eframe::egui;
use std::collections::BTreeSet;

pub const PALETTE: &[(&str, [u8; 3])] = &[
    ("Szałwia", [192, 213, 192]),
    ("Oliwka", [207, 212, 169]),
    ("Mech", [177, 201, 168]),
    ("Mięta", [181, 222, 209]),
    ("Morski", [161, 206, 204]),
    ("Błękit", [183, 212, 228]),
    ("Atrament", [182, 198, 219]),
    ("Łupek", [195, 205, 211]),
    ("Lawenda", [210, 198, 225]),
    ("Wrzos", [218, 192, 211]),
    ("Pudrowy róż", [231, 199, 199]),
    ("Terakota", [226, 189, 169]),
    ("Miedź", [223, 199, 169]),
    ("Ochra", [231, 212, 162]),
    ("Pergamin", [236, 224, 193]),
    ("Piasek", [218, 209, 191]),
    ("Pistacja", [217, 226, 180]),
    ("Eukaliptus", [164, 196, 184]),
    ("Porcelana", [198, 221, 231]),
    ("Barwinek", [191, 194, 227]),
    ("Morela", [244, 205, 178]),
    ("Malwa", [226, 183, 199]),
];

// Palette indices are persisted in SQLite. Keep display order independent.
pub const HUE_ORDER: &[usize] = &[
    21, 10, // Malwa, Pudrowy róż
    11, 20, 12, // Terakota, Morela, Miedź
    15, 14, 13, // Piasek, Pergamin, Ochra
    1, 16, 2, 0, // Oliwka, Pistacja, Mech, Szałwia
    17, 3, 4, // Eukaliptus, Mięta, Morski
    18, 5, 7, 6, // Porcelana, Błękit, Łupek, Atrament
    19, 8, 9, // Barwinek, Lawenda, Wrzos
];

pub fn hue_rank(index: Option<&usize>) -> Option<usize> {
    index.and_then(|id| HUE_ORDER.iter().position(|color| color == id))
}

pub fn color(index: Option<&usize>) -> egui::Color32 {
    index
        .and_then(|i| PALETTE.get(*i))
        .map_or(catalog::NAV, |(_, [r, g, b])| {
            egui::Color32::from_rgb(*r, *g, *b)
        })
}

#[derive(Default)]
pub struct TagInput {
    record: Option<String>,
    text: String,
    choices: Vec<String>,
    cursor: Option<usize>,
    confirm: Option<String>,
    focus: bool,
    pub advance: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hue_order_covers_every_stored_color_once() {
        assert_eq!(HUE_ORDER.len(), PALETTE.len());
        for id in 0..PALETTE.len() {
            assert!(hue_rank(Some(&id)).is_some());
        }
        assert_eq!(hue_rank(Some(&5)), hue_rank(Some(&18)).map(|rank| rank + 1));
        assert_eq!(hue_rank(None), None);
    }
    #[test]
    fn arrows_accept_a_suggestion_and_plain_enter_waits_for_confirmation() {
        let ctx = egui::Context::default();
        let mut picker = TagInput {
            record: Some("A".into()),
            focus: true,
            choices: vec!["Historia".into(), "Historie".into()],
            ..Default::default()
        };
        let frame = |picker: &mut TagInput, events| {
            let mut value = None;
            let _ = ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        value = picker.input(ui, "A");
                    });
                },
            );
            value
        };
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };
        frame(&mut picker, vec![]);
        frame(&mut picker, vec![egui::Event::Text("his".into())]);
        frame(&mut picker, vec![key(egui::Key::ArrowDown)]);
        frame(&mut picker, vec![key(egui::Key::ArrowDown)]);
        assert_eq!(
            frame(&mut picker, vec![key(egui::Key::Enter)]).as_deref(),
            Some("Historie")
        );
        picker.saved("Historie");
        frame(&mut picker, vec![]);
        frame(&mut picker, vec![egui::Event::Text("Nowy".into())]);
        assert!(frame(&mut picker, vec![key(egui::Key::Enter)]).is_none());
        assert_eq!(picker.confirm.as_deref(), Some("Nowy"));
        assert!(frame(&mut picker, vec![key(egui::Key::Escape)]).is_none());
        assert!(picker.confirm.is_none());
        assert!(picker.record.is_none());
        picker.record = Some("A".into());
        picker.focus = true;
        frame(&mut picker, vec![]);
        assert!(frame(&mut picker, vec![key(egui::Key::Tab)]).is_none());
        assert!(picker.advance);
        assert!(picker.record.is_none());
    }
}

impl TagInput {
    pub fn saved(&mut self, name: &str) {
        self.choices.retain(|choice| choice != name);
        self.text.clear();
        self.cursor = None;
        self.confirm = None;
        self.focus = true;
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        lib: &Library,
        id: &str,
        assigned: &[&str],
    ) -> Option<String> {
        if self.record.as_deref() != Some(id) {
            if self.record.is_some() {
                *self = Self::default();
            }
            if ui.small_button("+").on_hover_text("Dodaj tag").clicked() {
                self.record = Some(id.into());
                self.focus = true;
                let mut names = BTreeSet::new();
                names.extend(lib.tag_tree.names());
                for (key, fields) in &lib.details {
                    if !lib.trash.contains_key(key) {
                        names.extend(search_view::tags(fields));
                    }
                }
                self.choices = names
                    .into_iter()
                    .filter(|n| !assigned.contains(n))
                    .map(str::to_owned)
                    .collect();
            }
            if self.focus {
                ui.ctx().request_repaint();
            }
            return None;
        }
        ui.vertical(|ui| self.input(ui, id)).inner
    }

    fn input(&mut self, ui: &mut egui::Ui, id: &str) -> Option<String> {
        let mut add = None;
        let mut cancel;
        if let Some(name) = &self.confirm {
            ui.label(format!("Dodać tag „{name}”?"));
            cancel = ui
                .horizontal_wrapped(|ui| {
                    let size = crate::catalog::button_group_size(ui, &["Potwierdź", "Anuluj"]);
                    let confirm =
                        ui.add(crate::catalog::confirm_button("Potwierdź").min_size(size));
                    if std::mem::take(&mut self.focus) {
                        confirm.request_focus();
                    }
                    if confirm.clicked() {
                        add = Some(name.clone());
                    }
                    ui.add(egui::Button::new("Anuluj").min_size(size)).clicked()
                })
                .inner
                || ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        } else {
            let field = ui.make_persistent_id(("add-tag", id));
            let key = |k| {
                ui.memory(|m| m.has_focus(field))
                    && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, k))
            };
            let down = key(egui::Key::ArrowDown);
            let up = key(egui::Key::ArrowUp);
            let enter = key(egui::Key::Enter);
            if key(egui::Key::Tab) {
                *self = Self {
                    advance: true,
                    ..Default::default()
                };
                return None;
            }
            let editing = ui.memory(|m| {
                m.has_focus(field) || (m.had_focus_last_frame(field) && m.focused().is_none())
            });
            cancel = editing
                && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
            let response = ui.add(
                egui::TextEdit::singleline(&mut self.text)
                    .id(field)
                    .desired_width(145.)
                    .hint_text("Wpisz tag…"),
            );
            if std::mem::take(&mut self.focus) {
                response.request_focus();
            }
            if response.changed() {
                self.cursor = None;
            }
            let needle = fold(self.text.trim());
            let matches: Vec<_> = self
                .choices
                .iter()
                .filter(|v| !needle.is_empty() && fold(v).contains(&needle))
                .collect();
            if !matches.is_empty() {
                if down {
                    self.cursor = Some(self.cursor.map_or(0, |i| (i + 1).min(matches.len() - 1)));
                }
                if up {
                    self.cursor = Some(self.cursor.unwrap_or(1).saturating_sub(1));
                }
            }
            if enter && !self.text.trim().is_empty() {
                if let Some(name) = self.cursor.and_then(|i| matches.get(i)) {
                    add = Some((**name).clone());
                } else {
                    let mut exact = matches.iter().copied().filter(|n| fold(n) == needle);
                    self.confirm = Some(match (exact.next(), exact.next()) {
                        (Some(name), None) => name.clone(),
                        _ => self.text.trim().to_owned(),
                    });
                    self.focus = true;
                }
            }
            if !matches.is_empty() {
                egui::ScrollArea::vertical()
                    .id_salt(("tag-options", id))
                    .max_height(130.)
                    .show(ui, |ui| {
                        for (i, name) in matches.iter().enumerate() {
                            let option = ui.selectable_label(self.cursor == Some(i), name.as_str());
                            if (down || up) && self.cursor == Some(i) {
                                option.scroll_to_me(None);
                            }
                            if option.clicked() {
                                add = Some((**name).clone());
                            }
                        }
                    });
            }
            cancel |= ui.small_button("×").on_hover_text("Anuluj").clicked();
        }
        if cancel {
            *self = Self::default();
        }
        add
    }
}
