//! One folder for everything: settings, saves, shaders, logs and mods stand beside `Amer-Tequila.exe`, as in Tequila's own
//! portable mode, which a file beside the launcher turns on ([`MARK`], or the settings themselves).
//!
//! A new installation starts that way ([`usual`]). One with its data still in `%APPDATA%\app.tequila.launcher` is asked once, and
//! [`move_in`] takes the data along: saves are copied and compared before anything of the old ones goes, and any
//! error puts everything back. [`uninstall`] is what the uninstaller runs, so that nothing of Amer stays on the PC.

use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use tauri::{State, async_runtime};

use super::{
    clean::{self, delete},
    export,
};
use crate::{Launcher, Reply, config::Config, native, reply, saves::linked};

const CONFIG: &str = "launcher-config.json";
/// Tequila's own name for it.
const MARK: &str = "tequila-portable.txt";
/// Says after the restart which folder is to go: its files were still open before.
const MOVED: &str = "amer-moved.json";
/// WebView2's own files. In use while the launcher runs, and made again by itself.
const LEFT: &str = "webview";
/// The folder of settings from before, and the launcher's folder in `%LOCALAPPDATA%`.
const APP: &str = "app.tequila.launcher";

/// The original launcher, which keeps its data in the same folder of `%APPDATA%`: its installer's name, and its program.
const ORIGINAL: (&str, &str) = ("TEQUILA", "tequila-launcher.exe");

/// Whether the original launcher is installed on this PC too. Then that folder is also its own, and stays.
#[cfg(windows)]
fn original_installed() -> bool {
    use windows::{
        Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW},
        core::{HSTRING, w},
    };
    let mut dir = [0u16; 1024];
    let mut bytes = size_of_val(&dir) as u32;
    // SAFETY: `bytes` is the size of `dir`, which lives through the call.
    let found = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, &HSTRING::from(format!("Software\\{}", ORIGINAL.0)), w!("InstallDir"), RRF_RT_REG_SZ, None, Some(dir.as_mut_ptr().cast()), Some(&mut bytes))
    };
    let len = dir.iter().position(|c| *c == 0).unwrap_or(0);
    found.is_ok() && len > 0 && Path::new(&String::from_utf16_lossy(&dir[..len])).join(ORIGINAL.1).is_file()
}

#[cfg(not(windows))]
fn original_installed() -> bool {
    false
}

#[derive(Deserialize, Serialize)]
struct Moved {
    from: PathBuf,
}

fn writable(dir: &Path) -> bool {
    tempfile::tempfile_in(dir).is_ok()
}

/// The folder for settings and data when the launcher's own is not chosen yet.
pub(crate) fn usual(launcher: &Path, old: PathBuf) -> PathBuf {
    match launcher.parent() {
        Some(dir) if cfg!(windows) => choose(dir, old),
        _ => old,
    }
}

fn choose(dir: &Path, old: PathBuf) -> PathBuf {
    if !old.join(CONFIG).is_file() && writable(dir) && fs::write(dir.join(MARK), NOTE).is_ok() { dir.to_owned() } else { old }
}

const NOTE: &str = "Amer Tequila keeps its settings, saves, shaders and mods in this folder, because of this file.\r\n";

// ---- moving in ----

enum Done {
    Renamed(PathBuf, PathBuf),
    Copied(PathBuf),
}

/// Takes everything in `old` into `new` and makes `new` the launcher's folder. Nothing in `old` is lost on an error.
fn move_in(old: &Path, new: &Path) -> Result<()> {
    ensure!(old.is_absolute() && new.is_absolute() && !new.starts_with(old) && !old.starts_with(new), "The folders are inside each other");
    ensure!(writable(new), "{} cannot be written to", new.display());
    ensure!(!new.join(CONFIG).exists(), "{} has settings already", new.display());
    let config = fs::read(old.join(CONFIG)).context("Reading the settings")?;
    let mut names = Vec::new();
    for entry in fs::read_dir(old).with_context(|| format!("Reading {}", old.display()))? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == CONFIG || name == MOVED || name.starts_with(LEFT) {
            continue;
        }
        ensure!(!linked(&entry.metadata()?), "{} is a link", entry.path().display());
        let to = new.join(&name);
        let _ = fs::remove_dir(&to); // Only when it is an empty folder.
        // (Logs are only the launcher's own story, and its log here is open.)
        ensure!(name == "logs" || fs::symlink_metadata(&to).is_err(), "{} is there already", to.display());
        names.push(name);
    }
    names.sort();
    let mut done = Vec::new();
    let result = (|| -> Result<()> {
        for name in &names {
            let (from, to) = (old.join(name), new.join(name));
            // Saves are only ever copied. The rest changes its place at once on the same drive.
            if name != "data" && name != "logs" && fs::rename(&from, &to).is_ok() {
                done.push(Done::Renamed(from, to));
                continue;
            }
            if name != "logs" {
                done.push(Done::Copied(to.clone()));
            }
            copy(&from, &to)?;
            if name == "data" {
                ensure!(same(&from, &to)?, "The copy of your saves is not the same as your saves");
            }
        }
        let moved = serde_json::to_vec_pretty(&Moved { from: old.to_owned() })?;
        fs::write(new.join(MOVED), moved).with_context(|| format!("Writing {}", new.join(MOVED).display()))?;
        done.push(Done::Copied(new.join(MOVED)));
        // The last step: from now on the launcher's folder is this one.
        let part = new.join("launcher-config.json.new");
        fs::write(&part, rewritten(&config, old, new)?).with_context(|| format!("Writing {}", part.display()))?;
        fs::rename(&part, new.join(CONFIG)).context("Saving the settings")
    })();
    if result.is_err() {
        for step in done.into_iter().rev() {
            match step {
                Done::Renamed(from, to) => drop(fs::rename(to, from)),
                Done::Copied(to) if to.is_dir() => drop(fs::remove_dir_all(to)),
                Done::Copied(to) => drop(fs::remove_file(to)),
            }
        }
    }
    result
}

fn copy(from: &Path, to: &Path) -> Result<()> {
    let meta = fs::symlink_metadata(from).with_context(|| format!("Reading {}", from.display()))?;
    ensure!(!linked(&meta), "{} is a link", from.display());
    if !meta.is_dir() {
        let bytes = fs::copy(from, to).with_context(|| format!("Copying {}", from.display()))?;
        ensure!(bytes == meta.len(), "{} was not copied whole", from.display());
        return Ok(());
    }
    fs::create_dir_all(to).with_context(|| format!("Creating {}", to.display()))?;
    for entry in fs::read_dir(from).with_context(|| format!("Reading {}", from.display()))? {
        let entry = entry?;
        copy(&entry.path(), &to.join(entry.file_name()))?;
    }
    Ok(())
}

/// Whether both folders have the same files, byte for byte.
fn same(a: &Path, b: &Path) -> Result<bool> {
    Ok(export::contents(a)? == export::contents(b)?)
}

/// The settings with every path into the old folder pointing into the new one.
fn rewritten(config: &[u8], old: &Path, new: &Path) -> Result<Vec<u8>> {
    fn walk(value: &mut serde_json::Value, old: &Path, new: &Path) {
        match value {
            serde_json::Value::String(text) => {
                if let Ok(rest) = Path::new(text.as_str()).strip_prefix(old) {
                    *text = (if rest.as_os_str().is_empty() { new.to_owned() } else { new.join(rest) }).to_string_lossy().into_owned();
                }
            }
            serde_json::Value::Array(list) => list.iter_mut().for_each(|v| walk(v, old, new)),
            serde_json::Value::Object(map) => map.values_mut().for_each(|v| walk(v, old, new)),
            _ => {}
        }
    }
    let mut value = serde_json::from_slice(config).context("Reading the settings")?;
    walk(&mut value, old, new);
    Ok(serde_json::to_vec_pretty(&value)?)
}

/// At the start after a move: the old folder goes, when everything of it is here. In use, it goes the next time.
pub(crate) fn finish(base: &Path) {
    let record = base.join(MOVED);
    let Some(moved) = fs::read(&record).ok().and_then(|bytes| serde_json::from_slice::<Moved>(&bytes).ok()) else { return };
    let ours = moved.from.is_absolute() && moved.from.ends_with(APP) && moved.from != base && base.join(CONFIG).is_file();
    if ours && (!moved.from.join("data").exists() || base.join("data").is_dir()) && moved.from.exists() && delete(&moved.from).is_err() {
        return;
    }
    let _ = fs::remove_file(record);
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Home {
    from: PathBuf,
    to: PathBuf,
    size: u64,
}

fn launcher_dir() -> Result<PathBuf> {
    let exe = std::env::current_exe().context("Locating the launcher")?;
    Ok(exe.parent().context("Locating the launcher")?.to_owned())
}

/// What there is to move, or nothing: everything is in one folder already, or cannot be.
#[tauri::command]
pub(crate) async fn amer_home_status(state: State<'_, Launcher>) -> Reply<Option<Home>> {
    let from = state.base.clone();
    async_runtime::spawn_blocking(move || {
        let to = launcher_dir().ok()?;
        // (With the original launcher installed, the data is also its own, and is not taken away from it.)
        let split = cfg!(windows) && !original_installed() && from != to && from.ends_with(APP) && from.join(CONFIG).is_file();
        (split && writable(&to)).then(|| Home { size: clean::size(&from), from, to })
    })
    .await
    .map_err(|error| error.to_string())
}

/// The page starts the launcher again at once: from then on the new folder is the launcher's.
#[tauri::command]
pub(crate) async fn amer_home_move(state: State<'_, Launcher>) -> Reply<()> {
    let state = state.inner().clone();
    async_runtime::spawn_blocking(move || {
        reply((|| {
            let _operation = state.operations.try_lock().map_err(|_| anyhow::anyhow!("Another launcher operation is in progress"))?;
            ensure!(!state.runner.busy(), "Stop the game first");
            ensure!(!native::running(), native::RUNNING);
            let _settings = state.settings_io.lock().unwrap();
            move_in(&state.base, &launcher_dir()?).context("Nothing was moved, and everything is where it was")
        })())
    })
    .await
    .map_err(|error| error.to_string())?
}

// ---- uninstalling ----

/// The uninstaller's way in: `Amer-Tequila.exe --amer-uninstall saves` or `all`, and, when the programs are gone, `rest` and `rest-delete` for
/// what is not Amer's: it asks before it deletes that.
pub(crate) const UNINSTALL: &str = "--amer-uninstall";
/// What the launcher, vodka.exe, their runtimes and the add-ons put beside the launcher. Anything else there is the player's.
const FOLDERS: &[&str] = &[
    "D3D12", "ModLibrary", "addons", "benchmark", "benchmarks", "cache", "crashes", "data", "dlss", "dlss-int8", "dlss-nr-compat", "dlssg-to-xefg", "docs", "fsr", "licenses", "logs",
    "marketplace-cache", "mfg", "mods", "native", "optiscaler", "optiscaler-runtime", "packages", "plugins", "profiles", "reports", "rpc", "scripts", "sdk", "shader-replace",
    "stream", "streamline", "support", "textures", "trainer", "ultrawide", "vi_emotes", "virage", "webview", "xess",
];
const FILES: &[&str] = &[
    CONFIG, MARK, MOVED, "vodka-portable.txt", "amer.json", "bindings.ini", "discord-regions.json", "discord-rpc-cache.json", "launcher-window.json", "marketplace-installed.json",
    "marketplace-sources.json", "playtime.json", "vise.ini", "vise.log", "tequila.log", "tequila-native.log", "crashes.log", "sessions.json",
];
/// The start of names that have a number, a date or an ending in them.
const STARTS: &[&str] = &["webview-", "SDL3.dll", "sdl3-license.txt", "launcher-config", "vise-", ".vise", "Kerosene", "xinput1_4.dll", "ViceHook.dll", "vise_core.dll", ".amer", ".tequila"];

struct Around {
    roaming: Option<PathBuf>,
    local: Option<PathBuf>,
    downloads: Option<PathBuf>,
    /// The original launcher is installed too.
    original: bool,
}

/// The exit code: 0 done, 2 the saves could not be copied and nothing was deleted, 3 something still runs, 4 parts stayed, 5 there are
/// files that are not Amer's.
pub(crate) fn uninstall_main(args: &[std::ffi::OsString]) -> i32 {
    let what = args.first().and_then(|arg| arg.to_str()).unwrap_or("saves");
    let keep = what != "all";
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
    let around = Around { roaming: var("APPDATA"), local: var("LOCALAPPDATA"), downloads: downloads(), original: original_installed() };
    let Ok(root) = launcher_dir() else { return 4 };
    if what.starts_with("rest") {
        let rest = rest(&root);
        if what == "rest-delete" {
            return if rest.iter().filter(|path| delete(path).is_err()).count() == 0 { 0 } else { 4 };
        }
        return if rest.is_empty() { 0 } else { 5 };
    }
    if super::services::running(&root) {
        return 3;
    }
    match uninstall(&root, &around, keep, &today()) {
        Ok(left) if left.is_empty() => 0,
        Ok(left) => {
            left.iter().for_each(|line| eprintln!("{line}"));
            4
        }
        Err(error) => {
            eprintln!("{error:#}");
            2
        }
    }
}

fn saved(base: &Path) -> Option<Config> {
    serde_json::from_slice(&fs::read(base.join(CONFIG)).ok()?).ok()
}

fn uninstall(root: &Path, around: &Around, keep: bool, date: &str) -> Result<Vec<String>> {
    let roaming = around.roaming.as_ref().map(|dir| dir.join(APP));
    // The folder that has the settings now, and one that was left behind.
    let base = if root.join(CONFIG).is_file() || root.join(MARK).is_file() { Some(root.to_owned()) } else { roaming.clone().filter(|dir| dir.is_dir()) };
    let config = base.as_deref().and_then(saved);
    // The folder in `%APPDATA%` is another launcher's when that is installed, or when Amer has its own folder and did not leave this one.
    let home = base.as_deref() == Some(root);
    let from = fs::read(root.join(MOVED)).ok().and_then(|bytes| serde_json::from_slice::<Moved>(&bytes).ok()).map(|moved| moved.from);
    let spare = around.original || home && roaming.as_ref().is_some_and(|dir| dir.join(CONFIG).is_file() && from.as_ref() != Some(dir));
    let spared: Vec<PathBuf> = if !spare {
        Vec::new()
    } else {
        roaming.iter().cloned().chain(around.local.iter().flat_map(|dir| [dir.join(APP), dir.join("larp")])).collect()
    };
    let mut datas: Vec<PathBuf> = config.iter().map(|c| c.paths.data_dir.clone()).collect();
    datas.extend(base.iter().chain(roaming.iter().filter(|_| !spare)).map(|base| base.join("data")));
    datas.retain(|dir| dir.is_absolute() && dir.is_dir());
    datas.sort();
    datas.dedup();
    if keep {
        for data in &datas {
            let downloads = around.downloads.as_deref().context("Finding your Downloads folder")?;
            export::export(data, downloads, date).context("Your saves could not be copied to Downloads. Nothing was deleted")?;
        }
    }
    let mut left = Vec::new();
    let mut go = |path: &Path| {
        if spared.iter().any(|dir| path.starts_with(dir)) {
            return;
        }
        if let Err(error) = delete(path) {
            left.push(format!("{error:#}"));
        }
    };
    if let Some(config) = &config {
        // First, while their records are there: TrueKeys gives the game its own file back.
        clean::take_add_ons_out(root, config);
        // Folders the player chose elsewhere: only what the launcher and the game made in them.
        for path in clean::made_in(config) {
            go(&path);
        }
    }
    let game = root.join(crate::config::GAME_EXE).is_file() || config.is_some_and(|c| c.paths.game_dir == root);
    for name in FOLDERS.iter().filter(|_| !game) {
        go(&root.join(name));
    }
    for entry in fs::read_dir(root).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if FILES.contains(&name.as_str()) || STARTS.iter().any(|start| name.starts_with(start)) {
            go(&entry.path());
        }
    }
    for dir in roaming.iter().chain(&around.local.as_ref().map(|dir| dir.join(APP))) {
        go(dir);
    }
    if let Some(local) = &around.local {
        // The shader cache that Tequila's NVIDIA profile keeps apart. The driver makes it again for whoever else uses it.
        go(&local.join("larp").join("dxcache"));
        let _ = fs::remove_dir(local.join("larp")); // Only when empty.
    }
    Ok(left)
}

/// What is left beside the launcher and its uninstaller. Nothing where the game itself is, or on the root of a drive.
fn rest(root: &Path) -> Vec<PathBuf> {
    fn game(dir: &Path, deep: usize) -> bool {
        fs::read_dir(dir).into_iter().flatten().flatten().any(|entry| {
            let folder = entry.metadata().is_ok_and(|meta| meta.is_dir() && !linked(&meta));
            entry.file_name().eq_ignore_ascii_case(crate::config::GAME_EXE) || folder && deep > 0 && game(&entry.path(), deep - 1)
        })
    }
    if root.parent().is_none() || game(root, 3) {
        return Vec::new();
    }
    let own = |name: &std::ffi::OsStr| name.eq_ignore_ascii_case("Amer-Tequila.exe") || name.eq_ignore_ascii_case("Uninstall.exe");
    fs::read_dir(root).into_iter().flatten().flatten().filter(|entry| !own(&entry.file_name())).map(|entry| entry.path()).collect()
}

/// The player's Downloads folder.
fn downloads() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use windows::Win32::{
            System::Com::CoTaskMemFree,
            UI::Shell::{FOLDERID_Downloads, KF_FLAG_DEFAULT, SHGetKnownFolderPath},
        };
        // SAFETY: the text is read before it is given back, once.
        unsafe {
            let path = SHGetKnownFolderPath(&FOLDERID_Downloads, KF_FLAG_DEFAULT, None).ok()?;
            let text = path.to_string().ok();
            CoTaskMemFree(Some(path.0.cast()));
            text.map(PathBuf::from)
        }
    }
    #[cfg(not(windows))]
    None
}

/// The date for the backup's name, `2026-12-30`.
fn today() -> String {
    let days = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() / 86_400;
    date(days as i64)
}

/// Days since 1970 as a date (Howard Hinnant's civil_from_days).
fn date(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{:02}", doy - (153 * mp + 2) / 5 + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(path: PathBuf, body: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }

    fn read(path: PathBuf) -> String {
        fs::read_to_string(path).unwrap()
    }

    /// An installation as up to v1.1.4: the program in one folder, the rest in Roaming.
    fn before(at: &Path) -> (PathBuf, PathBuf) {
        let (old, new) = (at.join("Roaming").join(APP), at.join("Amer"));
        let config = serde_json::json!({
            "paths": { "dataDir": old.join("data"), "cacheDir": old.join("cache"), "larpExe": new.join("tequila.exe"), "gameDir": at.join("game") },
            "launch": { "vsync": true },
        });
        put(old.join(CONFIG), &config.to_string());
        put(old.join("data/7952987A/saves/u/SARC0001/0"), "save");
        put(old.join("data/amer/vi-emotes.json"), "{}");
        put(old.join("cache/shaders/a.bin"), "shader");
        put(old.join("logs/launcher.log"), "log");
        put(old.join("webview/x"), "web");
        put(old.join("launcher-window.json"), "{}");
        put(new.join("Amer-Tequila.exe"), "MZ");
        put(new.join("tequila.exe"), "MZ");
        put(new.join("holiday.jpg"), "photo");
        put(at.join("game/game_scarlett_master.exe"), "game");
        (old, new)
    }

    #[test]
    fn amer_everything_moves_beside_the_launcher_and_the_old_folder_goes_after_the_restart() {
        let temp = tempfile::tempdir().unwrap();
        let (old, new) = before(temp.path());
        move_in(&old, &new).unwrap();
        assert!(new.join("launcher-window.json").is_file() && new.join("logs/launcher.log").is_file() && !new.join("webview").exists());
        let config = saved(&new).unwrap();
        assert_eq!((config.paths.data_dir, config.paths.cache_dir), (new.join("data"), new.join("cache")));
        assert_eq!((config.paths.game_dir, config.launch.vsync), (temp.path().join("game"), true));
        assert_eq!(read(new.join("data/7952987A/saves/u/SARC0001/0")), "save");
        assert_eq!(read(new.join("cache/shaders/a.bin")), "shader");
        assert!(old.join("data/7952987A/saves/u/SARC0001/0").is_file(), "saves stay until the restart");
        finish(&new);
        assert!(!old.exists() && !new.join(MOVED).exists() && new.join("data").is_dir());
        finish(&new);
        assert!(new.join("data/7952987A/saves/u/SARC0001/0").is_file());
    }

    #[test]
    fn amer_a_move_that_fails_leaves_everything_as_it_was() {
        let temp = tempfile::tempdir().unwrap();
        let (old, new) = before(temp.path());
        // Something of the player's has the name.
        put(new.join("data/mine.txt"), "mine");
        assert!(move_in(&old, &new).is_err());
        assert_eq!(read(new.join("data/mine.txt")), "mine");
        fs::remove_dir_all(new.join("data")).unwrap();
        // Broken settings, found at the very end.
        put(old.join(CONFIG), "{");
        assert!(move_in(&old, &new).is_err());
        for kept in ["cache/shaders/a.bin", "data/7952987A/saves/u/SARC0001/0", "launcher-window.json"] {
            assert!(old.join(kept).is_file(), "{kept}");
            assert!(!new.join(kept).exists(), "{kept}");
        }
        assert!(!new.join(CONFIG).exists() && !new.join(MOVED).exists());
        // A record that names another folder deletes nothing.
        put(new.join(CONFIG), "{}");
        put(new.join(MOVED), &serde_json::json!({ "from": temp.path().join("game") }).to_string());
        finish(&new);
        assert!(temp.path().join("game/game_scarlett_master.exe").is_file());
    }

    #[test]
    fn amer_a_new_installation_starts_in_its_own_folder_and_an_old_one_is_found() {
        let temp = tempfile::tempdir().unwrap();
        let (old, new) = before(temp.path());
        assert_eq!(choose(&new, old.clone()), old);
        assert!(!new.join(MARK).exists());
        fs::remove_file(old.join(CONFIG)).unwrap();
        assert_eq!(choose(&new, old.clone()), new);
        assert!(new.join(MARK).is_file());
    }

    #[test]
    fn amer_uninstalling_leaves_only_the_players_files_and_a_copy_of_the_saves() {
        for moved in [false, true] {
            let temp = tempfile::tempdir().unwrap();
            let at = temp.path();
            let (old, new) = before(at);
            if moved {
                move_in(&old, &new).unwrap();
            }
            put(at.join("Local").join(APP).join("instance/lock"), "");
            put(at.join("Local/larp/dxcache/a.bin"), "");
            put(at.join("Local/other/x"), "other");
            for name in ["mods/a.asi", "plugins/vise.asi", "dlss/x.dll", "trainer/pin.json", "vise.log", "webview-2/x"] {
                put(new.join(name), "x");
            }
            let around = Around { roaming: Some(at.join("Roaming")), local: Some(at.join("Local")), downloads: Some(at.join("Downloads")), original: false };
            assert_eq!(uninstall(&new, &around, true, "2026-12-30").unwrap(), Vec::<String>::new());
            let mut rest: Vec<_> = fs::read_dir(&new).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
            rest.sort();
            // (The uninstaller itself takes the programs.)
            assert_eq!(rest, ["Amer-Tequila.exe", "holiday.jpg", "tequila.exe"], "moved: {moved}");
            assert!(!old.exists() && !at.join("Local").join(APP).exists() && !at.join("Local/larp").exists());
            assert!(at.join("Local/other/x").is_file() && at.join("game/game_scarlett_master.exe").is_file());
            assert_eq!(read(at.join("Downloads/Amer Backup 2026-12-30/7952987A/saves/u/SARC0001/0")), "save");
        }
    }

    #[test]
    fn amer_the_original_launcher_keeps_its_data() {
        // It is installed, and shares the folder; or Amer has its own, and the one in Roaming is another launcher's.
        for home in [false, true] {
            let temp = tempfile::tempdir().unwrap();
            let at = temp.path();
            let (old, new) = before(at);
            if home {
                put(new.join(MARK), "");
                put(new.join("data/7952987A/saves/u/SARC0001/0"), "mine");
            }
            put(at.join("Local").join(APP).join("instance/lock"), "");
            let around = Around { roaming: Some(at.join("Roaming")), local: Some(at.join("Local")), downloads: Some(at.join("Downloads")), original: !home };
            assert_eq!(uninstall(&new, &around, true, "2026-12-30").unwrap(), Vec::<String>::new());
            assert_eq!(read(old.join("data/7952987A/saves/u/SARC0001/0")), "save");
            assert!(old.join(CONFIG).is_file() && old.join("cache/shaders/a.bin").is_file() && at.join("Local").join(APP).join("instance/lock").is_file());
            assert!(!new.join("data").exists() && !new.join(MARK).exists());
            assert_eq!(read(at.join("Downloads/Amer Backup 2026-12-30/7952987A/saves/u/SARC0001/0")), if home { "mine" } else { "save" });
        }
    }

    #[test]
    fn amer_nothing_is_deleted_when_the_saves_cannot_be_copied() {
        let temp = tempfile::tempdir().unwrap();
        let (old, new) = before(temp.path());
        put(temp.path().join("Downloads"), "a file, not a folder");
        let around = |downloads| Around { roaming: Some(temp.path().join("Roaming")), local: None, downloads, original: false };
        assert!(uninstall(&new, &around(Some(temp.path().join("Downloads"))), true, "2026-12-30").is_err());
        assert!(uninstall(&new, &around(None), true, "2026-12-30").is_err());
        assert!(old.join("data/7952987A/saves/u/SARC0001/0").is_file() && old.join("cache/shaders/a.bin").is_file());
        // Asked for without a copy.
        uninstall(&new, &around(None), false, "2026-12-30").unwrap();
        assert!(!old.exists());
    }

    #[test]
    fn amer_a_launcher_in_the_games_folder_takes_nothing_of_the_game() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("game");
        for name in ["game_scarlett_master.exe", "data/common.rpf", CONFIG] {
            put(root.join(name), "{}");
        }
        let around = Around { roaming: None, local: None, downloads: None, original: false };
        uninstall(&root, &around, false, "2026-12-30").unwrap();
        assert!(root.join("data/common.rpf").is_file() && !root.join(CONFIG).exists());
    }

    #[test]
    fn amer_what_is_left_is_only_deleted_where_no_game_is() {
        let temp = tempfile::tempdir().unwrap();
        let (_, new) = before(temp.path());
        put(new.join("Uninstall.exe"), "MZ");
        let names = |list: Vec<PathBuf>| {
            let mut names: Vec<_> = list.iter().map(|p| p.file_name().unwrap().to_str().unwrap().to_owned()).collect();
            names.sort();
            names
        };
        assert_eq!(names(rest(&new)), ["holiday.jpg", "tequila.exe"]);
        put(new.join("a/b/Game_Scarlett_Master.exe"), "game");
        assert!(rest(&new).is_empty());
        assert!(rest(Path::new("/")).is_empty());
    }

    /// Runtimes that the launcher downloads beside itself. A new one has to be known here too.
    #[test]
    fn amer_every_runtime_goes_too() {
        let code = include_str!("../runtimes.rs").split("#[cfg(test)]\nmod tests").next().unwrap();
        let folders: Vec<_> = code.split("folder: \"").skip(1).filter_map(|rest| rest.split(['"', '/']).next()).filter(|name| !name.is_empty()).collect();
        assert!(folders.len() > 8 && folders.contains(&"streamline"), "{folders:?}");
        for name in folders {
            assert!(FOLDERS.contains(&name), "{name}");
        }
    }

    #[test]
    fn amer_dates_are_right() {
        assert_eq!((date(0), date(20_817), date(11_016)), ("1970-01-01".into(), "2026-12-30".into(), "2000-02-29".into()));
    }
}
