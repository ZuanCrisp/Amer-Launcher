//! Finds saves: in the folder the player picks, however deep, and where launchers keep them.
//! An older Amer, larp-more-better and the other launchers for this game share one layout
//! (`<profile>/<configuration>/<slot>`), so a save folder is known by what it holds, not by its name.
use super::*;
use serde_json::Value;

/// Folders looked at below a picked one, and how deep. Enough for a whole launcher folder or a backup drive's top.
const LIMIT: usize = 6000;
const DEPTH: usize = 7;
/// Never a save folder, and large: the shader cache, and what Windows and Git keep.
const SKIP: [&str; 12] = [
    "shaders", "pipelines", "images", "dstorage", "cache", "logs", "node_modules", ".git", "windows",
    "$recycle.bin", "system volume information", "steamapps",
];

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Source {
    pub(crate) path: PathBuf,
    label: String,
    /// The folder the player picked.
    chosen: bool,
    slots: usize,
    other_profiles: usize,
    newest: u64,
}

/// The name of a folder that is found only inside a folder of profiles.
fn inside_saves(name: &str) -> bool {
    let hex = |len: usize| name.len() == len && name.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-');
    hex(16) || hex(36) || name.starts_with("SARC") || save_layout::version_number(name).is_some()
}

/// Every folder of saves in `folder`: the folder itself, or below it. A folder inside a found one is not searched.
pub(crate) fn locate(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    // A profile, configuration or slot folder: go up to the folder of profiles.
    for up in folder.ancestors().take(5) {
        if plain_dir(up) && !inventory(up).slots.is_empty() {
            return vec![up.to_owned()];
        }
        if !up.file_name().and_then(|n| n.to_str()).is_some_and(inside_saves) {
            break;
        }
    }
    let mut level = vec![folder.to_owned()];
    let mut seen = 0;
    for _ in 0..DEPTH {
        let mut next = Vec::new();
        for dir in level {
            seen += 1;
            if seen > LIMIT {
                return found;
            }
            if !inventory(&dir).slots.is_empty() {
                found.push(dir);
                continue;
            }
            next.extend(entries(&dir).map(|e| e.path()).filter(|path| {
                let name = path.file_name().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
                !SKIP.contains(&name.as_str()) && plain_dir(path)
            }));
        }
        level = next;
    }
    found
}

/// A path that an older Amer (or VODKA) saved in its settings.
fn remembered(folder: &Path) -> Option<PathBuf> {
    let file = folder.join("launcher-config.json");
    let meta = fs::symlink_metadata(&file).ok()?;
    if !meta.is_file() || meta.len() > 1 << 20 {
        return None;
    }
    let bytes = fs::read(file).ok()?;
    let config: Value = serde_json::from_slice(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes)).ok()?;
    let path = PathBuf::from(config["paths"]["dataDir"].as_str()?);
    path.is_absolute().then_some(path)
}

/// Where to look without being asked: `(folder, label)`, for exact places only.
fn known(root: &Path, dirs: &Places) -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();
    let mut add = |dir: PathBuf, label: &str| {
        if let Some(data) = remembered(&dir) {
            out.push((data.join(TITLE).join("saves"), label.to_owned()));
        }
        for data in [dir.join("data"), dir] {
            out.push((data.join(TITLE).join("saves"), label.to_owned()));
        }
    };
    if let Some(roaming) = &dirs.roaming {
        add(roaming.join("app.skuza.vodka"), "Amer or VODKA");
    }
    if let Some(local) = &dirs.local {
        for name in ["Amer", "Amer LARP", "VODKA", "larp", "larp-more-better", "LarpMoreBetter"] {
            add(local.join(name), name);
        }
    }
    // Launchers unpacked beside this one, and one folder further out.
    for near in root.ancestors().skip(1).take(2) {
        for entry in entries(near).take(400).filter(|e| e.path() != root && plain_dir(&e.path())) {
            let name = entry.file_name().to_string_lossy().into_owned();
            add(entry.path(), &name);
        }
    }
    // What Clean install left in Downloads.
    if let Some(downloads) = &dirs.downloads {
        for entry in entries(downloads).take(4000) {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with("Amer Backup ") {
                add(entry.path(), &name);
            }
        }
    }
    out
}

#[derive(Debug, Default, Clone)]
pub(crate) struct Places {
    pub(crate) roaming: Option<PathBuf>,
    pub(crate) local: Option<PathBuf>,
    pub(crate) downloads: Option<PathBuf>,
}

/// Save folders other than the one in use, newest first; the picked folder's come first of all.
pub(crate) fn sources(root: &Path, picked: Option<&Path>, dirs: &Places) -> Vec<Source> {
    let data = root.join("data");
    let chosen = picked.into_iter().flat_map(locate).map(|path| {
        let label = picked.and_then(Path::file_name).unwrap_or_default().to_string_lossy().into_owned();
        (path, label, true)
    });
    let automatic = known(root, dirs).into_iter().map(|(path, label)| (path, label, false));
    let mut seen = std::collections::HashSet::new();
    let mut found = Vec::new();
    for (path, label, chosen) in chosen.chain(automatic) {
        let Ok(real) = separate_source(&path, &data) else { continue };
        if !seen.insert(real) {
            continue;
        }
        let (slots, newest, other_profiles) = shown_slots(&path);
        if slots + other_profiles > 0 {
            found.push(Source { path, label, chosen, slots, other_profiles, newest });
        }
    }
    found.sort_by_key(|s| (!s.chosen, std::cmp::Reverse(s.newest)));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLOT: &str = "0009000000000001/00000000-0000-0000-0000-00007952987a/SARC0001";

    fn save(saves: &Path, slot: &str, body: &str) {
        let dir = saves.join(slot);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("0"), body).unwrap();
    }

    #[test]
    fn amer_picking_any_folder_around_a_save_finds_it() {
        let temp = tempfile::tempdir().unwrap();
        let old = temp.path().join("backups/old launcher");
        let saves = old.join("data").join(TITLE).join("saves");
        save(&saves, SLOT, "one");
        for picked in [
            temp.path().to_owned(),
            old.clone(),
            old.join("data"),
            old.join("data").join(TITLE),
            saves.clone(),
            saves.join("0009000000000001"),
            saves.join(SLOT),
        ] {
            assert_eq!(locate(&picked), [saves.clone()], "{}", picked.display());
        }
        // A copy of the folder under any name, as larp-more-better names its backups.
        let copy = temp.path().join("other/20261224-101500");
        save(&copy, SLOT, "two");
        assert_eq!(locate(&temp.path().join("other")), [copy]);
        assert!(locate(&temp.path().join("nothing")).is_empty());
    }

    #[test]
    fn amer_finds_old_saves_without_being_asked_and_never_its_own() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("games/Amer LARP");
        let own = root.join("data").join(TITLE).join("saves");
        save(&own, SLOT, "mine");
        let roaming = temp.path().join("roaming");
        let moved = temp.path().join("elsewhere");
        fs::create_dir_all(roaming.join("app.skuza.vodka")).unwrap();
        let config = serde_json::json!({ "paths": { "dataDir": moved } });
        fs::write(roaming.join("app.skuza.vodka/launcher-config.json"), config.to_string()).unwrap();
        save(&moved.join(TITLE).join("saves"), SLOT, "moved");
        save(&temp.path().join("games/larp-old/data").join(TITLE).join("saves"), SLOT, "beside");
        save(&temp.path().join("downloads/Amer Backup 2026-12-24").join(TITLE).join("saves"), SLOT, "kept");
        let dirs = Places { roaming: Some(roaming), local: None, downloads: Some(temp.path().join("downloads")) };
        let found = sources(&root, None, &dirs);
        let mut labels: Vec<_> = found.iter().map(|s| s.label.as_str()).collect();
        labels.sort_unstable();
        assert_eq!(labels, ["Amer Backup 2026-12-24", "Amer or VODKA", "larp-old"]);
        assert!(found.iter().all(|s| s.slots == 1 && !s.chosen));
        // Picking this launcher's own folder offers nothing.
        assert!(sources(&root, Some(&root), &Places::default()).iter().all(|s| !s.chosen && !s.path.starts_with(&root)));
    }
}
