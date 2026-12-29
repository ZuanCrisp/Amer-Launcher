//! Takes out what Amer Tequila v0.8.1 put beside `tequila.exe` itself. Since Tequila v0.8.2 its Mod Manager does that
//! (`library.rs`), and VISE is Tequila's. Only files that Amer recorded and that are unchanged go. Kerosene comes back
//! through the manager at once; VI Emotes has to be turned on again, because it needs Tequila's VISE first.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::{STATE_DIR, emotes::file_sha256, launcher_dir};

const KEROSENE: &str = "mods/Kerosene/amer-installed.json";
const EMOTES: &str = "vi-emotes.json";
/// Amer's own copy of VISE, which it no longer needs.
const VISE: [&str; 2] = ["trainer/vise", "trainer/vise-kerosene.zip"];

type Files = BTreeMap<String, String>;

#[derive(Default, Deserialize)]
#[serde(default)]
struct Emotes {
    root: PathBuf,
    files: Files,
}

fn plain(rel: &str) -> bool {
    !rel.is_empty() && rel.split('/').all(|p| !p.is_empty() && p != "." && p != ".." && !p.contains([':', '\\']))
}

/// Deletes the recorded files that are unchanged, then the folders this leaves empty.
fn forget(root: &Path, files: &Files) -> Result<()> {
    let mut folders = std::collections::BTreeSet::new();
    for (rel, sha) in files {
        ensure!(plain(rel), "Unexpected file {rel} in the record");
        let path = root.join(rel);
        if file_sha256(&path)?.as_ref() == Some(sha) {
            fs::remove_file(&path).with_context(|| format!("Removing {}", path.display()))?;
        }
        folders.extend(Path::new(rel).ancestors().skip(1).filter(|p| !p.as_os_str().is_empty()).map(Path::to_owned));
    }
    for folder in folders.iter().rev() {
        let _ = fs::remove_dir(root.join(folder)); // Only when empty.
    }
    Ok(())
}

/// What was found and taken out.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Found {
    pub(crate) kerosene: bool,
    pub(crate) emotes: bool,
}

pub(crate) fn there(root: &Path, data: &Path) -> bool {
    root.join(KEROSENE).is_file() || data.join(STATE_DIR).join(EMOTES).is_file()
}

pub(crate) fn take_out(root: &Path, data: &Path) -> Result<Found> {
    let mut found = Found::default();
    let record = root.join(KEROSENE);
    if let Ok(bytes) = fs::read(&record) {
        forget(root, &serde_json::from_slice(&bytes).unwrap_or_default())?;
        fs::remove_file(&record)?;
        let _ = fs::remove_dir(root.join("mods/Kerosene"));
        found.kerosene = true;
    }
    let record = data.join(STATE_DIR).join(EMOTES);
    if let Ok(bytes) = fs::read(&record) {
        let state: Emotes = serde_json::from_slice(&bytes).unwrap_or_default();
        if state.root.is_dir() {
            unpark(&state.root)?;
            forget(&state.root, &state.files)?;
            if state.root.join("vise_core.dll").is_file() && cfg!(windows) {
                remove_vise(&state.root)?;
            }
        }
        fs::remove_file(&record)?;
        found.emotes = true;
    }
    Ok(found)
}

/// Amer's copy of VISE in its own folder, once nothing needs it for [`take_out`].
pub(crate) fn drop_bundle() {
    let Ok(dir) = launcher_dir() else { return };
    let _ = fs::remove_dir_all(dir.join(VISE[0]));
    let _ = fs::remove_file(dir.join(VISE[1]));
}

/// Amer switched VISE off by giving the files that start it another name.
fn unpark(root: &Path) -> Result<()> {
    for rel in ["xinput1_4.dll", "ViceHook.dll", "vise_core.dll"] {
        let (on, off) = (root.join(rel), root.join(format!("{rel}.amer-off")));
        if off.is_file() {
            if on.exists() {
                fs::remove_file(&off)?;
            } else {
                fs::rename(&off, &on)?;
            }
        }
    }
    Ok(())
}

/// VISE's own uninstaller, from the bundle it came from.
fn remove_vise(root: &Path) -> Result<()> {
    let bundle = launcher_dir()?.join(VISE[0]);
    let script = bundle.join("Install-VISE.cmd");
    ensure!(script.is_file(), "{} is gone, so VISE stays. Turn it off under Installed", script.display());
    let mut command = std::process::Command::new("cmd.exe");
    command.current_dir(&bundle);
    #[cfg(not(windows))]
    let _ = root;
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // With /s, cmd takes the outer quotes off and leaves the rest, so folders with spaces work.
        command.args(["/d", "/s", "/c"]).raw_arg(format!("\"\"{}\" /uninstall \"{}\"\"", script.display(), root.display()));
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let code = command.output().context("Starting VISE's uninstaller")?.status.code();
    ensure!(matches!(code, Some(0 | 4)), "VISE's uninstaller ended with {}", code.unwrap_or(-1));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(path: PathBuf, body: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }

    #[test]
    fn amer_takes_its_old_files_out_and_leaves_the_players() {
        let temp = tempfile::tempdir().unwrap();
        let (root, data) = (temp.path().join("root"), temp.path().join("data"));
        fs::create_dir_all(&root).unwrap();
        assert!(!there(&root, &data));
        assert_eq!(take_out(&root, &data).unwrap(), Found::default());
        for rel in ["xinput1_4.dll", "mods/Kerosene.asi", "mods/Kerosene/items.txt", "scripts/vi_emotes.luau", "plugins/changed.ini"] {
            put(root.join(rel), rel);
        }
        put(root.join("mods/Kerosene/settings.ini"), "mine");
        put(root.join("mods/other.asi"), "mine");
        let sha = |rel: &str| file_sha256(&root.join(rel)).unwrap().unwrap();
        let old: Files = ["xinput1_4.dll", "mods/Kerosene.asi", "mods/Kerosene/items.txt"].map(|r| (r.to_owned(), sha(r))).into();
        put(root.join(KEROSENE), &serde_json::to_string(&old).unwrap());
        let mut files = serde_json::json!({ "scripts/vi_emotes.luau": sha("scripts/vi_emotes.luau") });
        files["plugins/changed.ini"] = "0".repeat(64).into();
        put(data.join("amer/vi-emotes.json"), &serde_json::json!({ "root": root, "viseMenu": "vise", "version": "v2", "files": files }).to_string());
        assert!(there(&root, &data));
        assert_eq!(take_out(&root, &data).unwrap(), Found { kerosene: true, emotes: true });
        assert!(!there(&root, &data) && !root.join("scripts").exists() && !root.join("xinput1_4.dll").exists());
        for kept in ["mods/Kerosene/settings.ini", "mods/other.asi", "plugins/changed.ini"] {
            assert!(root.join(kept).is_file(), "{kept}");
        }
    }
}
