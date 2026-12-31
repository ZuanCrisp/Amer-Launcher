//! A verified copy of all saves outside the data folder, made before **Clean install** deletes anything. It keeps the
//! layout of a data folder (`<title>/saves`), so **PC Setup → Saves** can import it again.
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::saves::{TITLE, linked};

#[derive(Debug, Clone, Serialize)]
pub(crate) struct Exported {
    pub(crate) path: PathBuf,
    pub(crate) files: usize,
}

type Contents = BTreeMap<PathBuf, (u64, String)>;

/// Every file below `root` with its size and SHA-256. A link is an error: what it leads to is not a save.
pub(crate) fn contents(root: &Path) -> Result<Contents> {
    let mut found = Contents::new();
    let mut pending = vec![root.to_owned()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).with_context(|| format!("Reading {}", dir.display()))? {
            let path = entry?.path();
            let meta = fs::symlink_metadata(&path)?;
            ensure!(!linked(&meta), "Unexpected link at {}", path.display());
            if meta.is_dir() {
                pending.push(path);
                continue;
            }
            let mut file = fs::File::open(&path).with_context(|| format!("Opening {}", path.display()))?;
            let mut hash = Sha256::new();
            let size = io::copy(&mut file, &mut hash)?;
            found.insert(path.strip_prefix(root)?.to_owned(), (size, format!("{:x}", hash.finalize())));
        }
    }
    Ok(found)
}

/// Copies every save to a new folder in `parent` and compares the copy with the original. `None` when there are no
/// saves. A failed or different copy is an error, and leaves no folder behind.
pub(crate) fn export(data: &Path, parent: &Path, date: &str) -> Result<Option<Exported>> {
    ensure!(
        date.len() == 10
            && date.bytes().enumerate().all(|(i, b)| if matches!(i, 4 | 7) { b == b'-' } else { b.is_ascii_digit() }),
        "Invalid backup date"
    );
    let saves = data.join(TITLE).join("saves");
    match fs::symlink_metadata(&saves) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e).with_context(|| format!("Reading {}", saves.display())),
        Ok(meta) => ensure!(meta.is_dir() && !linked(&meta), "Expected a regular directory at {}", saves.display()),
    }
    let original = contents(&saves)?;
    if original.is_empty() {
        return Ok(None);
    }
    ensure!(!parent.starts_with(&saves), "The backup folder is inside the saves folder: {}", parent.display());
    fs::create_dir_all(parent).with_context(|| format!("Creating {}", parent.display()))?;
    let staging = tempfile::tempdir_in(parent).with_context(|| format!("Creating a backup folder in {}", parent.display()))?;
    let copy = staging.path().join(TITLE).join("saves");
    for rel in original.keys() {
        let to = copy.join(rel);
        fs::create_dir_all(to.parent().context("No folder")?)?;
        fs::copy(saves.join(rel), &to).with_context(|| format!("Backing up {}", rel.display()))?;
    }
    ensure!(
        contents(&copy)? == original && contents(&saves)? == original,
        "The save backup does not match your saves"
    );
    let base = format!("Amer Backup {date}");
    let path = (1..1000)
        .map(|n| parent.join(if n == 1 { base.clone() } else { format!("{base} ({n})") }))
        .find(|path| fs::symlink_metadata(path).is_err_and(|e| e.kind() == io::ErrorKind::NotFound))
        .context("Too many backups for one day")?;
    fs::rename(staging.path(), &path).with_context(|| format!("Creating {}", path.display()))?;
    Ok(Some(Exported { files: original.len(), path }))
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn save(data: &Path, slot: &str, body: &str) {
        let dir = data.join(TITLE).join("saves/user/title").join(slot);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("0"), body).unwrap();
    }

    #[test]
    fn amer_exports_a_complete_copy_that_tequila_finds_again() {
        let temp = tempfile::tempdir().unwrap();
        let (data, down) = (temp.path().join("data"), temp.path().join("Downloads"));
        save(&data, "SARC0001", "one");
        save(&data, "SARC0002", "two");
        let first = export(&data, &down, "2026-12-22").unwrap().unwrap();
        assert_eq!((first.path.clone(), first.files), (down.join("Amer Backup 2026-12-22"), 2));
        assert_eq!(contents(&first.path.join(TITLE).join("saves")).unwrap(), contents(&data.join(TITLE).join("saves")).unwrap());
        assert!(crate::saves::resolve_saves_dir(&first.path).is_ok());
        // A second one the same day never replaces the first.
        let second = export(&data, &down, "2026-12-22").unwrap().unwrap();
        assert_eq!(second.path, down.join("Amer Backup 2026-12-22 (2)"));
        assert_eq!(fs::read_dir(&down).unwrap().count(), 2);
    }

    #[test]
    fn amer_makes_no_empty_backup_and_refuses_a_bad_target() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("data");
        assert!(export(&data, temp.path(), "2026-12-22").unwrap().is_none());
        fs::create_dir_all(data.join(TITLE).join("saves")).unwrap();
        assert!(export(&data, temp.path(), "2026-12-22").unwrap().is_none());
        save(&data, "SARC0001", "one");
        let file = temp.path().join("file");
        fs::write(&file, b"").unwrap();
        assert!(export(&data, &file, "2026-12-22").is_err());
        assert!(export(&data, temp.path(), "../../../xx").is_err());
        assert!(export(&data, &data.join(TITLE).join("saves"), "2026-12-22").is_err());
    }
}
