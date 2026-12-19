use super::progress::Progress;
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::Read,
    os::windows::{
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::Path,
    sync::Mutex,
};
use windows_sys::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, FILE_BASIC_INFO, FILE_SHARE_READ, FileBasicInfo,
    GetFileInformationByHandle, GetFileInformationByHandleEx,
};

pub(super) struct Checksums(Connection);

fn version(file: &File, meta: &std::fs::Metadata) -> Option<String> {
    let handle = file.as_raw_handle();
    // Both Windows calls fill fixed-size output buffers for this open file.
    unsafe {
        let mut info = std::mem::zeroed::<BY_HANDLE_FILE_INFORMATION>();
        let mut basic = std::mem::zeroed::<FILE_BASIC_INFO>();
        if GetFileInformationByHandle(handle, &mut info) == 0 {
            return None;
        }
        let changed = if GetFileInformationByHandleEx(
            handle,
            FileBasicInfo,
            (&raw mut basic).cast(),
            size_of::<FILE_BASIC_INFO>() as u32,
        ) != 0
        {
            basic.ChangeTime
        } else {
            0
        };
        Some(format!(
            "{}:{}:{}:{}:{}:{}:{}",
            info.dwVolumeSerialNumber,
            info.nFileIndexHigh,
            info.nFileIndexLow,
            meta.creation_time(),
            meta.last_write_time(),
            changed,
            meta.len()
        ))
    }
}

impl Checksums {
    pub(super) fn open(library: &Path) -> Result<Self> {
        let db = Connection::open(library.with_extension("sha256.sqlite3"))?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS checksum(path TEXT PRIMARY KEY, version TEXT NOT NULL, sha256 TEXT NOT NULL)")?;
        Ok(Self(db))
    }

    pub(super) fn get(&self, path: &Path, progress: &Mutex<Progress>) -> Result<(String, u64)> {
        let key = path
            .to_str()
            .context("Niepoprawna nazwa pliku")?
            .replace('/', "\\");
        let mut file = File::options()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(path)
            .with_context(|| format!("Odczyt sumy: {}", path.display()))?;
        let meta = file.metadata()?;
        let stamp = version(&file, &meta);
        if let Some(stamp) = &stamp {
            let cached: Option<String> = self
                .0
                .query_row(
                    "SELECT sha256 FROM checksum WHERE path=? AND version=?",
                    params![key, stamp],
                    |r| r.get(0),
                )
                .optional()?;
            if let Some(hash) = cached
                && hash.len() == 64
                && hash.bytes().all(|b| b.is_ascii_hexdigit())
            {
                return Ok((hash, meta.len()));
            }
        }
        progress
            .lock()
            .unwrap()
            .stage(format!("Obliczanie SHA-256: {}", path.display()));
        let mut digest = Sha256::new();
        let mut buf = vec![0; 256 * 1024];
        let mut size = 0;
        loop {
            let n = file.read(&mut buf)?;
            if n == 0 {
                break;
            }
            digest.update(&buf[..n]);
            size += n as u64;
            progress.lock().unwrap().read = Some((size, meta.len()));
        }
        ensure!(
            size == meta.len(),
            "Zmieniono plik podczas obliczania sumy: {key}"
        );
        let hash = format!("{:x}", digest.finalize());
        if let Some(stamp) = stamp {
            self.0.execute("INSERT INTO checksum VALUES (?1,?2,?3) ON CONFLICT(path) DO UPDATE SET version=excluded.version,sha256=excluded.sha256",params![key,stamp,hash])?;
        }
        Ok((hash, size))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn persists_and_reads_only_changed_content() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let library = dir.path().join("library.db");
        let path = dir.path().join("0001.pdf");
        std::fs::write(&path, b"first")?;
        let progress = Mutex::new(Progress::default());
        let original = Checksums::open(&library)?.get(&path, &progress)?;
        assert_eq!(progress.lock().unwrap().read, Some((5, 5)));
        let cache = Checksums::open(&library)?;
        progress.lock().unwrap().read = None;
        assert_eq!(cache.get(&path, &progress)?, original);
        assert_eq!(progress.lock().unwrap().read, None);
        std::fs::write(&path, b"other")?;
        File::options()
            .write(true)
            .open(&path)?
            .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1700000000))?;
        assert_eq!(
            cache.get(&path, &progress)?.0,
            format!("{:x}", Sha256::digest(b"other"))
        );
        assert_eq!(progress.lock().unwrap().read, Some((5, 5)));
        Ok(())
    }
}
