use anyhow::{Context, Result, bail, ensure};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use reqwest::{Url, blocking::Client};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

const TOKEN: &str = "https://oauth2.googleapis.com/token";
const SCOPE: &str = "https://www.googleapis.com/auth/drive.file";

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Desktop {
    client_id: String,
    #[serde(default)]
    client_secret: String,
}

impl Desktop {
    pub fn from_file(path: &Path) -> Result<Self> {
        #[derive(Deserialize)]
        struct Document {
            installed: Desktop,
        }
        let doc: Document = serde_json::from_slice(&std::fs::read(path)?)
            .context("Wybierz JSON klienta Google typu Desktop app.")?;
        ensure!(
            doc.installed
                .client_id
                .ends_with(".apps.googleusercontent.com"),
            "Niepoprawny identyfikator klienta Google."
        );
        Ok(doc.installed)
    }
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Account {
    desktop: Desktop,
    refresh_token: String,
}

fn directory() -> Result<PathBuf> {
    Ok(
        PathBuf::from(std::env::var_os("LOCALAPPDATA").context("Brak lokalnego profilu Windows.")?)
            .join("Librarian"),
    )
}

impl Account {
    pub fn matches(&self, desktop: &Desktop) -> bool {
        self.desktop.client_id == desktop.client_id
            && self.desktop.client_secret == desktop.client_secret
    }
    pub fn load() -> Result<Self> {
        let dir = directory()?;
        match std::fs::read(dir.join("drive-account.dpapi")) {
            Ok(bytes) => Ok(serde_json::from_slice(&crate::credentials::transform(
                &bytes, false,
            )?)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                // Older Librarian versions created this dedicated desktop-client profile.
                let old = std::fs::read_to_string(dir.join("google-drive.conf"))
                    .context("Kliknij ikonę Google Drive, aby połączyć konto.")?;
                let account = Self::from_legacy(&old)?;
                account.save()?;
                Ok(account)
            }
            Err(e) => Err(e.into()),
        }
    }
    fn from_legacy(text: &str) -> Result<Self> {
        let mut section = false;
        let mut values = std::collections::HashMap::new();
        for line in text.lines().map(str::trim) {
            if line.starts_with('[') {
                section = line == "[librarian]";
            } else if section && let Some((k, v)) = line.split_once('=') {
                values.insert(k.trim(), v.trim());
            }
        }
        ensure!(
            values.get("type") == Some(&"drive"),
            "Połącz konto Google ponownie."
        );
        let token: Token = serde_json::from_str(
            values
                .get("token")
                .context("Połącz konto Google ponownie.")?,
        )?;
        Ok(Self {
            desktop: Desktop {
                client_id: values
                    .get("client_id")
                    .context("Wskaż klienta OAuth Librariana.")?
                    .to_string(),
                client_secret: values
                    .get("client_secret")
                    .copied()
                    .unwrap_or("")
                    .to_owned(),
            },
            refresh_token: token
                .refresh_token
                .filter(|s| !s.is_empty())
                .context("Połącz konto Google ponownie.")?,
        })
    }
    pub fn save(&self) -> Result<()> {
        let dir = directory()?;
        std::fs::create_dir_all(&dir)?;
        let mut file = tempfile::NamedTempFile::new_in(&dir)?;
        file.write_all(&crate::credentials::transform(
            &serde_json::to_vec(self)?,
            true,
        )?)?;
        file.as_file().sync_all()?;
        file.persist(dir.join("drive-account.dpapi"))?;
        Ok(())
    }
    pub fn access(&self, http: &Client) -> Result<(String, Instant)> {
        let token = self.desktop.exchange(
            http,
            &[
                ("grant_type", "refresh_token"),
                ("refresh_token", &self.refresh_token),
            ],
        )?;
        Ok((
            token.access_token,
            Instant::now()
                + Duration::from_secs(token.expires_in.unwrap_or(3600).saturating_sub(60)),
        ))
    }
}

#[derive(Deserialize)]
struct Token {
    access_token: String,
    refresh_token: Option<String>,
    expires_in: Option<u64>,
}

impl Desktop {
    fn exchange(&self, http: &Client, params: &[(&str, &str)]) -> Result<Token> {
        let mut form = params.to_vec();
        form.push(("client_id", &self.client_id));
        if !self.client_secret.is_empty() {
            form.push(("client_secret", &self.client_secret));
        }
        let res = http.post(TOKEN).form(&form).send()?;
        let res = super::google_response(res).context("Google odrzucił autoryzację.")?;
        Ok(res.json()?)
    }
}

fn random() -> Result<String> {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes).map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

pub(crate) struct Authorization {
    pub job: Option<JoinHandle<Result<Account>>>,
    cancel: Arc<AtomicBool>,
}
impl Drop for Authorization {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

impl Authorization {
    pub fn start(desktop: Desktop, ctx: &eframe::egui::Context) -> Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        listener.set_nonblocking(true)?;
        let redirect = format!("http://{}/callback", listener.local_addr()?);
        let state = random()?;
        let verifier = random()?;
        let mut url = Url::parse("https://accounts.google.com/o/oauth2/v2/auth")?;
        url.query_pairs_mut().extend_pairs([
            ("client_id", desktop.client_id.as_str()),
            ("redirect_uri", &redirect),
            ("response_type", "code"),
            ("scope", SCOPE),
            ("access_type", "offline"),
            ("prompt", "consent"),
            ("state", &state),
            (
                "code_challenge",
                &URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes())),
            ),
            ("code_challenge_method", "S256"),
        ]);
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let job = std::thread::spawn(move || {
            let code = callback(listener, &state, &flag)?;
            let token = desktop.exchange(
                &super::http()?,
                &[
                    ("grant_type", "authorization_code"),
                    ("code", &code),
                    ("redirect_uri", &redirect),
                    ("code_verifier", &verifier),
                ],
            )?;
            Ok(Account {
                desktop,
                refresh_token: token
                    .refresh_token
                    .context("Google nie przyznał dostępu offline.")?,
            })
        });
        ctx.open_url(eframe::egui::OpenUrl::new_tab(url.to_string()));
        Ok(Self {
            job: Some(job),
            cancel,
        })
    }
}

fn callback(listener: TcpListener, state: &str, cancel: &AtomicBool) -> Result<String> {
    let deadline = Instant::now() + Duration::from_secs(300);
    while !cancel.load(Ordering::Relaxed) && Instant::now() < deadline {
        let (mut socket, _) = match listener.accept() {
            Ok(pair) => pair,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(100));
                continue;
            }
            Err(e) => return Err(e.into()),
        };
        socket.set_read_timeout(Some(Duration::from_secs(2)))?;
        let mut line = String::new();
        if BufReader::new((&socket).take(8192))
            .read_line(&mut line)
            .is_err()
        {
            continue;
        }
        let mut parts = line.split_whitespace();
        let url = parts
            .next()
            .filter(|v| *v == "GET")
            .and_then(|_| parts.next())
            .and_then(|s| Url::parse(&format!("http://localhost{s}")).ok());
        let Some(url) = url.filter(|u| {
            u.path() == "/callback" && u.query_pairs().any(|(k, v)| k == "state" && v == state)
        }) else {
            let _ = socket.write_all(
                b"HTTP/1.1 400 Bad Request\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
            );
            continue;
        };
        let _=socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nConnection: close\r\n\r\nWroc do okna Librarian.");
        return url
            .query_pairs()
            .find(|(k, _)| k == "code")
            .map(|(_, v)| v.into_owned())
            .context("Google nie udzielił dostępu.");
    }
    bail!("Logowanie anulowane lub upłynął czas oczekiwania.")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn imports_only_owned_profile_and_refresh_token() {
        let a=Account::from_legacy("[other]\nclient_id=other\n[librarian]\ntype=drive\nclient_id=desktop\nclient_secret=secret\ntoken={\"access_token\":\"old\",\"refresh_token\":\"new\"}").unwrap();
        assert_eq!(a.desktop.client_id, "desktop");
        assert_eq!(a.refresh_token, "new");
    }
    #[test]
    fn callback_rejects_wrong_state_then_accepts_code() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let addr = listener.local_addr().unwrap();
        let worker =
            std::thread::spawn(move || callback(listener, "expected", &AtomicBool::new(false)));
        for state in ["wrong", "expected"] {
            let mut socket = std::net::TcpStream::connect(addr).unwrap();
            write!(
                socket,
                "GET /callback?code=ok&state={state} HTTP/1.1\r\n\r\n"
            )
            .unwrap();
            let mut result = String::new();
            socket.read_to_string(&mut result).unwrap();
            assert!(result.contains(if state == "wrong" {
                "400 Bad"
            } else {
                "200 OK"
            }));
        }
        assert_eq!(worker.join().unwrap().unwrap(), "ok");
    }
}
