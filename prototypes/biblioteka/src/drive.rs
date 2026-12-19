pub(crate) mod auth;
pub(crate) mod bibliography;
mod checksums;
mod files;
mod progress;
use anyhow::Result;
use auth::Authorization;
use eframe::egui;
use files::upload;
use progress::Progress;
#[derive(Clone, Copy, PartialEq)]
enum Contents {
    LibraryAndFiles,
    BibliographyOnly,
}
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    thread::JoinHandle,
    time::{Duration, Instant},
};

pub(crate) fn http() -> Result<reqwest::blocking::Client> {
    Ok(reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(90))
        .build()?)
}
pub(crate) fn google_response(
    response: reqwest::blocking::Response,
) -> Result<reqwest::blocking::Response> {
    use std::io::Read;
    if let Err(error) = response.error_for_status_ref() {
        let body = serde_json::from_reader::<_, serde_json::Value>(response.take(32 * 1024))
            .unwrap_or_default();
        let reason = body
            .pointer("/error/message")
            .or_else(|| body.get("error_description"))
            .or_else(|| body.get("error"))
            .and_then(|v| v.as_str())
            .unwrap_or("Brak opisu od Google.");
        return Err(anyhow::Error::new(error.without_url()).context(reason.to_owned()));
    }
    Ok(response)
}
#[derive(Default)]
pub struct Backup {
    missing: Option<PathBuf>,
    notice: Option<String>,
    needs_login: bool,
    authorization: Option<(Authorization, Option<PathBuf>, Contents)>,
    icon: Option<egui::TextureHandle>,
    progress: Arc<Mutex<Progress>>,
    job: Option<JoinHandle<Result<()>>>,
    status: String,
}

impl Backup {
    pub fn busy(&self) -> bool {
        self.authorization.is_some() || self.job.is_some()
    }

    fn start_copy(&mut self, account: auth::Account, root: Option<PathBuf>, contents: Contents) {
        self.progress = Arc::default();
        let progress = Arc::clone(&self.progress);
        self.job = Some(std::thread::spawn(move || {
            upload(account, root.as_deref(), contents, &progress).map_err(|error| {
                let state = progress.lock().unwrap().tooltip(Instant::now());
                error.context(format!("Synchronizacja nie powiodła się.\n{state}"))
            })
        }));
        self.status = "Trwa aktualizacja kopii na Google Drive…".into();
    }

    fn synchronize(
        &mut self,
        ctx: &egui::Context,
        root: Option<&Path>,
        contents: Contents,
    ) -> Result<()> {
        let path = crate::ai::install_dir()?.join("Runtime/google-drive-client.json");
        if !path.try_exists()? {
            self.missing = Some(path);
            return Ok(());
        }
        let desktop = auth::Desktop::from_file(&path)?;
        if contents == Contents::LibraryAndFiles && !root.is_some_and(Path::is_dir) {
            anyhow::bail!("Wybierz Katalog w menu Materiały.");
        }
        let root = root.map(Path::to_owned);
        if !self.needs_login
            && let Ok(account) = auth::Account::load()
            && account.matches(&desktop)
        {
            self.start_copy(account, root, contents);
        } else {
            self.authorization = Some((Authorization::start(desktop, ctx)?, root, contents));
            self.status = "Dokończ logowanie w przeglądarce.".into();
        }
        ctx.request_repaint();
        Ok(())
    }

    pub fn tick(&mut self, ctx: &egui::Context, root: Option<&Path>) {
        if let Some((auth, _, _)) = &self.authorization
            && auth.job.as_ref().unwrap().is_finished()
        {
            let (mut auth, requested, contents) = self.authorization.take().unwrap();
            let result = auth
                .job
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| Err(anyhow::anyhow!("Przerwano logowanie.")))
                .and_then(|account| {
                    account.save()?;
                    Ok(account)
                });
            match result {
                Ok(account) if root == requested.as_deref() => {
                    self.needs_login = false;
                    self.start_copy(account, requested, contents);
                }
                Ok(_) => {
                    self.notice = Some("Katalog został zmieniony. Kliknij ikonę ponownie.".into())
                }
                Err(e) => self.notice = Some(format!("{e:#}")),
            }
        }
        if self.job.as_ref().is_some_and(|job| job.is_finished()) {
            match self
                .job
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| Err(anyhow::anyhow!("Przerwano aktualizację.")))
            {
                Ok(()) => self.status = "Zakończono wybraną synchronizację z Google Drive.".into(),
                Err(e) => {
                    self.needs_login = e
                        .downcast_ref::<reqwest::Error>()
                        .and_then(|e| e.status())
                        .is_some_and(|s| matches!(s.as_u16(), 400 | 401));
                    self.status = format!("{e:#}");
                    self.notice = Some(self.status.clone());
                }
            }
        }
        if self.authorization.is_some() || self.job.is_some() {
            ctx.request_repaint_after(Duration::from_millis(300));
        }
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        if let Some(path) = &self.missing
            && !missing_client_dialog(ctx, path)
        {
            self.missing = None;
        }
        if let Some(message) = &self.notice {
            let mut open = true;
            egui::Window::new("Google Drive")
                .open(&mut open)
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label(message);
                });
            if !open {
                self.notice = None;
            }
        }
    }

    pub fn button(&mut self, ui: &mut egui::Ui, root: Option<&Path>, ordinary: bool) {
        let icon = self
            .icon
            .get_or_insert_with(|| {
                let rgba = image::load_from_memory(include_bytes!("../assets/google-drive.png"))
                    .expect("ikona Google Drive")
                    .into_rgba8();
                let image = egui::ColorImage::from_rgba_unmultiplied(
                    [rgba.width() as usize, rgba.height() as usize],
                    rgba.as_raw(),
                );
                ui.ctx()
                    .load_texture("google-drive", image, egui::TextureOptions::LINEAR)
            })
            .id();
        let response = ui
            .add_enabled(
                ordinary && self.authorization.is_none() && self.job.is_none(),
                egui::Button::image((icon, egui::vec2(22., 22.))),
            )
            .on_hover_text(if self.status.is_empty() {
                "Synchronizuj z Google Drive. Prawy przycisk: wyślij tylko bibliografię JSON."
            } else {
                &self.status
            });
        let mut action = response.clicked().then_some(Contents::LibraryAndFiles);
        if response.enabled() {
            response.context_menu(|ui| {
                if ui.button("Wyślij tylko pełną bibliografię JSON").clicked() {
                    action = Some(Contents::BibliographyOnly);
                    ui.close_menu();
                }
            });
        }
        if let Some(contents) = action {
            self.notice = None;
            self.missing = None;
            if let Err(e) = self.synchronize(ui.ctx(), root, contents) {
                self.notice = Some(format!("{e:#}"));
            }
        }
        self.dialogs(ui.ctx());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, response.enabled(), "Google Drive")
        });
        if self.job.is_some() {
            let (percent, preparing) = {
                let p = self.progress.lock().unwrap();
                (p.percent, p.preparing())
            };
            let (rect, bar) = ui.allocate_exact_size(egui::vec2(80., 20.), egui::Sense::hover());
            bar.widget_info(|| {
                let mut info = egui::WidgetInfo::labeled(
                    egui::WidgetType::ProgressIndicator,
                    true,
                    "Kopia na Google Drive",
                );
                info.value = Some(f64::from(percent));
                info
            });
            bar.on_hover_ui(|ui| {
                let details = self.progress.lock().unwrap().tooltip(Instant::now());
                ui.label(details);
            });
            let style = &ui.visuals().widgets.inactive;
            let painter = ui.painter();
            painter.rect_filled(rect, style.corner_radius, style.weak_bg_fill);
            let mut filled = rect;
            filled.max.x = rect.left() + rect.width() * f32::from(percent) / 100.;
            let fill_painter = painter.with_clip_rect(filled);
            if percent > 0 {
                fill_painter.rect_filled(rect, style.corner_radius, crate::catalog::TEAL);
            }
            painter.rect_stroke(
                rect,
                style.corner_radius,
                style.bg_stroke,
                egui::StrokeKind::Inside,
            );
            let label = painter.layout_no_wrap(
                if preparing {
                    "Analiza".into()
                } else {
                    format!("{percent}%")
                },
                egui::TextStyle::Button.resolve(ui.style()),
                crate::catalog::INK,
            );
            let position = egui::Align2::CENTER_CENTER
                .anchor_size(rect.center(), label.size())
                .min;
            painter.galley(position, label.clone(), crate::catalog::INK);
            if percent > 0 {
                fill_painter.galley_with_override_text_color(position, label, egui::Color32::WHITE);
            }
        }
    }
}

pub(crate) fn missing_client_dialog(ctx: &egui::Context, path: &Path) -> bool {
    let mut open = true;
    egui::Window::new("Brakuje pliku JSON Google Drive")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(430.)
        .show(ctx, |ui| {
            ui.label("1. W swoim projekcie Google Cloud włącz Google Drive API.");
            ui.label("2. W Google Auth Platform skonfiguruj ekran zgody. Jeśli projekt jest w trybie testowym, dodaj swoje konto do użytkowników testowych.");
            ui.label("3. W sekcji Klienci wybierz Utwórz klienta → Aplikacja komputerowa (Desktop app). Pobierz JSON.");
            ui.hyperlink_to(
                "Otwórz klientów OAuth w Google Cloud",
                "https://console.cloud.google.com/auth/clients",
            );
            ui.label("4. Zapisz plik pod poniższą nazwą i kliknij przycisk Google Drive ponownie.");
            ui.monospace(path.display().to_string());
        });
    open
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preparation_failure_reaches_notice_with_stage_and_server_reason() {
        use std::{
            io::{Read, Write},
            net::TcpListener,
        };
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            let mut request = [0; 1024];
            let _ = socket.read(&mut request).unwrap();
            let body = r#"{"error":{"message":"Drive API disabled"}}"#;
            write!(
                socket,
                "HTTP/1.1 403 Forbidden\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        });
        let mut backup = Backup::default();
        backup.job = Some(std::thread::spawn(move || {
            google_response(http()?.get(url).send()?)
                .map(|_| ())
                .map_err(|e| e.context("Otwieranie folderu Librarian"))
        }));
        server.join().unwrap();
        while !backup.job.as_ref().unwrap().is_finished() {
            std::thread::yield_now();
        }
        backup.tick(&Default::default(), None);
        let notice = backup.notice.unwrap();
        for expected in ["Librarian", "403", "Drive API disabled"] {
            assert!(notice.contains(expected), "{notice}");
        }
    }

    #[test]
    fn percent_is_centered_in_bar_during_job_only() {
        let ctx = egui::Context::default();
        crate::catalog::theme(&ctx);
        ctx.style_mut(|style| {
            style.interaction.tooltip_delay = 0.;
            style.interaction.show_tooltips_only_when_still = false;
        });
        let mut backup = Backup::default();
        let (finish, wait) = std::sync::mpsc::channel();
        backup.job = Some(std::thread::spawn(move || {
            wait.recv()?;
            Ok(())
        }));
        backup
            .progress
            .lock()
            .unwrap()
            .begin_file(Path::new("folder/plik.pdf"), Instant::now());
        backup.progress.lock().unwrap().percent = 37;
        let render = |backup: &mut Backup, events| {
            ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        ui.horizontal(|ui| backup.button(ui, None, false));
                    });
                },
            )
        };
        let output = render(&mut backup, vec![]);
        let text_center = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == "37%" => {
                    Some(t.pos + t.galley.size() / 2.)
                }
                _ => None,
            })
            .unwrap();
        assert!(output.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.rect.width() == 80. && r.rect.center().distance(text_center) < 1.5)));
        for percent in [0, 37, 100] {
            backup.progress.lock().unwrap().percent = percent;
            let frame = render(&mut backup, vec![]);
            let fill = frame.shapes.iter().find(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.fill == crate::catalog::TEAL && r.rect.width() == 80.));
            if percent == 0 {
                assert!(fill.is_none());
            } else {
                assert!((fill.unwrap().clip_rect.width() - 0.8 * f32::from(percent)).abs() < 0.1);
            }
        }
        backup
            .progress
            .lock()
            .unwrap()
            .begin_file(Path::new("folder/plik.pdf"), Instant::now());
        render(&mut backup, vec![egui::Event::PointerMoved(text_center)]);
        let hover = render(&mut backup, vec![]);
        assert!(hover.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.text().contains("folder/plik.pdf") && t.galley.text().contains("Średnia prędkość"))));
        finish.send(()).unwrap();
        while !backup.job.as_ref().unwrap().is_finished() {
            std::thread::yield_now();
        }
        backup.tick(&ctx, None);
        assert!(
            render(&mut backup, vec![]).shapes.iter().all(
                |s| !matches!(&s.shape, egui::Shape::Text(t) if t.galley.text().ends_with('%'))
            )
        );
    }
}
