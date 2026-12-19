use crate::{Library, materials::Number};
use eframe::egui;
use std::{
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    ptr,
};

#[derive(Default)]
pub struct MaterialView {
    pub drive: crate::drive::Backup,
    choices: Vec<PathBuf>,
    pub message: Option<String>,
    pub pdf: Option<PathBuf>,
}

impl MaterialView {
    pub fn setup(
        &mut self,
        ui: &mut egui::Ui,
        lib: &mut Library,
        review: &mut crate::chapters::Review,
        import_folder: &mut Option<PathBuf>,
        inbox: &mut crate::inbox::Inbox,
        attach: &mut crate::attach::Form,
        scope: &crate::Scope,
        selected: Option<&str>,
        lookup: &mut crate::material_lookup::Lookup,
    ) -> bool {
        let mut changed = false;
        ui.menu_button("Materiały", |ui| {
            if let Some(item) = selected.and_then(|id| lib.publications.iter().find(|p| p.id == id))
                && ui.button("Szukaj materiału po tytule…").clicked()
            {
                lookup.open(lib, item, ui.ctx());
                ui.close_menu();
            }
            if ui.button("Folder importowy…").clicked() {
                let mut dialog = rfd::FileDialog::new().set_title("Wskaż folder importowy PDF");
                if let Some(folder) = import_folder.as_ref() {
                    dialog = dialog.set_directory(folder);
                }
                if let Some(folder) = dialog.pick_folder() {
                    *import_folder = Some(folder);
                }
                ui.close_menu();
            }
            if let (Some(folder), Some(id)) = (import_folder.as_ref(), selected)
                && lib.publications.iter().any(|p| p.id == id)
                && ui
                    .button("Dołącz PDF z folderu importowego…")
                    .on_hover_text(folder.display().to_string())
                    .clicked()
            {
                attach.open(lib, id, folder);
                ui.close_menu();
            }
            if ui.button("Lokalny model AI…").clicked() {
                review.model_setup();
                ui.close_menu();
            }
            if ui.button("Katalog materiałów…").clicked()
                && let Some(root) = rfd::FileDialog::new()
                    .set_title("Wskaż katalog materiałów")
                    .pick_folder()
            {
                changed = true;
                self.message = lib
                    .materials
                    .configure(&lib.path, &root)
                    .err()
                    .map(|e| format!("{e:#}"));
            }
            if let Some(root) = &lib.materials.root {
                ui.label(egui::RichText::new(root.display().to_string()).small())
                    .on_hover_text(root.display().to_string());
                if ui.button("Odśwież materiały").clicked() {
                    lib.materials.refresh();
                    changed = true;
                }
            }
        });
        let import_button = ui
            .add_enabled(import_folder.is_some(), egui::Button::new("Import"))
            .on_hover_text(
                import_folder
                    .as_ref()
                    .map(|folder| folder.display().to_string())
                    .unwrap_or_default(),
            )
            .on_disabled_hover_text("Najpierw wskaż folder importowy w menu Materiały.");
        if import_button.clicked()
            && let Some(folder) = import_folder.as_ref()
        {
            let target = match scope {
                crate::Scope::Collection(id) => Some(id.as_str()),
                _ => None,
            };
            inbox.start(ui.ctx(), folder, lib, target);
        }
        changed
    }
    pub fn status(&mut self, ui: &mut egui::Ui, lib: &Library) {
        if let Some(e) = &lib.materials.error {
            ui.colored_label(egui::Color32::DARK_RED, e);
        }
        if let Some(message) = &self.message {
            let clear = ui
                .horizontal_wrapped(|ui| {
                    ui.label(message);
                    ui.small_button("Zamknij").clicked()
                })
                .inner;
            if clear {
                self.message = None;
            }
        }
    }

    pub fn open_item(&mut self, id: &str, lib: &Library) {
        let m = &lib.materials;
        self.choices.clear();
        self.message = None;
        if let Some(e) = m.problems.get(id) {
            self.message = Some(e.clone());
            return;
        }
        let Some(Number::Valid(n)) = m.numbers.get(id) else {
            self.message = Some("Opis nie ma numeru katalogowego.".into());
            return;
        };
        if m.root.is_none() {
            self.message = Some("Wskaż katalog materiałów.".into());
            return;
        }
        if let Some(err) = &m.error {
            self.message = Some(err.clone());
            return;
        }
        match m.files.get(n).map(Vec::as_slice).unwrap_or_default() {
            [] => self.message = Some(format!("Brak materiałów o numerze {n:04}.")),
            [only] => self.open(only),
            paths => self.choices = paths.to_vec(),
        }
    }

    pub fn item_links(&mut self, ui: &mut egui::Ui, id: &str, lib: &Library) {
        if let Some(reason) = lib.materials.problems.get(id) {
            ui.colored_label(egui::Color32::DARK_RED, reason);
        }
        if let Some(Number::Valid(n)) = lib.materials.numbers.get(id) {
            if let Some(paths) = lib.materials.files.get(n) {
                for path in paths {
                    if ui.link(filename(path)).clicked() {
                        self.open(path);
                    }
                }
            } else if lib.materials.root.is_some() {
                ui.label(format!("Brak materiałów o numerze {n:04}."));
            }
        }
    }

    pub fn form_open(&self) -> bool {
        !self.choices.is_empty()
    }
    pub fn chooser(&mut self, ui: &mut egui::Ui) {
        if self.choices.is_empty() {
            return;
        }
        let mut open = true;
        let mut selected = None;
        crate::catalog::form(ui, "Wybierz materiał", &mut open, |ui| {
            for path in &self.choices {
                if ui.link(filename(path)).clicked() {
                    selected = Some(path.clone());
                }
            }
        });
        if let Some(path) = selected {
            self.choices.clear();
            self.open(&path);
        }
        if !open {
            self.choices.clear();
        }
    }

    pub fn open(&mut self, original: &Path) {
        let path = if original.exists() {
            original.to_owned()
        } else {
            let dialog = rfd::FileDialog::new().set_title("Wskaż przeniesiony materiał");
            let replacement = if original.extension().is_none() {
                dialog.pick_folder()
            } else if is_pdf(original) {
                dialog.add_filter("PDF", &["pdf"]).pick_file()
            } else {
                dialog.pick_file()
            };
            let Some(replacement) = replacement else {
                return;
            };
            replacement
        };
        if path.is_file() && is_pdf(&path) {
            self.pdf = Some(path);
            return;
        }
        if let Err(e) = open_system(&path) {
            self.message = Some(format!("Nie można otworzyć {} ({e}).", path.display()));
        }
    }
}

pub fn filename(p: &Path) -> String {
    p.file_name()
        .unwrap_or(p.as_os_str())
        .to_string_lossy()
        .into_owned()
}
pub fn is_pdf(path: &Path) -> bool {
    path.extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("pdf"))
}

fn open_system(path: &Path) -> anyhow::Result<()> {
    use windows_sys::Win32::UI::{
        Shell::{OAIF_EXEC, OPENASINFO, SHOpenWithDialog, ShellExecuteW},
        WindowsAndMessaging::SW_SHOWNORMAL,
    };
    let filename: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let verb: Vec<u16> = "open".encode_utf16().chain([0]).collect();
    // Shell APIs receive the file as a separate UTF-16 argument. Both buffers
    // outlive the synchronous call; the system owns the launched application.
    let result = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            verb.as_ptr(),
            filename.as_ptr(),
            ptr::null(),
            ptr::null(),
            SW_SHOWNORMAL,
        )
    } as isize;
    if result == 31 {
        let options = OPENASINFO {
            pcszFile: filename.as_ptr(),
            pcszClass: ptr::null(),
            oaifInFlags: OAIF_EXEC,
        };
        let hr = unsafe { SHOpenWithDialog(ptr::null_mut(), &options) };
        anyhow::ensure!(
            hr >= 0 || hr as u32 == 0x800704c7,
            "Błąd wyboru aplikacji {hr:#x}"
        );
    } else {
        anyhow::ensure!(result > 32, "Błąd Windows {result}");
    }
    Ok(())
}
