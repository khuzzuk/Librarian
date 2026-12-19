use crate::{Library, changes, materials::Number};
use anyhow::{Context, Result, bail, ensure};
use rusqlite::{Connection, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    fs,
    os::windows::{ffi::OsStrExt, fs::OpenOptionsExt, io::AsRawHandle},
    path::{Path, PathBuf},
};
use windows_sys::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, FILE_FLAG_BACKUP_SEMANTICS, GetFileInformationByHandle, MoveFileW,
};

#[derive(Clone, Serialize, Deserialize)]
pub struct Move {
    pub from: PathBuf,
    pub to: PathBuf,
    identity: (u32, u64),
}
#[derive(Clone, Serialize, Deserialize)]
pub enum Operation {
    Purge { number: Option<u16> },
    Merge,
    Undo,
    Renumber,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Job {
    pub kind: Operation,
    pub root: Option<PathBuf>,
    pub before: Vec<Value>,
    pub after: Vec<Value>,
    pub moves: Vec<Move>,
}

pub(crate) fn identity(path: &Path) -> Result<(u32, u64)> {
    let f = fs::OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)?;
    handle_identity(&f)
}

pub(crate) fn handle_identity(f: &fs::File) -> Result<(u32, u64)> {
    let mut out = std::mem::MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::uninit();
    ensure!(
        unsafe { GetFileInformationByHandle(f.as_raw_handle(), out.as_mut_ptr()) } != 0,
        "{}",
        std::io::Error::last_os_error()
    );
    let info = unsafe { out.assume_init() };
    Ok((
        info.dwVolumeSerialNumber,
        (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
    ))
}

pub(crate) fn candidate(from: &Path, to: PathBuf) -> Result<Move> {
    Ok(Move {
        from: from.into(),
        to,
        identity: identity(from)?,
    })
}

pub(crate) fn next_variant(
    root: &Path,
    number: u16,
    path: &Path,
    planned: &mut HashSet<PathBuf>,
) -> Result<PathBuf> {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .context("Brak rozszerzenia materiału.")?;
    for suffix in std::iter::once(String::new()).chain(('a'..='z').map(|c| c.to_string())) {
        let p = root.join(format!("{number:04}{suffix}.{ext}"));
        let normalized = PathBuf::from(p.to_string_lossy().to_lowercase());
        if !p.try_exists()? && planned.insert(normalized) {
            return Ok(p);
        }
    }
    bail!("Brak wolnego wariantu pod numerem {number:04} dla rozszerzenia {ext}.")
}

pub(crate) fn bin_path(bin: &Path, path: &Path) -> Result<PathBuf> {
    let name = path.file_name().context("Brak nazwy pliku.")?;
    let original = bin.join(name);
    if !original.try_exists()? {
        return Ok(original);
    }
    let stem = path.file_stem().context("Brak nazwy.")?.to_string_lossy();
    let ext = path
        .extension()
        .map(|s| format!(".{}", s.to_string_lossy()))
        .unwrap_or_default();
    for i in 2u64.. {
        let p = bin.join(format!("{stem} ({i}){ext}"));
        if !p.try_exists()? {
            return Ok(p);
        }
    }
    unreachable!()
}

pub fn purge(lib: &Library, id: &str) -> Result<Job> {
    ensure!(
        lib.trash.contains_key(id),
        "Opis musi znajdować się w koszu."
    );
    let db = changes::database(&lib.path)?;
    let before = changes::data(&db, id)?;
    let n = match lib.materials.numbers.get(id) {
        Some(Number::Valid(n)) => Some(*n),
        _ => None,
    };
    let mut moves = vec![];
    if let Some(n) = n
        && let Some(root) = &lib.materials.root
    {
        ensure!(
            lib.materials.error.is_none(),
            "Katalog materiałów jest niedostępny."
        );
        ensure!(
            lib.materials.owners.get(&n).is_none_or(|v| v.len() == 1),
            "Rozwiąż konflikt numeru {n:04} przed przeniesieniem materiałów."
        );
        for p in lib.materials.files.get(&n).into_iter().flatten() {
            moves.push(candidate(p, bin_path(&root.join("bin"), p)?)?);
        }
    }
    Ok(Job {
        kind: Operation::Purge { number: n },
        root: lib.materials.root.clone(),
        before: vec![before],
        after: vec![],
        moves,
    })
}

fn number(lib: &Library, id: &str) -> Result<u16> {
    match lib.materials.numbers.get(id) {
        Some(Number::Valid(n)) => Ok(*n),
        _ => bail!("Opis nie ma prawidłowego numeru."),
    }
}

pub fn merge(lib: &Library, kept: &Value, removed: &Value, mut selected: Value) -> Result<Job> {
    let k = kept["key"].as_str().context("Brak klucza opisu.")?;
    let r = removed["key"].as_str().context("Brak klucza opisu.")?;
    ensure!(
        k != r && !lib.trash.contains_key(k) && !lib.trash.contains_key(r),
        "Scalanie wymaga dwóch aktywnych opisów."
    );
    let mut moves = vec![];
    if let Some(root) = &lib.materials.root {
        ensure!(
            lib.materials.error.is_none(),
            "Katalog materiałów jest niedostępny."
        );
        if let Some(Number::Valid(rn)) = lib.materials.numbers.get(r)
            && let Some(paths) = lib.materials.files.get(rn)
        {
            let kn = number(lib, k)?;
            ensure!(
                kn != *rn && lib.materials.owners[rn].len() == 1,
                "Rozwiąż konflikt numeru przed scaleniem."
            );
            let mut used = HashSet::new();
            for p in paths {
                let to = if p.is_dir() {
                    let to = root.join(format!("{kn:04}"));
                    ensure!(
                        !to.try_exists()?,
                        "Uporządkuj katalogi {} oraz {} przed scaleniem.",
                        p.display(),
                        to.display()
                    );
                    to
                } else {
                    next_variant(root, kn, p, &mut used)?
                };
                moves.push(candidate(p, to)?);
            }
        }
    }
    for field in ["tags", "collections"] {
        let mut union = kept[field].as_array().cloned().unwrap_or_default();
        for v in removed[field].as_array().into_iter().flatten() {
            if !union.iter().any(|e| {
                if field == "tags" {
                    e["tag"] == v["tag"]
                } else {
                    e == v
                }
            }) {
                union.push(v.clone());
            }
        }
        selected[field] = json!(union);
    }
    let mut deleted = removed.clone();
    deleted["deleted"] = json!(1);
    Ok(Job {
        kind: Operation::Merge,
        root: lib.materials.root.clone(),
        before: vec![kept.clone(), removed.clone()],
        after: vec![selected, deleted],
        moves,
    })
}

pub fn undo(lib: &Library, removed: &str) -> Result<Job> {
    let db = changes::database(&lib.path)?;
    let saved: String = db.query_row(
        "SELECT body FROM merge_backup WHERE removed=?",
        [removed],
        |r| r.get(0),
    )?;
    let original: Job = serde_json::from_str(&saved)?;
    let mut before = vec![];
    let mut after = vec![];
    for d in &original.before {
        let current = changes::data(&db, d["key"].as_str().context("Brak klucza.")?)?;
        let mut restored = d.clone();
        restored["version"] = current["version"].clone();
        after.push(restored);
        before.push(current);
    }
    let mut moves = vec![];
    let mut used = HashSet::new();
    for m in &original.moves {
        if !m.from.try_exists()? {
            used.insert(PathBuf::from(m.from.to_string_lossy().to_lowercase()));
        }
    }
    for m in &original.moves {
        ensure!(
            identity(&m.to)? == m.identity,
            "Materiał {} zmienił tożsamość.",
            m.to.display()
        );
        let target = if m.from.try_exists()? {
            let root = original
                .root
                .as_ref()
                .context("Brak katalogu materiałów.")?;
            ensure!(
                !m.to.is_dir(),
                "Poprzednia nazwa katalogu jest zajęta: {}",
                m.from.display()
            );
            next_variant(root, number(lib, removed)?, &m.to, &mut used)?
        } else {
            m.from.clone()
        };
        moves.push(candidate(&m.to, target)?);
    }
    Ok(Job {
        kind: Operation::Undo,
        root: original.root,
        before,
        after,
        moves,
    })
}

pub fn schedule(db_path: &Path, job: &Job) -> Result<i64> {
    let mut db = changes::database(db_path)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for item in &job.before {
        let id = item["key"].as_str().context("Brak klucza.")?;
        ensure!(
            changes::data(&tx, id)? == *item,
            "Opis zmienił się po przygotowaniu operacji."
        );
    }
    if matches!(job.kind, Operation::Undo) {
        ensure!(
            tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM merge_backup WHERE removed=?1 AND kept=?2)",
                params![job.before[1]["key"].as_str(), job.before[0]["key"].as_str()],
                |r| r.get::<_, bool>(0)
            )?,
            "Możliwość cofnięcia scalenia wygasła."
        );
    }
    if matches!(job.kind, Operation::Renumber) {
        let number = crate::materials::catalog_number(
            job.after[0]["archiveLocation"].as_str().unwrap_or_default(),
            job.after[0]["abstractNote"].as_str().unwrap_or_default(),
        );
        let index = crate::materials::Materials::load(&tx)?;
        ensure!(
            number == Number::Valid(changes::next_number(&tx, &index.files)?),
            "Numer docelowy został zajęty."
        );
    }
    tx.execute(
        "INSERT INTO file_job(body) VALUES(?)",
        [serde_json::to_string(job)?],
    )?;
    let id = tx.last_insert_rowid();
    for i in &job.before {
        tx.execute(
            "INSERT INTO file_job_item VALUES(?,?)",
            params![i["key"].as_str(), id],
        )?;
    }
    tx.commit()?;
    Ok(id)
}

fn move_once(root: &Path, m: &Move, to_bin: bool) -> Result<()> {
    let canonical = root.canonicalize()?;
    ensure!(
        m.from
            .parent()
            .context("Brak katalogu źródłowego.")?
            .canonicalize()?
            == canonical,
        "Nieprawidłowy katalog źródłowy."
    );
    let parent = m.to.parent().context("Brak katalogu docelowego.")?;
    if to_bin {
        ensure!(parent == root.join("bin"), "Nieprawidłowy katalog kosza.");
        fs::create_dir_all(parent)?;
        ensure!(
            parent.canonicalize()? == canonical.join("bin"),
            "Katalog bin wskazuje poza archiwum."
        );
    } else {
        ensure!(
            parent.canonicalize()? == canonical,
            "Nieprawidłowy katalog docelowy."
        );
    }
    if !m.from.try_exists()? {
        ensure!(
            m.to.try_exists()? && identity(&m.to)? == m.identity,
            "Brak oczekiwanego materiału {}",
            m.from.display()
        );
        return Ok(());
    }
    ensure!(
        identity(&m.from)? == m.identity,
        "Zmieniony materiał {}",
        m.from.display()
    );
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    let a = wide(&m.from);
    let b = wide(&m.to);
    // MoveFileW never replaces an existing destination, including in a race.
    if unsafe { MoveFileW(a.as_ptr(), b.as_ptr()) } == 0 {
        return Err(std::io::Error::last_os_error())
            .with_context(|| format!("{} → {}", m.from.display(), m.to.display()));
    }
    Ok(())
}

pub fn finish(path: &Path, id: i64) -> Result<()> {
    let mut db = changes::database(path)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let body: String = tx.query_row("SELECT body FROM file_job WHERE id=?", [id], |r| r.get(0))?;
    let job: Job = serde_json::from_str(&body)?;
    for m in &job.moves {
        move_once(
            job.root.as_deref().context("Brak katalogu.")?,
            m,
            matches!(job.kind, Operation::Purge { .. }),
        )?;
    }
    tx.execute("DELETE FROM file_job_item WHERE job=?", [id])?;
    for (before, after) in job.before.iter().zip(&job.after) {
        changes::edit(&tx, before, after.clone())?;
    }
    let first = job.before[0]["key"].as_str().context("Brak klucza.")?;
    match job.kind {
        Operation::Purge { number } => {
            ensure!(
                tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM trash WHERE item=?)",
                    [first],
                    |r| r.get::<_, bool>(0)
                )?,
                "Opis opuścił kosz."
            );
            if let Some(n) = number {
                tx.execute("INSERT OR IGNORE INTO reserved_number VALUES(?)", [n])?;
            }
            for sql in [
                "DELETE FROM merge_backup WHERE removed=?1 OR kept=?1",
                "DELETE FROM trash WHERE item=?",
                "DELETE FROM history WHERE item=?",
                "DELETE FROM detail WHERE publication=?",
                "DELETE FROM membership WHERE publication=?",
                "DELETE FROM zotero_record WHERE id=?",
                "DELETE FROM publication WHERE id=?",
            ] {
                tx.execute(sql, [first])?;
            }
        }
        Operation::Merge => {
            let removed = job.before[1]["key"].as_str().context("Brak klucza.")?;
            tx.execute(
                "INSERT OR REPLACE INTO merge_backup VALUES(?,?,?)",
                params![removed, first, body],
            )?;
            tx.execute(
                "UPDATE trash SET reason=? WHERE item=?",
                params![format!("scalono z {first}"), removed],
            )?;
        }
        Operation::Undo => {
            tx.execute("DELETE FROM merge_backup WHERE kept=?", [first])?;
        }
        Operation::Renumber => {}
    }
    tx.execute("DELETE FROM file_job WHERE id=?", [id])?;
    tx.commit()?;
    Ok(())
}

pub fn pending(db: &Connection) -> Result<Vec<i64>> {
    Ok(db
        .prepare("SELECT id FROM file_job ORDER BY id")?
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}
