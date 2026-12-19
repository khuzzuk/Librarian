use crate::{
    catalog::{self, Selection},
    chapters::Review,
    editor::Editor,
    library::{Library, Publication},
    material_lookup::Lookup,
    material_view::MaterialView,
    materials::Number,
    settings::Layout,
};
use eframe::egui;

pub(super) struct PublicationCard<'a> {
    pub editor: &'a mut Editor,
    pub chapters: &'a mut Review,
    pub lookup: &'a mut Lookup,
    pub materials: &'a mut MaterialView,
    pub client: Option<&'a mut crate::client::ClientView>,
}

#[derive(Default)]
pub(super) struct CardResponse {
    pub clear_selection: bool,
    pub changed: bool,
}

impl PublicationCard<'_> {
    pub fn show(
        mut self,
        ctx: &egui::Context,
        library: &Library,
        selection: &Selection,
        layout: &mut Layout,
        navigation_width: f32,
        form_open: bool,
    ) -> CardResponse {
        let width = ctx.screen_rect().width();
        let max_width = (width - navigation_width - 332.).clamp(180., width * 0.40);
        let panel = egui::SidePanel::right("details")
            .default_width(width * layout.value.details_percent / 100.)
            .width_range(180.0..=max_width)
            .frame(catalog::frame(
                egui::Color32::from_rgb(248, 248, 243),
                14,
                14,
            ))
            .show(ctx, |ui| {
                let (_, bounds) = ui.allocate_space(ui.available_size());
                let mut content = ui.new_child(egui::UiBuilder::new().max_rect(bounds));
                content.set_clip_rect(content.clip_rect().intersect(bounds));
                if form_open {
                    content.disable();
                }
                let item = selection
                    .active()
                    .and_then(|id| library.publications.iter().find(|item| item.id == id));
                let Some(item) = item else {
                    for label in ["Tytuł", "Autorzy", "Rok", "Tagi"] {
                        content.add_space(6.);
                        content.label(egui::RichText::new(label).color(catalog::MUTED));
                        content.add_space(14.);
                        content.separator();
                    }
                    return CardResponse::default();
                };

                content.spacing_mut().scroll.floating = false;
                egui::ScrollArea::vertical()
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                    .id_salt(("details", &item.id))
                    .auto_shrink([false, false])
                    .show(&mut content, |ui| {
                        self.show_item(ui, library, item, selection, layout)
                    })
                    .inner
            });
        layout.panel(ctx, false, panel.response.rect.width());
        panel.inner
    }

    fn show_item(
        &mut self,
        ui: &mut egui::Ui,
        library: &Library,
        item: &Publication,
        selection: &Selection,
        layout: &mut Layout,
    ) -> CardResponse {
        ui.set_width(ui.available_width());
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        let read_only = self.client.is_some();
        let clear_selection = ui
            .horizontal(|ui| {
                let has_material = match library.materials.numbers.get(&item.id) {
                    Some(Number::Valid(number)) => library
                        .materials
                        .files
                        .get(number)
                        .is_some_and(|paths| !paths.is_empty()),
                    _ => false,
                };
                if !read_only
                    && !has_material
                    && ui.small_button("Szukaj materiału po tytule…").clicked()
                {
                    self.lookup.open(library, item, ui.ctx());
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.small_button("×")
                        .on_hover_text("Wyczyść zaznaczenie")
                        .clicked()
                })
                .inner
            })
            .inner;
        if !read_only {
            self.chapters.card(ui, library, &item.id);
        }
        let edited = self.editor.inspect_with_client(
            ui,
            library,
            item,
            &selection.ids,
            self.materials,
            &mut layout.value.visible_fields,
            self.client.take(),
        );
        CardResponse {
            clear_selection,
            changed: edited,
        }
    }
}
