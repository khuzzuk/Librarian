use crate::library::{Library, Publication, Scope};
use crate::query::{Query, fold};
use eframe::egui;
use std::cell::OnceCell;
use std::collections::{BTreeSet, HashMap, HashSet};

struct TagCount {
    name: String,
    folded: String,
    count: usize,
}

const BRANCH_ICON_SIZE: egui::Vec2 = egui::vec2(20., 20.);
const TAG_HEADERS: [&str; 3] = ["Nazwa", "Kolor", "Liczba"];
const TAG_COLUMN_GAP: f32 = 3.;

fn tag_header_widths(ctx: &egui::Context) -> [f32; 3] {
    let style = ctx.style();
    let font = egui::TextStyle::Body.resolve(&style);
    ctx.fonts(|fonts| {
        let mut widths = TAG_HEADERS.map(|label| {
            let galley =
                fonts.layout_no_wrap(format!("{label} ↓"), font.clone(), egui::Color32::WHITE);
            // Leave room for the resize handle at the right edge.
            galley.size().x.ceil() + 6.
        });
        // The name cell also contains the tree arrow and a padded tag button.
        let name_space = BRANCH_ICON_SIZE.x
            + TAG_COLUMN_GAP
            + 2. * style.spacing.button_padding.x
            + 5. * font.size;
        widths[0] = widths[0].max(name_space);
        widths
    })
}

pub(super) fn minimum_tag_table_width(ctx: &egui::Context) -> f32 {
    tag_header_widths(ctx).iter().sum::<f32>()
        + 2. * TAG_COLUMN_GAP
        + ctx.style().spacing.scroll.allocated_width()
}

fn tag_column_widths(available: f32, proportions: [f32; 3], minimum: [f32; 3]) -> [f32; 3] {
    let remaining = (available - minimum.iter().sum::<f32>()).max(0.);
    let extra: [f32; 3] =
        std::array::from_fn(|i| (proportions[i] * available - minimum[i]).max(0.));
    let total_extra = extra.iter().sum::<f32>();
    if total_extra == 0. {
        return minimum;
    }
    std::array::from_fn(|i| minimum[i] + remaining * extra[i] / total_extra)
}

fn branch_icon(ui: &mut egui::Ui, closed: bool, searching: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(
        BRANCH_ICON_SIZE,
        if searching {
            egui::Sense::hover()
        } else {
            egui::Sense::click()
        },
    );
    let label = if searching {
        "Gałąź rozwinięta podczas wyszukiwania"
    } else if closed {
        "Rozwiń podtagi"
    } else {
        "Zwiń podtagi"
    };
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            ui.is_enabled() && !searching,
            label,
        )
    });
    let c = rect.center();
    let ink = crate::catalog::TEAL;
    if response.hovered() && !searching || response.has_focus() {
        ui.painter()
            .rect_filled(rect.shrink(1.), 5., ink.gamma_multiply(0.13));
    }
    let points = if closed {
        [(-2., -4.), (2., 0.), (-2., 4.)]
    } else {
        [(-4., -2.), (0., 2.), (4., -2.)]
    };
    ui.painter().add(egui::Shape::line(
        points
            .into_iter()
            .map(|(x, y)| c + egui::vec2(x, y))
            .collect(),
        egui::Stroke::new(
            1.8_f32,
            if searching {
                crate::catalog::MUTED
            } else {
                ink
            },
        ),
    ));
    response.on_hover_text(label)
}

#[derive(Default)]
pub struct SearchView {
    pub edit_tag: Option<String>,
    pub delete_tag: Option<String>,
    pub view: crate::settings::TagView,
    add_child: Option<(String, String)>,
    tag_drag: Option<(String, egui::Pos2)>,
    dragging: bool,
    draft: String,
    applied: String,
    extended: bool,
    color_error: Option<String>,
    pdf_text: HashMap<String, Vec<String>>,
    // Both caches depend on the applied criteria. Typing in either input
    // leaves them intact until a publication search or tag change is committed.
    accepted: OnceCell<HashSet<String>>,
    counts: Option<(Scope, Vec<TagCount>)>,
}

pub(crate) fn tags(fields: &[(String, String)]) -> BTreeSet<&str> {
    let mut names = BTreeSet::new();
    for (field, value) in fields {
        match field.as_str() {
            "Tag" if !value.is_empty() => {
                names.insert(value.as_str());
            }
            "Tagi" => {
                names.extend(value.split(',').map(str::trim).filter(|s| !s.is_empty()));
            }
            _ => {}
        }
    }
    names
}

impl SearchView {
    #[cfg(test)]
    pub fn submit_query(&mut self, text: &str, extended: bool) {
        self.draft = text.into();
        if self.extended != extended {
            self.extended = extended;
            self.invalidate();
        }
        self.submit();
    }

    pub(crate) fn invalidate(&mut self) {
        self.accepted.take();
        self.counts = None;
    }

    pub fn clear(&mut self) {
        self.draft.clear();
        self.applied.clear();
        self.view.selected.clear();
        self.view.tag_input.clear();
        self.invalidate();
    }

    pub fn set_pdf_text(&mut self, text: HashMap<String, Vec<String>>) {
        self.pdf_text = text;
        self.invalidate();
    }

    pub fn extended_query(&self) -> Option<&str> {
        (self.extended && !self.applied.is_empty()).then_some(self.applied.as_str())
    }

    fn submit(&mut self) {
        if self.applied != self.draft.trim() {
            self.applied = self.draft.trim().to_owned();
            self.invalidate();
        }
    }

    pub fn controls_mode(&mut self, ui: &mut egui::Ui, include_pdf_hint: bool) {
        if ui
            .checkbox(&mut self.extended, "Rozszerzone")
            .on_hover_text(if include_pdf_hint {
                "Uwzględnij abstrakt, DOI i tekst PDF"
            } else {
                "Uwzględnij abstrakt i DOI"
            })
            .changed()
        {
            self.invalidate();
        }
        let submit = ui
            .add_enabled(
                self.draft.trim() != self.applied,
                egui::Button::new("Szukaj (Enter)"),
            )
            .clicked();
        let edit = ui.add(
            egui::TextEdit::singleline(&mut self.draft)
                .hint_text("Szukaj publikacji…")
                .desired_width(ui.available_width().clamp(60., 250.)),
        );
        ui.ctx()
            .accesskit_node_builder(edit.id, |node| node.set_label("Szukaj publikacji"));
        if submit || (edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
            self.submit();
        }
    }

    pub fn select_tag(&mut self, tag: String) {
        self.view.tag_input.clear();
        if self.view.selected.insert(tag) {
            self.invalidate();
        }
    }

    pub fn matching_ids(&self, lib: &Library) -> Option<&HashSet<String>> {
        if self.applied.is_empty() && self.view.selected.is_empty() {
            return None;
        }
        Some(self.accepted.get_or_init(|| {
            let query = Query::new(&self.applied);
            lib.publications
                .iter()
                .filter(|item| {
                    let details = lib
                        .details
                        .get(&item.id)
                        .map(Vec::as_slice)
                        .unwrap_or_default();
                    let names = lib.tag_tree.expand(tags(details));
                    if !self.view.selected.is_empty() {
                        if !self
                            .view
                            .selected
                            .iter()
                            .all(|tag| names.contains(tag.as_str()))
                        {
                            return false;
                        }
                    }
                    if self.applied.is_empty() {
                        return true;
                    }
                    let mut fields = vec![item.title.as_str(), &item.kind, &item.year, &item.added];
                    fields.extend(names);
                    for (field, value) in details {
                        if value.is_empty()
                            || (!self.extended
                                && matches!(
                                    field.as_str(),
                                    "DOI"
                                        | "Krótki opis"
                                        | "Abstrakt"
                                        | "Streszczenie"
                                        | "abstractNote"
                                ))
                        {
                            continue;
                        }
                        fields.push(value);
                    }
                    if self.extended
                        && let Some(fragments) = self.pdf_text.get(&item.id)
                    {
                        fields.extend(fragments.iter().map(String::as_str));
                    }
                    query.matches(&fields)
                })
                .map(|item| item.id.clone())
                .collect()
        }))
    }

    pub fn filter(&self, lib: &Library, rows: &mut Vec<&Publication>) {
        if let Some(matches) = self.matching_ids(lib) {
            rows.retain(|item| matches.contains(&item.id));
        }
    }

    pub fn empty_results(&mut self, ui: &mut egui::Ui) {
        if self.applied.is_empty() {
            ui.label("Brak wyników dla wybranych tagów.");
        } else {
            ui.label(format!("Brak wyników dla „{}”.", self.applied));
        }
        if ui.button("Wyczyść wyszukiwanie").clicked() {
            self.clear();
        }
    }

    fn count_tags(&self, lib: &Library, scope: &Scope) -> Vec<TagCount> {
        let mut rows = lib.rows(scope);
        self.filter(lib, &mut rows);
        let mut counts = HashMap::new();
        if *scope == Scope::All && self.view.selected.is_empty() && self.applied.is_empty() {
            counts.extend(lib.tag_tree.names().map(|name| (name, 0)));
        }
        for item in rows {
            if let Some(fields) = lib.details.get(&item.id) {
                for tag in lib.tag_tree.expand(tags(fields)) {
                    *counts.entry(tag).or_insert(0) += 1;
                }
            }
        }
        let mut list: Vec<_> = counts
            .into_iter()
            .map(|(name, count)| TagCount {
                name: name.into(),
                folded: fold(name),
                count,
            })
            .collect();
        list.sort_by(|a, b| a.folded.cmp(&b.folded).then_with(|| a.name.cmp(&b.name)));
        list
    }

    #[cfg(test)]
    pub fn tag_panel(&mut self, ui: &mut egui::Ui, lib: &Library, scope: &Scope) -> bool {
        self.tag_panel_mode(ui, lib, scope, false)
    }

    pub fn tag_panel_mode(
        &mut self,
        ui: &mut egui::Ui,
        lib: &Library,
        scope: &Scope,
        read_only: bool,
    ) -> bool {
        ui.separator();
        ui.horizontal(|ui| {
            ui.strong("Tagi");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_visible(
                        !self.view.selected.is_empty(),
                        egui::Button::new("Wyczyść tagi").small(),
                    )
                    .clicked()
                {
                    self.view.selected.clear();
                    self.invalidate();
                }
            });
        });
        if self
            .counts
            .as_ref()
            .is_none_or(|(cached_scope, _)| cached_scope != scope)
        {
            self.counts = Some((scope.clone(), self.count_tags(lib, scope)));
        }
        let tag_search = ui.add(
            egui::TextEdit::singleline(&mut self.view.tag_input)
                .hint_text("Szukaj tagu…")
                .desired_width(f32::INFINITY),
        );
        ui.ctx()
            .accesskit_node_builder(tag_search.id, |node| node.set_label("Szukaj tagu"));
        let needle = fold(&self.view.tag_input);
        let mut placement = None;
        if let Some((parent, child)) = &mut self.add_child {
            ui.label(format!("Podtag dla „{parent}”"));
            let edit = ui.add(
                egui::TextEdit::singleline(child)
                    .hint_text("Nowy lub istniejący tag…")
                    .desired_width(f32::INFINITY),
            );
            let submit = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if !child.trim().is_empty() {
                let query = fold(child.trim());
                let mut candidates: BTreeSet<_> = lib
                    .details
                    .values()
                    .flat_map(|f| tags(f))
                    .chain(lib.tag_tree.names())
                    .filter(|n| *n != parent && *n != child && fold(n).contains(&query))
                    .collect();
                for _ in 0..4 {
                    if let Some(name) = candidates.pop_first()
                        && ui.small_button(name).clicked()
                    {
                        *child = name.into();
                    }
                }
            }
            let mut cancel = false;
            ui.horizontal_wrapped(|ui| {
                let size = crate::catalog::button_group_size(ui, &["Zapisz podtag", "Anuluj"]);
                let valid = !child.trim().is_empty();
                let save = ui.add_enabled(
                    valid,
                    crate::catalog::confirm_button("Zapisz podtag").min_size(size),
                );
                if valid && (save.clicked() || submit) {
                    placement = Some((child.trim().to_owned(), Some(parent.clone())));
                }
                cancel = ui.add(egui::Button::new("Anuluj").min_size(size)).clicked();
            });
            if cancel {
                self.add_child = None;
            }
        }
        let mut list: Vec<_> = self.counts.as_ref().unwrap().1.iter().collect();
        if let Some((key, asc)) = self.view.tag_sort {
            list.sort_by(|a, b| {
                let cmp = match key {
                    1 => crate::tag_ui::hue_rank(lib.tag_colors.get(&a.name))
                        .cmp(&crate::tag_ui::hue_rank(lib.tag_colors.get(&b.name))),
                    2 => a.count.cmp(&b.count),
                    _ => a.folded.cmp(&b.folded),
                };
                (if asc { cmp } else { cmp.reverse() }).then_with(|| a.folded.cmp(&b.folded))
            });
        }
        let rank: HashMap<_, _> = list
            .iter()
            .enumerate()
            .map(|(i, e)| (e.name.as_str(), i))
            .collect();
        let mut visible = BTreeSet::new();
        let mut branches = BTreeSet::new();
        for entry in &list {
            let path = lib.tag_tree.path(&entry.name);
            branches.extend(path.iter().copied().take(path.len() - 1));
            if needle.is_empty() || path.iter().any(|name| fold(name).contains(&needle)) {
                visible.extend(path);
            }
        }
        list.retain(|e| {
            visible.contains(e.name.as_str())
                && (!needle.is_empty()
                    || lib
                        .tag_tree
                        .path(&e.name)
                        .into_iter()
                        .filter(|n| *n != e.name)
                        .all(|n| !self.view.collapsed.contains(n)))
        });
        list.sort_by_cached_key(|e| {
            lib.tag_tree
                .path(&e.name)
                .into_iter()
                .map(|n| rank[n])
                .collect::<Vec<_>>()
        });
        let mut toggle = None;
        let mut change = None;
        use egui_extras::{Column, TableBuilder};
        ui.spacing_mut().item_spacing.x = TAG_COLUMN_GAP;
        let order = self.view.order;
        let minimum = tag_header_widths(ui.ctx());
        let available =
            (ui.available_width() - ui.spacing().scroll.allocated_width() - 2. * TAG_COLUMN_GAP)
                .max(minimum.iter().sum());
        let widths = tag_column_widths(available, self.view.widths, minimum);
        let (pos, pressed, down, released) = ui.input(|i| {
            let p = &i.pointer;
            (
                p.interact_pos(),
                p.primary_pressed(),
                p.primary_down(),
                p.primary_released(),
            )
        });
        if pressed || (!down && !released) {
            self.tag_drag = None;
            self.dragging = false;
        }
        if let Some((_, start)) = &self.tag_drag {
            self.dragging |= pos.is_some_and(|p| {
                start.distance(p) > ui.ctx().options(|o| o.input_options.max_click_dist)
            });
        }
        let painter = ui.painter().clone();
        let over_panel = pos.is_some_and(|p| ui.ctx().layer_id_at(p) == Some(ui.layer_id()));
        let mut table = TableBuilder::new(ui)
            .id_salt("scope-tags")
            .drag_to_scroll(false)
            .striped(true)
            .min_scrolled_height(0.)
            .auto_shrink([false, true])
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .sense(egui::Sense::click());
        for i in order {
            table = table.column(Column::exact(widths[i]).clip(true));
        }
        table
            .header(22., |mut header| {
                for (pos, i) in order.into_iter().enumerate() {
                    let label = TAG_HEADERS[i];
                    header.col(|ui| {
                        let suffix = match self.view.tag_sort {
                            Some((k, true)) if k == i => " ↑",
                            Some((k, false)) if k == i => " ↓",
                            _ => "",
                        };
                        let header_response = ui.add(
                            egui::Label::new(
                                egui::RichText::new(format!("{label}{suffix}")).strong(),
                            )
                            .sense(egui::Sense::click()),
                        );
                        header_response.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::WidgetType::Button,
                                ui.is_enabled(),
                                format!("Sortuj tagi według: {label}{suffix}"),
                            )
                        });
                        header_response.context_menu(|ui| {
                            for (label, other) in [
                                ("Przesuń w lewo", pos.checked_sub(1)),
                                ("Przesuń w prawo", (pos < 2).then_some(pos + 1)),
                            ] {
                                if let Some(other) = other
                                    && ui.button(label).clicked()
                                {
                                    self.view.order.swap(pos, other);
                                    ui.close_menu();
                                }
                            }
                        });
                        if pos < 2 {
                            let rect = ui.max_rect();
                            let center = rect.right_center() - egui::vec2(2., 0.);
                            let drag = ui
                                .interact(
                                    egui::Rect::from_center_size(
                                        center,
                                        egui::vec2(7., rect.height()),
                                    ),
                                    ui.id().with(("tag-divider", i)),
                                    egui::Sense::drag(),
                                )
                                .on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
                            ui.painter().vline(
                                center.x,
                                rect.y_range(),
                                ui.visuals().widgets.noninteractive.bg_stroke,
                            );
                            if drag.dragged() {
                                let other = order[pos + 1];
                                let delta = drag
                                    .drag_delta()
                                    .x
                                    .clamp(minimum[i] - widths[i], widths[other] - minimum[other]);
                                if delta != 0. {
                                    let mut resized = widths;
                                    resized[i] += delta;
                                    resized[other] -= delta;
                                    self.view.widths = resized.map(|width| width / available);
                                }
                            }
                        }
                        if header_response.clicked() {
                            self.view.tag_sort = match self.view.tag_sort {
                                Some((k, true)) if k == i => Some((i, false)),
                                Some((k, false)) if k == i => None,
                                _ => Some((i, true)),
                            };
                        }
                    });
                }
            })
            .body(|body| {
                body.rows(23., list.len(), |mut row| {
                    let entry = list[row.index()];
                    let color = crate::tag_ui::color(lib.tag_colors.get(&entry.name));
                    let palette = |ui: &mut egui::Ui| {
                        ui.label("Kolor tagu");
                        egui::Grid::new(("palette", &entry.name)).show(ui, |ui| {
                            for (position, &i) in crate::tag_ui::HUE_ORDER.iter().enumerate() {
                                let (label, _) = crate::tag_ui::PALETTE[i];
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new(label).color(crate::catalog::INK),
                                        )
                                        .fill(crate::tag_ui::color(Some(&i))),
                                    )
                                    .clicked()
                                {
                                    change = Some((entry.name.clone(), Some(i)));
                                    ui.close_menu();
                                }
                                if position % 2 == 1 {
                                    ui.end_row();
                                }
                            }
                        });
                        if ui.button("Bez koloru").clicked() {
                            change = Some((entry.name.clone(), None));
                            ui.close_menu();
                        }
                    };
                    // Both the swatch and the name's context menu open the same palette.
                    let mut palette = palette;
                    let mut control_clicked = false;
                    row.set_selected(self.view.selected.contains(&entry.name));
                    for i in order {
                        row.col(|ui| match i {
                            0 => {
                                let depth = lib.tag_tree.path(&entry.name).len();
                                ui.add_space((depth - 1) as f32 * 12.);
                                if branches.contains(entry.name.as_str()) {
                                    let closed = self.view.collapsed.contains(&entry.name)
                                        && needle.is_empty();
                                    if branch_icon(ui, closed, !needle.is_empty()).clicked() {
                                        control_clicked = true;
                                        if closed {
                                            self.view.collapsed.remove(&entry.name);
                                        } else {
                                            self.view.collapsed.insert(entry.name.clone());
                                        }
                                    }
                                } else {
                                    ui.allocate_space(BRANCH_ICON_SIZE);
                                }
                                let selected = self.view.selected.contains(&entry.name);
                                let mut button = egui::Button::new(
                                    egui::RichText::new(&entry.name).color(crate::catalog::INK),
                                )
                                .fill(color)
                                .truncate();
                                if selected {
                                    button = button
                                        .stroke(egui::Stroke::new(2.0_f32, crate::catalog::TEAL));
                                }
                                let hover = if read_only {
                                    entry.name.clone()
                                } else {
                                    format!("{} · prawy przycisk: hierarchia i kolor", entry.name)
                                };
                                let response = ui.add(button).on_hover_text(hover);
                                if response.clicked() {
                                    toggle = Some((entry.name.clone(), !selected));
                                }
                                if !read_only {
                                    response.context_menu(|ui| {
                                        if ui.button("Edytuj tag…").clicked() {
                                            self.edit_tag = Some(entry.name.clone());
                                            ui.close_menu();
                                        }
                                        if ui.button("Usuń tag…").clicked() {
                                            self.delete_tag = Some(entry.name.clone());
                                            ui.close_menu();
                                        }
                                        if depth < 3
                                            && ui.button("Dodaj lub przenieś podtag…").clicked()
                                        {
                                            self.add_child =
                                                Some((entry.name.clone(), String::new()));
                                            ui.close_menu();
                                        }
                                        if depth > 1
                                            && ui.button("Przenieś na główny poziom").clicked()
                                        {
                                            placement = Some((entry.name.clone(), None));
                                            ui.close_menu();
                                        }
                                        palette(ui);
                                    });
                                }
                            }
                            1 => {
                                let name = lib
                                    .tag_colors
                                    .get(&entry.name)
                                    .and_then(|i| crate::tag_ui::PALETTE.get(*i))
                                    .map_or("Bez koloru", |p| p.0);
                                if read_only {
                                    ui.label(
                                        egui::RichText::new("  ●  ")
                                            .color(crate::catalog::INK)
                                            .background_color(color),
                                    )
                                    .on_hover_text(name);
                                } else {
                                    let swatch = ui
                                        .menu_button(
                                            egui::RichText::new("  ●  ")
                                                .color(crate::catalog::INK)
                                                .background_color(color),
                                            &mut palette,
                                        )
                                        .response
                                        .on_hover_text(format!("{name} · Zmień kolor"));
                                    control_clicked |= swatch.clicked();
                                }
                            }
                            _ => {
                                if ui
                                    .add(
                                        egui::Label::new(entry.count.to_string())
                                            .selectable(false)
                                            .sense(egui::Sense::click()),
                                    )
                                    .clicked()
                                {
                                    toggle = Some((
                                        entry.name.clone(),
                                        !self.view.selected.contains(&entry.name),
                                    ));
                                }
                            }
                        });
                    }
                    let response = row.response();
                    let rect = response.interact_rect;
                    if !read_only
                        && over_panel
                        && let Some(p) = pos.filter(|p| rect.contains(*p))
                    {
                        if pressed {
                            self.tag_drag = Some((entry.name.clone(), p));
                        }
                        if self.dragging
                            && let Some((source, _)) = &self.tag_drag
                        {
                            let allowed = lib.tag_tree.can_move_under(source, &entry.name);
                            response.ctx.set_cursor_icon(if allowed {
                                egui::CursorIcon::Grabbing
                            } else {
                                egui::CursorIcon::NotAllowed
                            });
                            if allowed {
                                painter.rect_stroke(
                                    rect,
                                    3.,
                                    (2., crate::catalog::TEAL),
                                    egui::StrokeKind::Inside,
                                );
                                if released {
                                    placement = Some((source.clone(), Some(entry.name.clone())));
                                }
                            }
                        }
                    }
                    if !control_clicked && response.clicked() {
                        toggle = Some((
                            entry.name.clone(),
                            !self.view.selected.contains(&entry.name),
                        ));
                    }
                })
            });
        if !read_only && self.dragging {
            toggle = None;
            if let Some((name, _)) = &self.tag_drag {
                egui::DragAndDrop::set_payload(ui.ctx(), crate::catalog::DraggedTag(name.clone()));
            }
            if !released && let (Some((name, _)), Some(p)) = (&self.tag_drag, pos) {
                egui::Area::new(egui::Id::new("dragged-tag-label"))
                    .order(egui::Order::Tooltip)
                    .interactable(false)
                    .fixed_pos(p + egui::vec2(14., 16.))
                    .show(ui.ctx(), |ui| {
                        egui::Frame::popup(ui.style()).show(ui, |ui| {
                            ui.label(name);
                        });
                    });
            }
        }
        if released {
            self.tag_drag = None;
            self.dragging = false;
        }
        if !read_only && let Some((name, parent)) = placement {
            match crate::tag_tree::Tree::place(&lib.path, &name, parent.as_deref()) {
                Ok(()) => {
                    self.add_child = None;
                    self.color_error = None;
                    if let Some(parent) = parent {
                        for name in lib.tag_tree.path(&parent) {
                            self.view.collapsed.remove(name);
                        }
                    }
                    return true;
                }
                Err(e) => self.color_error = Some(e.to_string()),
            }
        }
        if let Some((name, checked)) = toggle {
            if checked {
                self.view.selected.insert(name);
            } else {
                self.view.selected.remove(&name);
            }
            self.invalidate();
        }
        if !read_only && let Some((name, index)) = change {
            let result = rusqlite::Connection::open(&lib.path).and_then(|db| match index {
                Some(i) => db.execute("INSERT INTO tag_color(name,color) VALUES(?,?) ON CONFLICT(name) DO UPDATE SET color=excluded.color",rusqlite::params![name,i as i64]),
                None => db.execute("DELETE FROM tag_color WHERE name=?",[name]),
            });
            match result {
                Ok(_) => {
                    self.color_error = None;
                    return true;
                }
                Err(e) => self.color_error = Some(format!("Nie zapisano koloru: {e}")),
            }
        }
        if let Some(e) = &self.color_error {
            ui.label(e);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrow_sidebar_displays_full_tag_headers_and_preserves_saved_widths() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let lib = Library::open(&dir.path().join("demo.db"), true)?;
        let ctx = egui::Context::default();
        crate::catalog::theme(&ctx);
        let mut view = SearchView::default();
        let saved = [0.94, 0.03, 0.03];
        view.view.widths = saved;
        view.view.order = [1, 0, 2];
        view.view.tag_sort = Some((2, false));
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(840., 480.),
            )),
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| {
            let frame = crate::catalog::frame(crate::catalog::NAV, 12, 16);
            let width = minimum_tag_table_width(ctx) + frame.inner_margin.sum().x;
            egui::SidePanel::left("test-nav")
                .exact_width(width)
                .frame(frame)
                .show(ctx, |ui| {
                    view.tag_panel(ui, &lib, &Scope::All);
                });
        });
        let mut headers = Vec::new();
        for shape in output.shapes {
            if let egui::Shape::Text(text) = shape.shape {
                let label = text.galley.text();
                if matches!(label, "Kolor" | "Nazwa" | "Liczba ↓") {
                    assert!(!text.galley.elided);
                    assert!(text.pos.x + text.galley.size().x <= shape.clip_rect.right() + 1.);
                    headers.push(label.to_owned());
                }
            }
        }
        assert_eq!(headers, ["Kolor", "Nazwa", "Liczba ↓"]);
        assert_eq!(view.view.widths, saved);
        Ok(())
    }

    #[test]
    fn branch_icon_toggles_children_and_keeps_filter() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("tree.db");
        Library::open(&path, true)?;
        crate::tag_tree::Tree::place(&path, "Java", Some("Programowanie"))?;
        let lib = Library::open(&path, true)?;
        let ctx = egui::Context::default();
        let mut view = SearchView::default();
        let mut frame = |events| {
            let output = ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default()
                        .show(ctx, |ui| view.tag_panel(ui, &lib, &Scope::All));
                },
            );
            let mut java = false;
            let mut icon = None;
            let mut labels = HashMap::new();
            for shape in output.shapes {
                match shape.shape {
                    egui::Shape::Text(t) if t.galley.text() == "Java" => java = true,
                    egui::Shape::Text(t) => {
                        labels.insert(t.galley.text().to_owned(), t.pos.x);
                    }
                    egui::Shape::Path(p) if p.points.len() == 3 && p.stroke.width == 1.8 => {
                        icon = Some(p.points)
                    }
                    _ => {}
                }
            }
            assert_eq!(labels["Programowanie"], labels["bibliografia"]);
            (java, icon.unwrap())
        };
        let (visible, down) = frame(vec![]);
        assert!(visible && down[0].y < down[1].y && down[0].y == down[2].y);
        let pos = down[1];
        for pressed in [true, false] {
            frame(vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ]);
        }
        let (visible, right) = frame(vec![]);
        assert!(!visible && right[0].x < right[1].x && right[0].x == right[2].x);
        assert!(view.view.selected.is_empty());
        Ok(())
    }

    #[test]
    fn three_level_tags_persist_filter_and_count_each_record_once() -> anyhow::Result<()> {
        use crate::tag_tree::Tree;
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("tree.db");
        Library::open(&path, true)?;
        Tree::place(&path, "Rzym", Some("Historia"))?;
        Tree::place(&path, "Cesarstwo", Some("Rzym"))?;
        assert!(Tree::place(&path, "Nowy", Some("Cesarstwo")).is_err());
        assert!(Tree::place(&path, "Historia", Some("Cesarstwo")).is_err());
        assert!(Tree::place(&path, "Rzym", Some("Rzym")).is_err());
        let mut lib = Library::open(&path, true)?;
        assert!(!lib.tag_tree.can_move_under("Rzym", "Rzym"));
        assert!(!lib.tag_tree.can_move_under("Historia", "Cesarstwo"));
        assert!(!lib.tag_tree.can_move_under("Historia", "Nowy"));
        assert!(lib.tag_tree.can_move_under("Rzym", "Nowy"));
        assert_eq!(
            lib.tag_tree.path("Cesarstwo"),
            ["Historia", "Rzym", "Cesarstwo"]
        );
        assert!(!lib.tag_tree.names().any(|name| name == "Nowy"));
        lib.details.get_mut("A").unwrap().extend([
            ("Tag".into(), "Cesarstwo".into()),
            ("Tag".into(), "Rzym".into()),
        ]);
        let mut search = SearchView::default();
        search.select_tag("Historia".into());
        let mut rows = lib.rows(&Scope::All);
        search.filter(&lib, &mut rows);
        assert_eq!(
            rows.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(),
            ["A"]
        );
        assert_eq!(
            search
                .count_tags(&lib, &Scope::All)
                .iter()
                .find(|t| t.name == "Historia")
                .unwrap()
                .count,
            1
        );
        Tree::place(&path, "Rzym", None)?;
        assert_eq!(
            Library::open(&path, true)?.tag_tree.path("Cesarstwo"),
            ["Rzym", "Cesarstwo"]
        );
        Ok(())
    }
    #[test]
    fn long_tag_table_stays_still_while_dragging_a_row() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("scroll.db");
        let mut lib = Library::open(&path, true)?;
        for i in 0..80 {
            lib.details
                .get_mut("A")
                .unwrap()
                .push(("Tag".into(), format!("Grupa {i:02}")));
        }
        let ctx = egui::Context::default();
        let mut view = SearchView::default();
        let mut frame = |events| {
            ctx.run(
                egui::RawInput {
                    events,
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(400., 340.),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default()
                        .show(ctx, |ui| view.tag_panel(ui, &lib, &Scope::All));
                },
            )
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Text(t) => {
                    Some((t.galley.text().to_owned(), t.pos + egui::vec2(3., 4.)))
                }
                _ => None,
            })
            .collect::<std::collections::BTreeMap<_, _>>()
        };
        frame(vec![]);
        frame(vec![]);
        let before = frame(vec![]);
        assert!(!before.contains_key("Grupa 79"));
        let source = before["Grupa 07"] + egui::vec2(85., 0.);
        let target = before["Grupa 01"];
        let press = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        frame(vec![egui::Event::PointerMoved(source), press(source, true)]);
        frame(vec![egui::Event::PointerMoved(
            source - egui::vec2(0., 20.),
        )]);
        frame(vec![egui::Event::PointerMoved(target)]);
        assert_eq!(frame(vec![]).get("Grupa 01"), Some(&target));
        frame(vec![press(target, false)]);
        assert_eq!(
            Library::open(&path, true)?.tag_tree.parent("Grupa 07"),
            Some("Grupa 01")
        );
        frame(vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0., -120.),
            modifiers: Default::default(),
        }]);
        assert_ne!(frame(vec![]).get("Grupa 01"), Some(&target));
        Ok(())
    }

    #[test]
    fn wide_sidebar_sorts_tags_and_persists_the_chosen_color() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("demo.db");
        let lib = Library::open(&path, true)?;
        let ctx = egui::Context::default();
        let mut view = SearchView::default();
        let mut frame = |events| {
            ctx.run(
                egui::RawInput {
                    events,
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(620., 600.),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default()
                        .show(ctx, |ui| view.tag_panel(ui, &lib, &Scope::All));
                },
            )
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Text(t) => {
                    Some((t.galley.text().to_owned(), t.pos + egui::vec2(3., 4.)))
                }
                _ => None,
            })
            .collect::<std::collections::BTreeMap<_, _>>()
        };
        let before = frame(vec![]);
        assert!(before["bibliografia"].y < before["metody"].y);
        assert!(before["1"].x > before["bibliografia"].x);
        let mut click = |label: &str, button| {
            let pos = frame(vec![])[label];
            for pressed in [true, false] {
                frame(vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button,
                        pressed,
                        modifiers: Default::default(),
                    },
                ]);
            }
            frame(vec![])
        };
        click("Liczba", egui::PointerButton::Primary);
        let desc = click("Liczba ↑", egui::PointerButton::Primary);
        assert!(desc["metody"].y < desc["bibliografia"].y);
        let reset = click("Liczba ↓", egui::PointerButton::Primary);
        assert_eq!(reset["metody"], before["metody"]);
        click("metody", egui::PointerButton::Secondary);
        click("Szałwia", egui::PointerButton::Primary);
        assert_eq!(
            Library::open(&path, true)?.tag_colors.get("metody"),
            Some(&0)
        );
        assert!(click("2", egui::PointerButton::Primary).contains_key("Wyczyść tagi"));
        assert!(!click("2", egui::PointerButton::Primary).contains_key("Wyczyść tagi"));
        click("Nazwa", egui::PointerButton::Secondary);
        let reordered = click("Przesuń w prawo", egui::PointerButton::Primary);
        assert!(reordered["Kolor"].x < reordered["Nazwa"].x);
        let start = reordered["Nazwa"] - egui::vec2(8., 0.);
        let end = start + egui::vec2(30., 0.);
        let drag = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        frame(vec![egui::Event::PointerMoved(start), drag(start, true)]);
        frame(vec![egui::Event::PointerMoved(end)]);
        frame(vec![drag(end, false)]);
        assert!(frame(vec![])["Nazwa"].x > reordered["Nazwa"].x + 10.);
        let empty = frame(vec![])["2"] + egui::vec2(35., 0.);
        frame(vec![egui::Event::PointerMoved(empty), drag(empty, true)]);
        frame(vec![drag(empty, false)]);
        assert!(frame(vec![]).contains_key("Wyczyść tagi"));
        let rows = frame(vec![]);
        let source = egui::pos2(empty.x, rows["bibliografia"].y);
        let target = rows["metody"];
        frame(vec![egui::Event::PointerMoved(source), drag(source, true)]);
        frame(vec![egui::Event::PointerMoved(target)]);
        assert_eq!(
            Library::open(&path, true)?.tag_tree.parent("bibliografia"),
            None
        );
        frame(vec![drag(target, false)]);
        assert_eq!(
            Library::open(&path, true)?.tag_tree.parent("bibliografia"),
            Some("metody")
        );
        assert_eq!(view.view.selected.len(), 1);
        Ok(())
    }
    #[test]
    fn clear_tags_shares_header_without_moving_search_or_first_row() {
        let dir = tempfile::tempdir().unwrap();
        let lib = Library::open(&dir.path().join("demo.db"), true).unwrap();
        for width in [145., 212.] {
            let ctx = egui::Context::default();
            let mut view = SearchView::default();
            let mut render = |events| {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(width, 420.),
                    )),
                    events,
                    ..Default::default()
                };
                ctx.run(raw, |ctx| {
                    egui::CentralPanel::default()
                        .show(ctx, |ui| view.tag_panel(ui, &lib, &Scope::All));
                })
                .shapes
                .into_iter()
                .filter_map(|s| match s.shape {
                    egui::Shape::Text(t) => Some((t.galley.text().to_owned(), t.pos)),
                    _ => None,
                })
                .collect::<std::collections::BTreeMap<_, _>>()
            };
            let before = render(vec![]);
            assert_eq!(before["bibliografia"].x, before["metody"].x);
            let pos = before["bibliografia"] + egui::vec2(4., 6.);
            let click = |pos, pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            render(vec![egui::Event::PointerMoved(pos), click(pos, true)]);
            render(vec![click(pos, false)]);
            let after = render(vec![]);
            for text in ["Szukaj tagu…", "bibliografia"] {
                assert_eq!(before[text], after[text]);
            }
            assert!(after["Wyczyść tagi"].x > after["Tagi"].x);
            assert!((after["Wyczyść tagi"].y - after["Tagi"].y).abs() < 4.);
            let pos = after["Wyczyść tagi"] + egui::vec2(4., 6.);
            render(vec![egui::Event::PointerMoved(pos), click(pos, true)]);
            render(vec![click(pos, false)]);
            assert!(!render(vec![]).contains_key("Wyczyść tagi"));
        }
    }

    #[test]
    fn draft_extended_scope_pdf_and_tags_are_independent() {
        let dir = tempfile::tempdir().unwrap();
        let mut lib = Library::open(&dir.path().join("test.db"), true).unwrap();
        lib.details.get_mut("A").unwrap().extend([
            ("DOI".into(), "unique-doi".into()),
            ("Krótki opis".into(), "starożytność".into()),
            ("Tag".into(), "Łódź, Polska".into()),
            ("Tag".into(), "bibliografia".into()),
        ]);
        let mut view = SearchView::default();
        view.set_pdf_text(HashMap::from([(
            "A".into(),
            vec!["Unikatowy dokument".into()],
        )]));
        let ids = |view: &SearchView, scope| {
            let mut rows = lib.rows(&scope);
            view.filter(&lib, &mut rows);
            rows.iter().map(|item| item.id.as_str()).collect::<Vec<_>>()
        };
        let counts = view.count_tags(&lib, &Scope::Collection("K".into()));
        assert!(
            counts
                .iter()
                .any(|entry| entry.name == "bibliografia" && entry.count == 1)
        );
        assert!(
            counts
                .iter()
                .any(|entry| entry.name == "Łódź, Polska" && entry.folded == "lodz, polska")
        );
        assert!(
            counts
                .iter()
                .any(|entry| entry.name == "metody" && entry.count == 2)
        );
        view.draft = "unique-doi starozyt unikat".into();
        assert_eq!(ids(&view, Scope::All).len(), 3);
        view.submit();
        assert!(ids(&view, Scope::All).is_empty());
        view.extended = true;
        view.invalidate();
        assert_eq!(ids(&view, Scope::All), ["A"]);
        view.view.selected.insert("brak".into());
        view.invalidate();
        assert!(view.count_tags(&lib, &Scope::All).is_empty());
        view.view.selected.clear();
        view.invalidate();
        assert_eq!(ids(&view, Scope::All), ["A"]);
        view.clear();
        assert_eq!(ids(&view, Scope::Unfiled), ["C"]);
        assert!(view.extended_query().is_none());
    }
}
