//! Amer Tequila: optional Kerosene trainer (story-mode mod menu).
//!
//! `trainer/kerosene/` beside the launcher holds the official, unmodified
//! `Kerosene-<version>-larp.zip` release of ACDevkit/Kerosene (MIT), the zip
//! Kerosene publishes for larp and its forks, Tequila included. When the player
//! turns on **Kerosene trainer** and plays, the launcher installs it the way
//! Kerosene's own INSTALL.txt describes for Tequila: `bin\xinput1_4.dll` beside
//! `tequila.exe` and the `mods` folder (`ViceHook.dll`, `Kerosene.asi`,
//! `Kerosene\`) next to it. In game, F4 (or RB + d-pad left) opens the menu.
//! Turning it off removes the loader files again.
//!
//! Only files this launcher installed, and that are still unchanged, are ever
//! replaced or removed: `mods/Kerosene/amer-installed.json` records their
//! SHA-256. A Kerosene the player installed or updated by hand, VISE's own
//! `xinput1_4.dll`, a file turned off in **Mods** and Kerosene's settings are
//! left alone. Every outcome goes to the launcher log; nothing blocks play.

use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};

/// Folder beside the launcher that holds the official Kerosene release.
pub(crate) const BUNDLE_DIR: &str = "trainer/kerosene";
/// What this launcher installed, relative to the runner folder.
const MANIFEST: &str = "mods/Kerosene/amer-installed.json";
/// The proxy loader Kerosene puts beside tequila.exe (the zip's `bin\xinput1_4.dll`).
const PROXY: &str = "xinput1_4.dll";
/// Files that make Kerosene load. Turning the trainer off removes these;
/// its data folder (names, pictures, the player's settings) stays.
const LOADERS: [&str; 3] = [PROXY, "mods/ViceHook.dll", "mods/Kerosene.asi"];

type Manifest = BTreeMap<String, String>;

fn bundle_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    Some(exe.parent()?.join(BUNDLE_DIR))
}

/// Installs (`enabled`) or removes Kerosene beside the runner for this play
/// session. `root` is the folder that holds tequila.exe.
pub(crate) fn apply(enabled: bool, root: &Path, mut note: impl FnMut(String)) {
    let Some(bundle) = bundle_dir() else {
        if enabled {
            note("Kerosene trainer: cannot locate the launcher folder; skipped.".to_owned());
        }
        return;
    };
    let result = if enabled {
        install(&bundle, root, &mut note)
    } else {
        remove(root, &mut note)
    };
    if let Err(error) = result {
        note(format!("Kerosene trainer: {error:#}"));
    }
}

/// The files this launcher installed, for **Clean install** to size.
pub(crate) fn installed_files(root: &Path) -> Vec<PathBuf> {
    read_manifest(root).keys().filter(|rel| safe_relative(rel)).map(|rel| root.join(rel)).collect()
}

fn sha256(path: &Path) -> Result<String> {
    let mut file = fs::File::open(path).with_context(|| format!("Reading {}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

/// A regular file (not a link or folder), or `None` when absent.
fn file_hash(path: &Path) -> Result<Option<String>> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => sha256(path).map(Some),
        Ok(_) => anyhow::bail!("{} is not a plain file; left untouched", path.display()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("Checking {}", path.display())),
    }
}

fn read_manifest(root: &Path) -> Manifest {
    fs::read(root.join(MANIFEST))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn write_manifest(root: &Path, manifest: &Manifest) -> Result<()> {
    let path = root.join(MANIFEST);
    if manifest.is_empty() {
        if path.exists() {
            fs::remove_file(&path).with_context(|| format!("Removing {}", path.display()))?;
        }
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, serde_json::to_vec_pretty(manifest)?)
        .with_context(|| format!("Writing {}", path.display()))
}

/// Plain relative names only: no `..`, no drive or root, ASCII file names.
fn safe_relative(rel: &str) -> bool {
    !rel.is_empty()
        && rel.split('/').all(|part| {
            !part.is_empty()
                && part != "."
                && part != ".."
                && !part.ends_with('.')
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b' '))
        })
}

/// `(source in the bundle, destination relative to the runner folder)` for
/// every file Kerosene's Tequila install puts in place.
fn plan(bundle: &Path) -> Result<Vec<(PathBuf, String)>> {
    let proxy = bundle.join("bin").join(PROXY);
    anyhow::ensure!(
        proxy.is_file() && bundle.join("mods/Kerosene.asi").is_file() && bundle.join("mods/ViceHook.dll").is_file(),
        "the bundled release in {} is incomplete. Reinstall Amer from its release.",
        bundle.display()
    );
    let mut files = vec![(proxy, PROXY.to_owned())];
    let mut stack = vec![bundle.join("mods")];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).with_context(|| format!("Reading {}", dir.display()))? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() {
                stack.push(entry.path());
            } else if kind.is_file() {
                let rel = entry
                    .path()
                    .strip_prefix(bundle)?
                    .to_str()
                    .context("non-UTF-8 file name in the bundled release")?
                    .replace('\\', "/");
                anyhow::ensure!(safe_relative(&rel), "unexpected file {rel} in the bundled release");
                files.push((entry.path(), rel));
            }
        }
    }
    files.sort_by(|a, b| a.1.cmp(&b.1));
    Ok(files)
}

/// A loader the player parked as `.off` / `.disabled` in **Mods**.
fn parked(dest: &Path) -> bool {
    ["off", "disabled"].iter().any(|ext| {
        let mut name = dest.as_os_str().to_owned();
        name.push(".");
        name.push(ext);
        Path::new(&name).exists()
    })
}

fn copy_file(src: &Path, dest: &Path) -> Result<()> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).with_context(|| format!("Creating {}", parent.display()))?;
    }
    let mut tmp = dest.as_os_str().to_owned();
    tmp.push(".amer-tmp");
    let tmp = PathBuf::from(tmp);
    fs::copy(src, &tmp).with_context(|| format!("Copying {}", src.display()))?;
    fs::rename(&tmp, dest).map_err(|error| {
        let _ = fs::remove_file(&tmp);
        anyhow::Error::new(error).context(format!("Replacing {}", dest.display()))
    })
}

fn install(bundle: &Path, root: &Path, note: &mut impl FnMut(String)) -> Result<()> {
    let files = plan(bundle)?;
    let mut manifest = read_manifest(root);
    let vise = root.join("vise_core.dll").exists();
    let (mut copied, mut current, mut kept) = (0usize, 0usize, Vec::new());
    for (src, rel) in &files {
        let dest = root.join(rel);
        if rel == PROXY && vise {
            // VISE's adapter is also xinput1_4.dll; Tequila's own mods loader
            // still loads mods\ViceHook.dll, which starts Kerosene.
            note("Kerosene trainer: VISE owns xinput1_4.dll, so Kerosene loads through the mods folder.".to_owned());
            continue;
        }
        if LOADERS.contains(&rel.as_str()) && parked(&dest) {
            kept.push(format!("{rel} (turned off in Mods)"));
            manifest.remove(rel);
            continue;
        }
        let want = sha256(src)?;
        let have = match file_hash(&dest) {
            Ok(have) => have,
            Err(error) => {
                kept.push(format!("{error:#}"));
                manifest.remove(rel);
                continue;
            }
        };
        match have {
            Some(have) if have == want => current += 1,
            Some(have) if manifest.get(rel) != Some(&have) => {
                // The player's own copy (or one Kerosene's updater wrote): keep it.
                kept.push(rel.clone());
                manifest.remove(rel);
                continue;
            }
            _ => {
                copy_file(src, &dest)?;
                copied += 1;
            }
        }
        manifest.insert(rel.clone(), want);
    }
    write_manifest(root, &manifest)?;
    note(format!(
        "Kerosene trainer is on: {} file(s) installed or updated, {} already current. Press F4 (or RB + d-pad left) in game.",
        copied, current
    ));
    if !kept.is_empty() {
        note(format!("Kerosene trainer: kept your own files: {}", kept.join(", ")));
    }
    Ok(())
}

fn remove(root: &Path, note: &mut impl FnMut(String)) -> Result<()> {
    let mut manifest = read_manifest(root);
    if manifest.is_empty() {
        return Ok(());
    }
    // Other ViceHook plugins in mods\ still need ViceHook and its loader.
    let others = fs::read_dir(root.join("mods"))
        .map(|dir| {
            dir.filter_map(|e| e.ok())
                .filter_map(|e| e.file_name().into_string().ok())
                .any(|name| {
                    name.to_ascii_lowercase().ends_with(".asi") && !name.eq_ignore_ascii_case("Kerosene.asi")
                })
        })
        .unwrap_or(false);
    let mut removed = 0usize;
    for rel in LOADERS {
        let Some(recorded) = manifest.get(rel).cloned() else {
            continue;
        };
        if others && rel != "mods/Kerosene.asi" {
            continue;
        }
        let dest = root.join(rel);
        match file_hash(&dest) {
            Ok(Some(have)) if have == recorded => {
                fs::remove_file(&dest).with_context(|| format!("Removing {}", dest.display()))?;
                removed += 1;
                manifest.remove(rel);
            }
            Ok(None) => {
                manifest.remove(rel);
            }
            // Changed since it was installed: it is the player's now.
            _ => {
                manifest.remove(rel);
            }
        }
    }
    write_manifest(root, &manifest)?;
    if removed > 0 {
        note(format!(
            "Kerosene trainer is off: removed {removed} loader file(s). Its settings in mods\\Kerosene are kept."
        ));
    }
    if others {
        note("Kerosene trainer: other ViceHook plugins are in mods, so ViceHook.dll and xinput1_4.dll stay.".to_owned());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bundle(dir: &Path, asi: &[u8]) {
        for (rel, data) in [
            ("bin/xinput1_4.dll", b"proxy".as_slice()),
            ("mods/ViceHook.dll", b"vicehook".as_slice()),
            ("mods/Kerosene.asi", asi),
            ("mods/Kerosene/items.txt", b"items".as_slice()),
            ("mods/Kerosene/xmas/star.png", b"star".as_slice()),
            ("install.bat", b"not installed".as_slice()),
        ] {
            let path = dir.join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, data).unwrap();
        }
    }

    fn run(enabled: bool, bundle: &Path, root: &Path) -> Vec<String> {
        let mut lines = Vec::new();
        let mut note = |line: String| lines.push(line);
        if enabled {
            install(bundle, root, &mut note).unwrap();
        } else {
            remove(root, &mut note).unwrap();
        }
        lines
    }

    #[test]
    fn amer_installs_like_kerosene_install_txt_for_tequila_and_removes_only_its_loaders() {
        let temp = tempfile::tempdir().unwrap();
        let (src, root) = (temp.path().join("bundle"), temp.path().join("tequila"));
        bundle(&src, b"kerosene");
        fs::create_dir_all(&root).unwrap();
        run(true, &src, &root);
        assert_eq!(fs::read(root.join("xinput1_4.dll")).unwrap(), b"proxy");
        assert_eq!(fs::read(root.join("mods/Kerosene.asi")).unwrap(), b"kerosene");
        assert_eq!(fs::read(root.join("mods/Kerosene/xmas/star.png")).unwrap(), b"star");
        assert!(!root.join("install.bat").exists() && !root.join("bin").exists());
        fs::write(root.join("mods/Kerosene/settings.ini"), b"menu_key=F4").unwrap();

        run(false, &src, &root);
        for rel in LOADERS {
            assert!(!root.join(rel).exists(), "{rel} should be removed");
        }
        assert!(root.join("mods/Kerosene/items.txt").exists());
        assert_eq!(fs::read(root.join("mods/Kerosene/settings.ini")).unwrap(), b"menu_key=F4");

        // On again: the loaders come back, the data stays current.
        run(true, &src, &root);
        assert!(root.join("mods/Kerosene.asi").exists());
    }

    #[test]
    fn amer_updates_its_own_files_but_keeps_the_players() {
        let temp = tempfile::tempdir().unwrap();
        let (src, root) = (temp.path().join("bundle"), temp.path().join("tequila"));
        bundle(&src, b"old");
        fs::create_dir_all(&root).unwrap();
        run(true, &src, &root);
        // A newer bundled release replaces what the launcher installed.
        bundle(&src, b"new");
        run(true, &src, &root);
        assert_eq!(fs::read(root.join("mods/Kerosene.asi")).unwrap(), b"new");
        // A copy the player (or Kerosene's update.bat) changed is never overwritten or removed.
        fs::write(root.join("mods/Kerosene.asi"), b"player").unwrap();
        let lines = run(true, &src, &root);
        assert!(lines.iter().any(|l| l.contains("kept your own files: mods/Kerosene.asi")));
        assert_eq!(fs::read(root.join("mods/Kerosene.asi")).unwrap(), b"player");
        run(false, &src, &root);
        assert_eq!(fs::read(root.join("mods/Kerosene.asi")).unwrap(), b"player");
        assert!(!root.join("xinput1_4.dll").exists());
    }

    #[test]
    fn amer_never_touches_a_kerosene_it_did_not_install() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("tequila");
        fs::create_dir_all(root.join("mods")).unwrap();
        fs::write(root.join("xinput1_4.dll"), b"proxy").unwrap();
        fs::write(root.join("mods/Kerosene.asi"), b"kerosene").unwrap();
        assert!(run(false, temp.path(), &root).is_empty());
        assert!(root.join("xinput1_4.dll").exists() && root.join("mods/Kerosene.asi").exists());
    }

    #[test]
    fn amer_leaves_vise_parked_files_and_other_plugins_alone() {
        let temp = tempfile::tempdir().unwrap();
        let (src, root) = (temp.path().join("bundle"), temp.path().join("tequila"));
        bundle(&src, b"kerosene");
        fs::create_dir_all(root.join("mods")).unwrap();
        fs::write(root.join("vise_core.dll"), b"vise").unwrap();
        fs::write(root.join("xinput1_4.dll"), b"vise proxy").unwrap();
        fs::write(root.join("mods/ViceHook.dll.disabled"), b"parked").unwrap();
        run(true, &src, &root);
        assert_eq!(fs::read(root.join("xinput1_4.dll")).unwrap(), b"vise proxy");
        assert!(!root.join("mods/ViceHook.dll").exists());
        assert!(root.join("mods/Kerosene.asi").exists());

        fs::remove_file(root.join("mods/ViceHook.dll.disabled")).unwrap();
        run(true, &src, &root);
        fs::write(root.join("mods/addon.asi"), b"addon").unwrap();
        run(false, &src, &root);
        assert!(!root.join("mods/Kerosene.asi").exists());
        assert!(root.join("mods/ViceHook.dll").exists(), "another plugin still needs ViceHook");
    }

    #[test]
    fn amer_plan_rejects_unsafe_names() {
        assert!(safe_relative("mods/Kerosene/xmas/star.png"));
        for bad in ["", "../x", "mods//a", "mods/a.", "mods/a:b", "C:/x"] {
            assert!(!safe_relative(bad), "{bad}");
        }
    }
}
