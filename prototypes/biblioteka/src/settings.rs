use eframe::egui;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::PathBuf,
    time::{Duration, Instant},
};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TagView {
    pub selected: std::collections::BTreeSet<String>,
    pub collapsed: std::collections::BTreeSet<String>,
    pub tag_input: String,
    pub tag_sort: Option<(usize, bool)>,
    pub order: [usize; 3],
    pub widths: [f32; 3],
}
impl Default for TagView {
    fn default() -> Self {
        Self {
            selected: Default::default(),
            collapsed: Default::default(),
            tag_input: String::new(),
            tag_sort: None,
            order: [0, 1, 2],
            widths: [0.54, 0.22, 0.24],
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct LibraryPosition {
    pub scope: crate::library::Scope,
    pub publication: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub client_mode: Option<bool>,
    pub import_folder: Option<PathBuf>,
    pub library_position: Option<LibraryPosition>,
    pub demo_position: Option<LibraryPosition>,
    pub tags: TagView,
    pub window_size: [f32; 2],
    pub maximized: bool,
    pub navigation_percent: f32,
    pub details_percent: f32,
    pub pdf_metadata_height: f32,
    pub ai_pdf_preview_share: f32,
    pub ai_model: String,
    pub visible_fields: BTreeMap<String, BTreeSet<String>>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            tags: TagView::default(),
            window_size: [1240., 740.],
            maximized: false,
            navigation_percent: 17.1,
            details_percent: 22.6,
            pdf_metadata_height: 74.,
            ai_pdf_preview_share: 0.42,
            ai_model: crate::ai::DEFAULT_MODEL.into(),
            visible_fields: crate::editor::default_visible_fields(),
            client_mode: None,
            import_folder: None,
            library_position: None,
            demo_position: None,
        }
    }
}

pub struct Layout {
    path: PathBuf,
    pub value: Settings,
    saved: Option<Settings>,
    observed: Settings,
    changed_at: Instant,
    previous_width: Option<f32>,
    maximize_on_open: bool,
    pub error: Option<String>,
}

impl Layout {
    pub fn dir(&self) -> Option<&std::path::Path> {
        self.path.parent()
    }

    pub fn load(path: PathBuf) -> Self {
        let saved = fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Settings>(&bytes).ok());
        let mut value = saved.clone().unwrap_or_default();
        let mut order = value.tags.order;
        order.sort();
        if order != [0, 1, 2] {
            value.tags.order = [0, 1, 2];
        }
        if value.tags.widths.iter().any(|w| !w.is_finite() || *w <= 0.)
            || (value.tags.widths.iter().sum::<f32>() - 1.).abs() > 0.01
        {
            value.tags.widths = TagView::default().widths;
        }
        value.window_size[0] = value.window_size[0].clamp(840., 16384.);
        value.window_size[1] = value.window_size[1].clamp(480., 16384.);
        value.navigation_percent = value.navigation_percent.clamp(5., 40.);
        value.details_percent = value.details_percent.clamp(5., 40.);
        value.pdf_metadata_height = value.pdf_metadata_height.max(32.);
        value.ai_pdf_preview_share = value.ai_pdf_preview_share.clamp(0.20, 0.65);
        value.ai_model = crate::ai::normalize_model_id(&value.ai_model).into();
        crate::editor::normalize_visible_fields(&mut value.visible_fields);
        Self {
            path,
            value: value.clone(),
            saved,
            observed: value.clone(),
            changed_at: Instant::now(),
            previous_width: None,
            maximize_on_open: value.maximized,
            error: None,
        }
    }

    pub fn observe(&mut self, ctx: &egui::Context) {
        let width = ctx.screen_rect().width();
        if self.previous_width.replace(width) != Some(width) {
            // egui remembers panel sizes in points. Reapply the saved proportions on resize.
            ctx.data_mut(|d| {
                for id in ["collections", "details"] {
                    d.remove::<egui::containers::panel::PanelState>(egui::Id::new(id));
                }
            });
        }
        if std::mem::take(&mut self.maximize_on_open) {
            // Windows must establish the normal restore bounds before maximizing.
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
            ctx.request_repaint();
        } else {
            ctx.input(|i| {
                let window = i.viewport();
                if window.minimized == Some(true) {
                    return;
                }
                if let Some(maximized) = window.maximized {
                    self.value.maximized = maximized;
                    if !maximized
                        && let Some(rect) = window.inner_rect
                        && rect.width() >= 840.
                        && rect.height() >= 480.
                    {
                        self.value.window_size = [rect.width(), rect.height()];
                    }
                }
            });
        }
        if self.observed != self.value {
            self.changed_at = Instant::now();
            self.observed.clone_from(&self.value);
        }
        if self.saved.as_ref() != Some(&self.value) {
            if self.changed_at.elapsed() >= Duration::from_millis(500) {
                self.save();
            } else {
                ctx.request_repaint_after(Duration::from_millis(500));
            }
        }
    }

    pub fn panel(&mut self, ctx: &egui::Context, nav: bool, width: f32) {
        let id = if nav { "collections" } else { "details" };
        if ctx
            .read_response(egui::Id::new(id).with("__resize"))
            .is_some_and(|r| r.dragged() || r.drag_stopped())
        {
            let percent = 100. * width / ctx.screen_rect().width();
            if nav {
                self.value.navigation_percent = percent;
            } else {
                self.value.details_percent = percent;
            }
            ctx.request_repaint();
        }
    }

    pub fn save(&mut self) {
        if self.saved.as_ref() == Some(&self.value) {
            return;
        }
        let result = (|| -> anyhow::Result<()> {
            let mut file = tempfile::NamedTempFile::new_in(self.path.parent().unwrap())?;
            serde_json::to_writer_pretty(&mut file, &self.value)?;
            file.write_all(b"\n")?;
            file.as_file().sync_all()?;
            file.persist(&self.path)?;
            Ok(())
        })();
        match result {
            Ok(()) => {
                self.saved = Some(self.value.clone());
                self.error = None;
            }
            Err(e) => {
                self.error = Some(format!("Nie udało się zapisać ustawień okna ({e})."));
                self.changed_at = Instant::now();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maximize_saved_window_once_after_creating_normal_bounds() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        fs::write(&path, r#"{"window_size":[951,601],"maximized":true}"#).unwrap();
        let mut layout = Layout::load(path);
        let ctx = egui::Context::default();
        for expected in [1, 0] {
            let frame = ctx.run(Default::default(), |ctx| layout.observe(ctx));
            let count = frame.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .iter()
                .filter(|command| matches!(command, egui::ViewportCommand::Maximized(true)))
                .count();
            assert_eq!(count, expected);
            assert_eq!(layout.value.window_size, [951., 601.]);
        }
    }
    #[test]
    fn dragging_divider_restores_proportion_at_a_different_window_width() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let ctx = egui::Context::default();
        let mut layout = Layout::load(path.clone());
        let draw = |layout: &mut Layout, width: f32, events| {
            let mut actual = 0.;
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, 600.),
                )),
                events,
                ..Default::default()
            };
            let _ = ctx.run(raw, |ctx| {
                layout.observe(ctx);
                actual = egui::SidePanel::left("collections")
                    .default_width(width * layout.value.navigation_percent / 100.)
                    .width_range(145.0..=width * 0.4)
                    .show(ctx, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label("Kolekcje");
                    })
                    .response
                    .rect
                    .width();
                layout.panel(ctx, true, actual);
            });
            actual
        };
        let start = egui::pos2(draw(&mut layout, 1000., vec![]), 200.);
        let end = egui::pos2(270., 200.);
        let click = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        draw(
            &mut layout,
            1000.,
            vec![egui::Event::PointerMoved(start), click(start, true)],
        );
        draw(&mut layout, 1000., vec![egui::Event::PointerMoved(end)]);
        draw(&mut layout, 1000., vec![]);
        draw(&mut layout, 1000., vec![click(end, false)]);
        layout.save();
        let mut restored = Layout::load(path);
        assert!(
            (restored.value.navigation_percent - 27.).abs() < 0.2,
            "start={start:?}, remembered={}",
            restored.value.navigation_percent
        );
        assert!((draw(&mut restored, 1200., vec![]) - 324.).abs() < 2.);
    }
    #[test]
    fn window_and_panel_percentages_survive_restart_and_corrupt_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        fs::write(&path, "{").unwrap();
        let mut layout = Layout::load(path.clone());
        assert_eq!(layout.value.window_size, [1240., 740.]);
        layout.save();
        layout.value = Settings {
            tags: TagView {
                order: [1, 0, 2],
                widths: [0.5, 0.2, 0.3],
                tag_sort: Some((2, false)),
                tag_input: "hist".into(),
                selected: ["Historia".into()].into(),
                collapsed: ["Rzym".into()].into(),
            },
            window_size: [1024., 700.],
            maximized: true,
            navigation_percent: 18.,
            details_percent: 29.,
            pdf_metadata_height: 140.,
            ai_model: "qwen3-vl-8b".into(),
            ..Default::default()
        };
        layout.save();
        let restored = Layout::load(path.clone());
        assert!(restored.value == layout.value);
        fs::write(&path, r#"{"ai_model":"nieznany-model"}"#).unwrap();
        assert_eq!(Layout::load(path).value.ai_model, crate::ai::DEFAULT_MODEL);
    }

    #[test]
    fn visible_fields_default_customize_and_survive_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut layout = Layout::load(path.clone());
        assert!(layout.value.visible_fields["book"].contains("ISBN"));
        assert!(layout.value.visible_fields["book"].contains("dateAdded"));
        assert!(!layout.value.visible_fields["book"].contains("title"));
        assert!(!layout.value.visible_fields["book"].contains("PMID"));
        assert!(layout.value.visible_fields["journalArticle"].contains("PMID"));

        layout
            .value
            .visible_fields
            .get_mut("book")
            .unwrap()
            .insert("PMID".into());
        layout
            .value
            .visible_fields
            .get_mut("book")
            .unwrap()
            .remove("callNumber");
        layout
            .value
            .visible_fields
            .get_mut("book")
            .unwrap()
            .remove("dateAdded");
        layout
            .value
            .visible_fields
            .get_mut("letter")
            .unwrap()
            .clear();
        layout.save();

        let restored = Layout::load(path.clone());
        assert!(restored.value.visible_fields["book"].contains("PMID"));
        assert!(!restored.value.visible_fields["book"].contains("callNumber"));
        assert!(!restored.value.visible_fields["book"].contains("dateAdded"));
        assert!(restored.value.visible_fields["letter"].is_empty());
        assert!(restored.value.visible_fields["journalArticle"].contains("PMID"));

        fs::write(
            &path,
            r#"{"visible_fields":{"book":["PMID","title","bogusField"],"unknownType":["ISBN"]}}"#,
        )
        .unwrap();
        let cleaned = Layout::load(path);
        assert_eq!(
            cleaned.value.visible_fields["book"],
            BTreeSet::from(["PMID".to_owned()])
        );
        assert!(!cleaned.value.visible_fields.contains_key("unknownType"));
        assert!(cleaned.value.visible_fields["journalArticle"].contains("PMID"));
    }
}
