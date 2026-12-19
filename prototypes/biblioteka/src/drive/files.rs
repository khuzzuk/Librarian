use super::{auth::Account, checksums::Checksums, progress::Progress};
use anyhow::{Context, Result, bail, ensure};
use reqwest::{
    Url,
    blocking::{Client, RequestBuilder, Response},
    header::{CONTENT_LENGTH, CONTENT_RANGE, LOCATION, RANGE},
};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::File,
    io::{Read, Seek, SeekFrom},
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::Mutex,
    time::Instant,
};

const FOLDER: &str = "application/vnd.google-apps.folder";
const URL: &str = "https://www.googleapis.com/drive/v3/files";
const UPLOAD: &str = "https://www.googleapis.com/upload/drive/v3/files";
const CHUNK: u64 = 4 * 1024 * 1024;

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Item {
    id: String,
    name: String,
    mime_type: String,
    sha256_checksum: Option<String>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page {
    #[serde(default)]
    files: Vec<Item>,
    next_page_token: Option<String>,
}

struct Drive {
    files_url: String,
    http: Client,
    account: Account,
    token: String,
    expires: Instant,
}
impl Drive {
    fn request(&mut self, req: RequestBuilder) -> Result<Response> {
        if self.expires <= Instant::now() {
            (self.token, self.expires) = self.account.access(&self.http)?;
        }
        super::google_response(
            req.bearer_auth(&self.token)
                .send()
                .map_err(|e| e.without_url())?,
        )
    }
    fn children(&mut self, parent: &str, name: Option<&str>) -> Result<HashMap<String, Vec<Item>>> {
        let mut query = format!(
            "'{}' in parents and trashed = false",
            parent.replace('\\', "\\\\").replace('\'', "\\'")
        );
        if let Some(name) = name {
            query.push_str(&format!(
                " and name = '{}'",
                name.replace('\\', "\\\\").replace('\'', "\\'")
            ));
        }
        let mut items: HashMap<String, Vec<Item>> = HashMap::new();
        let mut token = None;
        loop {
            let mut req = self.http.get(&self.files_url).query(&[
                ("q", query.as_str()),
                (
                    "fields",
                    "nextPageToken,files(id,name,mimeType,sha256Checksum)",
                ),
                ("pageSize", "1000"),
                ("spaces", "drive"),
            ]);
            if let Some(t) = token {
                req = req.query(&[("pageToken", t)]);
            }
            let page: Page = self.request(req)?.json()?;
            for item in page.files {
                items.entry(item.name.clone()).or_default().push(item);
            }
            token = page.next_page_token;
            if token.is_none() {
                break;
            }
        }
        Ok(items)
    }
    fn folder(&mut self, parent: &str, name: &str, existing: Option<&Item>) -> Result<String> {
        if let Some(item) = existing {
            ensure!(
                item.mime_type == FOLDER,
                "Na Drive istnieje plik o nazwie {name}."
            );
            return Ok(item.id.clone());
        }
        #[derive(Deserialize)]
        struct Created {
            id: String,
        }
        let req = self
            .http
            .post(&self.files_url)
            .query(&[("fields", "id")])
            .json(&json!({"name":name,"parents":[parent],"mimeType":FOLDER}));
        Ok(self.request(req)?.json::<Created>()?.id)
    }
    fn named_folder(&mut self, parent: &str, name: &str) -> Result<String> {
        let items = self.children(parent, Some(name))?;
        self.folder(parent, name, unique(&items, name)?)
    }
    fn plan(
        &mut self,
        root: &Path,
        parent: &str,
        queue: &mut Vec<Pending>,
        progress: &Mutex<Progress>,
        cache: &Checksums,
        planned_hashes: &mut HashMap<PathBuf, String>,
    ) -> Result<()> {
        progress.lock().unwrap().stage(format!(
            "Porównywanie folderu z Google Drive: {}",
            root.display()
        ));
        let items = self.children(parent, None)?;
        for entry in std::fs::read_dir(root)? {
            let entry = entry?;
            let path = entry.path();
            let meta = std::fs::symlink_metadata(&path)
                .with_context(|| format!("Odczyt metadanych {}", path.display()))?;
            if meta.file_attributes() & 0x400 != 0 {
                continue;
            }
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| anyhow::anyhow!("Nazwa pliku nie jest poprawnym tekstem Unicode."))?;
            let old = unique(&items, &name)?;
            if meta.is_dir() {
                progress
                    .lock()
                    .unwrap()
                    .stage(format!("Sprawdzanie folderu na Drive: {}", path.display()));
                let id = self.folder(parent, &name, old)?;
                self.plan(&path, &id, queue, progress, cache, planned_hashes)?;
            } else if meta.is_file() {
                if let Some(item) = old {
                    ensure!(
                        !item.mime_type.starts_with("application/vnd.google-apps."),
                        "Konflikt typu na Drive: {name}"
                    );
                }
                let (hash, size) = cache.get(&path, progress)?;
                planned_hashes.insert(path.clone(), hash.clone());
                progress.lock().unwrap().checked += 1;
                if old.and_then(|i| i.sha256_checksum.as_ref()) == Some(&hash) {
                    continue;
                }
                queue.push(Pending {
                    path: entry.path(),
                    name,
                    parent: parent.into(),
                    existing: old.map(|i| i.id.clone()),
                    hash,
                    size,
                });
                progress.lock().unwrap().queued = queue.len();
            }
        }
        Ok(())
    }
    fn send_file(
        &mut self,
        p: &Pending,
        progress: &Mutex<Progress>,
        done: u64,
        total: u64,
    ) -> Result<()> {
        let file = File::open(&p.path)?;
        ensure!(
            file.metadata()?.len() == p.size,
            "Rozmiar pliku uległ zmianie."
        );
        let req = if let Some(id) = &p.existing {
            self.http.patch(format!("{UPLOAD}/{id}")).json(&json!({}))
        } else {
            self.http
                .post(UPLOAD)
                .json(&json!({"name":p.name,"parents":[p.parent]}))
        };
        let response = self.request(
            req.query(&[("uploadType", "resumable"), ("fields", "id,sha256Checksum")])
                .header("X-Upload-Content-Length", p.size),
        )?;
        let location = Url::parse(
            response
                .headers()
                .get(LOCATION)
                .context("Google nie zwrócił adresu sesji.")?
                .to_str()?,
        )?;
        ensure!(
            location.scheme() == "https"
                && location
                    .host_str()
                    .is_some_and(|h| h == "googleapis.com" || h.ends_with(".googleapis.com")),
            "Niepoprawny adres sesji Google."
        );
        Self::upload_chunks(&self.http, &location, file, p, progress, done, total)
    }

    fn upload_chunks(
        http: &Client,
        location: &Url,
        mut file: File,
        p: &Pending,
        progress: &Mutex<Progress>,
        done: u64,
        total: u64,
    ) -> Result<()> {
        let mut offset = 0;
        let mut probe = false;
        let mut failures = 0;
        loop {
            let mut request = http.put(location.clone());
            if probe {
                request = request
                    .header(CONTENT_RANGE, format!("bytes */{}", p.size))
                    .header(CONTENT_LENGTH, 0);
            } else {
                let length = (p.size - offset).min(CHUNK);
                let mut bytes = vec![0; length as usize];
                file.seek(SeekFrom::Start(offset))?;
                file.read_exact(&mut bytes)?;
                if length > 0 {
                    request = request.header(
                        CONTENT_RANGE,
                        format!("bytes {offset}-{}/{}", offset + length - 1, p.size),
                    );
                }
                request = request.header(CONTENT_LENGTH, length).body(bytes);
            }
            let response = match request.send() {
                Ok(r) if !(r.status().is_server_error() || r.status().as_u16() == 429) => r,
                failed if failures < 3 => {
                    failures += 1;
                    let cause = match failed {
                        Ok(r) => r.status().to_string(),
                        Err(e) => e.without_url().to_string(),
                    };
                    progress
                        .lock()
                        .unwrap()
                        .stage(format!("Ponowienie {failures}/3: {cause}"));
                    std::thread::sleep(std::time::Duration::from_secs(1 << failures));
                    probe = true;
                    continue;
                }
                Ok(r) => super::google_response(r)?,
                Err(e) => return Err(e.without_url().into()),
            };
            progress.lock().unwrap().stage.clear();
            if response.status().as_u16() == 308 {
                let next = confirmed(
                    response
                        .headers()
                        .get(RANGE)
                        .map(|h| h.to_str())
                        .transpose()?,
                    p.size,
                )?;
                if next <= offset && !probe {
                    failures += 1;
                    ensure!(failures <= 3, "Google nie potwierdza kolejnych bajtów.");
                }
                if next > offset {
                    failures = 0;
                }
                offset = next;
                probe = offset == p.size;
                ensure!(!(probe && failures >= 3), "Sesja nie została zakończona.");
                if probe {
                    failures += 1;
                }
                report(progress, done + offset, total);
                continue;
            }
            let response = super::google_response(response)?;
            ensure!(
                response.status().is_success(),
                "Google odrzucił transfer ({}).",
                response.status()
            );
            #[derive(Deserialize)]
            struct Uploaded {
                #[serde(rename = "sha256Checksum")]
                hash: String,
            }
            ensure!(
                response.json::<Uploaded>()?.hash == p.hash,
                "Suma kontrolna wysłanego pliku uległa zmianie. Ponów aktualizację."
            );
            report(progress, done + p.size, total);
            return Ok(());
        }
    }
}

fn confirmed(range: Option<&str>, size: u64) -> Result<u64> {
    let Some(range) = range else { return Ok(0) };
    let end: u64 = range
        .strip_prefix("bytes=0-")
        .context("Niepoprawne potwierdzenie Google.")?
        .parse()?;
    ensure!(end < size, "Potwierdzenie Google poza plikiem.");
    Ok(end + 1)
}
fn report(progress: &Mutex<Progress>, bytes: u64, total: u64) {
    progress
        .lock()
        .unwrap()
        .report(bytes, total, Instant::now());
}
fn unique<'a>(items: &'a HashMap<String, Vec<Item>>, name: &str) -> Result<Option<&'a Item>> {
    match items.get(name).map(Vec::as_slice) {
        None | Some([]) => Ok(None),
        Some([one]) => Ok(Some(one)),
        _ => bail!("Kilka elementów na Drive ma nazwę {name}. Uporządkuj je przed ponowieniem."),
    }
}
struct Pending {
    path: PathBuf,
    name: String,
    parent: String,
    existing: Option<String>,
    size: u64,
    hash: String,
}

pub(super) fn upload(
    account: Account,
    root: Option<&Path>,
    contents: super::Contents,
    progress: &Mutex<Progress>,
) -> Result<()> {
    let http = super::http()?;
    progress
        .lock()
        .unwrap()
        .stage("Odświeżanie dostępu do Google Drive…".into());
    let (token, expires) = account.access(&http)?;
    let mut drive = Drive {
        files_url: URL.into(),
        http,
        account,
        token,
        expires,
    };
    progress
        .lock()
        .unwrap()
        .stage("Otwieranie folderu Librarian na Google Drive…".into());
    let parent = drive.named_folder("root", "Librarian")?;
    let database = crate::database_path(crate::AppMode::Full).map_err(anyhow::Error::msg)?;
    let cache = Checksums::open(&database)?;
    let mut planned_hashes = HashMap::new();
    let mut queue = Vec::new();
    if contents == super::Contents::LibraryAndFiles {
        let root = root
            .filter(|p| p.is_absolute() && p.is_dir())
            .context("Katalog jest niedostępny.")?;
        progress
            .lock()
            .unwrap()
            .stage("Otwieranie folderu Librarian/Katalog na Google Drive…".into());
        let folder = drive.named_folder(&parent, "Katalog")?;
        drive.plan(
            root,
            &folder,
            &mut queue,
            progress,
            &cache,
            &mut planned_hashes,
        )?;
    }
    let bibliography = super::bibliography::export(&database, root, |path| match contents {
        super::Contents::LibraryAndFiles => planned_hashes.get(path).cloned().with_context(|| {
            format!(
                "Katalog zmienił się podczas synchronizacji. Ponów aktualizację: {}",
                path.display()
            )
        }),
        super::Contents::BibliographyOnly => Ok(cache.get(path, progress)?.0),
    })?;
    let name = "bibliografia.json";
    progress
        .lock()
        .unwrap()
        .stage(format!("Porównywanie {name}"));
    let items = drive.children(&parent, Some(name))?;
    let old = unique(&items, name)?;
    let hash = format!("{:x}", Sha256::digest(&bibliography));
    if let Some(item) = old {
        ensure!(
            !item.mime_type.starts_with("application/vnd.google-apps."),
            "Konflikt typu bibliografia.json"
        );
    }
    let dir = tempfile::tempdir()?;
    if old.and_then(|i| i.sha256_checksum.as_ref()) != Some(&hash) {
        let path = dir.path().join(name);
        std::fs::write(&path, &bibliography)?;
        queue.push(Pending {
            path,
            name: name.into(),
            parent,
            existing: old.map(|i| i.id.clone()),
            size: bibliography.len() as u64,
            hash,
        });
    }
    let total = queue.iter().map(|p| p.size).sum();
    let mut done = 0;
    for p in queue {
        let label = root
            .and_then(|r| p.path.strip_prefix(r).ok())
            .unwrap_or(Path::new(&p.name));
        progress.lock().unwrap().begin_file(label, Instant::now());
        drive
            .send_file(&p, progress, done, total)
            .with_context(|| format!("Nie udało się wysłać {}", label.display()))?;
        done += p.size;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plans_nested_update_from_paginated_listing_and_preserves_remote_only_files() -> Result<()> {
        use std::{
            io::{BufRead, BufReader, Write},
            net::TcpListener,
        };
        let server = TcpListener::bind(("127.0.0.1", 0))?;
        let files_url = format!("http://{}/files", server.local_addr()?);
        let same = format!("{:x}", Sha256::digest(b"same"));
        let pages = [
            json!({"files":[{"id":"folder","name":"nested","mimeType":FOLDER}],"nextPageToken":"page2"}),
            json!({"files":[{"id":"keep","name":"cloud-only","mimeType":"text/plain"},{"id":"same","name":"a.txt","mimeType":"text/plain","sha256Checksum":same}]}),
            json!({"files":[{"id":"old","name":"b.txt","mimeType":"text/plain","sha256Checksum":"different"}]}),
        ];
        let worker = std::thread::spawn(move || -> Result<()> {
            for (index, page) in pages.iter().enumerate() {
                let (mut socket, _) = server.accept()?;
                let mut reader = BufReader::new(&socket);
                let mut line = String::new();
                reader.read_line(&mut line)?;
                ensure!(line.starts_with("GET /files?"), "unexpected request");
                if index == 1 {
                    ensure!(line.contains("pageToken=page2"), "pagination");
                }
                loop {
                    line.clear();
                    if reader.read_line(&mut line)? == 0 || line == "\r\n" {
                        break;
                    }
                }
                let body = page.to_string();
                write!(
                    socket,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )?;
            }
            Ok(())
        });
        let root = tempfile::tempdir()?;
        std::fs::create_dir(root.path().join("nested"))?;
        std::fs::write(root.path().join("a.txt"), b"same")?;
        std::fs::write(root.path().join("nested/b.txt"), b"updated")?;
        let mut drive = Drive {
            files_url,
            http: super::super::http()?,
            account: serde_json::from_value(
                json!({"desktop":{"client_id":"test"},"refresh_token":"unused"}),
            )?,
            token: "test".into(),
            expires: Instant::now() + std::time::Duration::from_secs(60),
        };
        let mut queue = Vec::new();
        let progress = Mutex::new(Progress::default());
        let cache_dir = tempfile::tempdir()?;
        let cache = Checksums::open(&cache_dir.path().join("library.db"))?;
        drive.plan(
            root.path(),
            "catalog",
            &mut queue,
            &progress,
            &cache,
            &mut HashMap::new(),
        )?;
        let state = progress.into_inner().unwrap();
        assert_eq!((state.checked, state.queued), (2, 1));
        worker.join().unwrap()?;
        assert_eq!(queue.len(), 1);
        assert_eq!(queue[0].existing.as_deref(), Some("old"));
        assert_eq!(queue[0].parent, "folder");
        assert_eq!(queue[0].size, 7);
        Ok(())
    }
    #[test]
    fn sends_remaining_bytes_after_partial_confirmation() -> Result<()> {
        use std::{
            io::{BufRead, BufReader, Write},
            net::TcpListener,
        };
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let url = Url::parse(&format!("http://{}/session", listener.local_addr()?))?;
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("plik");
        std::fs::write(&path, b"abcdef")?;
        let hash = format!("{:x}", Sha256::digest(b"abcdef"));
        let reply = json!({"sha256Checksum":hash}).to_string();
        let server = std::thread::spawn(move || -> Result<()> {
            for (range, expected) in [("0-5", b"abcdef".as_slice()), ("3-5", b"def".as_slice())] {
                let (mut socket, _) = listener.accept()?;
                let mut reader = BufReader::new(&socket);
                let mut headers = String::new();
                loop {
                    let mut line = String::new();
                    ensure!(reader.read_line(&mut line)? > 0, "EOF");
                    if line == "\r\n" {
                        break;
                    }
                    headers.push_str(&line);
                }
                ensure!(
                    headers
                        .to_ascii_lowercase()
                        .contains(&format!("content-range: bytes {range}/6")),
                    "range"
                );
                let mut bytes = vec![0; expected.len()];
                reader.read_exact(&mut bytes)?;
                ensure!(bytes == expected, "body");
                if range == "0-5" {
                    socket.write_all(b"HTTP/1.1 308 Resume Incomplete\r\nRange: bytes=0-2\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")?;
                } else {
                    write!(
                        socket,
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        reply.len(),
                        reply
                    )?;
                }
            }
            Ok(())
        });
        let progress = Mutex::new(Progress::default());
        let file = File::open(&path)?;
        Drive::upload_chunks(
            &super::super::http()?,
            &url,
            file,
            &Pending {
                path,
                name: "plik".into(),
                parent: "p".into(),
                existing: None,
                size: 6,
                hash,
            },
            &progress,
            0,
            6,
        )?;
        server.join().unwrap()?;
        assert_eq!(progress.lock().unwrap().percent, 100);
        Ok(())
    }
    #[test]
    fn ranges_are_server_confirmed() {
        assert_eq!(confirmed(None, 32).unwrap(), 0);
        assert_eq!(confirmed(Some("bytes=0-15"), 32).unwrap(), 16);
        assert!(confirmed(Some("bytes=0-32"), 32).is_err());
    }
}
