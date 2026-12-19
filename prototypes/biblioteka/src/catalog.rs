use crate::columns;
use crate::library::{Library, Publication};
use eframe::egui::{self, Align, Color32, FontFamily, FontId, RichText, Sense};
use egui_extras::{Column, TableBuilder};

pub const TEAL: Color32 = Color32::from_rgb(25, 92, 84);
pub const INK: Color32 = Color32::from_rgb(33, 47, 45);
pub const MUTED: Color32 = Color32::from_rgb(83, 101, 96);
pub const NAV: Color32 = Color32::from_rgb(240, 244, 240);
const SELECTED: Color32 = Color32::from_rgb(206, 231, 222);

pub fn theme(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Light);
    let mut style = egui::Style {
        visuals: egui::Visuals::light(),
        ..Default::default()
    };
    style.visuals.panel_fill = Color32::from_rgb(253, 253, 250);
    style.visuals.override_text_color = Some(INK);
    style.visuals.selection.bg_fill = SELECTED;
    style.visuals.selection.stroke = egui::Stroke::new(1.0_f32, TEAL);
    style.visuals.faint_bg_color = Color32::from_rgb(246, 248, 245);
    let widgets = &mut style.visuals.widgets;
    for (state, fill, border) in [
        (
            &mut widgets.inactive,
            Color32::from_rgb(231, 240, 235),
            Color32::from_rgb(159, 186, 174),
        ),
        (&mut widgets.hovered, SELECTED, TEAL),
        (&mut widgets.active, Color32::from_rgb(176, 213, 197), TEAL),
        (&mut widgets.open, SELECTED, TEAL),
    ] {
        state.weak_bg_fill = fill;
        state.bg_fill = fill;
        state.bg_stroke = egui::Stroke::new(1.0_f32, border);
        state.corner_radius = egui::CornerRadius::same(5);
        state.fg_stroke.color = TEAL;
    }
    style.spacing.item_spacing = egui::vec2(8., 5.);
    style
        .text_styles
        .insert(egui::TextStyle::Body, FontId::proportional(14.));
    ctx.set_style(style);
    let mut fonts = egui::FontDefinitions::default();
    let mut serif = fonts.families[&FontFamily::Proportional].clone();
    if let Some(dir) = std::env::var_os("WINDIR") {
        let directory = std::path::PathBuf::from(dir).join("Fonts");
        if let Ok(bytes) = std::fs::read(directory.join("segoeui.ttf")) {
            fonts
                .font_data
                .insert("Segoe UI".into(), egui::FontData::from_owned(bytes).into());
            for family in fonts.families.values_mut() {
                family.push("Segoe UI".into());
            }
            serif.push("Segoe UI".into());
        }
        let path = directory.join("georgia.ttf");
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("Georgia".into(), egui::FontData::from_owned(bytes).into());
            serif.insert(0, "Georgia".into());
        }
    }
    fonts
        .families
        .insert(FontFamily::Name("serif".into()), serif);
    ctx.set_fonts(fonts);
}

pub fn heading(text: &str, size: f32) -> RichText {
    RichText::new(text)
        .font(FontId::new(size, FontFamily::Name("serif".into())))
        .color(INK)
}

const ACTION_HEIGHT: f32 = 26.;

pub fn button_group_size(ui: &egui::Ui, labels: &[&str]) -> egui::Vec2 {
    egui::vec2(
        button_group_width(ui, labels, egui::TextStyle::Button),
        ACTION_HEIGHT,
    )
}

/// Wspólny wygląd akcji zatwierdzających formularz.
pub fn confirm_button(label: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(RichText::new(label.into()).color(Color32::WHITE).strong())
        .fill(TEAL)
        .corner_radius(5)
        .min_size(egui::vec2(0., ACTION_HEIGHT))
}

pub fn frame(fill: Color32, x: i8, y: i8) -> egui::Frame {
    egui::Frame::new()
        .fill(fill)
        .inner_margin(egui::Margin::symmetric(x, y))
}

pub fn nav_item(ui: &mut egui::Ui, active: bool, name: &str) -> bool {
    nav_response(ui, active, false, name).clicked()
}
pub fn nav_response(ui: &mut egui::Ui, active: bool, member: bool, name: &str) -> egui::Response {
    let width = ui.available_width();
    let color = if member {
        Color32::WHITE
    } else if active {
        TEAL
    } else {
        INK
    };
    let text = ui.painter().layout(
        name.to_owned(),
        FontId::proportional(14.),
        color,
        (width - 14.).max(1.),
    );
    let height = (text.size().y + 6.).max(27.);
    let (rect, response) = list_row_background(ui, active, height);
    if member {
        ui.painter().rect_filled(rect, 4., TEAL);
        if active {
            ui.painter().rect_stroke(
                rect.shrink(2.),
                3.,
                (1., Color32::WHITE),
                egui::StrokeKind::Inside,
            );
        }
    }
    ui.painter().galley(
        egui::pos2(rect.left() + 7., rect.center().y - text.size().y / 2.),
        text,
        color,
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            ui.is_enabled(),
            active,
            name,
        )
    });
    response.on_hover_text(name)
}

fn list_row_background(
    ui: &mut egui::Ui,
    active: bool,
    height: f32,
) -> (egui::Rect, egui::Response) {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), height), Sense::click());
    if active || response.hovered() {
        ui.painter().rect_filled(
            rect,
            4.,
            if active {
                SELECTED
            } else {
                Color32::from_rgb(228, 236, 230)
            },
        );
    }
    (rect, response)
}

pub fn list_row(ui: &mut egui::Ui, active: bool, labels: &[&str]) -> egui::Response {
    let (rect, response) = list_row_background(ui, active, 27.);
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            ui.is_enabled(),
            active,
            labels.join(" · "),
        )
    });
    let width = rect.width() / labels.len() as f32;
    for (i, name) in labels.iter().enumerate() {
        let start = rect.left() + width * i as f32;
        let area = egui::Rect::from_min_size(
            egui::pos2(start, rect.top()),
            egui::vec2(width, rect.height()),
        )
        .shrink2(egui::vec2(7., 0.));
        ui.painter()
            .with_clip_rect(area.intersect(ui.clip_rect()))
            .text(
                area.left_center(),
                egui::Align2::LEFT_CENTER,
                name,
                FontId::proportional(14.),
                if active { TEAL } else { INK },
            );
    }
    response
}

fn limited(ui: &mut egui::Ui, text: &str, lines: usize, color: Color32, indent: f32) {
    let mut job = egui::text::LayoutJob::simple(
        text.into(),
        FontId::proportional(14.),
        color,
        (ui.available_width() - indent).max(1.),
    );
    job.wrap.max_rows = lines;
    let galley = ui.fonts(|f| f.layout_job(job));
    let rect = ui.max_rect();
    let pos = egui::pos2(
        rect.left() + indent,
        rect.center().y - galley.size().y * 0.5,
    );
    ui.painter().galley(pos, galley, color);
}

pub struct DraggedTag(pub String);

pub struct DraggedPublications {
    pub keys: Vec<String>,
    rect: egui::Rect,
    grab_x: f32,
    shapes: Vec<egui::epaint::ClippedShape>,
}

impl DraggedPublications {
    fn paint(&self, ctx: &egui::Context) {
        let Some(pointer) =
            ctx.input(|i| i.pointer.hover_pos().filter(|_| i.pointer.primary_down()))
        else {
            return;
        };
        let screen = ctx.screen_rect();
        let left = (pointer.x - self.grab_x).clamp(
            screen.left(),
            (screen.right() - self.rect.width()).max(screen.left()),
        );
        let top = if pointer.y + 12. + self.rect.height() <= screen.bottom() {
            pointer.y + 12.
        } else {
            pointer.y - 12. - self.rect.height()
        };
        let delta = egui::pos2(left, top) - self.rect.min;
        let mut painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            egui::Id::new("publication_drag_preview"),
        ));
        painter.set_opacity(0.7);
        painter.rect_filled(self.rect.translate(delta), 3., SELECTED);
        for entry in &self.shapes {
            let mut shape = entry.shape.clone();
            shape.translate(delta);
            painter
                .with_clip_rect(entry.clip_rect.translate(delta))
                .add(shape);
        }
    }
}

pub enum TableAction {
    AssignTag(String, String),
    Column(usize, bool),
    MoveColumn(usize, usize, bool),
    Materials(String),
    RemoveTag,
    Unlink,
}

#[derive(Default)]
pub struct Selection {
    active: Option<String>,
    column_filter: String,
    pub ids: std::collections::BTreeSet<String>,
    anchor: Option<String>,
    reveal: bool,
    expanded: std::collections::BTreeSet<String>,
}
impl Selection {
    pub fn active(&self) -> Option<&str> {
        self.active.as_deref()
    }

    /// Open the details card while keeping the rows selected for group actions.
    pub fn open_card(&mut self, id: String) {
        self.active = Some(id);
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn restore(&mut self, id: &str, links: &crate::chapters::Links) {
        self.clear();
        self.ensure(id);
        if let Some((parent, _)) = links.get(id) {
            self.expanded.insert(parent.clone());
        }
        self.reveal = true;
    }
    pub fn click(&mut self, id: &str, order: &[&Publication], modifiers: egui::Modifiers) {
        if modifiers.shift
            && let Some(a) = self
                .anchor
                .as_ref()
                .and_then(|k| order.iter().position(|p| &p.id == k))
            && let Some(b) = order.iter().position(|p| p.id == id)
        {
            if !modifiers.ctrl {
                self.ids.clear();
            }
            self.ids
                .extend(order[a.min(b)..=a.max(b)].iter().map(|p| p.id.clone()));
        } else {
            if !modifiers.ctrl {
                self.ids.clear();
            }
            if !self.ids.insert(id.into()) && modifiers.ctrl {
                self.ids.remove(id);
            }
            self.anchor = Some(id.into());
        }
        self.active = if self.ids.contains(id) {
            Some(id.into())
        } else {
            self.ids.iter().next().cloned()
        };
    }
    fn ensure(&mut self, id: &str) {
        if !self.ids.contains(id) {
            self.ids.clear();
            self.ids.insert(id.into());
            self.anchor = Some(id.into());
        }
        self.active = Some(id.into());
    }
    pub fn retain_matching(&mut self, matches: &std::collections::HashSet<String>) {
        self.ids.retain(|id| matches.contains(id));
        if self.active.as_ref().is_some_and(|id| !matches.contains(id)) {
            self.active = None;
            self.reveal = false;
        }
        if self.anchor.as_ref().is_some_and(|id| !matches.contains(id)) {
            self.anchor = None;
        }
    }

    pub fn keys(&self) -> Vec<String> {
        self.ids.iter().cloned().collect()
    }
}

fn hierarchy<'a>(
    rows: &[&'a Publication],
    links: &crate::chapters::Links,
    expanded: &std::collections::BTreeSet<String>,
) -> (
    Vec<&'a Publication>,
    std::collections::HashSet<&'a str>,
    std::collections::HashSet<&'a str>,
) {
    use std::collections::{HashMap, HashSet};
    let available: HashSet<_> = rows.iter().map(|p| p.id.as_str()).collect();
    let mut groups: HashMap<&str, Vec<&Publication>> = HashMap::new();
    let mut children = HashSet::new();
    let mut roots = Vec::new();
    for &p in rows {
        if let Some((parent, _)) = links.get(&p.id)
            && let Some(&key) = available.get(parent.as_str())
        {
            groups.entry(key).or_default().push(p);
            children.insert(p.id.as_str());
        } else {
            roots.push(p);
        }
    }
    let mut result = Vec::with_capacity(rows.len());
    for p in roots {
        result.push(p);
        if expanded.contains(&p.id)
            && let Some(group) = groups.get(p.id.as_str())
        {
            result.extend(group);
        }
    }
    (result, groups.into_keys().collect(), children)
}

pub fn table(
    ui: &mut egui::Ui,
    data: (&[&Publication], &crate::chapters::Links),
    sort: &mut Option<(usize, bool)>,
    id: &str,
    layout: (&[bool], &[usize]),
    selection: &mut Selection,
    read_only: bool,
) -> Option<TableAction> {
    let (source, links) = data;
    let (rows, parents, children) = hierarchy(source, links, &selection.expanded);
    let width = ui.available_width();
    let type_w = (width * 0.18).clamp(63., 150.);
    let widths = [80., 38., type_w, 90., 160., 148., 135., 155.];
    let (visible, order) = layout;
    let indices: Vec<_> = order.iter().copied().filter(|&i| visible[i]).collect();
    let width_of = |i: usize| {
        widths
            .get(i)
            .copied()
            .unwrap_or_else(|| (columns::ALL[i].label.chars().count() as f32 * 8. + 24.).max(156.))
    };
    let min_width = indices.iter().map(|&i| width_of(i) + 8.).sum::<f32>() + 8.;
    let mut change = None;
    let focus = ui.interact(
        ui.available_rect_before_wrap(),
        ui.make_persistent_id(("library_keyboard", id)),
        Sense::click(),
    );
    focus.ctx.accesskit_node_builder(focus.id, |node| {
        node.set_role(egui::accesskit::Role::Group);
        node.set_label("Tabela publikacji");
    });
    if focus.clicked() {
        focus.request_focus();
    }
    let mut scroll_to = None;
    if std::mem::take(&mut selection.reveal) {
        scroll_to = rows
            .iter()
            .position(|p| selection.active() == Some(p.id.as_str()));
        if scroll_to.is_some() {
            focus.request_focus();
        }
    }
    if focus.has_focus() {
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                focus.id,
                egui::EventFilter {
                    vertical_arrows: true,
                    ..Default::default()
                },
            )
        });
        ui.input_mut(|input| {
            if rows.is_empty() {
                return;
            }
            input.events.retain(|event| {
                let egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = event
                else {
                    return true;
                };
                if !modifiers.is_none() || !matches!(key, egui::Key::ArrowUp | egui::Key::ArrowDown)
                {
                    return true;
                }
                let last = rows.len() - 1;
                let current = rows
                    .iter()
                    .position(|p| selection.active() == Some(p.id.as_str()));
                let index = if *key == egui::Key::ArrowDown {
                    current.map_or(0, |i| (i + 1).min(last))
                } else {
                    current.map_or(last, |i| i.saturating_sub(1))
                };
                let item = &rows[index].id;
                selection.click(item, &rows, egui::Modifiers::NONE);
                scroll_to = Some(index);
                false
            });
        });
    }
    if scroll_to.is_some() {
        ui.ctx().request_repaint();
    }
    ui.spacing_mut().item_spacing = egui::vec2(8., 2.);
    egui::ScrollArea::horizontal()
        .id_salt(("columns", id))
        .scroll_bar_visibility(if min_width > width {
            egui::scroll_area::ScrollBarVisibility::AlwaysVisible
        } else {
            egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded
        })
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(width.max(min_width));
            let ctx = ui.ctx().clone();
            let layer = ui.layer_id();
            let mut table = TableBuilder::new(ui)
                .id_salt(("publications", id, &indices))
                .striped(true)
                .sense(Sense::click_and_drag())
                .cell_layout(egui::Layout::left_to_right(Align::Center));
            if let Some(index) = scroll_to {
                table = table.scroll_to_row(index, None);
            }
            for &i in &indices {
                table = table.column(if i == 0 {
                    Column::remainder().at_least(width_of(i)).clip(true)
                } else {
                    Column::exact(width_of(i)).clip(true)
                });
            }
            table
                .header(34., |mut header| {
                    for &i in &indices {
                        header.col(|ui| {
                            let direction =
                                sort.or(Some((3, false))).filter(|(column, _)| *column == i);
                            let rect = ui.max_rect();
                            let response = ui.allocate_rect(rect, Sense::click_and_drag());
                            struct ColumnDrag(usize);
                            if response.drag_started_by(egui::PointerButton::Primary) {
                                response.dnd_set_drag_payload(ColumnDrag(i));
                            }
                            if let Some(drag) = response.dnd_hover_payload::<ColumnDrag>()
                                && drag.0 != i
                                && let Some(pos) = ui.ctx().pointer_interact_pos()
                            {
                                let after = pos.x >= rect.center().x;
                                let edge = if after {
                                    rect.right() - 1.
                                } else {
                                    rect.left() + 1.
                                };
                                ui.painter().vline(
                                    edge,
                                    rect.y_range(),
                                    egui::Stroke::new(2.0_f32, TEAL),
                                );
                                if response.dnd_release_payload::<ColumnDrag>().is_some() {
                                    change = Some(TableAction::MoveColumn(drag.0, i, after));
                                }
                            }
                            response.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::WidgetType::Button,
                                    ui.is_enabled(),
                                    format!("Sortuj według: {}", columns::ALL[i].label),
                                )
                            });
                            let text = ui.painter().text(
                                rect.left_center(),
                                egui::Align2::LEFT_CENTER,
                                &columns::ALL[i].label,
                                FontId::proportional(13.),
                                TEAL,
                            );
                            if response.secondary_clicked() {
                                selection.column_filter.clear();
                            }
                            response.context_menu(|ui| {
                                ui.set_width(265.);
                                ui.strong("Widoczne kolumny");
                                ui.add(
                                    egui::TextEdit::singleline(&mut selection.column_filter)
                                        .hint_text("Szukaj pola…"),
                                );
                                ui.separator();
                                let query = selection.column_filter.trim().to_lowercase();
                                egui::ScrollArea::vertical()
                                    .max_height(
                                        (ui.ctx().screen_rect().height() - 110.).clamp(80., 390.),
                                    )
                                    .show(ui, |ui| {
                                        for (index, col) in columns::ALL.iter().enumerate() {
                                            if !col.label.to_lowercase().contains(&query)
                                                && !col.key.to_lowercase().contains(&query)
                                            {
                                                continue;
                                            }
                                            let mut checked = visible[index];
                                            if ui
                                                .add_enabled(
                                                    !checked || indices.len() > 1,
                                                    egui::Checkbox::new(&mut checked, &col.label),
                                                )
                                                .changed()
                                            {
                                                change = Some(TableAction::Column(index, checked));
                                                ui.close_menu();
                                            }
                                        }
                                    });
                            });
                            if let Some((_, ascending)) = direction {
                                let center = text.right_center() + egui::vec2(6., 0.);
                                let dy = if ascending { -2.5 } else { 2.5 };
                                let points = vec![
                                    center + egui::vec2(-3.5, -dy),
                                    center + egui::vec2(3.5, -dy),
                                    center + egui::vec2(0., dy),
                                ];
                                ui.painter().add(egui::Shape::convex_polygon(
                                    points,
                                    TEAL,
                                    egui::Stroke::NONE,
                                ));
                            }
                            if response.clicked() {
                                *sort = match *sort {
                                    Some((j, true)) if j == i => Some((i, false)),
                                    Some((j, false)) if j == i => None,
                                    _ => Some((i, true)),
                                };
                            }
                        });
                    }
                })
                .body(|body| {
                    body.rows(44., rows.len(), |mut row| {
                        let item = rows[row.index()];
                        let first_shape =
                            ctx.graphics(|g| g.get(layer).map_or(0, |list| list.next_idx().0));
                        row.set_selected(selection.ids.contains(&item.id));
                        let mut toggled = false;
                        for &i in &indices {
                            let value = item.cell(i);
                            row.col(|ui| {
                                let mut indent = 0.;
                                if Some(&i) == indices.first() {
                                    if parents.contains(item.id.as_str()) {
                                        let rect = ui.max_rect();
                                        let hit = egui::Rect::from_center_size(
                                            egui::pos2(rect.left() + 9., rect.center().y),
                                            egui::vec2(18., 20.),
                                        );
                                        let open = selection.expanded.contains(&item.id);
                                        if ui
                                            .put(
                                                hit,
                                                egui::Button::new(if open { "−" } else { "+" }),
                                            )
                                            .on_hover_text("Rozwiń lub zwiń teksty książki")
                                            .clicked()
                                        {
                                            if open {
                                                selection.expanded.remove(&item.id);
                                            } else {
                                                selection.expanded.insert(item.id.clone());
                                            }
                                            toggled = true;
                                        }
                                        indent = 22.;
                                    } else if children.contains(item.id.as_str()) {
                                        indent = 28.;
                                    }
                                }
                                let display = if i == 2
                                    && links.get(&item.id).is_some_and(|(_, r)| r == "historical")
                                {
                                    "Tekst historyczny"
                                } else if i == 3 {
                                    value.split('T').next().unwrap_or(value)
                                } else {
                                    value
                                };
                                limited(
                                    ui,
                                    display,
                                    if i == 0 || i == 2 { 2 } else { 1 },
                                    if i == 0 { INK } else { MUTED },
                                    indent,
                                );
                            });
                        }
                        let response = row.response();
                        if !toggled && response.clicked() {
                            focus.request_focus();
                            selection.click(&item.id, &rows, response.ctx.input(|i| i.modifiers));
                            response.ctx.request_repaint();
                        }
                        response.widget_info(|| {
                            egui::WidgetInfo::selected(
                                egui::WidgetType::SelectableLabel,
                                response.enabled(),
                                selection.ids.contains(&item.id),
                                &item.title,
                            )
                        });
                        if !read_only
                            && id != "trash"
                            && response.dnd_hover_payload::<DraggedTag>().is_some()
                        {
                            response
                                .ctx
                                .layer_painter(response.layer_id)
                                .with_clip_rect(response.interact_rect)
                                .rect_stroke(
                                    response.interact_rect,
                                    3.,
                                    (2., TEAL),
                                    egui::StrokeKind::Inside,
                                );
                            if let Some(tag) = response.dnd_release_payload::<DraggedTag>() {
                                change =
                                    Some(TableAction::AssignTag(item.id.clone(), tag.0.clone()));
                            }
                        }
                        if !read_only && (response.drag_started() || response.secondary_clicked()) {
                            selection.ensure(&item.id);
                        }
                        if !read_only && response.drag_started() {
                            let rect = response.interact_rect;
                            let shapes = ctx.graphics(|g| {
                                g.get(layer)
                                    .into_iter()
                                    .flat_map(|list| list.all_entries().skip(first_shape))
                                    .filter_map(|entry| {
                                        let clip_rect = entry.clip_rect.intersect(rect);
                                        clip_rect.is_positive().then(|| {
                                            egui::epaint::ClippedShape {
                                                clip_rect,
                                                shape: entry.shape.clone(),
                                            }
                                        })
                                    })
                                    .collect()
                            });
                            response.dnd_set_drag_payload(DraggedPublications {
                                keys: selection.keys(),
                                rect,
                                shapes,
                                grab_x: ctx.input(|i| {
                                    i.pointer.press_origin().map_or(0., |p| p.x - rect.left())
                                }),
                            });
                        }
                        if !read_only {
                            response.context_menu(|ui| {
                                for (label, cmd) in [
                                    ("Usuń tag z zaznaczonych publikacji", TableAction::RemoveTag),
                                    ("Odepnij od tej kolekcji", TableAction::Unlink),
                                ] {
                                    if ui.button(label).clicked() {
                                        change = Some(cmd);
                                        ui.close_menu();
                                    }
                                }
                            });
                        }
                        if !toggled && response.double_clicked() {
                            change = Some(TableAction::Materials(item.id.clone()));
                        }
                    })
                });
        });
    if let Some(drag) = egui::DragAndDrop::payload::<DraggedPublications>(ui.ctx()) {
        drag.paint(ui.ctx());
    }
    change
}

pub enum TagClick {
    Delete(String),
    Edit(String),
    Filter(String),
    Remove(String),
}

fn tag_chip(
    ui: &mut egui::Ui,
    name: &str,
    editable: bool,
    fill: Color32,
    inherited_from: Option<&str>,
) -> Option<TagClick> {
    let editable = editable && inherited_from.is_none();
    let padding = 6.;
    let close_width = if editable { 21. } else { 0. };
    let allowed = (ui.max_rect().width() - 2. * padding - close_width).max(1.);
    let label = egui::WidgetText::from(RichText::new(name).size(12.).color(TEAL)).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        allowed,
        egui::TextStyle::Small,
    );
    let (id, rect) =
        ui.allocate_space(egui::vec2(label.size().x + 2. * padding + close_width, 22.));
    let split = rect.right() - close_width;
    let name_rect = egui::Rect::from_min_max(rect.min, egui::pos2(split, rect.bottom()));
    let name_response = ui
        .interact(name_rect, id, Sense::click())
        .on_hover_text(match inherited_from {
            Some(child) => format!("Tag odziedziczony z „{child}”. Kliknij, aby filtrować."),
            None => format!("Filtruj: {name}"),
        })
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let hovered = ui.rect_contains_pointer(rect);
    let mut action = None;
    name_response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            ui.is_enabled(),
            format!("Filtruj według tagu {name}"),
        )
    });
    name_response.context_menu(|ui| {
        if ui.button("Edytuj tag…").clicked() {
            action = Some(TagClick::Edit(name.into()));
            ui.close_menu();
        }
        if ui.button("Usuń tag…").clicked() {
            action = Some(TagClick::Delete(name.into()));
            ui.close_menu();
        }
    });
    if action.is_some() {
        return action;
    }
    ui.painter().rect_filled(
        rect,
        4.,
        if hovered {
            fill.gamma_multiply(0.94)
        } else {
            fill
        },
    );
    ui.painter().galley(
        egui::pos2(rect.left() + padding, rect.center().y - label.size().y / 2.),
        label,
        TEAL,
    );
    if editable {
        let remove_rect = egui::Rect::from_min_max(egui::pos2(split, rect.top()), rect.max);
        let remove = ui
            .interact(remove_rect, id.with("remove"), Sense::click())
            .on_hover_text(format!("Usuń tag „{name}” z tej publikacji"))
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        remove.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                ui.is_enabled(),
                format!("Usuń tag „{name}” z tej publikacji"),
            )
        });
        if hovered || remove.has_focus() {
            ui.painter().text(
                remove_rect.center(),
                egui::Align2::CENTER_CENTER,
                "×",
                FontId::proportional(15.),
                INK,
            );
        }
        if remove.clicked() {
            return Some(TagClick::Remove(name.into()));
        }
    }
    name_response
        .clicked()
        .then(|| TagClick::Filter(name.into()))
}

pub fn publication_tags<'a>(
    ui: &mut egui::Ui,
    tags: impl Iterator<Item = &'a str>,
    editable: bool,
    lib: &Library,
    end: impl FnOnce(&mut egui::Ui),
) -> Option<TagClick> {
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(4., 4.);
        let direct: Vec<_> = tags.collect();
        let mut shown = std::collections::BTreeSet::new();
        for &child in &direct {
            for tag in lib.tag_tree.path(child) {
                if !shown.insert(tag) {
                    continue;
                }
                if let Some(action) = tag_chip(
                    ui,
                    tag,
                    editable,
                    crate::tag_ui::color(lib.tag_colors.get(tag)),
                    (!direct.contains(&tag)).then_some(child),
                ) {
                    clicked = Some(action);
                }
            }
        }
        end(ui);
    });
    clicked
}

pub fn details(
    ui: &mut egui::Ui,
    lib: &Library,
    item: &Publication,
    materials: &mut crate::material_view::MaterialView,
) -> Option<TagClick> {
    ui.label(RichText::new(&item.kind).color(TEAL).strong());
    ui.add_space(4.);
    ui.label(heading(&item.title, 23.));
    let fields = lib
        .details
        .get(&item.id)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let is_author = |key: &str| matches!(key, "Autor" | "Autorka" | "Autorzy");
    let authors: Vec<_> = fields
        .iter()
        .filter(|(k, _)| is_author(k))
        .map(|(_, v)| v.as_str())
        .collect();
    if !authors.is_empty() {
        ui.label(authors.join(", "));
    }
    if !item.year.is_empty() {
        ui.label(RichText::new(&item.year).color(MUTED));
    }
    ui.add_space(4.);
    let clicked = publication_tags(
        ui,
        crate::search_view::tags(fields).into_iter(),
        false,
        lib,
        |_| {},
    );
    ui.separator();
    materials.item_links(ui, &item.id, lib);
    ui.label(RichText::new("Metadane").strong());

    let mut metadata: Vec<_> = fields
        .iter()
        .filter(|(k, _)| !is_author(k) && !matches!(k.as_str(), "Tag" | "Tagi"))
        .map(|(k, v)| (k.as_str(), v))
        .collect();
    metadata.push(("Data dodania", &item.added));
    metadata.sort_by_key(|(key, value)| {
        let rank = match *key {
            "Wydawca" | "Wydawnictwo" | "Tytuł czasopisma" | "Tytuł publikacji" | "Czasopismo"
            | "Tytuł książki" => 0,
            "Tom" | "Numer" | "Strony" => 1,
            "Data" | "ISBN" | "DOI" => 2,
            "Krótki opis" | "Abstrakt" => 4,
            _ => 3,
        };
        (value.is_empty(), rank)
    });
    for (key, value) in metadata {
        ui.add_space(3.);
        ui.label(RichText::new(key).size(12.).color(MUTED));
        ui.label(if value.is_empty() { "—" } else { value });
    }
    clicked
}

pub fn button_group_width(ui: &egui::Ui, labels: &[&str], style: egui::TextStyle) -> f32 {
    let font = style.resolve(ui.style());
    let widest = ui.fonts(|fonts| {
        labels
            .iter()
            .copied()
            .map(|label| {
                fonts
                    .layout_no_wrap(label.to_owned(), font.clone(), egui::Color32::WHITE)
                    .size()
                    .x
            })
            .fold(0., f32::max)
    });
    (widest + 2. * ui.spacing().button_padding.x).ceil()
}

pub fn form_header(ui: &mut egui::Ui, title: &str, open: &mut bool) {
    ui.horizontal_wrapped(|ui| {
        if ui.button("Wróć").clicked() {
            *open = false;
        }
        ui.heading(title);
    });
}

pub fn form(ui: &mut egui::Ui, title: &str, open: &mut bool, body: impl FnOnce(&mut egui::Ui)) {
    form_header(ui, title, open);
    if *open {
        egui::ScrollArea::vertical()
            .id_salt(("form", title))
            .auto_shrink([false, false])
            .show(ui, body);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Pos2, Rect, Shape};
    use std::collections::BTreeMap;

    #[test]
    fn card_tracks_inherited_tags_after_reparenting() -> anyhow::Result<()> {
        use crate::tag_tree::Tree;
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("library.sqlite");
        Library::open(&path, true)?;
        Tree::place(&path, "Rzym", Some("Historia"))?;
        for child in ["Republika", "Cesarstwo"] {
            Tree::place(&path, child, Some("Rzym"))?;
        }
        let ctx = egui::Context::default();
        let labels = |lib: &Library, direct: &[&str]| {
            ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    publication_tags(ui, direct.iter().copied(), true, lib, |_| {});
                });
            })
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect::<Vec<_>>()
        };
        let lib = Library::open(&path, false)?;
        assert_eq!(
            labels(&lib, &["Republika", "Cesarstwo"]),
            ["Historia", "Rzym", "Republika", "Cesarstwo"]
        );
        Tree::place(&path, "Rzym", Some("Starożytność"))?;
        let lib = Library::open(&path, false)?;
        assert_eq!(
            labels(&lib, &["Cesarstwo"]),
            ["Starożytność", "Rzym", "Cesarstwo"]
        );
        assert_eq!(labels(&lib, &["Historia"]), ["Historia"]);
        Ok(())
    }

    #[test]
    fn header_menus_toggle_one_library_setting_across_restarts() {
        use egui::{Modifiers, PointerButton};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.sqlite");
        let mut library = Library::open(&path, true).unwrap();
        let mut ctx = egui::Context::default();
        let mut scope = crate::Scope::All;
        let selection = std::cell::RefCell::new(Selection::default());
        let frame = |ctx: &egui::Context,
                     lib: &mut Library,
                     scope: &crate::Scope,
                     events: Vec<Event>|
         -> BTreeMap<String, Pos2> {
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1100., 460.))),
                events,
                ..Default::default()
            };
            let out = ctx.run(raw, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let rows = lib.rows(scope);
                    match table(
                        ui,
                        (&rows, &Default::default()),
                        &mut None,
                        "test",
                        (&lib.visible, &lib.column_order),
                        &mut selection.borrow_mut(),
                        false,
                    ) {
                        Some(TableAction::Column(i, on)) => lib.set_visible(i, on).unwrap(),
                        Some(TableAction::MoveColumn(from, to, after)) => {
                            lib.move_column(from, to, after).unwrap()
                        }
                        _ => {}
                    }
                });
            });
            out.shapes
                .into_iter()
                .filter_map(|s| match s.shape {
                    Shape::Text(t) if s.clip_rect.contains(t.pos) => {
                        Some((t.galley.text().to_owned(), t.pos + egui::vec2(3., 4.)))
                    }
                    _ => None,
                })
                .collect()
        };
        let click =
            |ctx: &egui::Context, lib: &mut Library, scope: &crate::Scope, pos: Pos2, button| {
                for pressed in [true, false] {
                    frame(
                        ctx,
                        lib,
                        scope,
                        vec![
                            Event::PointerMoved(pos),
                            Event::PointerButton {
                                pos,
                                button,
                                pressed,
                                modifiers: Modifiers::NONE,
                            },
                        ],
                    );
                }
                frame(ctx, lib, scope, vec![])
            };
        let view = frame(&ctx, &mut library, &scope, vec![]);
        let menu = click(
            &ctx,
            &mut library,
            &scope,
            view["Tytuł"],
            PointerButton::Secondary,
        );
        let view = click(
            &ctx,
            &mut library,
            &scope,
            menu["Autor"],
            PointerButton::Primary,
        );
        assert!(view.contains_key("Ewa Maj"));
        scope = crate::Scope::Collection("P".into());
        drop(library);
        library = Library::open(&path, false).unwrap();
        ctx = egui::Context::default();
        let view = frame(&ctx, &mut library, &scope, vec![]);
        assert!(view.contains_key("Autor") && view.contains_key("Ewa Maj"));
        let menu = click(
            &ctx,
            &mut library,
            &scope,
            view["Typ"],
            PointerButton::Secondary,
        );
        let view = click(
            &ctx,
            &mut library,
            &scope,
            menu["Autor"],
            PointerButton::Primary,
        );
        assert!(!view.contains_key("Autor") && !view.contains_key("Ewa Maj"));
        assert_eq!(library.visible, columns::defaults());
        scope = crate::Scope::All;
        let menu = click(
            &ctx,
            &mut library,
            &scope,
            view["Typ"],
            PointerButton::Secondary,
        );
        click(
            &ctx,
            &mut library,
            &scope,
            menu["Szukaj pola…"],
            PointerButton::Primary,
        );
        let menu = frame(
            &ctx,
            &mut library,
            &scope,
            vec![Event::Text("bookTitle".into())],
        );
        let col = columns::ALL
            .iter()
            .position(|c| c.key == "field:bookTitle")
            .unwrap();
        let label = &columns::ALL[col].label;
        let view = click(
            &ctx,
            &mut library,
            &scope,
            menu[label],
            PointerButton::Primary,
        );
        assert!(view.contains_key("Porządek zbiorów"));
        let reloaded = Library::open(&path, false).unwrap();
        assert!(reloaded.visible[col]);
        let from = view["Rok"];
        let to = view["Tytuł"];
        let pointer = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        frame(
            &ctx,
            &mut library,
            &scope,
            vec![Event::PointerMoved(from), pointer(from, true)],
        );
        frame(&ctx, &mut library, &scope, vec![Event::PointerMoved(to)]);
        frame(&ctx, &mut library, &scope, vec![pointer(to, false)]);
        let mut reopened = Library::open(&path, false).unwrap();
        let view = frame(&ctx, &mut reopened, &crate::Scope::All, vec![]);
        assert_eq!(&reopened.column_order[..2], &[1, 0]);
        assert!(view["Rok"].x < view["Tytuł"].x);
    }

    #[test]
    fn book_rows_expand_and_filtered_children_remain_accessible() {
        let items = ["child", "other", "parent"].map(|id| Publication {
            column_values: Default::default(),
            id: id.into(),
            title: id.into(),
            year: String::new(),
            kind: String::new(),
            added: String::new(),
            extra: Default::default(),
        });
        let rows: Vec<_> = items.iter().collect();
        let links = crate::chapters::Links::from([(
            "child".into(),
            ("parent".into(), "historical".into()),
        )]);
        let order = |source: &[&Publication], expanded| {
            hierarchy(source, &links, &expanded)
                .0
                .iter()
                .map(|p| p.id.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(order(&rows, Default::default()), ["other", "parent"]);
        assert_eq!(
            order(&rows, ["parent".into()].into()),
            ["other", "parent", "child"]
        );
        assert_eq!(order(&rows[..1], Default::default()), ["child"]);
    }
    #[test]
    fn headings_stay_in_place_as_visible_rows_change() {
        let items: Vec<_> = (0..200)
            .map(|i| Publication {
                column_values: Default::default(),
                extra: Default::default(),
                id: i.to_string(),
                title: format!("Publikacja {i}"),
                year: "2020".into(),
                kind: "Książka".into(),
                added: "2025-01-02".into(),
            })
            .collect();
        let rows: Vec<_> = items.iter().collect();
        for width in [340., 730., 1100.] {
            let ctx = egui::Context::default();
            let render = |events| {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(width, 420.))),
                    events,
                    ..Default::default()
                };
                let frame = ctx.run(raw, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        table(
                            ui,
                            (&rows, &Default::default()),
                            &mut None,
                            "test",
                            (
                                &columns::defaults(),
                                &(0..columns::ALL.len()).collect::<Vec<_>>(),
                            ),
                            &mut Selection::default(),
                            false,
                        );
                    });
                });
                frame
                    .shapes
                    .into_iter()
                    .filter_map(|s| match s.shape {
                        Shape::Text(t) if s.clip_rect.contains(t.pos) => {
                            Some((t.galley.text().to_owned(), t.pos))
                        }
                        _ => None,
                    })
                    .collect::<BTreeMap<_, _>>()
            };
            let pos = egui::pos2(130., 210.);
            render(vec![Event::PointerMoved(pos)]);
            let before = render(vec![]);
            render(vec![Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0., -1100.),
                modifiers: Default::default(),
            }]);
            for _ in 0..24 {
                render(vec![]);
            }
            let after = render(vec![]);
            for heading in &crate::COLUMNS[..4] {
                assert_eq!(
                    before[*heading], after[*heading],
                    "{heading}, szerokość {width}"
                );
            }
            assert!(before.contains_key("Publikacja 0"));
            assert!(!after.contains_key("Publikacja 0"));
            assert!(after.keys().any(|k| k.starts_with("Publikacja ")));
        }
    }
}
