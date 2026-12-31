//! Amer's save system, from the launcher Amer had on VODKA (GPL-3.0): larp.exe keeps its saves in the same
//! layout. An import copies the whole tree on the destination volume first, and only the final two renames
//! touch the saves in use. A failed second rename rolls the first one back.

use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
    time::SystemTime,
};

use anyhow::{Context, Result, bail, ensure};

#[allow(dead_code)]
#[path = "saves/layout.rs"]
pub(crate) mod save_layout;

pub(crate) const TITLE: &str = "7952987A";

// The game shows only the saves of its own profile and configuration.
const PROFILE: &str = "0009000000000001";
const CONFIGURATION: &str = "00000000-0000-0000-0000-00007952987a";
// It copies this one over at its start while its own configuration is empty.
const OLD_CONFIGURATION: &str = "00000000-0000-0000-0000-000000000000";

use save_layout::linked;
use serde::{Deserialize, Serialize};

pub(crate) mod backup;
pub(crate) mod export;
pub(crate) mod find;

pub(crate) enum Reason {
    Manual,
    Import(String),
    Restore,
}

impl Reason {
    fn description(&self) -> String {
        match self {
            Self::Manual => "Manual backup".into(),
            Self::Import(source) => format!("Before import from {source}"),
            Self::Restore => "Before restore".into(),
        }
    }

    fn collision(&self) -> &'static str {
        match self {
            Self::Import(_) => "Backup already exists. Please retry the import.",
            _ => "Backup already exists. Please retry.",
        }
    }
}

pub(crate) fn plain_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_dir() && !linked(&m))
}

fn data_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file() && !linked(&m) && m.len() > 0)
}

// Discovery is best effort. Import separately requires every entry to copy.
fn entries(dir: &Path) -> impl Iterator<Item = fs::DirEntry> {
    fs::read_dir(dir).into_iter().flatten().flatten()
}

fn modified_seconds(path: &Path) -> Option<u64> {
    fs::metadata(path)
        .ok()?
        .modified()
        .ok()?
        .duration_since(SystemTime::UNIX_EPOCH)
        .ok()
        .map(|d| d.as_secs())
}

#[derive(Debug)]
struct Story {
    name: String,
    newest: Option<u64>,
    label: Option<String>,
    version: Option<PathBuf>,
}

/// Use the runtime's readable version and display name, without migration or cleanup.
fn story(slot: &fs::DirEntry) -> Option<Story> {
    let file = slot.file_name();
    let name = file.to_str()?;
    if !name.starts_with("SARC") || name.contains('.') || !plain_dir(&slot.path()) {
        return None;
    }
    if !name.contains('~') {
        let legacy = save_layout::legacy_name(name)?;
        let versioned = save_layout::container_dir(slot.path().parent()?, &legacy);
        if versioned.try_exists().ok()? {
            // A committed or torn version takes precedence over the legacy folder.
            if !plain_dir(&versioned) {
                return None;
            }
            for child in fs::read_dir(&versioned).ok()? {
                if save_layout::version_number(child.ok()?.file_name().to_str()?).is_some() {
                    return None;
                }
            }
        }
        let contents = save_layout::legacy_contents(&slot.path()).ok()?;
        let newest = contents
            .blobs
            .into_iter()
            .filter(|(_, _, size)| *size > 0)
            .map(|(_, path, _)| modified_seconds(&path))
            .max()?;
        return Some(Story {
            name: legacy,
            newest,
            label: contents.display,
            version: None,
        });
    }

    let (path, manifest) = current_version(&slot.path()).ok()??;
    (!manifest.blobs.is_empty() && data_file(&path.join("0"))).then(|| Story {
        name: manifest.name,
        newest: modified_seconds(&path.join(save_layout::MANIFEST)),
        label: Some(manifest.display),
        version: Some(path),
    })
}

/// Read-only counterpart of xgamesave::current. A first write may have only
/// a staged version. Once a version number is occupied, one must be readable.
fn current_version(dir: &Path) -> io::Result<Option<(PathBuf, save_layout::Manifest)>> {
    let mut versions = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if let Some(n) = save_layout::version_number(&entry.file_name().to_string_lossy()) {
            versions.push((n, entry.path()));
        }
    }
    if versions.is_empty() {
        return Ok(None);
    }
    versions.sort_unstable_by_key(|(n, _)| std::cmp::Reverse(*n));
    for (_, path) in versions {
        // A torn version permits fallback. A read error stops recovery.
        if let Some(manifest) = save_layout::complete_manifest(&path)? {
            return Ok(Some((path, manifest)));
        }
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "no complete committed save version",
    ))
}

// A slot name is only unique within its profile and title. Keep these separate
// from storage names (legacy and versioned directories can denote the same slot).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Slot {
    profile: String,
    title: String,
    name: String,
}

#[derive(Debug, Default)]
struct Inventory {
    slots: BTreeMap<Slot, SlotStorage>,
    newest: Option<u64>,
    label: Option<String>,
}

#[derive(Debug)]
struct SlotStorage {
    root: PathBuf,
    version: Option<PathBuf>,
}

fn inventory(saves: &Path) -> Inventory {
    let mut result = Inventory::default();
    if !plain_dir(saves) {
        return result;
    }
    for profile in entries(saves).filter(|e| plain_dir(&e.path())) {
        for title in entries(&profile.path()).filter(|e| plain_dir(&e.path())) {
            add_slots(&title.path(), &mut result);
        }
    }
    result
}

fn add_slots(title: &Path, result: &mut Inventory) {
    let name = |dir: Option<&Path>| {
        let name = dir.and_then(Path::file_name).unwrap_or_default();
        name.to_string_lossy().into_owned()
    };
    for entry in entries(title) {
        let Some(story) = story(&entry) else { continue };
        if story.newest > result.newest {
            result.newest = story.newest;
            result.label = story.label.filter(|s| !s.trim().is_empty());
        } else if story.newest == result.newest {
            // Don't guess which of two equally recent slots to label.
            result.label = None;
        }
        result.slots.insert(
            Slot {
                profile: name(title.parent()),
                title: name(Some(title)),
                name: story.name,
            },
            SlotStorage {
                root: entry.path(),
                version: story.version,
            },
        );
    }
}

/// The data folder, with the game's own folder in it.
fn data_root(data_dir: &Path) -> Result<PathBuf> {
    fs::create_dir_all(data_dir.join(TITLE)).with_context(|| format!("Creating {}", data_dir.display()))?;
    Ok(data_dir.to_owned())
}

/// The part of the inventory that the game shows.
fn playable(saves: &Path) -> Inventory {
    let mut result = Inventory::default();
    let profile = saves.join(PROFILE);
    let mut title = profile.join(CONFIGURATION);
    if entries(&title).next().is_none() {
        title = profile.join(OLD_CONFIGURATION);
    }
    if [saves, &profile, &title].into_iter().all(plain_dir) {
        add_slots(&title, &mut result);
    }
    result
}

/// Slots the game shows, their newest date, and the number of other slots.
pub(crate) fn shown_slots(saves: &Path) -> (usize, u64, usize) {
    let shown = playable(saves);
    let slots = shown.slots.len();
    let others = story_slots(saves).0.saturating_sub(slots);
    (slots, shown.newest.unwrap_or_default(), others)
}

pub(crate) fn story_slots(saves: &Path) -> (usize, u64) {
    let found = inventory(saves);
    (found.slots.len(), found.newest.unwrap_or_default())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentSaves {
    data_dir: PathBuf,
    path: PathBuf,
    slots: usize,
    other_profiles: usize,
    newest: Option<u64>,
    label: Option<String>,
}

pub(crate) fn current_saves(data_dir: &Path) -> Result<CurrentSaves> {
    let data_dir = data_root(data_dir)?;
    let path = data_dir.join(TITLE).join("saves");
    if regular_directory(&path)? {
        fs::read_dir(&path).with_context(|| format!("Reading {}", path.display()))?;
    }
    let found = playable(&path);
    Ok(CurrentSaves {
        data_dir,
        slots: found.slots.len(),
        other_profiles: shown_slots(&path).2,
        path,
        newest: found.newest,
        label: found.label,
    })
}

fn regular_directory(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            ensure!(
                meta.is_dir() && !linked(&meta),
                "Expected a regular directory at {}",
                path.display()
            );
            Ok(true)
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e).with_context(|| format!("Checking {}", path.display())),
    }
}

// Unlike best-effort discovery, a staged scan must not skip unreadable entries.
fn staged_dirs(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut dirs = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            dirs.push(entry.path());
        }
    }
    Ok(dirs)
}

// Match xgamesave::versioned_folder. The readable prefix can be truncated
// by the writer, so the manifest parser checks the hash against the full name.
fn versioned_name(dir: &Path) -> Option<&str> {
    let (name, hash) = dir.file_name()?.to_str()?.rsplit_once('~')?;
    (hash.len() == 16 && hash.bytes().all(|b| b.is_ascii_hexdigit())).then_some(name)
}

fn legacy_save_name(dir: &Path) -> Option<String> {
    let name = save_layout::legacy_name(dir.file_name()?.to_str()?)?;
    let slot = name
        .strip_prefix("SARC")
        .is_some_and(|digits| digits.len() == 4 && digits.bytes().all(|b| b.is_ascii_digit()));
    (name == "Player" || slot).then_some(name)
}

fn validate_legacy(title: &Path, dir: &Path, name: &str) -> io::Result<()> {
    // Deletion must quarantine the legacy path even for a committed save.
    if !plain_dir(dir) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    // Migration leaves the legacy folder alone when a committed version
    // already owns this name. A staged write alone does not supersede it.
    let canonical = save_layout::container_dir(title, name);
    if canonical.try_exists()? && current_version(&canonical)?.is_some() {
        return Ok(());
    }
    save_layout::legacy_contents(dir).map(|_| ())
}

fn validate_staged_saves(saves: &Path) -> Result<()> {
    let mut unusable = Vec::new();
    for profile in staged_dirs(saves)? {
        for title in staged_dirs(&profile)? {
            // A file at a container path can block the runtime's next write.
            // Check every direct entry, including legacy names before migration.
            for entry in fs::read_dir(&title)? {
                let entry = entry?;
                let path = entry.path();
                if let Some(prefix) = versioned_name(&path) {
                    let name =
                        save_layout::legacy_name(prefix).unwrap_or_else(|| prefix.to_owned());
                    let blocked = if entry.file_type()?.is_dir() {
                        current_version(&path).is_err()
                    } else {
                        // A backup with a hash-like suffix need not occupy the
                        // actual container path the runtime will try to open.
                        save_layout::container_dir(&title, &name)
                            .as_os_str()
                            .eq_ignore_ascii_case(path.as_os_str())
                    };
                    if blocked {
                        unusable.push(name);
                    }
                } else if let Some(name) = legacy_save_name(&path)
                    && validate_legacy(&title, &path, &name).is_err()
                {
                    unusable.push(name);
                }
            }
        }
    }
    unusable.sort_unstable();
    unusable.dedup();
    ensure!(
        unusable.is_empty(),
        "Unusable save containers: {}. Choose another backup.",
        unusable.join(", ")
    );
    Ok(())
}

fn copy_tree(from: &Path, to: &Path) -> Result<u64> {
    // A mapped drive and its UNC path need not canonicalize alike. Never
    // descend into our own randomly named staging folder through an alias.
    let staging_name = to.parent().and_then(Path::file_name);
    let mut pending = vec![(from.to_owned(), to.to_owned())];
    let mut copied = 0;
    while let Some((dir, dest)) = pending.pop() {
        fs::create_dir(&dest).with_context(|| format!("Creating {}", dest.display()))?;
        for entry in fs::read_dir(&dir).with_context(|| format!("Reading {}", dir.display()))? {
            let entry = entry?;
            let target = dest.join(entry.file_name());
            // DirEntry::metadata does not follow symlinks.
            let metadata = entry.metadata()?;
            if linked(&metadata) || !(metadata.is_file() || metadata.is_dir()) {
                bail!(
                    "Choose a plain copy of your saves without links or special files. Found {}",
                    entry.path().display()
                );
            }
            if metadata.is_dir() {
                ensure!(
                    Some(entry.file_name().as_os_str()) != staging_name,
                    "Choose a save folder separate from the saves in use."
                );
                pending.push((entry.path(), target));
            } else {
                // Copy the contents into a fresh writable file. A read-only
                // backup must not lock the imported saves (pLexiiCoGrapher #1394).
                let source = entry.path();
                let mut input = fs::File::open(&source)
                    .with_context(|| format!("Opening {}", source.display()))?;
                let mut output = fs::File::create_new(&target)
                    .with_context(|| format!("Creating {}", target.display()))?;
                let bytes = io::copy(&mut input, &mut output)
                    .with_context(|| format!("Copying {}", source.display()))?;
                ensure!(
                    bytes == metadata.len(),
                    "Save changed while copying {}",
                    source.display()
                );
                // Keep the original save chronology across imports, backups and restores.
                output
                    .set_modified(metadata.modified()?)
                    .with_context(|| format!("Preserving the save date on {}", target.display()))?;
                copied += 1;
            }
        }
    }
    Ok(copied)
}

/// Use filesystem identity for case aliases, symlinks, junctions and mapped
/// drives. Check containment before creating even a staging directory.
pub(crate) fn separate_source(source: &Path, data_dir: &Path) -> Result<PathBuf> {
    ensure!(plain_dir(source), "No regular folder with saves at {}", source.display());
    let from = fs::canonicalize(source)?;
    let to = data_dir.join(TITLE).join("saves");
    let mut parent = to.as_path();
    while !parent.try_exists()? {
        // A drive that is gone cannot hold the source.
        let Some(next) = parent.parent() else {
            return Ok(from);
        };
        parent = next;
    }
    let resolved = fs::canonicalize(parent)?;
    if resolved.starts_with(&from)
        || (parent == to
            && (from.starts_with(&resolved) || larp_launcher::saves::canonical_identity(&from)? == larp_launcher::saves::canonical_identity(&resolved)?))
    {
        bail!("Choose a save folder separate from the saves in use.");
    }
    Ok(from)
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct FileRevision {
    secs: i64,
    nanos: u32,
    size: u64,
}

impl FileRevision {
    fn new(modified: SystemTime, size: u64) -> Self {
        // Normalize negative fractions too, so nanos is always in 0..1_000_000_000.
        let total = match modified.duration_since(SystemTime::UNIX_EPOCH) {
            Ok(elapsed) => elapsed.as_nanos() as i128,
            Err(before) => -(before.duration().as_nanos() as i128),
        };
        Self {
            secs: total.div_euclid(1_000_000_000) as i64,
            nanos: total.rem_euclid(1_000_000_000) as u32,
            size,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct SlotRevision {
    slot: Slot,
    files: BTreeMap<PathBuf, FileRevision>,
}

// Compare live blobs as well as manifests on the source and active trees so
// destination filesystems with coarser mtime precision (exFAT/FAT32) never
// falsely reject a confirmed import after staging.
fn revisions(inventory: &Inventory) -> Result<Vec<SlotRevision>> {
    let mut revisions = Vec::with_capacity(inventory.slots.len());
    for (slot, storage) in &inventory.slots {
        let live = storage.version.as_ref().unwrap_or(&storage.root);
        let mut files = BTreeMap::new();
        for entry in fs::read_dir(live)? {
            let entry = entry?;
            let metadata = entry.metadata()?;
            if metadata.is_file() && !linked(&metadata) {
                let name = entry.path().strip_prefix(&storage.root)?.to_owned();
                files.insert(name, FileRevision::new(metadata.modified()?, metadata.len()));
            }
        }
        revisions.push(SlotRevision {
            slot: slot.clone(),
            files,
        });
    }
    Ok(revisions)
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreview {
    /// The folder of profiles itself, whatever it is called.
    pub(crate) source: PathBuf,
    data_dir: PathBuf,
    slots: usize,
    newest: Option<u64>,
    current_newest: Option<u64>,
    older: bool,
    replaced_slots: Vec<Slot>,
    incoming_revisions: Vec<SlotRevision>,
    current_revisions: Vec<SlotRevision>,
}

fn comparison(
    source: &Path,
    data_dir: &Path,
    incoming: &Inventory,
    current: &Inventory,
) -> Result<ImportPreview> {
    Ok(ImportPreview {
        source: source.to_owned(),
        data_dir: data_dir.to_owned(),
        slots: incoming.slots.len(),
        newest: incoming.newest,
        current_newest: current.newest,
        older: matches!((incoming.newest, current.newest), (Some(a), Some(b)) if a < b),
        replaced_slots: incoming
            .slots
            .keys()
            .filter(|s| current.slots.contains_key(s))
            .cloned()
            .collect(),
        incoming_revisions: revisions(incoming)?,
        current_revisions: revisions(current)?,
    })
}

pub(crate) fn preview(source: &Path, data_dir: &Path) -> Result<ImportPreview> {
    let active = data_root(data_dir)?.join(TITLE).join("saves");
    regular_directory(&active)?;
    let incoming = inventory(&separate_source(source, data_dir)?);
    ensure!(
        !incoming.slots.is_empty(),
        "No story saves in {}",
        source.display()
    );
    comparison(source, data_dir, &incoming, &inventory(&active))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Imported {
    slots: usize,
    files: u64,
    backup_id: Option<String>,
    message: String,
}

// The original picker replaces a whole tree. The Saves page confirms a
// slot-level preview and carries over live slots absent from the source.
// Never merge version histories or use paths from the confirmation payload.
fn keep_other_slots(
    current: &Inventory,
    active: &Path,
    incoming: &Inventory,
    staged: &Path,
) -> Result<()> {
    for (slot, storage) in &current.slots {
        if incoming.slots.contains_key(slot) {
            continue;
        }
        let path = &storage.root;
        let dest = staged.join(path.strip_prefix(active)?);
        fs::create_dir_all(dest.parent().unwrap())?;
        copy_tree(path, &dest).with_context(|| format!("Keeping current slot {}", slot.name))?;
    }
    validate_staged_saves(staged)?;
    let merged = inventory(staged);
    for slot in current.slots.keys() {
        ensure!(
            merged.slots.contains_key(slot),
            "Cannot preserve save slot {}",
            slot.name
        );
    }
    Ok(())
}

fn import_with_staging_hook(
    source: &Path,
    data_dir: &Path,
    confirmed: Option<&ImportPreview>,
    label: Option<&str>,
    after_stage: impl FnOnce(&Path) -> Result<()>,
) -> Result<Imported> {
    let title = data_root(data_dir)?.join(TITLE);
    let active = title.join("saves");
    regular_directory(&active)?;
    let from = separate_source(source, data_dir)?;
    fs::create_dir_all(&title)?;
    let staging = tempfile::tempdir_in(&title)?;
    let staged = staging.path().join("saves");
    let files = copy_tree(&from, &staged).context("Copying the saves")?;
    after_stage(&staged)?;
    validate_staged_saves(&staged)?;
    let incoming = inventory(&staged);
    ensure!(
        !incoming.slots.is_empty(),
        "No story saves in {}",
        source.display()
    );
    if let Some(expected) = confirmed {
        // Compute incoming revisions from the source tree (`from`), not `staged`:
        // exFAT (10 ms) and FAT32 (2 s) truncate destination modification times
        // during staging, which would otherwise refuse every confirmed import.
        let source_inventory = inventory(&from);
        let current = inventory(&active);
        ensure!(
            *expected == comparison(source, data_dir, &source_inventory, &current)?,
            "Saves changed. Review the import again."
        );
        keep_other_slots(&current, &active, &incoming, &staged)?;
    }

    let name = label
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| source.display().to_string());
    let backup = backup::install(&staged, &title, Reason::Import(name))?;
    let note = backup.as_ref().map_or_else(String::new, |b| {
        format!(
            " Your previous saves were kept in {}.",
            b.path.display()
        )
    });
    Ok(Imported {
        slots: incoming.slots.len(),
        files,
        backup_id: backup.map(|b| b.id),
        message: format!("Imported {files} save files.{note}"),
    })
}

pub(crate) fn import(
    source: &Path,
    data_dir: &Path,
    confirmed: Option<&ImportPreview>,
    label: Option<&str>,
) -> Result<Imported> {
    import_with_staging_hook(source, data_dir, confirmed, label, |_| Ok(()))
}

fn install_or_restore(staged: &Path, to: &Path, backup: Option<&Path>, action: &str) -> Result<()> {
    if let Err(error) = fs::rename(staged, to) {
        if let Some(backup) = backup {
            fs::rename(backup, to).with_context(|| {
                format!(
                    "{action} failed ({error}). Restore your previous saves from {}",
                    backup.display()
                )
            })?;
        }
        return Err(error).with_context(|| format!("{action} at {}", to.display()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLOTS: &str = "0009000000000001/00000000-0000-0000-0000-00007952987a";

    fn save(saves: &Path, slot: &str, body: &str) {
        let dir = saves.join(SLOTS).join(slot);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("0"), body).unwrap();
    }

    fn read(saves: &Path, slot: &str) -> String {
        fs::read_to_string(saves.join(SLOTS).join(slot).join("0")).unwrap()
    }

    #[test]
    fn amer_import_replaces_only_the_same_slots_and_can_be_undone() {
        let temp = tempfile::tempdir().unwrap();
        let (data, old) = (temp.path().join("data"), temp.path().join("old/saves"));
        let own = data.join(TITLE).join("saves");
        save(&own, "SARC0001", "mine");
        save(&own, "SARC0002", "only here");
        save(&old, "SARC0001", "theirs");
        let plan = preview(&old, &data).unwrap();
        assert_eq!((plan.slots, plan.replaced_slots.len()), (1, 1));
        let done = import(&old, &data, Some(&plan), Some("Amer or VODKA")).unwrap();
        assert_eq!((read(&own, "SARC0001").as_str(), read(&own, "SARC0002").as_str()), ("theirs", "only here"));
        assert_eq!(read(&old, "SARC0001"), "theirs", "the source stays");
        let title = data.join(TITLE);
        let id = done.backup_id.unwrap();
        assert_eq!(backup::list(&title).unwrap()[0].reason, "Before import from Amer or VODKA");
        backup::restore(&title, &id).unwrap();
        assert_eq!(read(&own, "SARC0001"), "mine");
        assert_eq!(backup::list(&title).unwrap().len(), 2, "a restore keeps what it replaced");
    }

    #[test]
    fn amer_import_refuses_what_changed_since_it_was_shown() {
        let temp = tempfile::tempdir().unwrap();
        let (data, old) = (temp.path().join("data"), temp.path().join("old/saves"));
        save(&old, "SARC0001", "one");
        let plan = preview(&old, &data).unwrap();
        save(&old, "SARC0001", "changed");
        assert!(import(&old, &data, Some(&plan), None).is_err());
        assert_eq!(current_saves(&data).unwrap().slots, 0);
        // The launcher's own folder is never a source.
        save(&data.join(TITLE).join("saves"), "SARC0001", "mine");
        assert!(preview(&data.join(TITLE).join("saves"), &data).is_err());
    }
}
