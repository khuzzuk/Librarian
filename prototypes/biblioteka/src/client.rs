use crate::{
    Library,
    drive::{
        auth::{Account, Authorization, Desktop},
        bibliography::{FullBibliography, Publication},
    },
    library::ClientFile,
};
use anyhow::{Context, Result, bail, ensure};
use eframe::egui;
use reqwest::blocking::Client;
use rusqlite::{Connection, TransactionBehavior, params};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    thread::JoinHandle,
    time::{Duration, Instant},
};

const FOLDER: &str = "application/vnd.google-apps.folder";
const FILES_URL: &str = "https://www.googleapis.com/drive/v3/files";

pub(crate) type VisibleFields = BTreeMap<String, BTreeSet<String>>;

#[derive(Default)]
struct DownloadProgress {
    stage: String,
    received: u64,
    total: Option<u64>,
}

impl DownloadProgress {
    fn percent(&self) -> Option<u8> {
        let total = self.total.filter(|&t| t > 0)?;
        Some(((self.received.min(total) * 100) / total) as u8)
    }

    fn summary(&self) -> String {
        if let Some(pct) = self.percent() {
            format!("{} ({pct}%)", self.stage)
        } else if self.received > 0 {
            format!("{} ({} KB)", self.stage, self.received / 1024)
        } else {
            self.stage.clone()
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DriveItem {
    id: String,
    mime_type: String,
    sha256_checksum: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DrivePage {
    #[serde(default)]
    files: Vec<DriveItem>,
    next_page_token: Option<String>,
}

/// Strictly read-only Google Drive reader: performs HTTP GET requests only.
struct DriveReader {
    files_url: String,
    http: Client,
    account: Option<Account>,
    token: String,
    expires: Instant,
}

impl DriveReader {
    fn connect(account: Account) -> Result<Self> {
        let http = crate::drive::http()?;
        let (token, expires) = account.access(&http)?;
        Ok(Self {
            files_url: FILES_URL.into(),
            http,
            account: Some(account),
            token,
            expires,
        })
    }

    #[cfg(test)]
    fn with_url(files_url: String, token: String) -> Result<Self> {
        Ok(Self {
            files_url,
            http: Client::builder()
                .no_proxy()
                .redirect(reqwest::redirect::Policy::none())
                .timeout(Duration::from_secs(10))
                .build()?,
            account: None,
            token,
            expires: Instant::now() + Duration::from_secs(3600),
        })
    }

    fn get(&mut self, url: &str, query: &[(&str, &str)]) -> Result<reqwest::blocking::Response> {
        if self.expires <= Instant::now()
            && let Some(account) = &self.account
        {
            (self.token, self.expires) = account.access(&self.http)?;
        }
        let mut req = self.http.get(url);
        if !query.is_empty() {
            req = req.query(query);
        }
        crate::drive::google_response(
            req.bearer_auth(&self.token)
                .send()
                .map_err(|e| e.without_url())?,
        )
    }

    fn find_child(&mut self, parent: &str, name: &str, folder: bool) -> Result<DriveItem> {
        let q = format!(
            "'{}' in parents and trashed = false and name = '{}'",
            parent.replace('\\', "\\\\").replace('\'', "\\'"),
            name.replace('\\', "\\\\").replace('\'', "\\'")
        );
        let mut page_token: Option<String> = None;
        let mut found: Option<DriveItem> = None;
        loop {
            let mut query = vec![
                ("q", q.as_str()),
                ("fields", "nextPageToken,files(id,mimeType,sha256Checksum)"),
                ("pageSize", "100"),
                ("spaces", "drive"),
            ];
            let token_owned = page_token.clone();
            if let Some(t) = token_owned.as_deref() {
                query.push(("pageToken", t));
            }
            let url = self.files_url.clone();
            let page: DrivePage = self.get(&url, &query)?.json()?;
            for item in page.files {
                let is_folder = item.mime_type == FOLDER;
                if found.is_some() || folder != is_folder {
                    bail!("Konflikt plików na Dysku Google: {name}");
                }
                found = Some(item);
            }
            page_token = page.next_page_token;
            if page_token.is_none() {
                break;
            }
        }
        found.with_context(|| {
            format!(
                "Nie znaleziono {name}. Sprawdź konto i wykonaj synchronizację w pełnym Librarian."
            )
        })
    }

    fn download_media(
        &mut self,
        id: &str,
        output: &mut dyn Write,
        progress: Option<&Mutex<DownloadProgress>>,
    ) -> Result<()> {
        let url = format!("{}/{id}", self.files_url);
        let mut response = self.get(&url, &[("alt", "media")])?;
        let expected_len = response.content_length();
        if let Some(p) = progress {
            let mut guard = p.lock().unwrap();
            guard.received = 0;
            guard.total = expected_len;
        }
        let mut buf = [0u8; 64 * 1024];
        let mut received = 0u64;
        loop {
            let n = response.read(&mut buf)?;
            if n == 0 {
                break;
            }
            output.write_all(&buf[..n])?;
            received += n as u64;
            if let Some(p) = progress {
                p.lock().unwrap().received = received;
            }
        }
        if let Some(total) = expected_len {
            ensure!(
                received == total,
                "Pobrano niepełny plik ({received} z {total} B). Spróbuj ponownie."
            );
        }
        Ok(())
    }

    fn fetch_bibliography(
        &mut self,
        db_path: &Path,
        progress: &Mutex<DownloadProgress>,
    ) -> Result<Option<VisibleFields>> {
        progress.lock().unwrap().stage = "Otwieranie folderu Librarian…".into();
        let folder = self.find_child("root", "Librarian", true)?;
        progress.lock().unwrap().stage = "Wyszukiwanie bibliografia.json…".into();
        let index = self.find_child(&folder.id, "bibliografia.json", false)?;
        progress.lock().unwrap().stage = "Pobieranie bibliografia.json…".into();
        let mut bytes = Vec::new();
        self.download_media(&index.id, &mut bytes, Some(progress))?;
        progress.lock().unwrap().stage = "Zapisywanie lokalnej kopii…".into();
        import_bibliography(db_path, &bytes)
    }

    fn fetch_attachment(
        &mut self,
        cache_dir: &Path,
        rel_path: &str,
        expected_sha256: &str,
        progress: &Mutex<DownloadProgress>,
    ) -> Result<PathBuf> {
        let parts = validate_relative_path(rel_path)?;
        if let Some(cached) = cached_path(cache_dir, rel_path, expected_sha256) {
            return Ok(cached);
        }
        progress.lock().unwrap().stage = format!("Wyszukiwanie {}…", display_name(rel_path));
        let librarian = self.find_child("root", "Librarian", true)?;
        let mut parent = self.find_child(&librarian.id, "Katalog", true)?.id;
        let mut target_checksum = expected_sha256.trim().to_owned();
        for (i, part) in parts.iter().enumerate() {
            let is_folder = i + 1 < parts.len();
            let item = self.find_child(&parent, part, is_folder)?;
            parent = item.id;
            if !is_folder && target_checksum.is_empty() {
                target_checksum = item.sha256_checksum.unwrap_or_default();
            }
        }
        progress.lock().unwrap().stage = format!("Pobieranie {}…", display_name(rel_path));
        store_verified(cache_dir, rel_path, &target_checksum, |writer| {
            self.download_media(&parent, writer, Some(progress))
        })
    }
}

pub(crate) fn validate_relative_path(rel_path: &str) -> Result<Vec<&str>> {
    ensure!(
        !rel_path.is_empty() && !rel_path.contains('\\') && !rel_path.contains(':'),
        "Niepoprawna ścieżka pliku."
    );
    let parts: Vec<_> = rel_path.split('/').collect();
    ensure!(
        !parts.is_empty()
            && parts
                .iter()
                .all(|p| !p.is_empty() && *p != "." && *p != ".."),
        "Niepoprawna ścieżka pliku."
    );
    Ok(parts)
}

fn display_name(rel_path: &str) -> &str {
    rel_path.rsplit('/').next().unwrap_or(rel_path)
}

fn is_valid_sha256(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

pub(crate) fn cache_destination(cache_dir: &Path, rel_path: &str, sha256: &str) -> PathBuf {
    let hash = sha256.to_ascii_lowercase();
    if crate::material_view::is_pdf(Path::new(rel_path)) {
        return cache_dir.join(format!("{hash}.pdf"));
    }
    let name = display_name(rel_path).to_ascii_lowercase();
    let suffix = name
        .rsplit_once('.')
        .map(|(_, ext)| ext)
        .filter(|ext| {
            (1..=16).contains(&ext.len()) && ext.bytes().all(|b| b.is_ascii_alphanumeric())
        })
        .map(|ext| format!(".{ext}"))
        .unwrap_or_else(|| ".bin".into());
    cache_dir
        .join("attachments")
        .join(format!("{hash}{suffix}"))
}

pub(crate) fn cached_path(cache_dir: &Path, rel_path: &str, sha256: &str) -> Option<PathBuf> {
    if !is_valid_sha256(sha256) {
        return None;
    }
    let path = cache_destination(cache_dir, rel_path, sha256);
    path.is_file().then_some(path)
}

struct HashingWriter<'a, W: Write> {
    inner: &'a mut W,
    digest: Sha256,
}

impl<W: Write> Write for HashingWriter<'_, W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let n = self.inner.write(buf)?;
        self.digest.update(&buf[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

fn store_verified(
    cache_dir: &Path,
    rel_path: &str,
    expected_sha256: &str,
    writer_fn: impl FnOnce(&mut dyn Write) -> Result<()>,
) -> Result<PathBuf> {
    validate_relative_path(rel_path)?;
    std::fs::create_dir_all(cache_dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(cache_dir)?;
    let hash = {
        let mut hashing = HashingWriter {
            inner: tmp.as_file_mut(),
            digest: Sha256::new(),
        };
        writer_fn(&mut hashing)?;
        hashing.flush()?;
        format!("{:x}", hashing.digest.finalize())
    };
    if !expected_sha256.is_empty() {
        ensure!(
            hash.eq_ignore_ascii_case(expected_sha256),
            "Plik na Dysku ma inną sumę niż w bibliografii. Zsynchronizuj materiały w pełnym Librarian i odśwież bibliotekę."
        );
    }
    tmp.as_file().sync_all()?;
    let dest = cache_destination(cache_dir, rel_path, &hash);
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    tmp.persist(&dest)
        .map_err(|e| anyhow::Error::new(e.error).context("Nie można zapisać pliku w cache."))?;
    Ok(dest)
}

fn insert_publication(tx: &rusqlite::Transaction, p: &Publication, active: bool) -> Result<()> {
    tx.execute(
        "INSERT INTO publication(id,title,year,kind,added) VALUES(?,?,?,?,?)",
        params![p.id, p.title, p.year, p.kind, p.added],
    )?;
    if let Some(zotero) = &p.zotero {
        tx.execute(
            "INSERT INTO zotero_record(id,body) VALUES(?,?)",
            params![p.id, zotero.to_string()],
        )?;
    }
    for col in &p.collections {
        tx.execute(
            "INSERT OR IGNORE INTO membership(publication,collection) VALUES(?,?)",
            params![p.id, col],
        )?;
    }
    for (pos, (label, value)) in p.fields.iter().enumerate() {
        tx.execute(
            "INSERT INTO detail(publication,position,label,value) VALUES(?,?,?,?)",
            params![p.id, i64::try_from(pos)?, label, value],
        )?;
    }
    if active {
        if !p.files.is_empty() {
            for (rel_path, sha256) in &p.files {
                tx.execute(
                    "INSERT OR REPLACE INTO client_file(publication,rel_path,sha256) VALUES(?,?,?)",
                    params![p.id, rel_path, sha256],
                )?;
            }
        } else {
            for pdf in &p.pdfs {
                tx.execute(
                    "INSERT OR REPLACE INTO client_file(publication,rel_path,sha256) VALUES(?,?,?)",
                    params![p.id, pdf, ""],
                )?;
            }
        }
    }
    Ok(())
}

pub(crate) fn import_bibliography(db_path: &Path, bytes: &[u8]) -> Result<Option<VisibleFields>> {
    let state: FullBibliography =
        serde_json::from_slice(bytes).context("Niepoprawny format pliku bibliografia.json.")?;
    ensure!(
        state.version == 1,
        "Nieobsługiwana wersja bibliografii: {}.",
        state.version
    );
    let data_dir = db_path.parent().context("Brak katalogu danych.")?;
    std::fs::create_dir_all(data_dir)?;
    // Ensure schema v1..13 exists on db_path before importing.
    let _ = Library::open(db_path, false)?;
    let mut db = Connection::open(db_path)?;
    db.execute_batch(
        "PRAGMA foreign_keys=ON;
        CREATE TABLE IF NOT EXISTS client_file(
            publication TEXT NOT NULL REFERENCES publication(id) ON DELETE CASCADE,
            rel_path TEXT NOT NULL,
            sha256 TEXT NOT NULL,
            PRIMARY KEY(publication, rel_path)
        );
        CREATE TABLE IF NOT EXISTS client_meta(
            id INTEGER PRIMARY KEY CHECK(id=1),
            updated_at TEXT NOT NULL
        );",
    )?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute_batch(
        "PRAGMA defer_foreign_keys=ON;
        DELETE FROM client_file;
        DELETE FROM book_text;
        DELETE FROM membership;
        DELETE FROM detail;
        DELETE FROM zotero_record;
        DELETE FROM trash;
        DELETE FROM history;
        DELETE FROM shared_material_pair;
        DELETE FROM distinct_pair;
        DELETE FROM distinct_tag;
        DELETE FROM reserved_number;
        DELETE FROM tag_color;
        DELETE FROM tag_node;
        DELETE FROM publication;
        DELETE FROM collection;
        DELETE FROM column_order;
        DELETE FROM column_visibility;",
    )?;
    for col in &state.collections {
        tx.execute(
            "INSERT INTO collection(id,name,parent) VALUES(?,?,?)",
            params![col.id, col.name, col.parent],
        )?;
    }
    let mut book_links = Vec::new();
    for p in &state.publications {
        insert_publication(&tx, p, true)?;
        if let Some(link) = &p.book {
            book_links.push((p.id.as_str(), link.id.as_str(), link.role.as_str()));
        }
    }
    for trashed in &state.trash {
        insert_publication(&tx, &trashed.publication, false)?;
        tx.execute(
            "INSERT INTO trash(item,reason) VALUES(?,?)",
            params![trashed.publication.id, trashed.reason],
        )?;
        if let Some(link) = &trashed.publication.book {
            book_links.push((
                trashed.publication.id.as_str(),
                link.id.as_str(),
                link.role.as_str(),
            ));
        }
    }
    for (text_id, book_id, role) in book_links {
        if matches!(role, "chapter" | "historical") && text_id != book_id {
            tx.execute(
                "INSERT OR IGNORE INTO book_text(text_id,book_id,role) VALUES(?,?,?)",
                params![text_id, book_id, role],
            )?;
        }
    }
    for node in &state.tag_tree {
        tx.execute(
            "INSERT OR REPLACE INTO tag_node(name,parent) VALUES(?,?)",
            params![node.name, node.parent],
        )?;
    }
    for (name, color) in &state.tag_colors {
        tx.execute(
            "INSERT OR REPLACE INTO tag_color(name,color) VALUES(?,?)",
            params![name, i64::try_from(*color)?],
        )?;
    }
    for (position, name) in state.columns.order.iter().enumerate() {
        tx.execute(
            "INSERT OR REPLACE INTO column_order(name,position) VALUES(?,?)",
            params![name, i64::try_from(position)?],
        )?;
    }
    for (name, visible) in &state.columns.visibility {
        tx.execute(
            "INSERT OR REPLACE INTO column_visibility(name,visible) VALUES(?,?)",
            params![name, visible],
        )?;
    }
    for (a, b) in &state.distinct_pairs {
        tx.execute(
            "INSERT OR IGNORE INTO distinct_pair(a,b) VALUES(?,?)",
            params![a, b],
        )?;
    }
    for pair in &state.shared_material_pairs {
        tx.execute(
            "INSERT OR IGNORE INTO distinct_pair(a,b) VALUES(?,?)",
            params![pair.a, pair.b],
        )?;
        tx.execute(
            "INSERT OR IGNORE INTO shared_material_pair(number,a,b) VALUES(?,?,?)",
            params![pair.number, pair.a, pair.b],
        )?;
    }
    for (a, b) in &state.distinct_tags {
        tx.execute(
            "INSERT OR IGNORE INTO distinct_tag(a,b) VALUES(?,?)",
            params![a, b],
        )?;
    }
    for number in &state.reserved_numbers {
        tx.execute(
            "INSERT OR IGNORE INTO reserved_number(number) VALUES(?)",
            params![number],
        )?;
    }
    for (item, versions) in &state.history {
        for version in versions {
            tx.execute(
                "INSERT INTO history(item,data) VALUES(?,?)",
                params![item, version.to_string()],
            )?;
        }
    }
    tx.execute(
        "INSERT INTO client_meta(id,updated_at) VALUES(1, strftime('%Y-%m-%d %H:%M','now','localtime'))
         ON CONFLICT(id) DO UPDATE SET updated_at=excluded.updated_at",
        [],
    )?;
    tx.commit()?;

    // Persist the raw bibliografia.json copy atomically alongside klient.sqlite3.
    let mut file = tempfile::NamedTempFile::new_in(data_dir)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    file.persist(data_dir.join("bibliografia.json"))
        .map_err(|e| anyhow::Error::new(e.error).context("Nie można zapisać bibliografia.json."))?;

    Ok(state.visible_fields)
}

enum PendingAction {
    RefreshIndex,
    DownloadFile(ClientFile),
}

pub struct ClientView {
    db_path: PathBuf,
    cache_dir: PathBuf,
    missing: Option<PathBuf>,
    notice: Option<String>,
    needs_login: bool,
    authorization: Option<(Authorization, PendingAction)>,
    index_job: Option<JoinHandle<Result<Option<VisibleFields>>>>,
    file_job: Option<(String, JoinHandle<Result<PathBuf>>)>,
    progress: Arc<Mutex<DownloadProgress>>,
    status: String,
    choices: Vec<ClientFile>,
    pub refreshed: bool,
    pub refreshed_visible_fields: Option<VisibleFields>,
    pub opened_file: Option<PathBuf>,
}

impl ClientView {
    pub fn new(db_path: PathBuf) -> Self {
        let cache_dir = db_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("ClientCache");
        let last_updated = Connection::open(&db_path).ok().and_then(|db| {
            db.query_row("SELECT updated_at FROM client_meta WHERE id=1", [], |r| {
                r.get::<_, String>(0)
            })
            .ok()
        });
        let status = match last_updated {
            Some(ts) => format!("Ostatnie odświeżenie: {ts}"),
            None => "Kliknij „Odśwież z Google Drive”, aby pobrać bibliotekę.".into(),
        };
        Self {
            db_path,
            cache_dir,
            missing: None,
            notice: None,
            needs_login: false,
            authorization: None,
            index_job: None,
            file_job: None,
            progress: Arc::default(),
            status,
            choices: Vec::new(),
            refreshed: false,
            refreshed_visible_fields: None,
            opened_file: None,
        }
    }

    pub fn busy(&self) -> bool {
        self.authorization.is_some() || self.index_job.is_some() || self.file_job.is_some()
    }

    pub fn form_open(&self) -> bool {
        !self.choices.is_empty()
    }

    pub fn start_refresh(&mut self, ctx: &egui::Context) {
        self.begin(ctx, PendingAction::RefreshIndex);
    }

    fn begin(&mut self, ctx: &egui::Context, action: PendingAction) {
        if self.busy() {
            return;
        }
        self.notice = None;
        self.missing = None;
        if let PendingAction::DownloadFile(file) = &action
            && let Some(cached) = cached_path(&self.cache_dir, &file.rel_path, &file.sha256)
        {
            self.opened_file = Some(cached);
            return;
        }
        let path = match crate::ai::install_dir() {
            Ok(dir) => dir.join("Runtime/google-drive-client.json"),
            Err(e) => {
                self.notice = Some(format!("{e:#}"));
                return;
            }
        };
        match path.try_exists() {
            Ok(false) => {
                self.missing = Some(path);
                return;
            }
            Err(e) => {
                self.notice = Some(format!("{e:#}"));
                return;
            }
            Ok(true) => {}
        }
        let desktop = match Desktop::from_file(&path) {
            Ok(d) => d,
            Err(e) => {
                self.notice = Some(format!("{e:#}"));
                return;
            }
        };
        if !self.needs_login
            && let Ok(account) = Account::load()
            && account.matches(&desktop)
        {
            self.launch(account, action);
        } else {
            match Authorization::start(desktop, ctx) {
                Ok(auth) => {
                    self.authorization = Some((auth, action));
                    self.status = "Dokończ logowanie w przeglądarce…".into();
                }
                Err(e) => self.notice = Some(format!("{e:#}")),
            }
        }
        ctx.request_repaint();
    }

    fn launch(&mut self, account: Account, action: PendingAction) {
        self.progress = Arc::default();
        let progress = Arc::clone(&self.progress);
        match action {
            PendingAction::RefreshIndex => {
                let db_path = self.db_path.clone();
                self.status = "Pobieranie bibliografii z Google Drive…".into();
                self.index_job = Some(std::thread::spawn(move || {
                    let mut reader = DriveReader::connect(account)?;
                    reader.fetch_bibliography(&db_path, &progress)
                }));
            }
            PendingAction::DownloadFile(file) => {
                let cache_dir = self.cache_dir.clone();
                let rel = file.rel_path.clone();
                self.status = format!("Pobieranie {}…", display_name(&rel));
                self.file_job = Some((
                    rel.clone(),
                    std::thread::spawn(move || {
                        let mut reader = DriveReader::connect(account)?;
                        reader.fetch_attachment(&cache_dir, &rel, &file.sha256, &progress)
                    }),
                ));
            }
        }
    }

    pub fn tick(&mut self, ctx: &egui::Context) {
        if let Some((auth, _)) = &self.authorization
            && auth.job.as_ref().unwrap().is_finished()
        {
            let (mut auth, action) = self.authorization.take().unwrap();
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
                Ok(account) => {
                    self.needs_login = false;
                    self.launch(account, action);
                }
                Err(e) => {
                    self.status = format!("{e:#}");
                    self.notice = Some(self.status.clone());
                }
            }
        }
        if self.index_job.as_ref().is_some_and(|j| j.is_finished()) {
            match self
                .index_job
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| Err(anyhow::anyhow!("Przerwano pobieranie.")))
            {
                Ok(visible_fields) => {
                    self.refreshed = true;
                    self.refreshed_visible_fields = visible_fields;
                    self.status = "Pobrano aktualną bibliografię z Google Drive.".into();
                }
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
        if self.file_job.as_ref().is_some_and(|(_, j)| j.is_finished()) {
            let (rel, job) = self.file_job.take().unwrap();
            match job
                .join()
                .unwrap_or_else(|_| Err(anyhow::anyhow!("Przerwano pobieranie pliku.")))
            {
                Ok(path) => {
                    self.status = format!("Pobrano {}.", display_name(&rel));
                    self.opened_file = Some(path);
                }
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
        if self.busy() {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
    }

    pub fn toolbar(&mut self, ui: &mut egui::Ui) {
        let busy = self.busy();
        if ui
            .add_enabled(
                !busy,
                crate::catalog::confirm_button("Odśwież z Google Drive"),
            )
            .on_hover_text("Pobierz aktualny indeks bibliografii z Google Drive (tylko odczyt)")
            .clicked()
        {
            self.start_refresh(ui.ctx());
        }
        if busy {
            let summary = self.progress.lock().unwrap().summary();
            ui.spinner();
            ui.label(if summary.is_empty() {
                self.status.as_str()
            } else {
                summary.as_str()
            });
        } else {
            ui.label(
                egui::RichText::new("Tryb klienta (tylko odczyt)").color(crate::catalog::MUTED),
            )
            .on_hover_text(&self.status);
        }
        self.dialogs(ui.ctx());
    }

    pub fn open_item(&mut self, ctx: &egui::Context, id: &str, lib: &Library) {
        self.choices.clear();
        let files = lib
            .client_files
            .get(id)
            .map(Vec::as_slice)
            .unwrap_or_default();
        match files {
            [] => self.notice = Some("Ta publikacja nie ma załączników na Google Drive.".into()),
            [only] => self.begin(ctx, PendingAction::DownloadFile(only.clone())),
            many => self.choices = many.to_vec(),
        }
    }

    pub fn chooser(&mut self, ui: &mut egui::Ui) {
        if self.choices.is_empty() {
            return;
        }
        let mut open = true;
        let mut picked = None;
        let choices = self.choices.clone();
        crate::catalog::form(ui, "Wybierz materiał", &mut open, |ui| {
            for file in &choices {
                let cached = cached_path(&self.cache_dir, &file.rel_path, &file.sha256).is_some();
                let action_label = if cached {
                    if crate::material_view::is_pdf(Path::new(&file.rel_path)) {
                        "Otwórz PDF"
                    } else {
                        "Otwórz plik"
                    }
                } else {
                    "Pobierz"
                };
                ui.horizontal_wrapped(|ui| {
                    ui.label(display_name(&file.rel_path));
                    if ui.small_button(action_label).clicked() {
                        picked = Some(file.clone());
                    }
                });
            }
        });
        if let Some(file) = picked {
            self.choices.clear();
            self.begin(ui.ctx(), PendingAction::DownloadFile(file));
        } else if !open {
            self.choices.clear();
        }
    }

    pub fn item_links(&mut self, ui: &mut egui::Ui, id: &str, lib: &Library) {
        let files = lib
            .client_files
            .get(id)
            .map(Vec::as_slice)
            .unwrap_or_default();
        if files.is_empty() {
            return;
        }
        ui.strong("Materiały (Google Drive)");
        let busy = self.busy();
        let active_rel = self.file_job.as_ref().map(|(rel, _)| rel.clone());
        let mut download_file = None;
        for file in files {
            let name = display_name(&file.rel_path);
            let is_pdf = crate::material_view::is_pdf(Path::new(&file.rel_path));
            let cached = cached_path(&self.cache_dir, &file.rel_path, &file.sha256);
            ui.horizontal_wrapped(|ui| {
                ui.label(name);
                if active_rel.as_deref() == Some(file.rel_path.as_str()) {
                    ui.spinner();
                    ui.small(self.progress.lock().unwrap().summary());
                } else if let Some(local) = cached {
                    let label = if is_pdf {
                        "Otwórz PDF"
                    } else {
                        "Otwórz plik"
                    };
                    if ui.small_button(label).clicked() {
                        self.opened_file = Some(local);
                    }
                } else {
                    let label = if is_pdf {
                        "Pobierz PDF"
                    } else {
                        "Pobierz plik"
                    };
                    if ui
                        .add_enabled(!busy, egui::Button::new(label).small())
                        .clicked()
                    {
                        download_file = Some(file.clone());
                    }
                }
            });
        }
        if let Some(file) = download_file {
            self.begin(ui.ctx(), PendingAction::DownloadFile(file));
        }
        ui.separator();
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        if let Some(path) = &self.missing
            && !crate::drive::missing_client_dialog(ctx, path)
        {
            self.missing = None;
        }
        if let Some(message) = &self.notice {
            let mut open = true;
            egui::Window::new("Klient Google Drive")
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader},
        net::TcpListener,
    };

    #[test]
    fn full_state_round_trips_into_client_sqlite_and_preserves_reader_places() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let source_db = dir.path().join("biblioteka.sqlite3");
        let mut src = Library::open(&source_db, true)?;
        src.set_visible(2, false)?;
        src.move_column(1, 0, false)?;
        let root = dir.path().join("Katalog");
        std::fs::create_dir(&root)?;
        std::fs::write(root.join("0042.pdf"), b"%PDF-1.4\n%%EOF\n")?;
        src.materials.configure(&source_db, &root)?;
        let db = Connection::open(&source_db)?;
        db.execute("UPDATE zotero_record SET body=json_set(body,'$.data.archiveLocation','0042') WHERE id='A'", [])?;
        db.execute("INSERT INTO tag_node VALUES('Historia', NULL)", [])?;
        db.execute("INSERT INTO tag_node VALUES('Rzym', 'Historia')", [])?;
        db.execute("INSERT INTO tag_color VALUES('Rzym', 4)", [])?;
        db.execute(
            "INSERT OR REPLACE INTO book_text VALUES('B','A','chapter')",
            [],
        )?;
        db.execute("INSERT INTO trash VALUES('C','usunięto lokalnie')", [])?;
        db.execute(
            "INSERT INTO history(item,data) VALUES('A',?)",
            [r#"{"key":"A","title":"Wersja 1"}"#],
        )?;
        let mut settings = crate::settings::Layout::load(dir.path().join("settings.json"));
        settings
            .value
            .visible_fields
            .get_mut("book")
            .unwrap()
            .insert("PMID".into());
        settings.save();

        let bytes = crate::drive::bibliography::export(&source_db, Some(&root), |p| {
            let content = std::fs::read(p)?;
            Ok(format!("{:x}", Sha256::digest(content)))
        })?;

        let client_dir = tempfile::tempdir()?;
        let client_db = client_dir.path().join("klient.sqlite3");
        let _ = Library::open(&client_db, false)?;
        Connection::open(&client_db)?.execute(
            "INSERT INTO reader_place(path,page,offset) VALUES('cached.pdf', 7, 42.5)",
            [],
        )?;

        let visible = import_bibliography(&client_db, &bytes)?;
        assert!(visible.unwrap().get("book").unwrap().contains("PMID"));
        assert!(client_dir.path().join("bibliografia.json").is_file());

        let loaded = Library::open(&client_db, false)?;
        assert_eq!(loaded.publications.len(), 3);
        assert!(loaded.trash.contains_key("C"));
        assert_eq!(loaded.rows(&crate::Scope::All).len(), 2);
        assert_eq!(loaded.tag_colors.get("Rzym"), Some(&4));
        assert_eq!(loaded.tag_tree.path("Rzym"), vec!["Historia", "Rzym"]);
        assert_eq!(
            loaded.chapters.links.get("B"),
            Some(&("A".into(), "chapter".into()))
        );
        assert!(!loaded.visible[2]);
        assert_eq!(loaded.column_order[0], 1);
        assert_eq!(loaded.client_files["A"].len(), 1);
        assert_eq!(loaded.client_files["A"][0].rel_path, "0042.pdf");
        let (page, offset): (i64, f32) = Connection::open(&client_db)?.query_row(
            "SELECT page,offset FROM reader_place WHERE path='cached.pdf'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        assert_eq!((page, offset), (7, 42.5));
        Ok(())
    }

    #[test]
    fn rejects_invalid_version_and_preserves_existing_client_copy() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let client_db = dir.path().join("klient.sqlite3");
        let valid = r#"{"version":1,"publications":[{"id":"X","title":"Zachowany","year":"2026","kind":"Książka","added":"2026-01-01","zotero":null,"collections":[],"book":null,"fields":[],"pdfs":[],"files":{}}],"collections":[]}"#.as_bytes();
        import_bibliography(&client_db, valid)?;
        let bad = br#"{"version":2,"publications":[],"collections":[]}"#;
        assert!(import_bibliography(&client_db, bad).is_err());
        let lib = Library::open(&client_db, false)?;
        assert_eq!(lib.publications.len(), 1);
        assert_eq!(lib.publications[0].title, "Zachowany");
        Ok(())
    }

    #[test]
    fn downloads_only_with_get_verifies_sha256_and_uses_local_cache() -> Result<()> {
        let pdf_bytes = b"%PDF-1.4\nhello client\n%%EOF\n".to_vec();
        let pdf_hash = format!("{:x}", Sha256::digest(&pdf_bytes));
        let txt_bytes = b"notatki czytelnika".to_vec();
        let txt_hash = format!("{:x}", Sha256::digest(&txt_bytes));
        let index_json = serde_json::json!({
            "version": 1,
            "collections": [],
            "publications": [{
                "id": "P1",
                "title": "Publikacja z Drive",
                "year": "2026",
                "kind": "Książka",
                "added": "2026-12-19",
                "zotero": null,
                "collections": [],
                "book": null,
                "fields": [],
                "pdfs": ["0001/tekst.pdf"],
                "files": {
                    "0001/tekst.pdf": pdf_hash,
                    "0001/notatki.txt": txt_hash
                }
            }]
        })
        .to_string();

        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let base = format!("http://{}/files", listener.local_addr()?);
        let pdf_clone = pdf_bytes.clone();
        let txt_clone = txt_bytes.clone();
        let pdf_hash_srv = pdf_hash.clone();
        let txt_hash_srv = txt_hash.clone();
        let server = std::thread::spawn(move || -> Result<Vec<String>> {
            let mut methods = Vec::new();
            // 1. find Librarian, 2. find bibliografia.json, 3. media bibliografia.json
            // 4. find Librarian, 5. find Katalog, 6. find 0001, 7. find tekst.pdf, 8. media tekst.pdf
            // 9. find Librarian, 10. find Katalog, 11. find 0001, 12. find notatki.txt, 13. media notatki.txt
            let responses: Vec<(&str, Vec<u8>)> = vec![
                ("application/json", format!(r#"{{"files":[{{"id":"lib-id","mimeType":"{FOLDER}"}}]}}"#).into_bytes()),
                ("application/json", r#"{"files":[{"id":"idx-id","mimeType":"application/json"}]}"#.as_bytes().to_vec()),
                ("application/json", index_json.into_bytes()),
                ("application/json", format!(r#"{{"files":[{{"id":"lib-id","mimeType":"{FOLDER}"}}]}}"#).into_bytes()),
                ("application/json", format!(r#"{{"files":[{{"id":"kat-id","mimeType":"{FOLDER}"}}]}}"#).into_bytes()),
                ("application/json", format!(r#"{{"files":[{{"id":"dir-id","mimeType":"{FOLDER}"}}]}}"#).into_bytes()),
                ("application/json", format!(r#"{{"files":[{{"id":"pdf-id","mimeType":"application/pdf","sha256Checksum":"{pdf_hash_srv}"}}]}}"#).into_bytes()),
                ("application/pdf", pdf_clone),
                ("application/json", format!(r#"{{"files":[{{"id":"lib-id","mimeType":"{FOLDER}"}}]}}"#).into_bytes()),
                ("application/json", format!(r#"{{"files":[{{"id":"kat-id","mimeType":"{FOLDER}"}}]}}"#).into_bytes()),
                ("application/json", format!(r#"{{"files":[{{"id":"dir-id","mimeType":"{FOLDER}"}}]}}"#).into_bytes()),
                ("application/json", format!(r#"{{"files":[{{"id":"txt-id","mimeType":"text/plain","sha256Checksum":"{txt_hash_srv}"}}]}}"#).into_bytes()),
                ("text/plain", txt_clone),
            ];
            for (content_type, body) in responses {
                let (mut socket, _) = listener.accept()?;
                let mut reader = BufReader::new(&socket);
                let mut line = String::new();
                reader.read_line(&mut line)?;
                let method = line.split_whitespace().next().unwrap_or("").to_owned();
                ensure!(method == "GET", "Niedozwolona metoda HTTP: {method}");
                methods.push(method);
                loop {
                    line.clear();
                    if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
                        break;
                    }
                }
                write!(
                    socket,
                    "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                )?;
                socket.write_all(&body)?;
            }
            Ok(methods)
        });

        let dir = tempfile::tempdir()?;
        let db_path = dir.path().join("klient.sqlite3");
        let cache_dir = dir.path().join("ClientCache");
        let progress = Mutex::new(DownloadProgress::default());
        let mut reader = DriveReader::with_url(base, "test-token".into())?;

        reader.fetch_bibliography(&db_path, &progress)?;
        let lib = Library::open(&db_path, false)?;
        assert_eq!(lib.publications.len(), 1);
        assert_eq!(lib.client_files["P1"].len(), 2);

        let pdf_cached =
            reader.fetch_attachment(&cache_dir, "0001/tekst.pdf", &pdf_hash, &progress)?;
        assert_eq!(pdf_cached, cache_dir.join(format!("{pdf_hash}.pdf")));
        assert_eq!(std::fs::read(&pdf_cached)?, pdf_bytes);

        // Second request hits local cache with ZERO network calls!
        let pdf_again =
            reader.fetch_attachment(&cache_dir, "0001/tekst.pdf", &pdf_hash, &progress)?;
        assert_eq!(pdf_again, pdf_cached);

        let txt_cached =
            reader.fetch_attachment(&cache_dir, "0001/notatki.txt", &txt_hash, &progress)?;
        assert_eq!(
            txt_cached,
            cache_dir
                .join("attachments")
                .join(format!("{txt_hash}.txt"))
        );
        assert_eq!(std::fs::read(&txt_cached)?, txt_bytes);

        let methods = server.join().unwrap()?;
        assert_eq!(methods.len(), 13);
        assert!(methods.iter().all(|m| m == "GET"));
        Ok(())
    }

    #[test]
    fn rejects_checksum_mismatch_and_path_traversal() -> Result<()> {
        let dir = tempfile::tempdir()?;
        assert!(validate_relative_path("../tajne.pdf").is_err());
        assert!(validate_relative_path("0001\\plik.pdf").is_err());
        assert!(validate_relative_path("").is_err());

        let wrong_hash = "0".repeat(64);
        let err = store_verified(dir.path(), "0001/plik.pdf", &wrong_hash, |w| {
            w.write_all(b"inna tresc")?;
            Ok(())
        });
        assert!(err.is_err());
        assert!(cached_path(dir.path(), "0001/plik.pdf", &wrong_hash).is_none());
        Ok(())
    }
}
