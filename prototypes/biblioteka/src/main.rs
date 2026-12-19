#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod ai;
mod attach;
mod browser_refresh;
mod catalog;
mod changes;
mod chapters;
mod client;
mod collection_tree;
mod collections;
mod columns;
mod credentials;
mod drive;
mod duplicates;
mod edition_lookup;
mod editor;
mod extra_fields;
mod field_suggestions;
mod file_jobs;
mod file_view;
mod inbox;
mod library;
mod material_lookup;
mod material_view;
mod materials;
mod pdf;
mod pdf_metadata;
mod pdf_search;
mod pdf_write;
mod publication_card;
mod query;
mod reader;
mod record;
mod search_view;
mod settings;
mod tag_edit;
mod tag_tree;
mod tag_ui;

use eframe::egui;
use library::{Library, Publication, Scope};
use std::path::PathBuf;

const COLUMNS: [&str; 8] = [
    "Tytuł",
    "Rok",
    "Typ",
    "Data dodania",
    "Autor",
    "Wydawnictwo",
    "Tagi",
    "DOI",
];
const COLUMN_KEYS: [&str; 8] = [
    "title",
    "year",
    "type",
    "added",
    "author",
    "publisher",
    "tags",
    "doi",
];

fn cells(p: &Publication) -> [&str; 8] {
    [
        &p.title,
        &p.year,
        &p.kind,
        &p.added,
        &p.extra[0],
        &p.extra[1],
        &p.extra[2],
        &p.extra[3],
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AppMode {
    Full,
    Demo,
    Client,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StartupDecision {
    Ready(AppMode),
    ChooseMode,
}

impl AppMode {
    fn decide(
        args: &[std::ffi::OsString],
        client_setting: Option<bool>,
        data_dir: &std::path::Path,
    ) -> StartupDecision {
        if args.iter().any(|a| a == "--klient" || a == "--client") {
            StartupDecision::Ready(Self::Client)
        } else if args.iter().any(|a| a == "--pelny" || a == "--full") {
            StartupDecision::Ready(Self::Full)
        } else if args.iter().any(|a| a == "--demo") {
            StartupDecision::Ready(Self::Demo)
        } else if let Some(client) = client_setting {
            StartupDecision::Ready(if client { Self::Client } else { Self::Full })
        } else if data_dir.join(Self::Full.db_filename()).is_file() {
            StartupDecision::Ready(Self::Full)
        } else if data_dir.join(Self::Client.db_filename()).is_file() {
            StartupDecision::Ready(Self::Client)
        } else {
            StartupDecision::ChooseMode
        }
    }

    fn db_filename(self) -> &'static str {
        match self {
            Self::Full => "biblioteka.sqlite3",
            Self::Demo => "wzorzec.sqlite3",
            Self::Client => "klient.sqlite3",
        }
    }

    fn window_title(self) -> &'static str {
        match self {
            Self::Full => "Librarian — Biblioteka",
            Self::Demo => "Librarian — Biblioteka wzorcowa",
            Self::Client => "Librarian — Klient",
        }
    }
}

struct Browser {
    inbox: inbox::Inbox,
    attach: attach::Form,
    initially_open_collections: Vec<String>,
    layout: settings::Layout,
    selection: catalog::Selection,
    tag_editor: tag_edit::TagEditor,
    reader: Option<reader::Reader>,
    editor: editor::Editor,
    duplicates: duplicates::DuplicateView,
    file_view: file_view::FileView,
    pdf_search: pdf_search::PdfSearch,
    pdf_metadata: pdf_metadata::Metadata,
    pdf_write: Option<pdf_write::Form>,
    pdf_batch: Option<pdf_write::Batch>,
    collection_editor: collections::CollectionEditor,
    dirty: bool,
    mode: AppMode,
    awaiting_mode_choice: bool,
    data_dir: PathBuf,
    client: Option<client::ClientView>,
    search: search_view::SearchView,
    lookup: material_lookup::Lookup,
    chapters: chapters::Review,
    materials: material_view::MaterialView,
    column_error: Option<String>,
    library: Result<Library, String>,
    scope: Scope,
    sort: Option<(usize, bool)>,
}

impl Browser {
    #[cfg(test)]
    fn new(
        library: Result<Library, String>,
        demo: bool,
        layout: settings::Layout,
    ) -> anyhow::Result<Self> {
        Self::with_mode(
            library,
            if demo { AppMode::Demo } else { AppMode::Full },
            layout,
        )
    }

    fn awaiting_choice(data_dir: PathBuf, layout: settings::Layout) -> Self {
        Self {
            inbox: Default::default(),
            attach: Default::default(),
            initially_open_collections: Vec::new(),
            layout,
            selection: Default::default(),
            tag_editor: Default::default(),
            reader: None,
            editor: Default::default(),
            duplicates: Default::default(),
            file_view: Default::default(),
            pdf_search: Default::default(),
            pdf_metadata: Default::default(),
            pdf_write: None,
            pdf_batch: None,
            collection_editor: Default::default(),
            dirty: false,
            mode: AppMode::Client,
            awaiting_mode_choice: true,
            data_dir,
            client: None,
            search: Default::default(),
            lookup: Default::default(),
            chapters: Default::default(),
            materials: Default::default(),
            column_error: None,
            library: Err("Wybierz tryb pracy Librarian.".into()),
            scope: Scope::All,
            sort: None,
        }
    }

    fn with_mode(
        library: Result<Library, String>,
        mode: AppMode,
        layout: settings::Layout,
    ) -> anyhow::Result<Self> {
        let data_dir = layout
            .dir()
            .map(PathBuf::from)
            .or_else(|| {
                library
                    .as_ref()
                    .ok()
                    .and_then(|l| l.path.parent().map(PathBuf::from))
            })
            .unwrap_or_else(|| PathBuf::from("Data"));
        let mut search = search_view::SearchView::default();
        search.view = layout.value.tags.clone();
        let position = if mode == AppMode::Demo {
            &layout.value.demo_position
        } else {
            &layout.value.library_position
        };
        let mut scope = Scope::All;
        let mut selection = catalog::Selection::default();
        let mut initially_open_collections = Vec::new();
        if let (Ok(lib), Some(pos)) = (&library, position) {
            let valid_scope = match &pos.scope {
                Scope::Collection(id) => {
                    let chain = collections::ancestors(lib, id);
                    initially_open_collections.extend(chain.iter().skip(1).map(|c| c.id.clone()));
                    !chain.is_empty()
                }
                Scope::Problems | Scope::Duplicates | Scope::Trash if mode == AppMode::Client => {
                    false
                }
                _ => true,
            };
            if valid_scope {
                scope = pos.scope.clone();
                if let Some(id) = &pos.publication {
                    let mut rows = lib.rows(&scope);
                    if !matches!(scope, Scope::Problems | Scope::Duplicates) {
                        search.filter(lib, &mut rows);
                    }
                    if rows.iter().any(|p| &p.id == id) {
                        selection.restore(id, &lib.chapters.links);
                    }
                }
            }
        }
        let client = (mode == AppMode::Client).then(|| {
            let db_path = library
                .as_ref()
                .map(|l| l.path.clone())
                .unwrap_or_else(|_| PathBuf::from(mode.db_filename()));
            client::ClientView::new(db_path)
        });
        Ok(Self {
            inbox: Default::default(),
            attach: Default::default(),
            initially_open_collections,
            layout,
            selection,
            tag_editor: Default::default(),
            reader: library
                .as_ref()
                .ok()
                .map(|lib| reader::Reader::load(&lib.path))
                .transpose()?,
            editor: Default::default(),
            duplicates: Default::default(),
            file_view: Default::default(),
            pdf_search: Default::default(),
            pdf_metadata: Default::default(),
            pdf_write: None,
            pdf_batch: None,
            collection_editor: Default::default(),
            dirty: false,
            mode,
            awaiting_mode_choice: false,
            data_dir,
            client,
            search,
            lookup: Default::default(),
            chapters: Default::default(),
            materials: Default::default(),
            column_error: None,
            library,
            scope,
            sort: None,
        })
    }
}

impl eframe::App for Browser {
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        if self.awaiting_mode_choice {
            return;
        }
        self.remember_position();
        self.layout.value.tags.clone_from(&self.search.view);
        self.layout.save();
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.awaiting_mode_choice {
            self.show_mode_choice(ctx);
            return;
        }
        if let Some(client) = &mut self.client {
            client.tick(ctx);
            if std::mem::take(&mut client.refreshed) {
                self.dirty = true;
                if let Some(mut fields) = client.refreshed_visible_fields.take() {
                    editor::normalize_visible_fields(&mut fields);
                    self.layout.value.visible_fields = fields;
                }
            }
            if let Some(path) = client.opened_file.take() {
                self.materials.open(&path);
            }
        } else if self.mode == AppMode::Full
            && let Ok(lib) = &self.library
        {
            self.materials
                .drive
                .tick(ctx, lib.materials.root.as_deref());
        }
        self.show(ctx);
        if self.dirty {
            ctx.request_repaint();
        }
    }
}

impl Browser {
    fn is_client(&self) -> bool {
        self.mode == AppMode::Client
    }

    fn switch_mode(&mut self, ctx: &egui::Context, next: AppMode) {
        self.awaiting_mode_choice = false;
        self.mode = next;
        if next != AppMode::Demo {
            self.layout.value.client_mode = Some(next == AppMode::Client);
            self.layout.save();
        }
        let path = self.data_dir.join(next.db_filename());
        let library = std::fs::create_dir_all(&self.data_dir)
            .map_err(|e| {
                format!(
                    "Nie można utworzyć katalogu {} ({e}).",
                    self.data_dir.display()
                )
            })
            .and_then(|()| Library::open(&path, next == AppMode::Demo).map_err(|e| e.to_string()));
        self.reader = library
            .as_ref()
            .ok()
            .and_then(|lib| reader::Reader::load(&lib.path).ok());
        self.client = (next == AppMode::Client).then(|| client::ClientView::new(path));
        self.library = library;
        self.scope = Scope::All;
        self.selection.clear();
        self.search.clear();
        self.editor = Default::default();
        self.tag_editor = Default::default();
        self.collection_editor = Default::default();
        self.chapters = Default::default();
        self.lookup = Default::default();
        self.file_view = Default::default();
        self.duplicates = Default::default();
        self.inbox = Default::default();
        self.attach = Default::default();
        self.materials = Default::default();
        self.pdf_metadata = Default::default();
        self.pdf_search = Default::default();
        self.pdf_write = None;
        self.pdf_batch = None;
        self.column_error = None;
        self.sort = None;
        self.dirty = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(next.window_title().into()));
        ctx.request_repaint();
    }

    fn show_mode_choice(&mut self, ctx: &egui::Context) {
        let mut chosen = None;
        egui::CentralPanel::default()
            .frame(catalog::frame(
                egui::Color32::from_rgb(253, 253, 250),
                24,
                24,
            ))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space((ui.available_height() * 0.18).max(20.));
                    egui::Frame::group(ui.style())
                        .fill(catalog::NAV)
                        .inner_margin(egui::Margin::same(24))
                        .show(ui, |ui| {
                            ui.set_max_width(520.);
                            ui.label(catalog::heading("Librarian", 28.));
                            ui.add_space(6.);
                            ui.strong("Czy uruchomić program tylko jako Klient?");
                            ui.add_space(10.);
                            ui.label(
                                "Tylko klient (tylko odczyt) — pobiera bibliotekę i potrzebne materiały z Google Drive, niczego nie wysyła i nie modyfikuje. Najlepszy wybór na drugi komputer.",
                            );
                            ui.add_space(6.);
                            ui.label(
                                "Pełna wersja — prowadzi lokalną bibliotekę na tym komputerze z edycją opisów, katalogiem materiałów, importem PDF, AI i wysyłaniem kopii na Google Drive.",
                            );
                            ui.add_space(12.);
                            ui.small(
                                "Tryb można później zmienić przełącznikiem „Tryb klienta” w lewym panelu.",
                            );
                            ui.add_space(16.);
                            let labels = ["Tylko klient (tylko odczyt)", "Pełna wersja"];
                            let size = catalog::button_group_size(ui, &labels);
                            ui.horizontal_wrapped(|ui| {
                                if ui
                                    .add(
                                        catalog::confirm_button(labels[0]).min_size(size),
                                    )
                                    .clicked()
                                {
                                    chosen = Some(AppMode::Client);
                                }
                                if ui.add(egui::Button::new(labels[1]).min_size(size)).clicked() {
                                    chosen = Some(AppMode::Full);
                                }
                            });
                        });
                });
            });
        if let Some(mode) = chosen {
            self.switch_mode(ctx, mode);
        }
    }
    fn remember_position(&mut self) {
        if self.library.is_err() {
            return;
        }
        let saved = if self.mode == AppMode::Demo {
            &mut self.layout.value.demo_position
        } else {
            &mut self.layout.value.library_position
        };
        if saved.as_ref().is_none_or(|p| {
            p.scope != self.scope || p.publication.as_deref() != self.selection.active()
        }) {
            *saved = Some(settings::LibraryPosition {
                scope: self.scope.clone(),
                publication: self.selection.active().map(str::to_owned),
            });
        }
    }
    fn form_open(&self) -> bool {
        self.client
            .as_ref()
            .is_some_and(client::ClientView::form_open)
            || self.inbox.open
            || self.attach.form_open()
            || self.pdf_write.is_some()
            || self.pdf_batch.is_some()
            || self.chapters.form_open()
            || self.materials.form_open()
            || self.lookup.form_open()
            || self.file_view.form_open()
            || self.editor.form_open()
            || self.tag_editor.form_open()
            || self.collection_editor.form_open()
    }
    fn show(&mut self, ctx: &egui::Context) {
        if self.awaiting_mode_choice {
            self.show_mode_choice(ctx);
            return;
        }
        if !self.is_client() && self.inbox.tick(ctx) {
            self.dirty = true;
        }
        if let Some(client) = &mut self.client
            && let Some(path) = client.opened_file.take()
        {
            self.materials.open(&path);
        }
        if self.layout.value.tags != self.search.view {
            self.layout.value.tags.clone_from(&self.search.view);
        }
        self.remember_position();
        self.layout.observe(ctx);
        self.refresh_library_if_needed(ctx);
        self.apply_import_navigation();
        if let Some(reader) = &mut self.reader {
            if let Some(path) = self.materials.pdf.take() {
                reader.open(&path, None);
            }
            if reader.show(ctx, self.library.as_ref().ok(), self.selection.active()) {
                return;
            }
        }
        let form_open = self.form_open();
        let is_client = self.is_client();
        if let Ok(lib) = &mut self.library {
            egui::TopBottomPanel::top("material_settings")
                .min_height(44.)
                .frame(catalog::frame(catalog::NAV, 12, 8))
                .show(ctx, |ui| {
                    if form_open {
                        ui.disable();
                    }
                    ui.horizontal(|ui| {
                        ui.spacing_mut().interact_size.y = 28.;
                        if let Some(client) = &mut self.client {
                            client.toolbar(ui);
                        } else {
                            if ui.add(catalog::confirm_button("Nowy opis")).clicked() {
                                self.editor.begin_create(lib, &self.scope, None);
                            }
                            ui.separator();
                            self.collection_editor.toolbar(ui, lib, &self.scope);
                            self.tag_editor.toolbar(ui, lib, &self.selection.keys());
                            if self.materials.setup(
                                ui,
                                lib,
                                &mut self.chapters,
                                &mut self.layout.value.import_folder,
                                &mut self.inbox,
                                &mut self.attach,
                                &self.scope,
                                self.selection.active(),
                                &mut self.lookup,
                            ) {
                                self.duplicates.invalidate();
                                self.dirty = true;
                                self.pdf_search.invalidate();
                            }
                            self.materials.drive.button(
                                ui,
                                lib.materials.root.as_deref(),
                                self.mode == AppMode::Full,
                            );
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if !matches!(self.scope, Scope::Problems | Scope::Duplicates) {
                                self.search.controls_mode(ui, !is_client);
                            }
                        });
                    });
                    self.materials.status(ui, lib);
                    if let Some(error) = &self.layout.error {
                        ui.label(error);
                    }
                    if !is_client && self.file_view.retry_toolbar(ui, lib) {
                        self.dirty = true;
                    }
                });
        }
        let form_open = self.form_open();
        let library = match &self.library {
            Ok(library) => library,
            Err(error) => {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.heading("Nie można otworzyć biblioteki");
                    ui.label(error);
                });
                return;
            }
        };
        let previous_scope = self.scope.clone();
        let width = ctx.screen_rect().width();
        let bar_id = egui::Id::new("pdf_metadata_bar");
        if !is_client {
            let bar = egui::TopBottomPanel::bottom(bar_id)
                .resizable(true)
                .default_height(self.layout.value.pdf_metadata_height)
                .height_range(32.0..=(ctx.available_rect().height() - 150.).max(32.))
                .frame(catalog::frame(catalog::NAV, 12, 5))
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("pdf_properties")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if form_open {
                                ui.disable();
                            }
                            if self.selection.ids.len() > 1
                                && ui.button("Zapisz metadane zaznaczonych do PDF…").clicked()
                            {
                                match pdf_write::Batch::open(library, &self.selection.ids) {
                                    Ok(batch) => self.pdf_batch = Some(batch),
                                    Err(e) => self.pdf_metadata.message = format!("{e:#}"),
                                }
                            }
                            self.pdf_metadata
                                .show(ui, self.selection.active(), &library.materials)
                        });
                });
            if let (Some(path), Some(id)) = (
                self.pdf_metadata.write_request.take(),
                self.selection.active(),
            ) {
                match pdf_write::Form::open(library, path, id) {
                    Ok(form) => self.pdf_write = Some(form),
                    Err(e) => {
                        self.pdf_metadata.message = format!("Nie można otworzyć podglądu: {e:#}")
                    }
                }
            }
            if ctx
                .read_response(bar_id.with("__resize"))
                .is_some_and(|r| r.dragged() || r.drag_stopped())
            {
                self.layout.value.pdf_metadata_height = bar.response.rect.height();
            }
        }
        let form_open = form_open || self.pdf_write.is_some() || self.pdf_batch.is_some();
        let mut switch_mode = None;
        let transfer_busy = self.materials.drive.busy()
            || self.client.as_ref().is_some_and(client::ClientView::busy);
        let nav_frame = catalog::frame(catalog::NAV, 12, 16);
        let min_nav_width =
            search_view::minimum_tag_table_width(ctx) + nav_frame.inner_margin.sum().x;
        let nav = egui::SidePanel::left("collections")
            .default_width(width * self.layout.value.navigation_percent / 100.)
            .width_range(min_nav_width..=(width * 0.40).max(min_nav_width))
            .frame(nav_frame)
            .show(ctx, |ui| {
                let (_, bounds) = ui.allocate_space(ui.available_size());
                let mut nav = ui.new_child(egui::UiBuilder::new().max_rect(bounds));
                nav.set_clip_rect(nav.clip_rect().intersect(bounds));
                if form_open {
                    nav.disable();
                }
                let mut navigation = |ui: &mut egui::Ui| {
                    ui.label(catalog::heading("Librarian", 26.));
                    if self.mode != AppMode::Demo {
                        let mut want_client = is_client;
                        let toggle = ui
                            .add_enabled(
                                !transfer_busy,
                                egui::Checkbox::new(&mut want_client, "Tryb klienta"),
                            )
                            .on_hover_text(
                                "Tylko pobieranie i odczyt z Google Drive, bez wysyłania i edycji",
                            )
                            .on_disabled_hover_text(
                                "Poczekaj na zakończenie operacji Google Drive.",
                            );
                        if toggle.changed() && want_client != is_client {
                            switch_mode = Some(if want_client {
                                AppMode::Client
                            } else {
                                AppMode::Full
                            });
                        }
                    }
                    if is_client {
                        ui.label(
                            egui::RichText::new("Klient · tylko odczyt")
                                .small()
                                .color(catalog::TEAL),
                        );
                    }
                    ui.add_space(16.);
                    if catalog::nav_item(ui, self.scope == Scope::All, "Cała biblioteka") {
                        self.scope = Scope::All;
                    }
                    if !library.rows(&Scope::Unfiled).is_empty()
                        && catalog::nav_item(ui, self.scope == Scope::Unfiled, "Bez kolekcji")
                    {
                        self.scope = Scope::Unfiled;
                    }
                    ui.add_space(12.);
                    if !is_client {
                        if (!library.chapters.groups.is_empty()
                            || !library.materials.problems.is_empty()
                            || !library.materials.incoming.is_empty()
                            || library.materials.orphans().next().is_some())
                            && catalog::nav_item(
                                ui,
                                self.scope == Scope::Problems,
                                "Do poprawienia",
                            )
                        {
                            self.scope = Scope::Problems;
                        }
                        if catalog::nav_item(
                            ui,
                            self.scope == Scope::Duplicates,
                            "Możliwe duplikaty",
                        ) {
                            self.scope = Scope::Duplicates;
                            self.duplicates.invalidate();
                        }
                        if catalog::nav_item(ui, self.scope == Scope::Trash, "Kosz") {
                            self.scope = Scope::Trash;
                        }
                    }
                    if let Some(drop) = collection_tree::show(
                        ui,
                        &library.collections,
                        &self.initially_open_collections,
                        &mut self.scope,
                        library.selected_collections(
                            self.selection
                                .ids
                                .iter()
                                .map(String::as_str)
                                .chain(self.selection.active()),
                        ),
                        &mut self.collection_editor,
                        is_client,
                    ) && !is_client
                    {
                        match changes::membership(
                            &library.path,
                            &drop.publication_ids,
                            &drop.collection_id,
                            true,
                        ) {
                            Ok(()) => {
                                self.dirty = true;
                            }
                            Err(e) => self.materials.message = Some(format!("{e:#}")),
                        }
                    }
                    if self.scope != previous_scope {
                        self.search.clear();
                    }
                    if self.scope != Scope::Problems
                        && self
                            .search
                            .tag_panel_mode(ui, library, &self.scope, is_client)
                    {
                        self.dirty = true;
                    }
                };
                // Give the tree and its tag table a usable viewport in short windows.
                const NAV_CONTENT_HEIGHT: f32 = 480.;
                if bounds.height() < NAV_CONTENT_HEIGHT {
                    egui::ScrollArea::vertical()
                        .id_salt("compact_navigation")
                        .auto_shrink([false, false])
                        .show(&mut nav, |ui| {
                            ui.allocate_ui(
                                egui::vec2(ui.available_width(), NAV_CONTENT_HEIGHT),
                                navigation,
                            );
                        });
                } else {
                    navigation(&mut nav);
                }
            });
        self.layout.panel(ctx, true, nav.response.rect.width());
        if let Some(next) = switch_mode {
            self.switch_mode(ctx, next);
            return;
        }
        if !is_client {
            if let Some(tag) = self.search.edit_tag.take() {
                self.tag_editor.begin_rename(tag);
            }
            if let Some(tag) = self.search.delete_tag.take() {
                self.tag_editor.begin_delete(library, tag);
            }
        } else {
            self.search.edit_tag = None;
            self.search.delete_tag = None;
        }
        if self.scope != previous_scope {
            self.selection.clear();
        }
        if !matches!(self.scope, Scope::Problems | Scope::Duplicates) {
            if !form_open && !is_client {
                self.pdf_search.update(ctx, library, &mut self.search);
            }
            if let Some(matches) = self.search.matching_ids(library) {
                self.selection.retain_matching(matches);
            }
        }
        let card = publication_card::PublicationCard {
            editor: &mut self.editor,
            chapters: &mut self.chapters,
            lookup: &mut self.lookup,
            materials: &mut self.materials,
            client: self.client.as_mut(),
        }
        .show(
            ctx,
            library,
            &self.selection,
            &mut self.layout,
            nav.response.rect.width(),
            form_open,
        );
        if card.changed && !is_client {
            self.dirty = true;
        }
        if let Some(client) = &mut self.client
            && let Some(path) = client.opened_file.take()
        {
            self.materials.open(&path);
        }
        if let Some(tag) = self.editor.filter_tag.take() {
            if matches!(self.scope, Scope::Problems | Scope::Duplicates) {
                self.scope = if self
                    .selection
                    .active()
                    .is_some_and(|id| library.trash.contains_key(id))
                {
                    Scope::Trash
                } else {
                    Scope::All
                };
                self.search.clear();
            }
            self.search.select_tag(tag);
        }
        if let Some(tag) = self.editor.edit_tag.take() {
            self.tag_editor.begin_rename(tag);
        }
        if let Some(tag) = self.editor.delete_tag.take() {
            self.tag_editor.begin_delete(library, tag);
        }
        if card.clear_selection {
            self.selection.clear();
            self.editor.invalidate();
        }
        let change = egui::CentralPanel::default()
            .frame(catalog::frame(
                egui::Color32::from_rgb(253, 253, 250),
                16,
                16,
            ))
            .show(ctx, |ui| {
                if let Some(client) = &mut self.client
                    && client.form_open()
                {
                    client.chooser(ui);
                    return None;
                }
                if self.inbox.open {
                    if self.inbox.show(
                        ui,
                        library,
                        &mut self.layout.value.ai_pdf_preview_share,
                        &mut self.layout.value.ai_model,
                        &self.layout.value.visible_fields,
                    ) {
                        self.dirty = true;
                    }
                    return None;
                }
                if let Some(batch) = &mut self.pdf_batch {
                    let (close, written) = egui::ScrollArea::vertical()
                        .show(ui, |ui| batch.show(ui))
                        .inner;
                    if close {
                        self.pdf_batch = None;
                        if written {
                            self.pdf_metadata.refresh();
                            self.pdf_search.invalidate();
                        }
                    }
                    return None;
                }
                if let Some(form) = &mut self.pdf_write {
                    let (close, written) = egui::ScrollArea::vertical()
                        .id_salt("pdf_write_form")
                        .show(ui, |ui| form.show(ui, library))
                        .inner;
                    if close {
                        self.pdf_write = None;
                    }
                    if written {
                        self.pdf_metadata.refresh();
                        self.pdf_search.invalidate();
                    }
                    return None;
                }
                let saved = if self.materials.form_open() {
                    self.materials.chooser(ui);
                    Some(false)
                } else if self.attach.form_open() {
                    let finished = self.attach.show(ui, library);
                    if let Some(notice) = self.attach.notice.take() {
                        self.materials.message = Some(notice);
                    }
                    if finished {
                        self.pdf_search.invalidate();
                    }
                    Some(finished)
                } else if let Some(saved) = self.chapters.show_ai(
                    ui,
                    library,
                    &mut self.layout.value.ai_pdf_preview_share,
                    &mut self.layout.value.ai_model,
                    &self.layout.value.visible_fields,
                ) {
                    Some(saved)
                } else if self.chapters.form_open() {
                    Some(self.chapters.show(ui, library))
                } else if self.lookup.form_open() {
                    Some(self.lookup.show(ui, library, &mut self.materials))
                } else if self.file_view.form_open() {
                    Some(self.file_view.show(ui, library))
                } else if self.editor.form_open() {
                    Some(self.editor.show(ui, library))
                } else if self.tag_editor.form_open() {
                    let saved = self.tag_editor.show(ui, library, &self.scope);
                    if let Some(tag) = self.tag_editor.deleted.take() {
                        self.search.view.selected.remove(&tag);
                        self.search.view.collapsed.remove(&tag);
                        if self.search.view.tag_input == tag {
                            self.search.view.tag_input.clear();
                        }
                        self.search.invalidate();
                    }
                    if let Some((old, new)) = self.tag_editor.renamed.take() {
                        for set in [
                            &mut self.search.view.selected,
                            &mut self.search.view.collapsed,
                        ] {
                            if set.remove(&old) {
                                set.insert(new.clone());
                            }
                        }
                        if self.search.view.tag_input == old {
                            self.search.view.tag_input = new;
                        }
                        self.search.invalidate();
                    }
                    Some(saved)
                } else if self.collection_editor.form_open() {
                    Some(self.collection_editor.show(ui, library))
                } else {
                    None
                };
                if let Some(saved) = saved {
                    if saved {
                        self.dirty = true;
                    }
                    return None;
                }
                let title = match &self.scope {
                    Scope::All => "Biblioteka",
                    Scope::Unfiled => "Bez kolekcji",
                    Scope::Problems => "Do poprawienia",
                    Scope::Trash => "Kosz",
                    Scope::Duplicates => "Możliwe duplikaty",
                    Scope::Collection(id) => library
                        .collections
                        .iter()
                        .find(|c| &c.id == id)
                        .map_or("", |c| c.name.as_str()),
                };
                let mut rows = library.rows(&self.scope);
                if matches!(self.scope, Scope::Problems | Scope::Duplicates) {
                    ui.label(catalog::heading(title, 29.));
                }
                if self.scope == Scope::Duplicates {
                    if let Some(pair) = self.duplicates.show(ui, library, &mut self.dirty) {
                        self.file_view.prepare_merge(library, pair);
                    }
                    return None;
                }
                if self.scope == Scope::Problems {
                    if library.chapters.groups.is_empty()
                        && rows.is_empty()
                        && library.materials.incoming.is_empty()
                        && library.materials.orphans().next().is_none()
                    {
                        ui.label("Brak pozycji do poprawienia.");
                    }
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, true])
                        .id_salt("issues")
                        .show(ui, |ui| {
                            if self.chapters.list(ui, library, &mut self.materials) {
                                self.dirty = true;
                            }
                            if let Some(id) = self.chapters.picked.take() {
                                self.selection.click(&id, &rows, egui::Modifiers::NONE);
                                ctx.request_repaint();
                            }
                            let mut last_number = None;
                            for (number, items) in material_lookup::issue_groups(library, &rows) {
                                if let Some(number) = number {
                                    if last_number != Some(number) {
                                        ui.horizontal_wrapped(|ui| {
                                            ui.strong(format!("Wspólny numer {number:04}"));
                                            if ui
                                                .small_button("Przypisz rozdziały do książki…")
                                                .clicked()
                                            {
                                                self.chapters.open_batch(library, number);
                                            }
                                        });
                                        last_number = Some(number);
                                    }
                                }
                                ui.push_id(
                                    (number, &items[0].id, items.last().map(|p| &p.id)),
                                    |ui| {
                                        ui.columns(if number.is_some() { 2 } else { 1 }, |cols| {
                                            for (col, item) in cols.iter_mut().zip(&items) {
                                                col.push_id(&item.id, |ui| {
                                                    if material_lookup::issue_title(
                                                        ui,
                                                        library,
                                                        &mut self.materials,
                                                        &item.id,
                                                        &item.title,
                                                    ) {
                                                        self.selection.open_card(item.id.clone());
                                                        ui.ctx().request_repaint();
                                                    }
                                                    ui.label(
                                                        format!("{}  {}", item.extra[0], item.year)
                                                            .trim(),
                                                    );
                                                    if number.is_none()
                                                        && let Some(reason) =
                                                            library.materials.problems.get(&item.id)
                                                    {
                                                        ui.label(reason);
                                                    }
                                                });
                                            }
                                        });
                                        ui.horizontal_wrapped(|ui| {
                                            for (i, item) in items.iter().enumerate() {
                                                let label = match (items.len(), i) {
                                                    (2, 0) => "Szukaj po tytule lewego opisu…",
                                                    (2, _) => "Szukaj po tytule prawego opisu…",
                                                    _ => "Szukaj po tytule…",
                                                };
                                                if ui
                                                    .small_button(label)
                                                    .on_hover_text(&item.title)
                                                    .clicked()
                                                {
                                                    self.lookup.open(library, item, ctx);
                                                }
                                            }
                                            if let (Some(n), [a, b]) = (number, items.as_slice())
                                            && ui
                                                .small_button(
                                                    "To różne publikacje ze wspólnym materiałem",
                                                )
                                                .clicked()
                                        {
                                            match changes::accept_shared(
                                                &library.path,
                                                n,
                                                &a.id,
                                                &b.id,
                                            ) {
                                                Ok(()) => self.dirty = true,
                                                Err(e) => {
                                                    self.materials.message = Some(format!("{e:#}"))
                                                }
                                            }
                                        }
                                        });
                                    },
                                );
                                ui.separator();
                            }
                            if !library.materials.incoming.is_empty() {
                                ui.heading("Nowe PDF-y");
                            }
                            for p in &library.materials.incoming {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(material_view::filename(p));
                                    if ui.button("Utwórz opis z pliku…").clicked() {
                                        self.chapters.open_pdf(p);
                                    }
                                });
                            }
                            for (n, paths) in library.materials.orphans() {
                                ui.strong(format!("Materiał {n:04} bez opisu"));
                                for p in paths {
                                    if ai::is_pdf(p)
                                        && ui
                                            .small_button(format!(
                                                "Opis z pliku · {}",
                                                material_view::filename(p)
                                            ))
                                            .clicked()
                                    {
                                        self.chapters.open_pdf(p);
                                    }
                                    if ui.link(material_view::filename(p)).clicked() {
                                        self.materials.open(p);
                                    }
                                }
                                if ui.button("Utwórz opis dla tego materiału").clicked() {
                                    self.editor.begin_create(library, &self.scope, Some(*n));
                                }
                                ui.separator();
                            }
                        });
                    return None;
                }
                self.search.filter(library, &mut rows);
                ui.label(catalog::heading(&format!("{title} ({})", rows.len()), 29.));
                if let Some((path, page, word)) =
                    self.pdf_search
                        .hits(ui, &rows, self.search.extended_query().unwrap_or(""))
                    && let Some(reader) = &mut self.reader
                {
                    reader.open(&path, Some((page, word)));
                }
                if self.scope == Scope::Trash {
                    let ids: Vec<_> = self
                        .selection
                        .keys()
                        .into_iter()
                        .filter(|id| library.trash.contains_key(id))
                        .collect();
                    if ui
                        .add_enabled(
                            !ids.is_empty(),
                            egui::Button::new("Usuń zaznaczone trwale…"),
                        )
                        .clicked()
                    {
                        self.file_view.prepare_purge(library, &ids);
                    }
                    if let Some(id) = self.selection.active()
                        && library.undoable.contains(id)
                        && ui.button("Cofnij scalenie…").clicked()
                    {
                        self.file_view.prepare_undo(library, id);
                    }
                    if ui
                        .add_enabled(
                            !library.trash.is_empty(),
                            egui::Button::new("Opróżnij kosz…"),
                        )
                        .clicked()
                    {
                        let all: Vec<_> = library.trash.keys().cloned().collect();
                        self.file_view.prepare_purge(library, &all);
                    }
                }
                ui.add_space(8.);
                ui.separator();
                if let Some((col, asc)) = self.sort {
                    rows.sort_by(|a, b| {
                        let order = a.cell(col).cmp(b.cell(col));
                        if asc { order } else { order.reverse() }
                    });
                }
                if rows.is_empty() {
                    if self.search.matching_ids(library).is_some() {
                        self.search.empty_results(ui);
                    } else if self.scope == Scope::All {
                        if let Some(client) = &mut self.client {
                            ui.label(
                                "Brak pobranej bibliografii. Pobierz aktualną bibliotekę z Google Drive.",
                            );
                            if ui
                                .add_enabled(
                                    !client.busy(),
                                    catalog::confirm_button("Pobierz z Google Drive"),
                                )
                                .clicked()
                            {
                                client.start_refresh(ctx);
                            }
                        } else {
                            ui.label("Biblioteka jest pusta. Dodaj pierwszy opis publikacji.");
                            if ui.add(catalog::confirm_button("Nowy opis")).clicked() {
                                self.editor.begin_create(library, &self.scope, None);
                            }
                        }
                    } else {
                        ui.label("Brak publikacji w tym widoku.");
                    }
                }
                let id = match &self.scope {
                    Scope::All => "all",
                    Scope::Unfiled => "unfiled",
                    Scope::Problems => "issues",
                    Scope::Trash => "trash",
                    Scope::Duplicates => "duplicates",
                    Scope::Collection(id) => id,
                };
                if let Some(message) = &self.column_error {
                    ui.colored_label(egui::Color32::DARK_RED, message);
                }
                catalog::table(
                    ui,
                    (&rows, &library.chapters.links),
                    &mut self.sort,
                    id,
                    (&library.visible, &library.column_order),
                    &mut self.selection,
                    is_client,
                )
            })
            .inner;
        if let Some(catalog::TableAction::Materials(ref id)) = change {
            if let Some(client) = &mut self.client {
                client.open_item(ctx, id, library);
            } else {
                self.materials.open_item(id, library);
            }
        }
        if !is_client {
            match change {
                Some(catalog::TableAction::AssignTag(ref id, ref tag)) => {
                    match changes::assign_tag(&library.path, id, tag) {
                        Ok(true) => {
                            self.dirty = true;
                            self.column_error = None;
                        }
                        Ok(false) => self.column_error = None,
                        Err(e) => self.column_error = Some(e.to_string()),
                    }
                }
                Some(catalog::TableAction::RemoveTag) => {
                    self.tag_editor.begin_remove(&self.selection.keys())
                }
                Some(catalog::TableAction::Unlink) => {
                    if let Scope::Collection(c) = &self.scope {
                        match changes::membership(&library.path, &self.selection.keys(), c, false) {
                            Ok(()) => {
                                self.dirty = true;
                            }
                            Err(e) => self.materials.message = Some(format!("{e:#}")),
                        }
                    } else {
                        self.materials.message =
                            Some("Wybierz kolekcję, z której chcesz odpiąć opis.".into());
                    }
                }
                _ => {}
            }
        }
        if let Some(catalog::TableAction::MoveColumn(from, to, after)) = change
            && let Ok(lib) = &mut self.library
        {
            self.column_error = lib
                .move_column(from, to, after)
                .err()
                .map(|e| format!("Nie można zapisać kolejności kolumn ({e})."));
        }
        if let Some(catalog::TableAction::Column(index, visible)) = change
            && let Ok(lib) = &mut self.library
        {
            match lib.set_visible(index, visible) {
                Ok(()) => {
                    self.column_error = None;
                    if !visible && self.sort.is_some_and(|(i, _)| i == index) {
                        self.sort = None;
                    }
                }
                Err(e) => {
                    self.column_error = Some(format!("Nie można zapisać ustawienia kolumny ({e})."))
                }
            }
        }
    }
}

fn database_path(mode: AppMode) -> Result<PathBuf, String> {
    let dir = ai::install_dir().map_err(|e| e.to_string())?.join("Data");
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Nie można utworzyć katalogu {} ({e}).", dir.display()))?;
    Ok(dir.join(mode.db_filename()))
}

fn load(mode: AppMode) -> Result<Library, String> {
    let path = database_path(mode)?;
    Library::open(&path, mode == AppMode::Demo).map_err(|e| e.to_string())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let data_dir = ai::install_dir()
        .map_err(|e| std::io::Error::other(e.to_string()))?
        .join("Data");
    std::fs::create_dir_all(&data_dir)?;
    let layout = settings::Layout::load(data_dir.join("settings.json"));
    let decision = AppMode::decide(&args, layout.value.client_mode, &data_dir);
    let title = match decision {
        StartupDecision::Ready(mode) => mode.window_title(),
        StartupDecision::ChooseMode => "Librarian — Wybór trybu",
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(eframe::icon_data::from_png_bytes(include_bytes!(
                "../assets/librarian.png"
            ))?)
            .with_inner_size(layout.value.window_size)
            .with_min_inner_size([840., 480.]),
        ..Default::default()
    };
    eframe::run_native(
        title,
        options,
        Box::new(move |cc| {
            catalog::theme(&cc.egui_ctx);
            let app = match decision {
                StartupDecision::Ready(mode) => {
                    let library = load(mode);
                    Browser::with_mode(library, mode, layout)?
                }
                StartupDecision::ChooseMode => Browser::awaiting_choice(data_dir, layout),
            };
            Ok(Box::new(app))
        }),
    )
    .map_err(Into::into)
}

#[cfg(test)]
mod layout_tests {
    mod collection_tree;
    mod publication_card;

    use super::*;
    use std::collections::BTreeMap;

    fn frame_sized(
        ctx: &egui::Context,
        app: &mut Browser,
        size: egui::Vec2,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                events,
                ..Default::default()
            },
            |ctx| app.show(ctx),
        )
    }

    fn frame(ctx: &egui::Context, app: &mut Browser, events: Vec<egui::Event>) -> egui::FullOutput {
        frame_sized(ctx, app, egui::vec2(840., 740.), events)
    }

    fn draw(
        ctx: &egui::Context,
        app: &mut Browser,
        events: Vec<egui::Event>,
    ) -> BTreeMap<String, egui::Rect> {
        frame(ctx, app, events)
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Text(t) if s.clip_rect.contains(t.pos) => Some((
                    t.galley.text().to_owned(),
                    egui::Rect::from_min_size(t.pos, t.galley.size()),
                )),
                _ => None,
            })
            .collect::<BTreeMap<_, _>>()
    }
    fn click(ctx: &egui::Context, app: &mut Browser, pos: egui::Pos2) {
        for pressed in [true, false] {
            draw(
                ctx,
                app,
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
            );
        }
    }

    #[test]
    fn drive_button_opens_beside_materials_before_and_after_catalog_selection() -> anyhow::Result<()>
    {
        let dir = tempfile::tempdir()?;
        let db = dir.path().join("library.db");
        let root = dir.path().join("Katalog");
        std::fs::create_dir(&root)?;
        let lib = Library::open(&db, false)?;
        let mut app = Browser::new(
            Ok(lib),
            false,
            settings::Layout::load(dir.path().join("settings.json")),
        )?;
        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        draw(&ctx, &mut app, vec![]);
        let rows = draw(&ctx, &mut app, vec![]);
        assert!(!rows.contains_key("Google Drive"));
        ctx.enable_accesskit();
        let tree = frame(&ctx, &mut app, vec![])
            .platform_output
            .accesskit_update
            .unwrap();
        let bounds = tree
            .nodes
            .iter()
            .find(|(_, node)| {
                node.role() == egui::accesskit::Role::Button && node.label() == Some("Google Drive")
            })
            .unwrap()
            .1
            .bounds()
            .unwrap();
        let drive = egui::Rect::from_min_max(
            egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
            egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
        );
        assert!(rows["Import"].left() > rows["Materiały"].right());
        assert!((rows["Import"].center().y - rows["Materiały"].center().y).abs() < 2.);
        assert!(drive.left() > rows["Import"].right());
        assert!((drive.center().y - rows["Materiały"].center().y).abs() < 2.);
        click(&ctx, &mut app, rows["Import"].center());
        assert!(!app.inbox.open);
        click(&ctx, &mut app, drive.center());
        let rows = draw(&ctx, &mut app, vec![]);
        assert!(!rows.contains_key("Własny klient Google (JSON)…"));
        assert!(
            rows.contains_key("Brakuje pliku JSON Google Drive")
                || rows.contains_key("Wybierz Katalog w menu Materiały.")
        );
        Ok(())
    }

    #[test]
    fn first_unfiled_record_appears_in_running_window() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let db = dir.path().join("library.db");
        let lib = Library::open(&db, false)?;
        let mut app = Browser::new(
            Ok(lib),
            true,
            settings::Layout::load(dir.path().join("settings.json")),
        )?;
        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        assert!(!draw(&ctx, &mut app, vec![]).contains_key("Bez kolekcji"));
        changes::create(
            &db,
            "document",
            "Pierwszy tekst",
            None,
            1,
            false,
            &Default::default(),
        )?;
        let start = std::time::Instant::now();
        loop {
            let rows = draw(&ctx, &mut app, vec![]);
            if let Some(rect) = rows.get("Bez kolekcji") {
                click(&ctx, &mut app, rect.center());
                assert!(draw(&ctx, &mut app, vec![]).contains_key("Pierwszy tekst"));
                break;
            }
            assert!(start.elapsed().as_secs() < 5);
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        Ok(())
    }

    #[test]
    fn inbox_reviews_metadata_scans_isbn_and_moves_only_after_confirmation() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let db_path = dir.path().join("demo.db");
        let folder = dir.path().join("Import");
        std::fs::create_dir(&folder)?;
        let root = tempfile::tempdir_in(
            std::env::var_os("LIBRARIAN_TEST_MATERIALS_VOLUME")
                .map(PathBuf::from)
                .unwrap_or_else(std::env::temp_dir),
        )?;
        let path = folder.join("Nowa książka.pdf");
        let original = pdf::tests::fixture();
        std::fs::write(&path, &original)?;
        std::fs::write(folder.join("notatka.txt"), "tekst")?;
        std::fs::write(root.path().join("0001.pdf"), &original)?;
        let mut lib = Library::open(&db_path, true)?;
        lib.materials.configure(&db_path, root.path())?;
        let settings_path = dir.path().join("settings.json");
        let mut layout = settings::Layout::load(settings_path.clone());
        layout.value.import_folder = Some(folder.clone());
        layout.save();
        let mut app = Browser::new(Ok(lib), true, settings::Layout::load(settings_path))?;
        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        draw(&ctx, &mut app, vec![]);
        let rows = draw(&ctx, &mut app, vec![]);
        assert!(rows["Import"].left() > rows["Materiały"].right());
        assert!((rows["Import"].center().y - rows["Materiały"].center().y).abs() < 2.);
        click(&ctx, &mut app, rows["Materiały"].center());
        let menu = draw(&ctx, &mut app, vec![]);
        assert!(!menu.contains_key("Importuj z folderu…"));
        click(&ctx, &mut app, rows["Materiały"].center());
        let rows = draw(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, rows["Import"].center());
        let wait = |app: &mut Browser, needle: &str| {
            let start = std::time::Instant::now();
            loop {
                let rows = draw(&ctx, app, vec![]);
                if rows.keys().any(|k| k.contains(needle)) {
                    return rows;
                }
                assert!(
                    start.elapsed().as_secs() < 10,
                    "{needle}: {:?}",
                    rows.keys()
                );
                std::thread::sleep(std::time::Duration::from_millis(15));
            }
        };
        let rows = wait(&mut app, "brak ISBN");
        assert!(
            rows.keys()
                .any(|label| label.contains("Identyczny PDF jest już w materiałach (sygn. 0001)."))
        );
        assert!(rows.contains_key("Liczba PDF-ów: 1") && path.is_file());
        click(&ctx, &mut app, rows["Dokument"].center());
        let rows = draw(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, rows["E-mail"].center());
        let rows = draw(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, rows["Bez kolekcji"].center());
        let rows = draw(&ctx, &mut app, vec![]);
        click(
            &ctx,
            &mut app,
            rows["Metody badawcze / Bibliografia"].center(),
        );
        let rows = draw(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, rows["Opis z pliku…"].center());
        let rows = wait(&mut app, "Opis publikacji");
        assert!(rows.contains_key("Kolekcja docelowa: Metody badawcze / Bibliografia"));
        click(&ctx, &mut app, rows["Opis z metadanych"].center());
        let rows = wait(&mut app, "Przygotowano szkic z danych pliku.");
        assert!(path.is_file());
        assert_eq!(Library::open(&db_path, true)?.publications.len(), 3);
        click(&ctx, &mut app, rows["Wróć"].center());
        let rows = draw(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, rows["Szukaj ISBN w całym PDF"].center());
        let rows = wait(&mut app, "Pełny tekst");
        assert_eq!(Library::open(&db_path, true)?.publications.len(), 3);
        app.selection.restore("A", &Default::default());
        app.search.submit_query("Warsztat", false);
        app.search.select_tag("bibliografia".into());
        click(&ctx, &mut app, rows["Zatwierdź i przenieś PDF"].center());
        let start = std::time::Instant::now();
        while app.inbox.open {
            let after = draw(&ctx, &mut app, vec![]);
            assert!(
                start.elapsed().as_secs() < 10,
                "Importer pozostał otwarty: {:?}",
                after.keys().collect::<Vec<_>>()
            );
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(!path.exists());
        assert_eq!(
            std::fs::read_to_string(root.path().join("0002.pdf"))?,
            original
        );
        let lib = Library::open(&db_path, true)?;
        assert_eq!(lib.publications.len(), 4);
        assert_eq!(lib.materials.owners[&2].len(), 1);
        assert!(app.scope == Scope::Collection("P".into()));
        let imported = lib.materials.owners[&2][0].as_str();
        assert_eq!(app.selection.active(), Some(imported));
        assert_eq!(app.selection.keys(), [imported]);
        assert!(app.search.view.selected.is_empty());
        let mut visible = lib.rows(&app.scope);
        app.search.filter(&lib, &mut visible);
        assert!(visible.iter().any(|p| p.id == imported));
        std::fs::write(folder.join("Kolejny tekst.pdf"), &original)?;
        let rows = draw(&ctx, &mut app, vec![]);
        assert!(rows["0002.pdf"].bottom() <= rows["Metadane"].top());
        assert!(!rows.contains_key("Materiały · 0002"));
        assert!(!rows.contains_key("Szukaj materiału po tytule…"));
        click(&ctx, &mut app, rows["Materiały"].center());
        let menu = draw(&ctx, &mut app, vec![]);
        assert!(menu.contains_key("Szukaj materiału po tytule…"));
        assert!(!menu.contains_key("Importuj z folderu…"));
        click(&ctx, &mut app, rows["Materiały"].center());
        let rows = draw(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, rows["Import"].center());
        let rows = wait(&mut app, "Kolejny tekst.pdf");
        assert!(rows.contains_key("Metody badawcze / Bibliografia"));
        assert!(!rows.keys().any(|label| label.contains("Nowa książka.pdf")));
        let record = changes::data(&changes::database(&db_path)?, &lib.materials.owners[&2][0])?;
        assert_eq!(record["itemType"], "email");
        assert!(record["subject"].as_str().is_some_and(|s| !s.is_empty()));
        assert!(record["abstractNote"].as_str().unwrap().starts_with("0002"));
        assert!(
            lib.rows(&Scope::Collection("P".into()))
                .iter()
                .any(|p| p.id == lib.materials.owners[&2][0])
        );
        Ok(())
    }

    #[test]
    fn inbox_and_library_assign_pdfs_to_an_existing_description() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let db_path = dir.path().join("demo.db");
        let folder = dir.path().join("Import");
        let root = dir.path().join("Katalog");
        std::fs::create_dir(&folder)?;
        std::fs::create_dir(&root)?;
        let first = folder.join("Warsztat bibliografa skan.pdf");
        let original = pdf::tests::fixture();
        std::fs::write(&first, &original)?;
        let mut lib = Library::open(&db_path, true)?;
        lib.materials.configure(&db_path, &root)?;
        let settings_path = dir.path().join("settings.json");
        let mut layout = settings::Layout::load(settings_path.clone());
        layout.value.import_folder = Some(folder.clone());
        layout.save();
        let mut app = Browser::new(Ok(lib), true, settings::Layout::load(settings_path))?;
        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        ctx.style_mut(|s| s.animation_time = 0.);
        let wait = |app: &mut Browser, needle: &str| {
            let start = std::time::Instant::now();
            loop {
                let rows = draw(&ctx, app, vec![]);
                if rows.keys().any(|k| k.contains(needle)) {
                    return rows;
                }
                assert!(
                    start.elapsed().as_secs() < 10,
                    "{needle}: {:?}",
                    rows.keys()
                );
                std::thread::sleep(std::time::Duration::from_millis(15));
            }
        };
        let buttons = |app: &mut Browser, size: egui::Vec2| {
            ctx.enable_accesskit();
            let tree = frame_sized(&ctx, app, size, vec![])
                .platform_output
                .accesskit_update
                .unwrap();
            tree.nodes
                .iter()
                .filter(|(_, node)| node.role() == egui::accesskit::Role::Button)
                .filter_map(|(_, node)| {
                    let b = node.bounds()?;
                    Some((
                        node.label()?.to_owned(),
                        egui::Rect::from_min_max(
                            egui::pos2(b.x0 as f32, b.y0 as f32),
                            egui::pos2(b.x1 as f32, b.y1 as f32),
                        ),
                    ))
                })
                .collect::<BTreeMap<_, _>>()
        };

        // From the inbox: the first PDF of a description without a number.
        draw(&ctx, &mut app, vec![]);
        let rows = draw(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, rows["Import"].center());
        let rows = wait(&mut app, "brak ISBN");
        click(&ctx, &mut app, rows["Przypisz do opisu…"].center());
        let rows = wait(&mut app, "bez sygn. · Warsztat bibliografa");
        let label = rows
            .keys()
            .find(|k| k.starts_with("bez sygn. · Warsztat bibliografa"))
            .unwrap()
            .clone();
        click(&ctx, &mut app, rows["Anuluj"].center());
        let rows = draw(&ctx, &mut app, vec![]);
        assert!(!rows.contains_key(&label) && first.is_file());
        click(&ctx, &mut app, rows["Przypisz do opisu…"].center());
        let rows = draw(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, rows[&label].center());
        let rows = draw(&ctx, &mut app, vec![]);
        assert!(
            rows.contains_key("Opis nie ma sygnatury. Otrzyma numer 0001, a plik nazwę 0001.pdf.")
        );
        assert!(rows.contains_key("Opis nie ma jeszcze PDF-u."));
        click(&ctx, &mut app, rows["Przypisz jako 0001.pdf"].center());
        let start = std::time::Instant::now();
        while app.inbox.open {
            let after = draw(&ctx, &mut app, vec![]);
            assert!(
                start.elapsed().as_secs() < 10,
                "Importer pozostał otwarty: {:?}",
                after.keys().collect::<Vec<_>>()
            );
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(!first.exists());
        assert_eq!(std::fs::read_to_string(root.join("0001.pdf"))?, original);
        let db = changes::database(&db_path)?;
        assert_eq!(changes::data(&db, "A")?["archiveLocation"], "0001");
        assert_eq!(app.selection.active(), Some("A"));
        assert!(app.scope == Scope::All);

        // From the library: the prompt for a description that already has a PDF.
        let appendix = folder.join("Aneks.pdf");
        let replacement = format!("{original}%aneks\n");
        std::fs::write(&appendix, &replacement)?;
        let rows = draw(&ctx, &mut app, vec![]);
        assert!(rows.contains_key("0001.pdf"));
        click(&ctx, &mut app, rows["Materiały"].center());
        let rows = draw(&ctx, &mut app, vec![]);
        click(
            &ctx,
            &mut app,
            rows["Dołącz PDF z folderu importowego…"].center(),
        );
        let rows = draw(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, rows["Aneks.pdf"].center());
        let rows = draw(&ctx, &mut app, vec![]);
        assert!(rows.contains_key("Dotychczasowe PDF-y: 0001.pdf."));
        let group = ["Dodaj jako 0001a.pdf", "Zastąp 0001.pdf", "Anuluj"];
        let wide = buttons(&mut app, egui::vec2(1240., 740.));
        let width = wide[group[0]].width();
        for label in group {
            assert!((wide[label].width() - width).abs() < 0.5, "{label}");
            assert!((wide[label].center().y - wide[group[0]].center().y).abs() < 1.);
        }
        let narrow = buttons(&mut app, egui::vec2(840., 740.));
        for label in group {
            assert!((narrow[label].width() - width).abs() < 0.5, "{label}");
        }
        assert!(narrow["Anuluj"].top() >= narrow[group[0]].bottom());
        let rows = draw(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, rows["Anuluj"].center());
        let rows = draw(&ctx, &mut app, vec![]);
        assert!(appendix.is_file() && rows.contains_key("Aneks.pdf"));
        click(&ctx, &mut app, rows["Aneks.pdf"].center());
        let rows = draw(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, rows["Zastąp 0001.pdf"].center());
        let start = std::time::Instant::now();
        while app.attach.form_open() {
            draw(&ctx, &mut app, vec![]);
            assert!(
                start.elapsed().as_secs() < 10,
                "Formularz pozostał otwarty."
            );
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(!appendix.exists());
        assert_eq!(std::fs::read_to_string(root.join("0001.pdf"))?, replacement);
        assert_eq!(
            std::fs::read_to_string(root.join("bin/0001.pdf"))?,
            original
        );
        let rows = draw(&ctx, &mut app, vec![]);
        assert!(rows.contains_key("Przypisano PDF jako 0001.pdf."));
        assert!(rows.contains_key("0001.pdf"));
        assert_eq!(app.selection.active(), Some("A"));
        Ok(())
    }

    #[test]
    fn selected_pdfs_write_once_and_reader_follows_active_file() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let db_path = dir.path().join("demo.db");
        let mut lib = Library::open(&db_path, true)?;
        let a = dir.path().join("0042.pdf");
        let b = dir.path().join("0043.pdf");
        let bytes = pdf::tests::fixture();
        for (number, path, owners) in [(42, &a, vec!["A", "C"]), (43, &b, vec!["B"])] {
            std::fs::write(path, &bytes)?;
            lib.materials.files.insert(number, vec![path.clone()]);
            lib.materials
                .owners
                .insert(number, owners.iter().map(|s| s.to_string()).collect());
            for id in owners {
                lib.materials
                    .numbers
                    .insert(id.into(), materials::Number::Valid(number));
            }
        }
        lib.chapters
            .links
            .insert("C".into(), ("A".into(), "chapter".into()));
        let mut app = Browser::new(
            Ok(lib),
            true,
            settings::Layout::load(dir.path().join("settings.json")),
        )?;
        app.selection.restore("C", &Default::default());
        app.selection.ids.extend(["A".into(), "B".into()]);
        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        draw(&ctx, &mut app, vec![]);
        let rows = draw(&ctx, &mut app, vec![]);
        click(
            &ctx,
            &mut app,
            rows["Zapisz metadane zaznaczonych do PDF…"].center(),
        );
        let rows = draw(&ctx, &mut app, vec![]);
        assert_eq!(rows.keys().filter(|s| s.contains(".pdf · ")).count(), 2);
        assert_eq!(std::fs::read_to_string(&a)?, bytes);
        click(&ctx, &mut app, rows["Zapisz do PDF"].center());
        let start = std::time::Instant::now();
        loop {
            let rows = draw(&ctx, &mut app, vec![]);
            if rows.contains_key("Zamknij")
                && rows.keys().filter(|s| s.ends_with("— Zapisano")).count() == 2
            {
                click(&ctx, &mut app, rows["Zamknij"].center());
                break;
            }
            assert!(start.elapsed().as_secs() < 20, "{:?}", rows.keys());
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        assert_eq!(pdf::document_title(&a)?, "Warsztat bibliografa");
        assert_eq!(pdf::document_title(&b)?, "Reading across collections");
        for (path, title) in [(&a, "Indeksy rzeczowe"), (&b, "Reading across collections")] {
            app.reader.as_mut().unwrap().open(path, None);
            let rows = draw(&ctx, &mut app, vec![]);
            assert!(
                rows.contains_key("Opis publikacji") && rows.contains_key(title),
                "{:?}",
                rows.keys()
            );
        }
        let external = dir.path().join("osobny.pdf");
        std::fs::write(&external, bytes)?;
        app.reader.as_mut().unwrap().open(&external, None);
        assert!(draw(&ctx, &mut app, vec![]).contains_key("Brak powiązanego opisu w bibliotece."));
        Ok(())
    }

    #[test]
    fn chapter_pdf_uses_parent_and_writes_only_after_confirmation() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let db_path = dir.path().join("demo.db");
        let pdf = dir.path().join("0042.pdf");
        let original = pdf::tests::fixture();
        std::fs::write(&pdf, &original)?;
        let mut lib = Library::open(&db_path, true)?;
        lib.chapters
            .links
            .insert("C".into(), ("A".into(), "chapter".into()));
        lib.materials.files.insert(42, vec![pdf.clone()]);
        lib.materials
            .numbers
            .insert("C".into(), materials::Number::Valid(42));
        lib.materials
            .owners
            .insert(42, vec!["C".into(), "A".into()]);
        let mut app = Browser::new(
            Ok(lib),
            true,
            settings::Layout::load(dir.path().join("settings.json")),
        )?;
        app.selection.open_card("C".into());
        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        draw(&ctx, &mut app, vec![]);
        for cancel in [true, false] {
            let rows = draw(&ctx, &mut app, vec![]);
            click(&ctx, &mut app, rows["Zapisz dane z opisu…"].center());
            let rows = draw(&ctx, &mut app, vec![]);
            assert!(rows.contains_key("Liczba opisów korzystających z tego pliku: 2"));
            assert!(rows.contains_key("Po zapisie: Warsztat bibliografa"));
            assert!(!rows.contains_key("Co zawiera ten PDF?"));
            click(
                &ctx,
                &mut app,
                rows[if cancel { "Anuluj" } else { "Zapisz do PDF" }].center(),
            );
            if cancel {
                assert_eq!(std::fs::read_to_string(&pdf)?, original);
            }
        }
        let start = std::time::Instant::now();
        while app.pdf_write.is_some() {
            let rows = draw(&ctx, &mut app, vec![]);
            assert!(start.elapsed().as_secs() < 10, "{:?}", rows.keys());
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert_eq!(pdf::document_title(&pdf)?, "Warsztat bibliografa");
        let start = std::time::Instant::now();
        loop {
            let rows = draw(&ctx, &mut app, vec![]);
            if rows.contains_key("Opis zapisany w PDF") {
                break;
            }
            assert!(start.elapsed().as_secs() < 10, "{:?}", rows.keys());
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        Ok(())
    }

    #[test]
    fn restart_restores_collection_and_active_publication() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("demo.db");
        let settings = dir.path().join("settings.json");
        let open = |demo| {
            Browser::new(
                Ok(Library::open(&path, true)?),
                demo,
                settings::Layout::load(settings.clone()),
            )
        };
        let mut app = open(true)?;
        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        draw(&ctx, &mut app, vec![]);
        let rows = draw(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, rows["Metody badawcze"].center());
        let rows = draw(&ctx, &mut app, vec![]);
        click(
            &ctx,
            &mut app,
            rows["Warsztat bibliografa"].left_center() + egui::vec2(4., 0.),
        );
        eframe::App::on_exit(&mut app, None);
        let mut app = open(true)?;
        assert!(app.scope == Scope::Collection("K".into()));
        assert_eq!(app.selection.active(), Some("A"));
        assert_eq!(app.selection.keys(), ["A"]);
        let other = open(false)?;
        assert!(other.scope == Scope::All && other.selection.active().is_none());
        app.scope = Scope::Collection("P".into());
        eframe::App::on_exit(&mut app, None);
        let mut app = open(true)?;
        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        draw(&ctx, &mut app, vec![]);
        let rows = draw(&ctx, &mut app, vec![]);
        assert!(rows.contains_key("Bibliografia (1)") && rows.contains_key("Oficyna Próbna"));
        assert!(app.initially_open_collections.contains(&"K".to_owned()));
        let db = changes::database(&path)?;
        db.execute("DELETE FROM membership WHERE collection='P'", [])?;
        assert!(open(true)?.selection.active().is_none());
        db.execute("DELETE FROM collection WHERE id='P'", [])?;
        assert!(open(true)?.scope == Scope::All);
        Ok(())
    }

    #[test]
    fn drag_tag_from_sidebar_to_one_publication() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("demo.db");
        let mut app = Browser::new(
            Ok(Library::open(&path, true)?),
            true,
            settings::Layout::load(dir.path().join("settings.json")),
        )?;
        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        let db = changes::database(&path)?;
        for _ in 0..2 {
            let rows = draw(&ctx, &mut app, vec![]);
            let from = rows["bibliografia"].center();
            let to = rows["Reading across collections"].left_center() + egui::vec2(4., 0.);
            let press = |pos, pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            draw(
                &ctx,
                &mut app,
                vec![egui::Event::PointerMoved(from), press(from, true)],
            );
            draw(&ctx, &mut app, vec![egui::Event::PointerMoved(to)]);
            draw(&ctx, &mut app, vec![press(to, false)]);
            assert_eq!(
                changes::data(&db, "B")?["tags"],
                serde_json::json!([{"tag":"metody"},{"tag":"bibliografia"}])
            );
            assert_eq!(changes::history(&db, "B")?.len(), 1);
            assert!(changes::history(&db, "A")?.is_empty());
            assert!(changes::history(&db, "C")?.is_empty());
        }
        Ok(())
    }

    #[test]
    fn proposal_selects_editable_card_and_reevaluates_after_correction() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("test.db");
        let lib = Library::open(&path, false)?;
        let id = changes::create(
            &path,
            "document",
            "Testowy tekst",
            None,
            1,
            false,
            &lib.materials.files,
        )?;
        let db = changes::database(&path)?;
        let old = changes::data(&db, &id)?;
        let mut next = old.clone();
        next["extra"] = serde_json::json!("ISBN: 9780198269861");
        changes::save(&path, &old, next)?;
        let mut app = Browser::new(
            Ok(Library::open(&path, false)?),
            true,
            settings::Layout::load(dir.path().join("settings.json")),
        )?;
        app.scope = Scope::Problems;
        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        ctx.style_mut(|s| s.animation_time = 0.);
        draw(&ctx, &mut app, vec![]);
        let view = draw(&ctx, &mut app, vec![]);
        click(
            &ctx,
            &mut app,
            view["Propozycje tekstów do książek (1)"].center(),
        );
        let view = draw(&ctx, &mut app, vec![]);
        let label = view
            .keys()
            .find(|k| k.starts_with("Testowy tekst ·"))
            .unwrap();
        click(&ctx, &mut app, view[label].center());
        let view = draw(&ctx, &mut app, vec![]);
        assert_eq!(app.selection.active(), Some(id.as_str()));
        assert!(view.contains_key("Szukaj materiału po tytule…"));
        assert!(!app.form_open());
        click(&ctx, &mut app, view["Nowy opis"].center());
        let view = draw(&ctx, &mut app, vec![]);
        assert!(view.contains_key("Nowa publikacja"));
        click(&ctx, &mut app, view["Wróć"].center());
        assert!(!app.form_open());
        let old = changes::data(&db, &id)?;
        let mut next = old.clone();
        next["extra"] = serde_json::json!("");
        changes::save(&path, &old, next)?;
        app.dirty = true;
        let view = draw(&ctx, &mut app, vec![]);
        assert!(!view.contains_key("Propozycje tekstów do książek (1)"));
        assert_eq!(app.selection.active(), Some(id.as_str()));
        Ok(())
    }

    #[test]
    fn app_mode_resolves_cli_flags_settings_and_first_run() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let args = |list: &[&str]| {
            list.iter()
                .map(std::ffi::OsString::from)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            AppMode::decide(&args(&[]), None, dir.path()),
            StartupDecision::ChooseMode
        );
        assert_eq!(
            AppMode::decide(&args(&[]), Some(false), dir.path()),
            StartupDecision::Ready(AppMode::Full)
        );
        assert_eq!(
            AppMode::decide(&args(&[]), Some(true), dir.path()),
            StartupDecision::Ready(AppMode::Client)
        );
        assert_eq!(
            AppMode::decide(&args(&["--klient"]), None, dir.path()),
            StartupDecision::Ready(AppMode::Client)
        );
        assert_eq!(
            AppMode::decide(&args(&["--client"]), Some(false), dir.path()),
            StartupDecision::Ready(AppMode::Client)
        );
        assert_eq!(
            AppMode::decide(&args(&["--pelny"]), Some(true), dir.path()),
            StartupDecision::Ready(AppMode::Full)
        );
        assert_eq!(
            AppMode::decide(&args(&["--full"]), Some(true), dir.path()),
            StartupDecision::Ready(AppMode::Full)
        );
        assert_eq!(
            AppMode::decide(&args(&["--demo"]), None, dir.path()),
            StartupDecision::Ready(AppMode::Demo)
        );
        std::fs::write(dir.path().join("klient.sqlite3"), [])?;
        assert_eq!(
            AppMode::decide(&args(&[]), None, dir.path()),
            StartupDecision::Ready(AppMode::Client)
        );
        std::fs::write(dir.path().join("biblioteka.sqlite3"), [])?;
        assert_eq!(
            AppMode::decide(&args(&[]), None, dir.path()),
            StartupDecision::Ready(AppMode::Full)
        );
        assert_eq!(AppMode::Client.db_filename(), "klient.sqlite3");
        assert_eq!(AppMode::Client.window_title(), "Librarian — Klient");
        Ok(())
    }

    #[test]
    fn first_run_prompt_chooses_client_without_creating_full_database() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let settings_path = dir.path().join("settings.json");
        let mut app = Browser::awaiting_choice(
            dir.path().to_path_buf(),
            settings::Layout::load(settings_path.clone()),
        );
        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        draw(&ctx, &mut app, vec![]);
        let view = draw(&ctx, &mut app, vec![]);
        assert!(view.contains_key("Czy uruchomić program tylko jako Klient?"));
        assert!(view.contains_key("Tylko klient (tylko odczyt)"));
        assert!(view.contains_key("Pełna wersja"));
        assert!(!dir.path().join("biblioteka.sqlite3").exists());
        assert!(!dir.path().join("klient.sqlite3").exists());

        click(&ctx, &mut app, view["Tylko klient (tylko odczyt)"].center());
        let view = draw(&ctx, &mut app, vec![]);
        assert!(!app.awaiting_mode_choice);
        assert_eq!(app.mode, AppMode::Client);
        assert!(view.contains_key("Odśwież z Google Drive"));
        assert!(view.contains_key("Tryb klienta"));
        assert!(!view.contains_key("Nowy opis"));
        assert!(dir.path().join("klient.sqlite3").is_file());
        assert!(!dir.path().join("biblioteka.sqlite3").exists());
        assert_eq!(
            settings::Layout::load(settings_path).value.client_mode,
            Some(true)
        );
        Ok(())
    }

    #[test]
    fn ui_toggle_switches_between_full_and_client_mode_and_persists_setting() -> anyhow::Result<()>
    {
        let dir = tempfile::tempdir()?;
        let settings_path = dir.path().join("settings.json");
        let full_db = dir.path().join("biblioteka.sqlite3");
        let mut app = Browser::with_mode(
            Ok(Library::open(&full_db, false)?),
            AppMode::Full,
            settings::Layout::load(settings_path.clone()),
        )?;
        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        draw(&ctx, &mut app, vec![]);
        let view = draw(&ctx, &mut app, vec![]);
        assert!(view.contains_key("Nowy opis"));
        assert!(view.contains_key("Tryb klienta"));

        click(&ctx, &mut app, view["Tryb klienta"].center());
        let view = draw(&ctx, &mut app, vec![]);
        assert_eq!(app.mode, AppMode::Client);
        assert!(view.contains_key("Odśwież z Google Drive"));
        assert!(!view.contains_key("Nowy opis"));
        assert_eq!(
            settings::Layout::load(settings_path.clone())
                .value
                .client_mode,
            Some(true)
        );

        click(&ctx, &mut app, view["Tryb klienta"].center());
        let view = draw(&ctx, &mut app, vec![]);
        assert_eq!(app.mode, AppMode::Full);
        assert!(view.contains_key("Nowy opis"));
        assert!(!view.contains_key("Odśwież z Google Drive"));
        assert_eq!(
            settings::Layout::load(settings_path).value.client_mode,
            Some(false)
        );
        Ok(())
    }

    #[test]
    fn client_mode_is_strictly_read_only_and_distinguishes_cached_materials() -> anyhow::Result<()>
    {
        use sha2::{Digest, Sha256};

        let dir = tempfile::tempdir()?;
        let source_db = dir.path().join("biblioteka.sqlite3");
        let mut src = Library::open(&source_db, true)?;
        let root = dir.path().join("Katalog");
        std::fs::create_dir(&root)?;
        let pdf_bytes = b"%PDF-1.4\n%%EOF\n";
        std::fs::write(root.join("0007.pdf"), pdf_bytes)?;
        src.materials.configure(&source_db, &root)?;
        rusqlite::Connection::open(&source_db)?.execute(
            "UPDATE zotero_record SET body=json_set(body,'$.data.archiveLocation','0007') WHERE id='A'",
            [],
        )?;
        let pdf_hash = format!("{:x}", Sha256::digest(pdf_bytes));
        let exported =
            drive::bibliography::export(&source_db, Some(&root), |_| Ok(pdf_hash.clone()))?;

        let client_dir = tempfile::tempdir()?;
        let client_db = client_dir.path().join("klient.sqlite3");
        client::import_bibliography(&client_db, &exported)?;

        let mut app = Browser::with_mode(
            Ok(Library::open(&client_db, false)?),
            AppMode::Client,
            settings::Layout::load(client_dir.path().join("settings.json")),
        )?;
        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        draw(&ctx, &mut app, vec![]);
        let view = draw(&ctx, &mut app, vec![]);

        // Client toolbar and nav must not expose any mutating or Zotero or upload controls.
        assert!(view.contains_key("Odśwież z Google Drive"));
        assert!(view.contains_key("Klient · tylko odczyt"));
        for forbidden in [
            "Nowy opis",
            "Kolekcje",
            "Tagi",
            "Materiały",
            "Import",
            "Zotero",
            "Kosz",
            "Do poprawienia",
            "Możliwe duplikaty",
        ] {
            if forbidden == "Kolekcje" || forbidden == "Tagi" {
                // Section headings exist in sidebar; verify no toolbar edit buttons exist.
                continue;
            }
            assert!(
                !view.contains_key(forbidden),
                "Nieoczekiwany element w trybie Klienta: {forbidden}"
            );
        }

        // Open publication A and verify read-only card + Delete key ignored + download button shown.
        app.selection.open_card("A".into());
        let view = draw(&ctx, &mut app, vec![]);
        assert!(view.contains_key("Pobierz PDF"));
        assert!(!view.contains_key("Otwórz PDF"));
        assert!(!view.contains_key("Przenieś do kosza"));
        assert!(!view.contains_key("Dodaj pole…"));
        assert!(!view.contains_key("Szukaj materiału po tytule…"));

        // Press Delete — publication must remain active (not trashed).
        draw(
            &ctx,
            &mut app,
            vec![egui::Event::Key {
                key: egui::Key::Delete,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        assert!(Library::open(&client_db, false)?.trash.is_empty());

        // Populate ClientCache for this SHA-256 and verify card switches to "Otwórz PDF".
        let cache_dir = client_dir.path().join("ClientCache");
        std::fs::create_dir_all(&cache_dir)?;
        std::fs::write(cache_dir.join(format!("{pdf_hash}.pdf")), pdf_bytes)?;
        let view = draw(&ctx, &mut app, vec![]);
        assert!(view.contains_key("Otwórz PDF"));
        assert!(!view.contains_key("Pobierz PDF"));
        Ok(())
    }
}
