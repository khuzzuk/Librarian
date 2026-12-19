use crate::{ai::names::Updates, changes, file_jobs, materials::Materials};
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::{Read, Seek};
use std::{
    fs, io,
    os::windows::{ffi::OsStrExt, fs::OpenOptionsExt, io::AsRawHandle},
    path::{Path, PathBuf},
    time::SystemTime,
};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Stamp {
    identity: (u32, u64),
    bytes: u64,
    modified: SystemTime,
}
impl Stamp {
    fn from_handle(file: &fs::File) -> Result<Self> {
        let m = file.metadata()?;
        Ok(Self {
            identity: file_jobs::handle_identity(file)?,
            bytes: m.len(),
            modified: m.modified()?,
        })
    }
    pub fn read(path: &Path) -> Result<Self> {
        let m = fs::symlink_metadata(path)?;
        ensure!(m.is_file(), "Wymagany jest zwykły plik.");
        Ok(Self {
            identity: file_jobs::identity(path)?,
            bytes: m.len(),
            modified: m.modified()?,
        })
    }
}

#[derive(Serialize, Deserialize)]
struct Pending {
    #[serde(default)]
    sha256: Option<[u8; 32]>,
    source: PathBuf,
    source_stamp: Stamp,
    stage: PathBuf,
    destination: PathBuf,
    stage_stamp: Stamp,
    /// The material previously stored at `destination`, retired to `bin` first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    replaced: Option<Replaced>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Replaced {
    stamp: Stamp,
    sha256: [u8; 32],
}

/// Where an inbox PDF goes under the number of an existing description.
#[derive(Clone, Debug, PartialEq)]
pub enum Placement {
    /// The first free name: `NNNN.pdf`, then `NNNNa.pdf`…
    Next,
    /// Take the name of this material and retire it to `bin`.
    Replace(PathBuf),
}

/// Move the replaced material to `bin` only while the destination still holds it.
fn retire(destination: &Path, old: &Replaced) -> Result<()> {
    let stamp = match Stamp::read(destination) {
        Ok(stamp) => stamp,
        Err(e)
            if e.root_cause()
                .downcast_ref::<io::Error>()
                .is_some_and(|e| e.kind() == io::ErrorKind::NotFound) =>
        {
            return Ok(());
        }
        Err(e) => return Err(e),
    };
    // Identical replacements are rejected, so equal contents identify the old file.
    let is_old = stamp == old.stamp
        || (stamp.bytes == old.stamp.bytes && digest(&fs::File::open(destination)?)? == old.sha256);
    if !is_old {
        return Ok(());
    }
    let parent = destination.parent().context("Brak katalogu materiałów.")?;
    let bin = parent.join("bin");
    fs::create_dir_all(&bin)?;
    ensure!(
        bin.canonicalize()? == parent.canonicalize()?.join("bin"),
        "Katalog bin wskazuje poza Katalog."
    );
    let target = file_jobs::bin_path(&bin, destination)?;
    let wide = |p: &Path| {
        p.as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<_>>()
    };
    let (from, to) = (wide(destination), wide(&target));
    // MoveFileW never replaces an existing destination.
    if unsafe { windows_sys::Win32::Storage::FileSystem::MoveFileW(from.as_ptr(), to.as_ptr()) }
        == 0
    {
        return Err(io::Error::last_os_error()).with_context(|| {
            format!(
                "Zamknij dotychczasowy PDF {} i ponów import, aby dokończyć podmianę.",
                destination.display()
            )
        });
    }
    Ok(())
}

pub(super) fn digest(mut file: &fs::File) -> Result<[u8; 32]> {
    let mut hash = Sha256::new();
    let mut buffer = [0; 65536];
    loop {
        let bytes = file.read(&mut buffer)?;
        if bytes == 0 {
            return Ok(hash.finalize().into());
        }
        hash.update(&buffer[..bytes]);
    }
}

fn verify_destination(job: &Pending, destination: &fs::File) -> Result<()> {
    let stamp = Stamp::from_handle(destination)?;
    ensure!(
        stamp.bytes == job.stage_stamp.bytes,
        "Rozmiar docelowego PDF-u uległ zmianie."
    );
    if let Some(expected) = job.sha256 {
        ensure!(
            digest(destination)? == expected,
            "Treść docelowego PDF-u różni się od zatwierdzonego pliku."
        );
    } else if stamp != job.stage_stamp {
        let source = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&job.source)
            .context(
                "Starszy import bez sumy kontrolnej. Nie można potwierdzić celu bez oryginału.",
            )?;
        ensure!(
            Stamp::from_handle(&source)? == job.source_stamp
                && digest(&source)? == digest(destination)?,
            "Nie można potwierdzić zgodności docelowego PDF-u z oryginałem."
        );
    }
    Ok(())
}

fn move_original(job: &Pending) -> Result<()> {
    use windows_sys::Win32::Storage::FileSystem::{
        DELETE, FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES, FILE_RENAME_INFO,
        FileRenameInfo, SetFileInformationByHandle,
    };
    let file = fs::OpenOptions::new()
        .access_mode(DELETE | FILE_READ_ATTRIBUTES)
        .share_mode(1)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(&job.source)
        .context("Zamknij źródłowy PDF i ponów import, aby dokończyć przenoszenie.")?;
    ensure!(
        Stamp::from_handle(&file)? == job.source_stamp,
        "Źródłowy PDF zmienił się."
    );
    let name: Vec<u16> = std::path::absolute(&job.destination)?
        .as_os_str()
        .encode_wide()
        .collect();
    let bytes = std::mem::size_of_val(name.as_slice());
    // FILE_RENAME_INFO ends with an inline, variable-length UTF-16 filename.
    let size = std::mem::size_of::<FILE_RENAME_INFO>() + bytes;
    let mut buffer = vec![0usize; size.div_ceil(std::mem::size_of::<usize>())];
    let info = buffer.as_mut_ptr().cast::<FILE_RENAME_INFO>();
    unsafe {
        (*info).FileNameLength = bytes.try_into()?;
        std::ptr::copy_nonoverlapping(
            name.as_ptr(),
            std::ptr::addr_of_mut!((*info).FileName).cast(),
            name.len(),
        );
        if SetFileInformationByHandle(
            file.as_raw_handle(),
            FileRenameInfo,
            info.cast(),
            size.try_into()?,
        ) == 0
        {
            return Err(io::Error::last_os_error())
                .context("Nie udało się przenieść źródłowego PDF-u.");
        }
    }
    Ok(())
}

fn finish(db: &mut Connection, key: &str) -> Result<()> {
    use rusqlite::OptionalExtension;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let body: Option<String> = tx
        .query_row("SELECT body FROM inbox_move WHERE source=?", [key], |r| {
            r.get(0)
        })
        .optional()?;
    let Some(body) = body else { return Ok(()) };
    let job: Pending = serde_json::from_str(&body)?;
    if let Some(old) = &job.replaced {
        retire(&job.destination, old)?;
    }
    let direct = job.stage == job.source;
    if direct {
        if job.destination.try_exists()? {
            ensure!(
                !job.source.try_exists()?,
                "Źródło i cel istnieją. Numer materiału jest zajęty."
            );
        } else {
            ensure!(
                job.source.try_exists()?,
                "Brakuje źródłowego PDF-u {}. Oczekiwany plik docelowy to {}.",
                job.source.display(),
                job.destination.display()
            );
            move_original(&job)?;
        }
    } else if !job.destination.try_exists()? {
        if !job.stage.try_exists()? {
            let materials = Materials::load(&tx)?;
            let number = crate::materials::material_number(&job.destination, false);
            if materials.root.as_deref() == job.destination.parent()
                && materials.error.is_none()
                && number.is_some_and(|n| !materials.owners.contains_key(&n))
                && job.source.is_file()
            {
                tx.execute("DELETE FROM inbox_move WHERE source=?", [key])?;
                tx.commit()?;
                return Ok(());
            }
            anyhow::bail!(
                "Brakuje kopii roboczej {} potrzebnej do zapisania {}.",
                job.stage.display(),
                job.destination.display()
            );
        }
        ensure!(
            Stamp::read(&job.stage)? == job.stage_stamp,
            "Kopia robocza zmieniła się."
        );
        let wide = |p: &Path| {
            p.as_os_str()
                .encode_wide()
                .chain(Some(0))
                .collect::<Vec<_>>()
        };
        let from = wide(&job.stage);
        let to = wide(&job.destination);
        // MoveFileW never replaces an existing destination.
        if unsafe { windows_sys::Win32::Storage::FileSystem::MoveFileW(from.as_ptr(), to.as_ptr()) }
            == 0
        {
            return Err(io::Error::last_os_error()).with_context(|| {
                format!(
                    "Nie udało się przenieść kopii roboczej {} do {}.",
                    job.stage.display(),
                    job.destination.display()
                )
            });
        }
    }
    let destination = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(&job.destination)
        .with_context(|| {
            format!(
                "Nie można otworzyć docelowego PDF-u {}.",
                job.destination.display()
            )
        })?;
    verify_destination(&job, &destination)?;
    // Validate and remove the same object while the verified destination is held open.
    use windows_sys::Win32::Storage::FileSystem::{
        DELETE, FILE_DISPOSITION_INFO, FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES,
        FileDispositionInfo, SetFileInformationByHandle,
    };
    if !direct {
        match fs::OpenOptions::new()
            .access_mode(DELETE | FILE_READ_ATTRIBUTES)
            .share_mode(1)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(&job.source)
        {
            Ok(file) if Stamp::from_handle(&file)? == job.source_stamp => {
                let disposition = FILE_DISPOSITION_INFO { DeleteFile: 1 };
                if unsafe {
                    SetFileInformationByHandle(
                        file.as_raw_handle(),
                        FileDispositionInfo,
                        (&disposition as *const FILE_DISPOSITION_INFO).cast(),
                        std::mem::size_of_val(&disposition) as u32,
                    )
                } == 0
                {
                    return Err(io::Error::last_os_error())
                        .context("Ponów import, aby dokończyć przenoszenie PDF-u.");
                }
            }
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e).context("Opis zapisany. Zamknij źródłowy PDF i ponów import."),
        }
    }
    tx.execute("DELETE FROM inbox_move WHERE source=?", [key])?;
    tx.commit()?;
    Ok(())
}

pub fn resume(db_path: &Path) -> Result<(bool, Vec<(PathBuf, String)>)> {
    let mut db = changes::database(db_path)?;
    let keys = db
        .prepare("SELECT source FROM inbox_move")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut moved = false;
    let mut failed = Vec::new();
    for key in keys {
        match finish(&mut db, &key) {
            Ok(()) => moved = true,
            Err(error) => failed.push((
                PathBuf::from(&key),
                format!(
                    "Oczekujące przeniesienie: {}",
                    super::file_error(&error, Path::new(&key))
                ),
            )),
        }
    }
    Ok((moved, failed))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_stage_releases_only_an_unassigned_import() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let db_path = dir.path().join("db");
        let root = dir.path().join("materials");
        fs::create_dir(&root)?;
        let mut lib = crate::Library::open(&db_path, false)?;
        lib.materials.configure(&db_path, &root)?;
        changes::create(
            &db_path,
            "book",
            "Opis",
            None,
            1,
            false,
            &lib.materials.files,
        )?;
        let source = dir.path().join("source.pdf");
        fs::write(&source, "oryginał")?;
        let mut job = Pending {
            sha256: None,
            source_stamp: Stamp::read(&source)?,
            stage_stamp: Stamp::read(&source)?,
            source: source.clone(),
            stage: root.join("brak.part"),
            destination: root.join("0001.pdf"),
            replaced: None,
        };
        let db = changes::database(&db_path)?;
        let key = source.to_str().unwrap();
        for (number, blocked) in [(1, true), (2, false)] {
            job.destination = root.join(format!("{number:04}.pdf"));
            db.execute(
                "INSERT OR REPLACE INTO inbox_move VALUES(?,?)",
                params![key, serde_json::to_string(&job)?],
            )?;
            let snapshot = super::super::scan(dir.path(), &db_path, Some(&root))?;
            assert_eq!(snapshot.rows.len(), 1);
            assert_eq!(snapshot.rows[0].queued, !blocked);
            if blocked {
                assert!(snapshot.rows[0].status.contains("brak.part"));
            }
            assert_eq!(
                db.query_row("SELECT count(*) FROM inbox_move", [], |r| r
                    .get::<_, i64>(0))?,
                i64::from(blocked)
            );
            assert_eq!(fs::read_to_string(&source)?, "oryginał");
            assert!(!job.destination.exists());
        }
        Ok(())
    }
    fn attach_fixture() -> Result<(tempfile::TempDir, PathBuf, PathBuf, PathBuf)> {
        let dir = tempfile::tempdir()?;
        let db = dir.path().join("db");
        let root = dir.path().join("materials");
        let inbox = dir.path().join("import");
        fs::create_dir(&root)?;
        fs::create_dir(&inbox)?;
        let mut lib = crate::Library::open(&db, true)?;
        lib.materials.configure(&db, &root)?;
        Ok((dir, db, root, inbox))
    }

    fn put(folder: &Path, name: &str, body: &str) -> Result<(PathBuf, Stamp)> {
        let path = folder.join(name);
        fs::write(&path, body)?;
        let stamp = Stamp::read(&path)?;
        Ok((path, stamp))
    }

    #[test]
    fn attach_numbers_record_adds_next_and_replaces_into_bin() -> Result<()> {
        let (_dir, db, root, inbox) = attach_fixture()?;
        let conn = changes::database(&db)?;
        let base = changes::data(&conn, "A")?;
        assert!(base["archiveLocation"].is_null());
        let (first, stamp) = put(&inbox, "pierwszy.pdf", "pierwszy")?;
        let to = attach(&db, &first, &stamp, &base, &Placement::Next)?;
        assert_eq!(to, root.join("0001.pdf"));
        assert!(!first.exists());
        assert_eq!(fs::read_to_string(&to)?, "pierwszy");
        let numbered = changes::data(&conn, "A")?;
        assert_eq!(numbered["archiveLocation"], "0001");
        assert_eq!(changes::history(&conn, "A")?[0], base);
        let (second, stamp) = put(&inbox, "drugi.pdf", "drugi")?;
        assert!(attach(&db, &second, &stamp, &base, &Placement::Next).is_err());
        assert!(second.is_file());
        let to = attach(&db, &second, &stamp, &numbered, &Placement::Next)?;
        assert_eq!(to, root.join("0001a.pdf"));
        assert_eq!(changes::data(&conn, "A")?, numbered);
        let (same, stamp) = put(&inbox, "taki sam.pdf", "drugi")?;
        let identical = Placement::Replace(root.join("0001a.pdf"));
        assert!(attach(&db, &same, &stamp, &numbered, &identical).is_err());
        assert!(same.is_file());
        fs::create_dir(root.join("bin"))?;
        fs::write(root.join("bin/0001.pdf"), "dawny")?;
        let (third, stamp) = put(&inbox, "trzeci.pdf", "trzeci")?;
        let replace = Placement::Replace(root.join("0001.pdf"));
        let to = attach(&db, &third, &stamp, &numbered, &replace)?;
        assert_eq!(to, root.join("0001.pdf"));
        assert!(!third.exists());
        assert_eq!(fs::read_to_string(&to)?, "trzeci");
        assert_eq!(
            fs::read_to_string(root.join("bin/0001 (2).pdf"))?,
            "pierwszy"
        );
        assert_eq!(fs::read_to_string(root.join("bin/0001.pdf"))?, "dawny");
        assert_eq!(fs::read_to_string(root.join("0001a.pdf"))?, "drugi");
        assert_eq!(changes::data(&conn, "A")?, numbered);
        let count: i64 = conn.query_row("SELECT count(*) FROM inbox_move", [], |r| r.get(0))?;
        assert_eq!(count, 0);
        Ok(())
    }

    #[test]
    fn attach_keeps_numbered_record_and_numbers_abstract_type() -> Result<()> {
        let (_dir, db, root, inbox) = attach_fixture()?;
        let conn = changes::database(&db)?;
        let numbered_id = changes::create(
            &db,
            "book",
            "Z numerem",
            None,
            1,
            false,
            &Default::default(),
        )?;
        let numbered = changes::data(&conn, &numbered_id)?;
        let history_before = changes::history(&conn, &numbered_id)?.len();
        let (pdf, stamp) = put(&inbox, "gotowy.pdf", "tresc-1")?;
        let to = attach(&db, &pdf, &stamp, &numbered, &Placement::Next)?;
        assert_eq!(to, root.join("0001.pdf"));
        assert!(!pdf.exists());
        assert_eq!(fs::read_to_string(&to)?, "tresc-1");
        assert_eq!(changes::data(&conn, &numbered_id)?, numbered);
        assert_eq!(changes::history(&conn, &numbered_id)?.len(), history_before);

        let email_id = changes::create(&db, "email", "List", None, 2, false, &Default::default())?;
        let mut unnumbered = changes::data(&conn, &email_id)?;
        unnumbered["abstractNote"] = json!("Uwaga");
        changes::save(&db, &changes::data(&conn, &email_id)?, unnumbered)?;
        let before = changes::data(&conn, &email_id)?;
        let (mail_pdf, stamp) = put(&inbox, "list.pdf", "tresc-mail")?;
        let to = attach(&db, &mail_pdf, &stamp, &before, &Placement::Next)?;
        assert_eq!(to, root.join("0002.pdf"));
        assert!(!mail_pdf.exists());
        let after = changes::data(&conn, &email_id)?;
        assert_eq!(after["abstractNote"], "0002\nUwaga");
        assert!(after["archiveLocation"].is_null());
        assert_eq!(changes::history(&conn, &email_id)?[0], before);
        Ok(())
    }

    #[test]
    fn locked_replaced_pdf_resumes_once_without_retiring_the_new_file() -> Result<()> {
        let (_dir, db, root, inbox) = attach_fixture()?;
        let conn = changes::database(&db)?;
        let (first, stamp) = put(&inbox, "a.pdf", "stary")?;
        attach(
            &db,
            &first,
            &stamp,
            &changes::data(&conn, "B")?,
            &Placement::Next,
        )?;
        let numbered = changes::data(&conn, "B")?;
        let old = root.join("0001.pdf");
        let lock = fs::OpenOptions::new().read(true).share_mode(1).open(&old)?;
        let (next, stamp) = put(&inbox, "b.pdf", "nowy")?;
        let replace = Placement::Replace(old.clone());
        assert!(attach(&db, &next, &stamp, &numbered, &replace).is_err());
        assert!(next.is_file());
        assert_eq!(fs::read_to_string(&old)?, "stary");
        let (_, failed) = resume(&db)?;
        assert_eq!(failed.len(), 1);
        assert!(failed[0].1.contains("podmian"));
        drop(lock);
        resume(&db)?;
        resume(&db)?;
        assert!(!next.exists());
        assert_eq!(fs::read_to_string(&old)?, "nowy");
        assert_eq!(fs::read_dir(root.join("bin"))?.count(), 1);
        assert_eq!(fs::read_to_string(root.join("bin/0001.pdf"))?, "stary");
        Ok(())
    }

    #[test]
    fn recovery_verifies_content_when_file_ids_change() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let source = dir.path().join("source.pdf");
        let destination = dir.path().join("0001.pdf");
        fs::write(&source, b"good")?;
        fs::copy(&source, &destination)?;
        let mut job = Pending {
            sha256: Some(digest(&fs::File::open(&source)?)?),
            source_stamp: Stamp::read(&source)?,
            stage_stamp: Stamp::read(&source)?,
            stage: dir.path().join("staging"),
            source,
            destination,
            replaced: None,
        };
        verify_destination(&job, &fs::File::open(&job.destination)?)?;
        fs::write(&job.destination, b"fake")?;
        assert!(verify_destination(&job, &fs::File::open(&job.destination)?).is_err());
        job.sha256 = None;
        assert!(verify_destination(&job, &fs::File::open(&job.destination)?).is_err());
        fs::copy(&job.source, &job.destination)?;
        verify_destination(&job, &fs::File::open(&job.destination)?)?;
        Ok(())
    }

    #[test]
    fn locked_source_resumes_without_a_second_publication() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let db = dir.path().join("db");
        let root = dir.path().join("materials");
        fs::create_dir(&root)?;
        let mut lib = crate::Library::open(&db, true)?;
        lib.materials.configure(&db, &root)?;
        let path = dir.path().join("incoming.pdf");
        fs::write(&path, crate::pdf::tests::fixture())?;
        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&path)?;
        let stamp = Stamp::read(&path)?;
        let doc = json!({"itemType":"document","title":"Test","creators":[],"tags":[],"collections":[],"relations":{}});
        assert!(accept(&db, &path, &stamp, doc.clone(), Updates::empty()).is_err());
        assert!(!root.join("0001.pdf").exists() && path.is_file());
        assert!(accept(&db, &path, &stamp, doc, Updates::empty()).is_err());
        drop(lock);
        resume(&db)?;
        resume(&db)?;
        assert!(!path.exists() && !root.join("0002.pdf").exists());
        assert_eq!(
            fs::read(root.join("0001.pdf"))?,
            crate::pdf::tests::fixture().as_bytes()
        );
        assert_eq!(crate::Library::open(&db, true)?.publications.len(), 4);
        Ok(())
    }
}

pub fn accept(
    db_path: &Path,
    source: &Path,
    expected: &Stamp,
    mut record: Value,
    updates: Updates<'_>,
) -> Result<(u16, String)> {
    ensure!(
        record[crate::editor::title_field(&record)]
            .as_str()
            .is_some_and(|s| !s.trim().is_empty()),
        "Uzupełnij tytuł opisu."
    );
    let mut db = changes::database(db_path)?;
    let root = PathBuf::from(
        db.query_row("SELECT path FROM material_root WHERE id=1", [], |r| {
            r.get::<_, String>(0)
        })
        .context("Najpierw wskaż katalog materiałów.")?,
    );
    ensure!(
        file_jobs::identity(source.parent().context("Brak folderu źródłowego.")?)?
            != file_jobs::identity(&root)?,
        "Folder importowy musi być osobny."
    );
    let mut input = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(source)?;
    ensure!(
        Stamp::from_handle(&input)? == *expected,
        "PDF zmienił się. Uruchom import ponownie."
    );
    let sha256 = digest(&input)?;
    let stage = if expected.identity.0 == file_jobs::identity(&root)?.0 {
        None
    } else {
        input.rewind()?;
        let mut stage = tempfile::Builder::new()
            .prefix(".librarian-")
            .suffix(".part")
            .tempfile_in(&root)?;
        ensure!(
            io::copy(&mut input, stage.as_file_mut())? == expected.bytes,
            "Kopiowanie PDF nie zostało zakończone."
        );
        stage.as_file().sync_all()?;
        Some(stage.into_temp_path())
    };
    let key = source.to_str().context("Nieprawidłowa ścieżka PDF.")?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    ensure!(
        !tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM inbox_move WHERE source=?)",
            [key],
            |r| r.get::<_, bool>(0)
        )?,
        "Plik ma już zatwierdzony import. Wznów import."
    );
    let materials = Materials::load(&tx)?;
    ensure!(
        materials.root.as_ref() == Some(&root) && materials.error.is_none(),
        "Katalog materiałów zmienił się lub jest niedostępny."
    );
    let number = changes::next_number(&tx, &materials.files)?;
    let destination = root.join(format!("{number:04}.pdf"));
    ensure!(!destination.try_exists()?, "Numer materiału został zajęty.");
    let id = changes::new_key(&tx)?;
    record["key"] = json!(id);
    record["version"] = json!(0);
    changes::set_import_number(&mut record, number)?;
    changes::edit(&tx, &Value::Null, record)?;
    updates.apply(&tx)?;
    let job = Pending {
        sha256: Some(sha256),
        source: source.into(),
        source_stamp: expected.clone(),
        stage: stage
            .as_ref()
            .map_or_else(|| source.into(), |p| p.to_path_buf()),
        stage_stamp: match &stage {
            Some(p) => Stamp::read(p)?,
            None => expected.clone(),
        },
        destination,
        replaced: None,
    };
    tx.execute(
        "INSERT INTO inbox_move VALUES(?,?)",
        params![key, serde_json::to_string(&job)?],
    )?;
    tx.commit()?;
    if let Some(stage) = stage {
        stage.keep()?;
    }
    drop(input);
    finish(&mut db, key)?;
    Ok((number, id))
}

/// Store an inbox PDF under the number of the existing description `base`.
///
/// A description without a number receives the next free one in the same
/// transaction as the journal entry. Returns the destination of the PDF.
pub fn attach(
    db_path: &Path,
    source: &Path,
    expected: &Stamp,
    base: &Value,
    placement: &Placement,
) -> Result<PathBuf> {
    let id = base["key"].as_str().context("Brak klucza opisu.")?;
    let mut db = changes::database(db_path)?;
    let root = PathBuf::from(
        db.query_row("SELECT path FROM material_root WHERE id=1", [], |r| {
            r.get::<_, String>(0)
        })
        .context("Najpierw wskaż katalog materiałów.")?,
    );
    ensure!(
        file_jobs::identity(source.parent().context("Brak folderu źródłowego.")?)?
            != file_jobs::identity(&root)?,
        "Folder importowy musi być osobny."
    );
    let mut input = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(source)?;
    ensure!(
        Stamp::from_handle(&input)? == *expected,
        "PDF zmienił się. Uruchom import ponownie."
    );
    let sha256 = digest(&input)?;
    let replaced = match placement {
        Placement::Next => None,
        Placement::Replace(path) => {
            ensure!(
                path.parent() == Some(root.as_path()) && crate::material_view::is_pdf(path),
                "Podmieniany plik musi być PDF-em z Katalogu."
            );
            let old = fs::File::open(path)
                .with_context(|| format!("Nie można otworzyć {}.", path.display()))?;
            let replaced = Replaced {
                stamp: Stamp::from_handle(&old)?,
                sha256: digest(&old)?,
            };
            ensure!(
                replaced.sha256 != sha256,
                "Ten PDF jest identyczny z {}. Podmiana niczego nie zmieni.",
                crate::material_view::filename(path)
            );
            Some((path.clone(), replaced))
        }
    };
    let stage = if expected.identity.0 == file_jobs::identity(&root)?.0 {
        None
    } else {
        input.rewind()?;
        let mut stage = tempfile::Builder::new()
            .prefix(".librarian-")
            .suffix(".part")
            .tempfile_in(&root)?;
        ensure!(
            io::copy(&mut input, stage.as_file_mut())? == expected.bytes,
            "Kopiowanie PDF nie zostało zakończone."
        );
        stage.as_file().sync_all()?;
        Some(stage.into_temp_path())
    };
    let key = source.to_str().context("Nieprawidłowa ścieżka PDF.")?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    ensure!(
        !tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM inbox_move WHERE source=?)",
            [key],
            |r| r.get::<_, bool>(0)
        )?,
        "Plik ma już zatwierdzony import. Wznów import."
    );
    let materials = Materials::load(&tx)?;
    ensure!(
        materials.root.as_ref() == Some(&root) && materials.error.is_none(),
        "Katalog materiałów zmienił się lub jest niedostępny."
    );
    ensure!(
        changes::data(&tx, id)? == *base,
        "Opis zmienił się. Wybierz go ponownie."
    );
    ensure!(
        base["deleted"] != 1
            && !tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM trash WHERE item=?)",
                [id],
                |r| r.get::<_, bool>(0)
            )?,
        "Opis jest w koszu."
    );
    if let Some(problem) = materials.problems.get(id) {
        anyhow::bail!("{problem}. Najpierw popraw numer opisu.");
    }
    let number = match materials.numbers.get(id) {
        Some(crate::materials::Number::Valid(n)) => *n,
        Some(crate::materials::Number::Invalid(s)) => {
            anyhow::bail!("Nieprawidłowe pole „Miejsce w archiwum”: {s}")
        }
        _ => {
            let n = changes::next_number(&tx, &materials.files)?;
            let mut numbered = base.clone();
            changes::set_catalog_number(&mut numbered, n, base)?;
            changes::edit(&tx, base, numbered)?;
            n
        }
    };
    let destination = match &replaced {
        None => file_jobs::next_variant(
            &root,
            number,
            Path::new("nowy.pdf"),
            &mut Default::default(),
        )?,
        Some((path, old)) => {
            ensure!(
                crate::materials::material_number(path, false) == Some(number),
                "Podmieniany PDF nie należy do tego opisu."
            );
            ensure!(
                Stamp::read(path)? == old.stamp,
                "Podmieniany PDF zmienił się. Wybierz go ponownie."
            );
            path.clone()
        }
    };
    let job = Pending {
        sha256: Some(sha256),
        source: source.into(),
        source_stamp: expected.clone(),
        stage: stage
            .as_ref()
            .map_or_else(|| source.into(), |p| p.to_path_buf()),
        stage_stamp: match &stage {
            Some(p) => Stamp::read(p)?,
            None => expected.clone(),
        },
        destination: destination.clone(),
        replaced: replaced.map(|(_, old)| old),
    };
    tx.execute(
        "INSERT INTO inbox_move VALUES(?,?)",
        params![key, serde_json::to_string(&job)?],
    )?;
    tx.commit()?;
    if let Some(stage) = stage {
        stage.keep()?;
    }
    drop(input);
    finish(&mut db, key)?;
    Ok(destination)
}
