//! Amer Launcher: a verified copy of all saves outside the data folder,
//! made before a clean install deletes anything. The copy keeps the layout of
//! a data folder (`<title>/saves`), so **Saves** can import it again.
use super::*;
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Exported {
    pub(crate) path: PathBuf,
    pub(crate) slots: usize,
}

/// Symbolic links and, on Windows, any other reparse point such as a junction.
pub(crate) fn is_link(meta: &fs::Metadata) -> bool {
    linked(meta)
}

type Contents = BTreeMap<PathBuf, (u64, String)>;

fn contents(root: &Path) -> Result<Contents> {
    let mut found = Contents::new();
    let mut pending = vec![root.to_owned()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).with_context(|| format!("Reading {}", dir.display()))? {
            let entry = entry?;
            let path = entry.path();
            let meta = entry.metadata()?;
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

/// Copies every save to a new folder in `parent` and compares the copy with
/// the original byte for byte. `None` when there are no saves. A failed or
/// different copy is an error, and leaves no folder behind.
pub(crate) fn export(data_dir: &Path, parent: &Path, date: &str) -> Result<Option<Exported>> {
    ensure!(
        date.len() == 10
            && date.bytes().enumerate().all(|(i, b)| if matches!(i, 4 | 7) { b == b'-' } else { b.is_ascii_digit() }),
        "Invalid backup date"
    );
    let saves = data_dir.join(TITLE).join("saves");
    if !regular_directory(&saves)? {
        return Ok(None);
    }
    let original = contents(&saves)?;
    if original.is_empty() {
        return Ok(None);
    }
    ensure!(
        !parent.starts_with(&saves),
        "The backup folder is inside the saves folder: {}",
        parent.display()
    );
    fs::create_dir_all(parent).with_context(|| format!("Creating {}", parent.display()))?;
    let staging = tempfile::tempdir_in(parent)
        .with_context(|| format!("Creating a backup folder in {}", parent.display()))?;
    let title = staging.path().join(TITLE);
    fs::create_dir(&title)?;
    copy_tree(&saves, &title.join("saves")).context("Backing up your saves")?;
    ensure!(
        contents(&title.join("saves"))? == original && contents(&saves)? == original,
        "The save backup does not match your saves"
    );
    let base = format!("Amer Backup {date}");
    let path = (1..1000)
        .map(|n| parent.join(if n == 1 { base.clone() } else { format!("{base} ({n})") }))
        .find(|path| fs::symlink_metadata(path).is_err_and(|e| e.kind() == io::ErrorKind::NotFound))
        .context("Too many backups for one day")?;
    fs::rename(staging.path(), &path).with_context(|| format!("Creating {}", path.display()))?;
    Ok(Some(Exported { slots: story_slots(&saves).0, path }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn save(data: &Path, slot: &str, body: &str) {
        let dir = data.join(TITLE).join("saves/user/title").join(slot);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("0"), body).unwrap();
    }

    #[test]
    fn exports_a_complete_copy_that_the_importer_accepts() {
        let temp = tempfile::tempdir().unwrap();
        let (data, down) = (temp.path().join("data"), temp.path().join("Downloads"));
        save(&data, "SARC0001", "one");
        save(&data, "SARC0002", "two");
        let first = export(&data, &down, "2026-12-22").unwrap().unwrap();
        assert_eq!(first.path, down.join("Amer Backup 2026-12-22"));
        let saves = first.path.join(TITLE).join("saves");
        assert_eq!(contents(&saves).unwrap(), contents(&data.join(TITLE).join("saves")).unwrap());
        assert_eq!(find::locate(&first.path), [saves.clone()]);
        // A second one the same day never replaces the first.
        let second = export(&data, &down, "2026-12-22").unwrap().unwrap();
        assert_eq!(second.path, down.join("Amer Backup 2026-12-22 (2)"));
        assert_eq!(fs::read_dir(&down).unwrap().count(), 2);
    }

    #[test]
    fn no_saves_is_not_a_backup_and_a_bad_target_is_an_error() {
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
