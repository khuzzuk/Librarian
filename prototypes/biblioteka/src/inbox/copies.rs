use super::{Row, Stamp, storage::digest};
use crate::{material_view::is_pdf, materials::material_number};
use anyhow::{Context, Result};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs,
    path::{Path, PathBuf},
};

pub(super) type Previous = HashMap<PathBuf, (Option<Stamp>, String)>;

fn candidates(
    folder: &Path,
    number: Option<u16>,
    sizes: &BTreeSet<u64>,
    files: &mut BTreeMap<u64, Vec<(u16, PathBuf)>>,
) -> Result<()> {
    for entry in fs::read_dir(folder)
        .with_context(|| format!("Nie można odczytać folderu {}.", folder.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        let Some(n) = number.or_else(|| material_number(&path, kind.is_dir())) else {
            continue;
        };
        if kind.is_dir() {
            candidates(&path, Some(n), sizes, files)?;
        } else if kind.is_file() && is_pdf(&path) {
            let size = entry.metadata()?.len();
            if sizes.contains(&size) {
                files.entry(size).or_default().push((n, path));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbered_materials_match_by_contents_across_names() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().join("materiały");
        fs::create_dir_all(root.join("0052"))?;
        let path = dir.path().join("Pomoce_dla_graczy.pdf");
        fs::write(&path, "abcd")?;
        fs::write(root.join("2435.pdf"), "abcd")?;
        fs::write(root.join("2447.pdf"), "abce")?;
        fs::write(root.join("0052").join("Dodatek.PDF"), "abcd")?;
        let mut rows = [Row::new(path)];
        check(&mut rows, Some(&root), &Previous::new());
        assert_eq!(
            rows[0].copy_notice,
            "Identyczny PDF jest już w materiałach (sygn. 0052, sygn. 2435)."
        );
        Ok(())
    }
}

fn hash(path: &Path) -> Result<[u8; 32]> {
    fs::File::open(path)
        .map_err(anyhow::Error::from)
        .and_then(|f| digest(&f))
        .with_context(|| format!("Nie można porównać pliku {}.", path.display()))
}

pub(super) fn check(rows: &mut [Row], root: Option<&Path>, previous: &Previous) {
    let Some(root) = root else { return };
    let mut pending = Vec::new();
    for row in rows {
        if let Some((stamp, notice)) = previous.get(&row.path)
            && stamp == &row.stamp
        {
            row.copy_notice.clone_from(notice);
        } else if let Ok(meta) = fs::metadata(&row.path) {
            pending.push((meta.len(), row));
        }
    }
    if pending.is_empty() {
        return;
    }
    let sizes = pending.iter().map(|(size, _)| *size).collect();
    let mut files = BTreeMap::new();
    if let Err(e) = candidates(root, None, &sizes, &mut files) {
        for (_, row) in pending {
            row.copy_notice = format!("Nie udało się sprawdzić kopii w katalogu materiałów. {e}");
        }
        return;
    }
    let mut hashes = HashMap::new();
    for (size, row) in pending {
        let Some(matches) = files.get(&size) else {
            continue;
        };
        let result = (|| -> Result<BTreeSet<u16>> {
            let source = hash(&row.path)?;
            let mut numbers = BTreeSet::new();
            for (n, path) in matches {
                let signature = match hashes.entry(path) {
                    std::collections::hash_map::Entry::Occupied(e) => *e.get(),
                    std::collections::hash_map::Entry::Vacant(e) => *e.insert(hash(path)?),
                };
                if signature == source {
                    numbers.insert(*n);
                }
            }
            Ok(numbers)
        })();
        row.copy_notice = match result {
            Ok(ns) if !ns.is_empty() => format!(
                "Identyczny PDF jest już w materiałach ({}).",
                ns.into_iter()
                    .map(|n| format!("sygn. {n:04}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Ok(_) => String::new(),
            Err(e) => e.to_string(),
        };
    }
}
