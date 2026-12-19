mod layout;
use crate::pdf;
use anyhow::{Context, Result};
use eframe::egui;
use layout::{Layout, Settings, Spread, Zoom};
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Default, PartialEq)]
struct Place {
    page: usize,
    /// Distance from the top of the page, in PDF points.
    offset: f32,
}

enum Metadata {
    Count(usize),
    Pages(Vec<pdf::Page>),
}

type ImageJob = (usize, Receiver<Result<egui::ColorImage, String>>);

struct Tab {
    path: PathBuf,
    settings: Settings,
    views: Vec<Spread>,
    count: Option<usize>,
    metadata: Option<Receiver<Result<Metadata, String>>>,
    selected_page: usize,
    last_wheel: Option<Instant>,
    scale: f32,
    place: Place,
    pages: Vec<pdf::Page>,
    images: BTreeMap<usize, Result<egui::TextureHandle, String>>,
    job: Option<ImageJob>,
    error: Option<String>,
    restore_scroll: bool,
    hit: Option<usize>,
    selection: Option<(usize, usize)>,
}

impl Tab {
    fn new(path: PathBuf, place: Place) -> Self {
        Self {
            path,
            settings: Settings::default(),
            views: vec![],
            count: None,
            metadata: None,
            selected_page: place.page,
            last_wheel: None,
            scale: 1.,
            place,
            pages: vec![],
            images: BTreeMap::new(),
            job: None,
            error: None,
            restore_scroll: true,
            hit: None,
            selection: None,
        }
    }

    fn from_database(db: &Connection, path: PathBuf) -> Result<Self> {
        let mut tab = Self::new(path.clone(), place(db, &path)?);
        if let Some(raw) = db
            .query_row(
                "SELECT settings FROM reader_view WHERE path=?",
                [path_str(&path)?],
                |r| r.get::<_, String>(0),
            )
            .optional()?
        {
            tab.settings =
                serde_json::from_str(&raw).context("Nie można odczytać ustawień widoku PDF.")?;
        }
        Ok(tab)
    }

    fn set_page(&mut self, page: usize, hit: Option<usize>) {
        self.selected_page = page;
        self.place = Place { page, offset: 0. };
        self.restore_scroll = true;
        self.hit = hit;
        self.selection = None;
    }

    fn reset_loading(&mut self) {
        self.error = None;
        self.images.clear();
        self.pages.clear();
        self.views.clear();
        self.metadata = None;
        self.count = None;
        self.job = None;
        self.restore_scroll = true;
    }

    fn poll_metadata(&mut self, ctx: &egui::Context) {
        if !self.pages.is_empty() {
            return;
        }
        if self.metadata.is_none() {
            let (tx, rx) = mpsc::channel();
            self.metadata = Some(rx);
            let path = self.path.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let count = pdf::page_count(&path)
                    .map(Metadata::Count)
                    .map_err(|e| format!("{e:#}"));
                let proceed = count.is_ok();
                if tx.send(count).is_err() {
                    return;
                }
                ctx.request_repaint();
                if proceed {
                    let result = pdf::pages(&path)
                        .map(Metadata::Pages)
                        .map_err(|e| format!("{e:#}"));
                    let _ = tx.send(result);
                    ctx.request_repaint();
                }
            });
        }
        while let Some(rx) = &self.metadata {
            match rx.try_recv() {
                Ok(Ok(Metadata::Count(n))) => {
                    self.count = Some(n);
                    if self.place.page >= n {
                        self.set_page(n - 1, None);
                    }
                }
                Ok(Ok(Metadata::Pages(pages))) => {
                    self.views = layout::spreads(&pages, &self.settings);
                    self.pages = pages;
                    self.metadata = None;
                }
                Ok(Err(e)) => self.error = Some(e),
                Err(TryRecvError::Disconnected) => {
                    self.error = Some("Odczyt PDF został przerwany.".into());
                }
                Err(TryRecvError::Empty) => break,
            }
            if self.error.is_some() {
                break;
            }
        }
    }

    // Visible pages first, then the next and previous spreads. Keep the same
    // textures when the user turns one spread in either direction.
    fn wanted_pages(&self) -> Vec<usize> {
        let page = self.place.page;
        let mut wanted = vec![page];
        let spread = self.spread();
        wanted.extend(spread.other(page));
        for n in [spread.last().checked_add(1), spread.first().checked_sub(1)]
            .into_iter()
            .flatten()
        {
            if n < self.count.unwrap_or(self.pages.len()) {
                wanted.push(n);
                if let Some(view) = self.views.get(spread_index(&self.views, n)) {
                    wanted.extend(view.other(n));
                }
            }
        }
        wanted
    }

    fn poll(&mut self, ctx: &egui::Context) {
        if self.error.is_some() {
            return;
        }
        if self.pages.is_empty() && self.metadata.is_none() && !self.path.is_file() {
            self.error = Some(format!("Plik jest niedostępny: {}", self.path.display()));
            return;
        }
        self.poll_metadata(ctx);
        if self.error.is_some() {
            return;
        }
        let wanted = self.wanted_pages();
        self.images.retain(|n, _| wanted.contains(n));
        if let Some((n, rx)) = &self.job {
            let result = match rx.try_recv() {
                Ok(result) => result,
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => {
                    Err("Renderowanie PDF zostało przerwane.".into())
                }
            };
            if wanted.contains(n) {
                let texture = result.map(|image| {
                    ctx.load_texture(format!("pdf-page-{n}"), image, egui::TextureOptions::LINEAR)
                });
                self.images.insert(*n, texture);
            }
            self.job = None;
        }
        for n in wanted {
            if let Some(entry) = self.images.get(&n) {
                if let Err(e) = entry
                    && (n == self.place.page || self.spread().other(self.place.page) == Some(n))
                    && (self.count.is_some() || !self.pages.is_empty())
                {
                    self.error = Some(e.clone());
                    return;
                }
                continue;
            }
            let (tx, rx) = mpsc::channel();
            self.job = Some((n, rx));
            let path = self.path.clone();
            let repaint = ctx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(pdf::render(&path, n).map_err(|e| format!("{e:#}")));
                repaint.request_repaint();
            });
            break;
        }
    }

    fn spread(&self) -> Spread {
        self.views
            .get(spread_index(&self.views, self.place.page))
            .copied()
            .unwrap_or(Spread {
                left: Some(self.place.page),
                ..Default::default()
            })
    }

    fn turn(&mut self, forward: bool) {
        let v = self.spread();
        let target = if forward {
            v.last()
                .checked_add(1)
                .filter(|n| *n < self.count.unwrap_or(self.pages.len()))
        } else {
            v.first().checked_sub(1)
        };
        if let Some(n) = target {
            let first = self
                .views
                .get(spread_index(&self.views, n))
                .map_or(n, |v| v.first());
            self.set_page(first, None);
        }
    }

    fn document_ui(&mut self, ui: &mut egui::Ui, allow_pairing: bool) -> bool {
        let ctx = ui.ctx().clone();
        self.poll(&ctx);
        if let Some(e) = &self.error {
            ui.label(self.path.display().to_string());
            ui.label(e);
            return ui.button("Ponów otwarcie").clicked();
        } else if !matches!(self.images.get(&self.place.page), Some(Ok(_))) {
            if ui.input(|i| i.raw_scroll_delta.y != 0.) {
                self.last_wheel = Some(Instant::now());
            }
            ui.spinner();
            ui.label("Otwieranie strony…");
        } else {
            if self.pages.is_empty() {
                let page = self.place.page;
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(page > 0, egui::Button::new("Poprzednia"))
                        .clicked()
                    {
                        self.turn(false);
                    }
                    ui.label(format!("Strona {}", page + 1));
                    if ui
                        .add_enabled(
                            self.count.is_some_and(|n| page + 1 < n),
                            egui::Button::new("Następna"),
                        )
                        .clicked()
                    {
                        self.turn(true);
                    }
                });
                if let Some(Ok(texture)) = self.images.get(&self.place.page) {
                    let area = ui.available_rect_before_wrap();
                    let size = texture.size_vec2();
                    let scale = (area.width() / size.x).min(area.height() / size.y);
                    ui.painter().image(
                        texture.id(),
                        egui::Rect::from_center_size(area.center(), size * scale),
                        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                        egui::Color32::WHITE,
                    );
                }
                if page != self.place.page {
                    ctx.request_repaint();
                }
                return false;
            }
            let previous_settings = self.settings.clone();
            let spread = self.spread();
            let mut next = self.place.page + 1;
            let mut turn = None;
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(spread.first() > 0, egui::Button::new("Poprzednia"))
                    .clicked()
                {
                    turn = Some(false);
                }
                ui.add(egui::DragValue::new(&mut next).range(1..=self.pages.len()))
                    .on_hover_text("Przejdź do strony PDF");
                if spread.first() != spread.last() {
                    ui.label(format!("({}–{})", spread.first() + 1, spread.last() + 1));
                }
                ui.label(format!("z {}", self.pages.len()));
                if ui
                    .add_enabled(
                        spread.last() + 1 < self.pages.len(),
                        egui::Button::new("Następna"),
                    )
                    .clicked()
                {
                    turn = Some(true);
                }
                ui.separator();
                if allow_pairing {
                    let mode_name = |layout| match layout {
                        Layout::Auto => "Automatyczny",
                        Layout::Single => "Jedna strona",
                        Layout::Double => "Dwie strony",
                    };
                    egui::ComboBox::from_id_salt("pdf-layout")
                        .selected_text(mode_name(self.settings.layout))
                        .show_ui(ui, |ui| {
                            for mode in [Layout::Auto, Layout::Single, Layout::Double] {
                                ui.selectable_value(
                                    &mut self.settings.layout,
                                    mode,
                                    mode_name(mode),
                                );
                            }
                        });
                }
                let zoom_name = |zoom| match zoom {
                    Zoom::Fit => "Cała strona".into(),
                    Zoom::Width => "Na szerokość".into(),
                    Zoom::Height => "Na wysokość".into(),
                    Zoom::Percent(n) => format!("{n}%"),
                };
                egui::ComboBox::from_id_salt("pdf-zoom")
                    .selected_text(zoom_name(self.settings.zoom))
                    .show_ui(ui, |ui| {
                        for zoom in [Zoom::Fit, Zoom::Height, Zoom::Width, Zoom::Percent(100)] {
                            ui.selectable_value(&mut self.settings.zoom, zoom, zoom_name(zoom));
                        }
                    });
                for (label, factor) in [("−", 0.8), ("+", 1.25)] {
                    if ui.button(label).clicked() {
                        self.settings.zoom = Zoom::Percent(
                            (self.scale * 75. * factor).round().clamp(10., 800.) as u16,
                        );
                    }
                }
                if allow_pairing {
                    ui.menu_button("Parowanie", |ui| {
                        if ui
                            .checkbox(&mut self.settings.flipped, "Przesuń parowanie o stronę")
                            .changed()
                        {
                            if !spread.paired {
                                self.settings.layout = Layout::Double;
                            }
                            ui.close_menu();
                        }
                        let n = self.selected_page;
                        let mut single = self.settings.separate.contains(&n);
                        if ui
                            .checkbox(&mut single, format!("Pokaż stronę {} osobno", n + 1))
                            .changed()
                        {
                            if single {
                                self.settings.separate.insert(n);
                            } else {
                                self.settings.separate.remove(&n);
                            }
                            ui.close_menu();
                        }
                    });
                }
                if ui
                    .add_enabled(
                        self.selection.is_some(),
                        egui::Button::new("Kopiuj zaznaczenie"),
                    )
                    .clicked()
                    && let Some((a, b)) = self.selection
                {
                    ctx.copy_text(self.pages[self.selected_page].selected_text(a, b));
                }
            });
            if previous_settings != self.settings {
                if previous_settings.layout != self.settings.layout
                    || previous_settings.flipped != self.settings.flipped
                    || previous_settings.separate != self.settings.separate
                {
                    self.views = layout::spreads(&self.pages, &self.settings);
                    self.place.page = self.selected_page;
                    self.hit = None;
                    self.selection = None;
                }
                self.restore_scroll = true;
                ctx.request_repaint();
            } else if let Some(forward) = turn {
                self.turn(forward);
                ctx.request_repaint();
            } else if next != self.place.page + 1 {
                self.set_page(next - 1, None);
                ctx.request_repaint();
            }
            if matches!(self.images.get(&self.place.page), Some(Ok(_))) {
                self.page_ui(ui);
            }
        }
        false
    }

    fn page_ui(&mut self, ui: &mut egui::Ui) {
        let spread = self.spread();
        let current = &self.pages[self.place.page];
        let viewport = ui.available_size().max(egui::vec2(1., 1.));
        let slots = if spread.paired {
            vec![spread.left, spread.right]
        } else {
            vec![Some(self.place.page)]
        };
        let width: f32 = slots
            .iter()
            .map(|slot| slot.map_or(current.width, |n| self.pages[n].width))
            .sum();
        let height = slots
            .iter()
            .flatten()
            .map(|&n| self.pages[n].height)
            .fold(1., f32::max);
        let scale = match self.settings.zoom {
            Zoom::Fit => (viewport.x / width).min(viewport.y / height),
            Zoom::Width => viewport.x / width,
            Zoom::Height => viewport.y / height,
            Zoom::Percent(percent) => percent as f32 / 100. * 96. / 72.,
        }
        .max(0.001);
        self.scale = scale;
        let mut scroll = egui::ScrollArea::both()
            .id_salt(("pdf", &self.path))
            .drag_to_scroll(false)
            .auto_shrink([false, false]);
        ui.spacing_mut().scroll.floating = true;
        if self.restore_scroll {
            let offset = self
                .hit
                .and_then(|i| current.words.get(i))
                .map_or(self.place.offset * scale, |w| {
                    (w.rect[1] * scale - viewport.y / 3.).max(0.)
                });
            let horizontal = self
                .hit
                .and_then(|i| current.words.get(i))
                .map_or(0., |word| {
                    let preceding = if spread.right == Some(self.place.page) {
                        spread.left.map_or(current.width, |n| self.pages[n].width)
                    } else {
                        0.
                    };
                    ((preceding + word.rect[0]) * scale - viewport.x / 3.).max(0.)
                });
            scroll = scroll
                .vertical_scroll_offset(offset)
                .horizontal_scroll_offset(horizontal);
            self.restore_scroll = false;
        }
        let prior_offset = self.place.offset * scale;
        let output = scroll.show(ui, |ui| {
            let area = egui::vec2(width * scale, height * scale);
            let (canvas, _) = ui.allocate_exact_size(area.max(viewport), egui::Sense::hover());
            let mut x = canvas.center().x - area.x / 2.;
            for slot in slots {
                let Some(n) = slot else {
                    x += current.width * scale;
                    continue;
                };
                let page = &self.pages[n];
                let size = egui::vec2(page.width, page.height) * scale;
                let rect =
                    egui::Rect::from_min_size(egui::pos2(x, canvas.center().y - size.y / 2.), size);
                x += size.x;
                let Some(Ok(texture)) = self.images.get(&n) else {
                    continue;
                };
                let response = ui.interact(
                    rect,
                    ui.id().with(("page", n)),
                    egui::Sense::click_and_drag(),
                );
                ui.painter().image(
                    texture.id(),
                    rect,
                    egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                    egui::Color32::WHITE,
                );
                let at = |point: egui::Pos2| {
                    let local = (point - rect.min) / scale;
                    page.word_at(local.x, local.y)
                };
                let origin = ui.input(|i| i.pointer.press_origin());
                if response.drag_started() || response.clicked() {
                    response.request_focus();
                    let word = origin
                        .or_else(|| response.interact_pointer_pos())
                        .and_then(at);
                    self.selected_page = n;
                    self.selection = word.map(|i| (i, i));
                }
                if self.selected_page == n
                    && (response.dragged() || response.drag_stopped())
                    && let Some((_, end)) = &mut self.selection
                    && let Some(index) = response.interact_pointer_pos().and_then(at)
                {
                    *end = index;
                }
                let paint = |index: usize, color| {
                    if let Some(w) = page.words.get(index) {
                        let [x0, y0, x1, y1] = w.rect;
                        let mark = egui::Rect::from_min_max(
                            rect.min + egui::vec2(x0, y0) * scale,
                            rect.min + egui::vec2(x1, y1) * scale,
                        );
                        ui.painter().rect_filled(mark, 0., color);
                    }
                };
                if n == self.place.page
                    && let Some(i) = self.hit
                {
                    paint(i, egui::Color32::from_rgba_unmultiplied(242, 176, 35, 110));
                }
                if n == self.selected_page
                    && let Some((a, b)) = self.selection
                {
                    for i in a.min(b)..=a.max(b) {
                        paint(i, egui::Color32::from_rgba_unmultiplied(65, 154, 199, 95));
                    }
                    if (response.has_focus() || !ui.ctx().wants_keyboard_input())
                        && ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy)))
                    {
                        ui.ctx().copy_text(page.selected_text(a, b));
                    }
                }
            }
        });
        self.place.offset = output.state.offset.y / scale;
        let wheel = ui.input(|i| i.raw_scroll_delta.y);
        if wheel != 0. && ui.rect_contains_pointer(output.inner_rect) {
            let now = Instant::now();
            let fresh = self
                .last_wheel
                .is_none_or(|t| now.duration_since(t) > Duration::from_millis(170));
            self.last_wheel = Some(now);
            let bottom = (output.content_size.y - output.inner_rect.height()).max(0.);
            if fresh
                && ((wheel < 0. && prior_offset >= bottom - 1.)
                    || (wheel > 0. && prior_offset <= 1.))
            {
                self.turn(wheel < 0.);
                ui.ctx().request_repaint();
            }
        }
    }
}

fn spread_index(views: &[Spread], page: usize) -> usize {
    views.partition_point(|v| v.last() < page)
}

pub(crate) struct EmbeddedPage(Tab);

impl EmbeddedPage {
    pub fn new(path: &Path) -> Self {
        let mut tab = Tab::new(path.into(), Place::default());
        tab.settings.layout = Layout::Single;
        Self(tab)
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        if self.0.document_ui(ui, false) {
            self.0.reset_loading();
            ui.ctx().request_repaint();
        }
    }
}

pub struct Reader {
    description: Option<(String, Result<serde_json::Value, String>)>,
    db: Connection,
    tabs: Vec<Tab>,
    active: Option<usize>,
    error: Option<String>,
    dirty_places: bool,
    last_save: Instant,
}

fn path_str(path: &Path) -> Result<&str> {
    path.to_str().context("Nieobsługiwana ścieżka PDF.")
}

fn place(db: &Connection, path: &Path) -> Result<Place> {
    Ok(db
        .query_row(
            "SELECT page,offset FROM reader_place WHERE path=?",
            [path_str(path)?],
            |r| {
                let p: i64 = r.get(0)?;
                Ok(Place {
                    page: p.max(0) as usize,
                    offset: r.get::<_, f32>(1)?.max(0.),
                })
            },
        )
        .optional()?
        .unwrap_or_default())
}

impl Reader {
    pub fn load(db_path: &Path) -> Result<Self> {
        let db = Connection::open(db_path)?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS reader_view(path TEXT PRIMARY KEY, settings TEXT NOT NULL)",
        )?;
        let paths = db
            .prepare("SELECT path FROM reader_tab ORDER BY position,path")?
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let active_path: Option<String> = db
            .query_row("SELECT path FROM reader_active WHERE id=1", [], |r| {
                r.get(0)
            })
            .optional()?
            .flatten();
        let active = active_path.and_then(|p| paths.iter().position(|v| *v == p));
        let tabs = paths
            .into_iter()
            .map(|p| {
                let p = PathBuf::from(p);
                Tab::from_database(&db, p)
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            db,
            description: None,
            tabs,
            active,
            error: None,
            dirty_places: false,
            last_save: Instant::now(),
        })
    }

    fn save(&mut self) -> Result<()> {
        let tx = self.db.transaction()?;
        tx.execute("DELETE FROM reader_tab", [])?;
        for (i, t) in self.tabs.iter().enumerate() {
            let path = path_str(&t.path)?;
            tx.execute(
                "INSERT INTO reader_tab(path,position) VALUES(?,?)",
                params![path, i64::try_from(i)?],
            )?;
            tx.execute("INSERT INTO reader_view(path,settings) VALUES(?,?) ON CONFLICT(path) DO UPDATE SET settings=excluded.settings WHERE reader_view.settings<>excluded.settings",params![path,serde_json::to_string(&t.settings)?])?;
            tx.execute("INSERT INTO reader_place(path,page,offset) VALUES(?,?,?) ON CONFLICT(path) DO UPDATE SET page=excluded.page,offset=excluded.offset",params![path,i64::try_from(t.place.page)?,t.place.offset])?;
        }
        let active = self
            .active
            .map(|i| path_str(&self.tabs[i].path))
            .transpose()?;
        tx.execute("INSERT INTO reader_active(id,path) VALUES(1,?) ON CONFLICT(id) DO UPDATE SET path=excluded.path",[active])?;
        tx.commit()?;
        self.dirty_places = false;
        self.last_save = Instant::now();
        Ok(())
    }

    fn persist(&mut self) {
        if let Err(e) = self.save() {
            self.error = Some(format!("Nie można zapisać miejsca lektury: {e}"));
        }
    }

    fn open_path(&mut self, path: &Path, hit: Option<(usize, usize)>) -> Result<()> {
        let path = std::path::absolute(path)?;
        let index = match self.tabs.iter().position(|t| t.path == path) {
            Some(i) => i,
            None => {
                self.tabs.push(Tab::from_database(&self.db, path)?);
                self.tabs.len() - 1
            }
        };
        if let Some((page, word)) = hit {
            self.tabs[index].set_page(page, Some(word));
        }
        self.active = Some(index);
        self.save()
    }

    pub fn open(&mut self, path: &Path, hit: Option<(usize, usize)>) {
        let picked;
        let target = if path.is_file() {
            path
        } else {
            picked = rfd::FileDialog::new()
                .set_title("Wskaż przeniesiony PDF")
                .add_filter("Dokument PDF", &["pdf"])
                .pick_file();
            let Some(replacement) = picked.as_deref() else {
                return;
            };
            replacement
        };
        if let Err(e) = self.open_path(target, hit) {
            self.error = Some(format!("Nie można otworzyć PDF: {e}"));
        }
    }

    fn close(&mut self, index: usize) {
        // Save the last in-memory position even if closing during a scroll.
        if let Err(e) = self.save() {
            self.error = Some(e.to_string());
            return;
        }
        self.tabs.remove(index);
        self.active = match self.active {
            Some(i) if i == index => None,
            Some(i) if i > index => Some(i - 1),
            other => other,
        };
        self.persist();
    }

    fn tabs_ui(&mut self, ui: &mut egui::Ui) {
        let mut switch = None;
        let mut close = None;
        egui::ScrollArea::horizontal()
            .id_salt("pdf-tabs")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(self.active.is_none(), "Biblioteka")
                        .clicked()
                    {
                        switch = Some(None);
                    }
                    for (i, t) in self.tabs.iter().enumerate() {
                        ui.push_id(i, |ui| {
                            let name = t
                                .path
                                .file_name()
                                .unwrap_or(t.path.as_os_str())
                                .to_string_lossy();
                            if ui
                                .selectable_label(self.active == Some(i), name)
                                .on_hover_text(t.path.display().to_string())
                                .clicked()
                            {
                                switch = Some(Some(i));
                            }
                            if ui
                                .small_button("×")
                                .on_hover_text("Zamknij kartę")
                                .clicked()
                            {
                                close = Some(i);
                            }
                        });
                        ui.separator();
                    }
                });
            });
        if let Some(i) = close {
            self.close(i);
        } else if let Some(active) = switch {
            self.active = active;
            self.persist();
        }
    }

    pub fn show(
        &mut self,
        ctx: &egui::Context,
        library: Option<&crate::Library>,
        selected: Option<&str>,
    ) -> bool {
        if self.tabs.is_empty() && self.error.is_none() {
            self.description = None;
            return false;
        }
        egui::TopBottomPanel::top("pdf-tabs").show(ctx, |ui| {
            self.tabs_ui(ui);
            if let Some(error) = &self.error {
                ui.label(error);
            }
        });
        let Some(i) = self.active else {
            self.description = None;
            return false;
        };
        let tab = &mut self.tabs[i];
        if let Some(lib) = library {
            let owners = crate::materials::material_number(&tab.path, false)
                .filter(|n| {
                    lib.materials
                        .files
                        .get(n)
                        .is_some_and(|files| files.contains(&tab.path))
                })
                .and_then(|n| lib.materials.owners.get(&n));
            let owner = owners.and_then(|owners| {
                selected
                    .and_then(|id| owners.iter().find(|owner| owner.as_str() == id))
                    .or_else(|| {
                        owners
                            .iter()
                            .find(|id| !lib.chapters.links.contains_key(*id))
                    })
                    .or_else(|| owners.first())
            });
            if self.description.as_ref().map(|(id, _)| id) != owner {
                self.description = owner.map(|id| {
                    (
                        id.clone(),
                        crate::changes::data(&self.db, id).map_err(|e| e.to_string()),
                    )
                });
            }
            egui::SidePanel::right("reader-publication")
                .resizable(true)
                .default_width(260.)
                .width_range(145.0..=ctx.available_rect().width().max(320.) * 0.5)
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("reader-description")
                        .show(ui, |ui| {
                            ui.strong("Opis publikacji");
                            match &self.description {
                                Some((_, Ok(doc))) => crate::pdf_write::description(ui, doc),
                                Some((_, Err(e))) => {
                                    ui.label(e);
                                }
                                None => {
                                    ui.weak("Brak powiązanego opisu w bibliotece.");
                                }
                            }
                        });
                });
        }
        let before = (tab.place, tab.settings.clone());
        let retry = egui::CentralPanel::default()
            .show(ctx, |ui| tab.document_ui(ui, true))
            .inner;
        self.dirty_places |= before.0 != tab.place || before.1 != tab.settings;
        if retry {
            let path = tab.path.clone();
            if path.is_file() {
                self.tabs[i].reset_loading();
            } else if let Some(new) = rfd::FileDialog::new()
                .set_title("Wskaż przeniesiony PDF")
                .add_filter("Dokument PDF", &["pdf"])
                .pick_file()
            {
                if new == path {
                    self.tabs[i].reset_loading();
                } else if let Some(existing) = self.tabs.iter().position(|t| t.path == new) {
                    self.close(i);
                    let adjusted = if existing > i { existing - 1 } else { existing };
                    self.active = Some(adjusted);
                } else {
                    self.tabs[i].path = new;
                    self.tabs[i].reset_loading();
                }
                self.persist();
            }
            ctx.request_repaint();
        }
        if self.dirty_places {
            if self.last_save.elapsed() >= Duration::from_millis(350) {
                self.persist();
            } else {
                ctx.request_repaint_after(Duration::from_millis(350));
            }
        }
        true
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        if self.dirty_places {
            let _ = self.save();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait_for_image(tab: &mut Tab, ctx: &egui::Context, page: usize) -> egui::TextureId {
        let start = Instant::now();
        loop {
            tab.poll(ctx);
            assert!(tab.error.is_none(), "{:?}", tab.error);
            if let Some(Ok(image)) = tab.images.get(&page) {
                return image.id();
            }
            assert!(start.elapsed() < Duration::from_secs(30));
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    #[test]
    fn preview_and_cached_turns_before_text_is_ready() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("book.pdf");
        std::fs::write(&path, pdf::tests::fixture_with_pages(4))?;
        let mut reader = Reader::load(&db(dir.path())?)?;
        reader.open_path(&path, None)?;
        let ctx = egui::Context::default();
        let (tx, rx) = mpsc::channel();
        reader.tabs[0].metadata = Some(rx);
        tx.send(Ok(Metadata::Count(4)))?;
        let first = wait_for_image(&mut reader.tabs[0], &ctx, 0);
        let frame = ctx.run(Default::default(), |ctx| {
            reader.show(ctx, None, None);
        });
        assert!(
            frame
                .shapes
                .iter()
                .any(|s| matches!(&s.shape, egui::Shape::Mesh(m) if m.texture_id == first))
        );
        let tab = &mut reader.tabs[0];
        let next = wait_for_image(tab, &ctx, 1);
        tab.turn(true);
        tab.poll(&ctx);
        assert_eq!(tab.images[&tab.place.page].as_ref().unwrap().id(), next);
        tab.turn(false);
        tab.poll(&ctx);
        assert_eq!(tab.images[&tab.place.page].as_ref().unwrap().id(), first);
        Ok(())
    }

    #[test]
    #[ignore = "Wymaga wielostronicowego pliku LIBRARIAN_TEST_PDF"]
    fn time_first_image_and_cached_return() -> Result<()> {
        let path = PathBuf::from(std::env::var("LIBRARIAN_TEST_PDF")?);
        let mut tab = Tab::new(path, Place::default());
        tab.settings.layout = Layout::Single;
        let ctx = egui::Context::default();
        let start = Instant::now();
        let first = wait_for_image(&mut tab, &ctx, 0);
        println!(
            "Pierwsza tekstura {:?}, gotowa warstwa tekstowa: {}",
            start.elapsed(),
            !tab.pages.is_empty()
        );
        let next = wait_for_image(&mut tab, &ctx, 1);
        tab.turn(true);
        tab.poll(&ctx);
        assert_eq!(tab.images[&tab.place.page].as_ref().unwrap().id(), next);
        let start = Instant::now();
        tab.turn(false);
        tab.poll(&ctx);
        assert_eq!(tab.images[&tab.place.page].as_ref().unwrap().id(), first);
        println!("Przywrócenie tekstury {:?}", start.elapsed());
        Ok(())
    }

    #[test]
    fn fit_shows_joined_pages_and_one_wheel_gesture_turns_the_spread() {
        let ctx = egui::Context::default();
        let mut tab = Tab::new(
            PathBuf::from("test.pdf"),
            Place {
                page: 1,
                offset: 0.,
            },
        );
        tab.pages = vec![
            pdf::Page {
                width: 400.,
                height: 600.,
                words: vec![]
            };
            5
        ];
        tab.settings.layout = Layout::Double;
        tab.views = layout::spreads(&tab.pages, &tab.settings);
        let texture = ctx.load_texture(
            "page",
            egui::ColorImage::new([2, 2], egui::Color32::WHITE),
            Default::default(),
        );
        tab.images.insert(tab.place.page, Ok(texture.clone()));
        tab.images.insert(2, Ok(texture.clone()));
        let frame = |tab: &mut Tab, events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(900., 500.),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| tab.page_ui(ui));
                },
            )
        };
        let output = frame(&mut tab, vec![]);
        let images = output
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Mesh(m) if m.texture_id == texture.id() => {
                    let rect = m.calc_bounds();
                    assert!(s.clip_rect.contains_rect(rect));
                    Some(rect)
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(images.len(), 2);
        assert!((images[0].right() - images[1].left()).abs() < 1.);
        let wheel = || {
            vec![
                egui::Event::PointerMoved(egui::pos2(200., 200.)),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0., -50.),
                    modifiers: Default::default(),
                },
            ]
        };
        frame(&mut tab, wheel());
        assert_eq!(tab.place.page, 3);
        tab.images.insert(tab.place.page, Ok(texture.clone()));
        tab.images.insert(4, Ok(texture));
        frame(&mut tab, wheel());
        assert_eq!(tab.place.page, 3);
    }

    #[test]
    #[ignore = "Wymaga lokalnego pliku LIBRARIAN_TEST_PDF"]
    fn read_actual_book_layout() -> Result<()> {
        let path = PathBuf::from(std::env::var("LIBRARIAN_TEST_PDF")?);
        let pages = pdf::pages(&path)?;
        let views = layout::spreads(&pages, &Settings::default());
        let order: Vec<_> = views
            .iter()
            .flat_map(|v| [v.left, v.right].into_iter().flatten())
            .collect();
        assert_eq!(order, (0..pages.len()).collect::<Vec<_>>());
        println!(
            "Strony PDF: {}, pełne pary: {}",
            pages.len(),
            views
                .iter()
                .filter(|v| v.left.is_some() && v.right.is_some())
                .count()
        );
        Ok(())
    }

    #[test]
    fn matching_word_is_visible_and_drag_copies_through_egui() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut reader = Reader::load(&db(dir.path())?)?;
        reader.open_path(&dir.path().join("0001.pdf"), Some((0, 1)))?;
        let ctx = egui::Context::default();
        let texture = ctx.load_texture(
            "fixture",
            egui::ColorImage::new([10, 30], egui::Color32::WHITE),
            egui::TextureOptions::LINEAR,
        );
        let texture_id = texture.id();
        let tab = &mut reader.tabs[0];
        tab.settings.zoom = Zoom::Width;
        tab.images.insert(tab.place.page, Ok(texture));
        tab.pages = vec![pdf::Page {
            width: 400.,
            height: 1200.,
            words: vec![
                pdf::Word {
                    text: "Ala".into(),
                    rect: [20., 40., 55., 60.],
                },
                pdf::Word {
                    text: "Ala".into(),
                    rect: [20., 800., 55., 820.],
                },
                pdf::Word {
                    text: "druga".into(),
                    rect: [60., 800., 110., 820.],
                },
            ],
        }];
        let frame = |reader: &mut Reader, events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(800., 500.),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    assert!(reader.show(ctx, None, None));
                },
            )
        };
        frame(&mut reader, vec![]);
        let output = frame(&mut reader, vec![]);
        let mesh = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Mesh(mesh) if mesh.texture_id == texture_id => {
                    Some((mesh.calc_bounds(), s.clip_rect))
                }
                _ => None,
            })
            .context("Brak bitmapy strony.")?;
        let screen = |x, y| mesh.0.min + egui::vec2(x, y) * (mesh.0.width() / 400.);
        let start = screen(35., 810.);
        let finish = screen(80., 810.);
        assert!(mesh.1.contains(start) && mesh.1.contains(finish));
        assert!(!mesh.1.contains(screen(35., 50.)));
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        frame(
            &mut reader,
            vec![egui::Event::PointerMoved(start), button(start, true)],
        );
        frame(&mut reader, vec![egui::Event::PointerMoved(finish)]);
        frame(&mut reader, vec![button(finish, false)]);
        let output = frame(&mut reader, vec![egui::Event::Copy]);
        assert!(
            output
                .platform_output
                .commands
                .iter()
                .any(|c| matches!(c,egui::OutputCommand::CopyText(t) if t=="Ala druga"))
        );
        Ok(())
    }
    fn db(dir: &Path) -> Result<PathBuf> {
        let path = dir.join("session.sqlite");
        Connection::open(&path)?.execute_batch("CREATE TABLE reader_tab(path TEXT PRIMARY KEY,position INTEGER NOT NULL); CREATE TABLE reader_place(path TEXT PRIMARY KEY,page INTEGER NOT NULL,offset REAL NOT NULL); CREATE TABLE reader_active(id INTEGER PRIMARY KEY,path TEXT);")?;
        Ok(path)
    }

    #[test]
    fn closing_reopening_and_restoring_tabs_preserves_each_place() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let db = db(dir.path())?;
        let a = dir.path().join("0001.pdf");
        let b = dir.path().join("0001a.pdf");
        let c = dir.path().join("0002.pdf");
        let mut reader = Reader::load(&db)?;
        reader.open_path(&a, None)?;
        reader.tabs[0].place = Place {
            page: 4,
            offset: 111.,
        };
        reader.open_path(&b, None)?;
        reader.tabs[1].place = Place {
            page: 7,
            offset: 222.,
        };
        reader.tabs[1].settings.layout = Layout::Double;
        reader.tabs[1].settings.flipped = true;
        reader.tabs[1].settings.separate.insert(7);
        reader.tabs[1].settings.zoom = Zoom::Height;
        reader.open_path(&c, None)?;
        reader.close(1);
        drop(reader);
        let mut restored = Reader::load(&db)?;
        assert_eq!(restored.tabs.len(), 2);
        assert_eq!(restored.tabs[restored.active.unwrap()].path, c);
        assert_eq!(restored.tabs[0].place.offset, 111.);
        restored.open_path(&b, None)?;
        assert_eq!(restored.tabs[2].place.page, 7);
        assert_eq!(restored.tabs[2].place.offset, 222.);
        assert_eq!(
            restored.tabs[2].settings,
            Settings {
                layout: Layout::Double,
                flipped: true,
                separate: [7].into_iter().collect(),
                zoom: Zoom::Height
            }
        );
        restored.open_path(&b, Some((1, 12)))?;
        assert_eq!(restored.tabs.len(), 3);
        assert_eq!(restored.tabs[2].place.page, 1);
        assert_eq!(restored.tabs[2].hit, Some(12));
        restored.tabs[2].selection = Some((10, 12));
        restored.close(2);
        restored.open_path(&b, None)?;
        assert_eq!(restored.tabs[2].selection, None);
        restored.active = None;
        restored.save()?;
        assert!(Reader::load(&db)?.active.is_none());
        Ok(())
    }

    #[test]
    fn unavailable_active_tab_survives_restart_with_retry() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let db = db(dir.path())?;
        let missing = dir.path().join("przeniesiony.pdf");
        let mut reader = Reader::load(&db)?;
        reader.open_path(&missing, None)?;
        drop(reader);
        let mut reader = Reader::load(&db)?;
        let ctx = egui::Context::default();
        let output = ctx.run(egui::RawInput::default(), |ctx| {
            assert!(reader.show(ctx, None, None));
        });
        assert!(
            reader.tabs[0]
                .error
                .as_ref()
                .unwrap()
                .contains("przeniesiony.pdf")
        );
        assert!(
            output.shapes.iter().any(
                |s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()=="Ponów otwarcie")
            )
        );
        Ok(())
    }
}
