use crate::{
    catalog,
    library::{Collection, Scope},
};
use eframe::egui;
use std::collections::HashSet;

pub(super) struct PublicationDrop {
    pub collection_id: String,
    pub publication_ids: Vec<String>,
}

pub(super) fn show(
    ui: &mut egui::Ui,
    collections: &[Collection],
    initially_open: &[String],
    scope: &mut Scope,
    highlighted: HashSet<String>,
    editor: &mut crate::collections::CollectionEditor,
    read_only: bool,
) -> Option<PublicationDrop> {
    ui.label(
        egui::RichText::new("Kolekcje")
            .strong()
            .color(catalog::MUTED),
    );
    ui.separator();
    egui::ScrollArea::vertical()
        .id_salt("tree")
        .max_height((ui.available_height() - 112.).max(40.))
        .auto_shrink([false, true])
        .show(ui, |ui| {
            let key = ui.make_persistent_id("highlighted_collections");
            let previous = ui
                .data_mut(|d| d.remove_temp::<HashSet<String>>(key))
                .unwrap_or_default();
            let mut reveal = HashSet::new();
            for id in highlighted.difference(&previous) {
                let mut current = id;
                while let Some(parent) = collections
                    .iter()
                    .find(|c| c.id == *current)
                    .and_then(|c| c.parent.as_ref())
                {
                    if !reveal.insert(parent.as_str()) {
                        break;
                    }
                    current = parent;
                }
            }
            let mut tree = TreeInteraction {
                highlighted: &highlighted,
                reveal,
                editor,
                initially_open,
                collections,
                scope,
                drop: None,
                rows: Vec::new(),
                read_only,
            };
            tree.branch(ui, None, true);
            if let Some(row) = tree.rows.iter().find(|r| {
                highlighted.contains(&r.collection.id) && !previous.contains(&r.collection.id)
            }) {
                row.response.scroll_to_me(None);
            }
            tree.keyboard(ui);
            let dropped = tree.drop;
            ui.data_mut(|d| d.insert_temp(key, highlighted));
            dropped
        })
        .inner
}

struct TreeInteraction<'a> {
    highlighted: &'a HashSet<String>,
    reveal: HashSet<&'a str>,
    editor: &'a mut crate::collections::CollectionEditor,
    initially_open: &'a [String],
    collections: &'a [Collection],
    scope: &'a mut Scope,
    drop: Option<PublicationDrop>,
    rows: Vec<CollectionRow<'a>>,
    read_only: bool,
}
struct CollectionRow<'a> {
    collection: &'a Collection,
    response: egui::Response,
    branch: Option<egui::Id>,
}
impl TreeInteraction<'_> {
    fn keyboard(&mut self, ui: &egui::Ui) {
        use egui::Key::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp};
        use egui::collapsing_header::CollapsingState;
        if !ui.is_enabled() {
            return;
        }
        let Some(index) = self.rows.iter().position(|row| row.response.has_focus()) else {
            return;
        };
        let row = &self.rows[index];
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                row.response.id,
                egui::EventFilter {
                    vertical_arrows: true,
                    horizontal_arrows: true,
                    ..Default::default()
                },
            )
        });
        let key = ui.input_mut(|input| {
            [ArrowUp, ArrowDown, ArrowLeft, ArrowRight]
                .into_iter()
                .find(|&key| input.consume_key(egui::Modifiers::NONE, key))
        });
        let Some(key) = key else { return };
        let mut next = index;
        match key {
            ArrowUp => next = index.saturating_sub(1),
            ArrowDown => next = (index + 1).min(self.rows.len() - 1),
            ArrowLeft | ArrowRight => {
                let mut state = row
                    .branch
                    .and_then(|id| CollapsingState::load(ui.ctx(), id));
                let open = state.as_ref().is_some_and(|s| s.is_open());
                if let Some(state) = &mut state
                    && open != (key == ArrowRight)
                {
                    state.set_open(!open);
                    state.store(ui.ctx());
                } else if key == ArrowRight && open {
                    next = self
                        .rows
                        .iter()
                        .position(|r| r.collection.parent.as_ref() == Some(&row.collection.id))
                        .unwrap_or(index);
                } else if key == ArrowLeft
                    && let Some(parent) = &row.collection.parent
                {
                    next = self
                        .rows
                        .iter()
                        .position(|r| &r.collection.id == parent)
                        .unwrap_or(index);
                }
            }
            _ => unreachable!(),
        }
        let target = &self.rows[next];
        *self.scope = Scope::Collection(target.collection.id.clone());
        if !target.response.has_focus() {
            target.response.request_focus();
        }
        target.response.scroll_to_me(None);
        ui.ctx().request_repaint();
    }

    fn branch(&mut self, ui: &mut egui::Ui, parent: Option<&str>, visible: bool) {
        for c in self
            .collections
            .iter()
            .filter(|c| c.parent.as_deref() == parent)
        {
            let target = Scope::Collection(c.id.clone());
            let mut row = |ui: &mut egui::Ui| {
                let response = catalog::nav_response(
                    ui,
                    *self.scope == target,
                    self.highlighted.contains(&c.id),
                    &c.name,
                );
                if !self.read_only {
                    response.context_menu(|ui| {
                        if ui.button("Utwórz podkolekcję").clicked() {
                            self.editor.begin_create(Some(c.id.clone()));
                            ui.close_menu();
                        }
                    });
                }
                if response.is_pointer_button_down_on() && !response.has_focus() {
                    response.request_focus();
                }
                if response.clicked() {
                    *self.scope = target.clone();
                    if !response.has_focus() {
                        response.request_focus();
                    }
                }
                if !self.read_only
                    && response
                        .dnd_hover_payload::<catalog::DraggedPublications>()
                        .is_some()
                {
                    ui.painter().rect_stroke(
                        response.rect,
                        4.,
                        (2., catalog::TEAL),
                        egui::StrokeKind::Inside,
                    );
                }
                if !self.read_only
                    && let Some(drag) =
                        response.dnd_release_payload::<catalog::DraggedPublications>()
                {
                    self.drop = Some(PublicationDrop {
                        collection_id: c.id.clone(),
                        publication_ids: drag.keys.clone(),
                    });
                }
                response
            };
            if self
                .collections
                .iter()
                .any(|child| child.parent.as_deref() == Some(&c.id))
            {
                let id = ui.make_persistent_id(("collection", &c.id));
                let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
                    ui.ctx(),
                    id,
                    self.initially_open.contains(&c.id),
                );
                if self.reveal.contains(c.id.as_str()) {
                    state.set_open(true);
                }
                let header = state.show_header(ui, row);
                let open = header.is_open();
                let index = self.rows.len();
                let (toggle, header, _) =
                    header.body(|ui| self.branch(ui, Some(&c.id), visible && open));
                if toggle.clicked() {
                    *self.scope = target;
                    header.inner.request_focus();
                }
                if visible {
                    self.rows.insert(
                        index,
                        CollectionRow {
                            collection: c,
                            response: header.inner,
                            branch: Some(id),
                        },
                    );
                }
            } else {
                let response = ui
                    .horizontal(|ui| {
                        ui.add_space(ui.spacing().indent);
                        row(ui)
                    })
                    .inner;
                if visible {
                    self.rows.push(CollectionRow {
                        collection: c,
                        response,
                        branch: None,
                    });
                }
            }
        }
    }
}
