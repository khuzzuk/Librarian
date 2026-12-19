use crate::{Browser, Library, Scope, load};
use eframe::egui;

impl Browser {
    pub(super) fn refresh_library_if_needed(&mut self, ctx: &egui::Context) {
        let reload = self.dirty
            || self
                .library
                .as_mut()
                .is_ok_and(|lib| lib.unfiled_changed(ctx).unwrap_or(false));
        if !reload {
            return;
        }

        let next = match &self.library {
            Ok(lib) => Library::open(&lib.path, self.mode == crate::AppMode::Demo)
                .map_err(|e| e.to_string()),
            Err(_) => load(self.mode),
        };
        if let (Ok(old), Ok(new), Some(id)) = (&self.library, &next, self.selection.active())
            && old.trash.contains_key(id) != new.trash.contains_key(id)
        {
            self.selection.clear();
        }
        if let (Ok(old), Ok(new)) = (&self.library, &next)
            && (old.materials.root != new.materials.root
                || old.materials.files != new.materials.files
                || old.materials.owners != new.materials.owners)
        {
            self.pdf_search.invalidate();
        }
        self.library = next;
        self.pdf_metadata = Default::default();
        self.search.invalidate();
        if let Ok(lib) = &self.library
            && let Some(id) = self.editor.created.take()
        {
            if matches!(
                self.scope,
                Scope::Problems | Scope::Duplicates | Scope::Trash
            ) {
                self.scope = Scope::Unfiled;
            }
            if self
                .search
                .matching_ids(lib)
                .is_some_and(|matches| !matches.contains(&id))
            {
                self.search.clear();
            }
            self.selection.restore(&id, &lib.chapters.links);
        }
        self.file_view.invalidate();
        self.duplicates.invalidate();
        self.editor.invalidate();
        self.tag_editor.invalidate();
        self.dirty = false;
    }

    pub(super) fn apply_import_navigation(&mut self) {
        if let Ok(lib) = &self.library
            && let Some((id, collection)) = self.inbox.imported.take()
        {
            self.scope = collection.map_or(Scope::Unfiled, Scope::Collection);
            self.search.clear();
            self.selection.restore(&id, &lib.chapters.links);
        }
        if let Ok(lib) = &self.library
            && let Some(id) = self.inbox.attached.take()
        {
            // Keep the current view when it already lists the description.
            if matches!(
                self.scope,
                Scope::Problems | Scope::Duplicates | Scope::Trash
            ) || !lib.rows(&self.scope).iter().any(|p| p.id == id)
            {
                self.scope = Scope::All;
            }
            self.search.clear();
            self.selection.restore(&id, &lib.chapters.links);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_import_selects_unfiled_record_when_library_becomes_available() -> anyhow::Result<()>
    {
        let dir = tempfile::tempdir()?;
        let layout = crate::settings::Layout::load(dir.path().join("settings.json"));
        let mut app = Browser::new(Err("Biblioteka niedostępna".into()), true, layout)?;
        app.inbox.imported = Some(("C".into(), None));
        app.apply_import_navigation();
        assert!(app.inbox.imported.is_some());
        assert!(app.selection.active().is_none());

        app.library = Ok(Library::open(&dir.path().join("demo.db"), true)?);
        app.apply_import_navigation();
        assert!(app.scope == Scope::Unfiled);
        assert_eq!(app.selection.active(), Some("C"));
        assert_eq!(app.selection.keys(), ["C"]);
        assert!(app.inbox.imported.is_none());
        Ok(())
    }
}
