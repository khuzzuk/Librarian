use crate::reader::EmbeddedPage;
use eframe::egui;
use std::path::Path;

#[derive(Default)]
pub(super) struct PdfPreview {
    reader: Option<EmbeddedPage>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_pages_and_saved_split() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("tekst.pdf");
        std::fs::write(&path, crate::pdf::tests::fixture_with_pages(2))?;
        let settings = dir.path().join("settings.json");
        let mut layout = crate::settings::Layout::load(settings.clone());
        let mut preview = PdfPreview::default();
        let ctx = egui::Context::default();
        let mut draw = |preview: &mut PdfPreview, width, events| {
            let mut editor = egui::Rect::NOTHING;
            let output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(width, 600.),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        editor = preview
                            .split(ui, &path, &mut layout.value.ai_pdf_preview_share)
                            .max_rect();
                    });
                },
            );
            let labels: Vec<_> = output
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Text(t) => Some(t.galley.text()),
                    _ => None,
                })
                .collect();
            let ready = labels.contains(&"Kopiuj zaznaczenie") && labels.contains(&"Cała strona");
            assert!(!labels.contains(&"Parowanie") && !labels.contains(&"Automatyczny"));
            let number = labels.iter().find_map(|s| s.parse::<usize>().ok());
            let button = |label| {
                output.shapes.iter().find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.text() == label => {
                        Some(t.pos + t.galley.size() * 0.5)
                    }
                    _ => None,
                })
            };
            (
                editor,
                button("Następna"),
                ready,
                number,
                button("+"),
                labels.iter().any(|label| label.ends_with('%')),
            )
        };
        let press = |pos, pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Default::default(),
        };
        for page in 0..2 {
            let start = std::time::Instant::now();
            let (editor, next, _, number, zoom_in, _) = loop {
                let frame = draw(&mut preview, 920., vec![]);
                if frame.2 {
                    break frame;
                }
                assert!(start.elapsed().as_secs() < 10);
                std::thread::sleep(std::time::Duration::from_millis(10));
            };
            assert_eq!(number, Some(page + 1));
            let next = next.unwrap();
            if page == 0 {
                draw(
                    &mut preview,
                    920.,
                    vec![egui::Event::PointerMoved(next), press(next, true)],
                );
                draw(&mut preview, 920., vec![press(next, false)]);
            } else {
                let plus = zoom_in.unwrap();
                draw(
                    &mut preview,
                    920.,
                    vec![egui::Event::PointerMoved(plus), press(plus, true)],
                );
                draw(&mut preview, 920., vec![press(plus, false)]);
                assert!(draw(&mut preview, 920., vec![]).5);
                let from = editor.right_center() + egui::vec2(4., 0.);
                let to = from - egui::vec2(100., 0.);
                draw(
                    &mut preview,
                    920.,
                    vec![egui::Event::PointerMoved(from), press(from, true)],
                );
                draw(&mut preview, 920., vec![egui::Event::PointerMoved(to)]);
                draw(&mut preview, 920., vec![press(to, false)]);
            }
        }
        let (narrow, ..) = draw(&mut preview, 420., vec![]);
        assert!(narrow.width() > 390. && narrow.height() < 350.);
        assert!(layout.value.ai_pdf_preview_share > 0.5);
        layout.save();
        assert_eq!(
            crate::settings::Layout::load(settings)
                .value
                .ai_pdf_preview_share,
            layout.value.ai_pdf_preview_share
        );
        Ok(())
    }
}

impl PdfPreview {
    pub fn split(&mut self, ui: &mut egui::Ui, path: &Path, share: &mut f32) -> egui::Ui {
        let rect = ui.available_rect_before_wrap();
        let horizontal = rect.width() >= 650.;
        let extent = if horizontal {
            rect.width()
        } else {
            rect.height()
        };
        let usable = (extent - 8.).max(1.);
        let mut form = rect;
        let mut preview = rect;
        let cut = usable * (1. - *share);
        if horizontal {
            form.max.x = rect.left() + cut;
            preview.min.x = form.right() + 8.;
        } else {
            form.max.y = rect.top() + cut;
            preview.min.y = form.bottom() + 8.;
        }
        let divider = if horizontal {
            egui::Rect::from_min_max(form.right_top(), preview.left_bottom())
        } else {
            egui::Rect::from_min_max(form.left_bottom(), preview.right_top())
        };
        let drag = ui
            .interact(divider, ui.id().with("ai_pdf_divider"), egui::Sense::drag())
            .on_hover_cursor(if horizontal {
                egui::CursorIcon::ResizeHorizontal
            } else {
                egui::CursorIcon::ResizeVertical
            });
        if drag.dragged() {
            let delta = if horizontal {
                drag.drag_delta().x
            } else {
                drag.drag_delta().y
            };
            *share = (*share - delta / usable).clamp(0.20, 0.65);
            ui.ctx().request_repaint();
        }
        let stroke = ui.style().interact(&drag).bg_stroke;
        if horizontal {
            ui.painter()
                .vline(divider.center().x, divider.y_range(), stroke);
        } else {
            ui.painter()
                .hline(divider.x_range(), divider.center().y, stroke);
        }
        let mut pane = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("ai_pdf_preview")
                .max_rect(preview),
        );
        pane.set_clip_rect(ui.clip_rect().intersect(preview));
        self.reader
            .get_or_insert_with(|| EmbeddedPage::new(path))
            .show(&mut pane);
        let mut editor = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("ai_pdf_editor")
                .max_rect(form),
        );
        editor.set_clip_rect(ui.clip_rect().intersect(form));
        editor
    }
}
