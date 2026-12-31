//! One folder for everything. larp-more-better's launcher keeps settings, saves, mods and logs beside itself already. What it had
//! elsewhere is brought there too: the shader cache (`prepare.py` changes the default, and the page offers to move an old one),
//! the launcher's own small files and WebView2's. [`uninstall`] is what the uninstaller runs, so that nothing stays on the PC.

use std::{
    collections::BTreeSet,
    ffi::{OsStr, OsString},
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use larp_launcher::{frontier, launch, store};

use super::{addons, clean::delete, saves::export};

/// Up to v0.9.1, WebView2's files were in this folder of `%LOCALAPPDATA%`.
const WEBVIEW: &str = "app.zuancrisp.amer-larp";
/// The folder of larp-more-better's launcher in `%LOCALAPPDATA%`: pictures, and what it noted about the Steam shortcut.
const LAUNCHER: &str = "LarpLauncher";
const SHADERS: &str = "larp-more-better";

/// WebView2's files, beside the launcher.
pub(crate) fn webview(root: &Path) -> PathBuf {
    root.join("data/webview")
}

fn var(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute())
}

/// At every start: takes over the note about the Steam shortcut, and deletes the window's old folder.
pub(crate) fn tidy(root: &Path) {
    let Some(local) = var("LOCALAPPDATA") else { return };
    take_over(root, &local);
}

fn take_over(root: &Path, local: &Path) {
    let (old, new) = (local.join(LAUNCHER).join("steam"), root.join("data/launcher/steam"));
    if old.is_dir() && !new.exists() {
        let _ = copy(&old, &new);
    }
    let _ = delete(&local.join(WEBVIEW));
}

fn copy(from: &Path, to: &Path) -> Result<()> {
    let meta = fs::symlink_metadata(from)?;
    if export::is_link(&meta) {
        return Ok(());
    }
    if meta.is_file() {
        fs::copy(from, to)?;
        return Ok(());
    }
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        copy(&entry.path(), &to.join(entry.file_name()))?;
    }
    Ok(())
}

// ---- uninstalling ----

/// The uninstaller's way in: `Amer-LARP.exe --amer-uninstall saves` or `all`, and, when the programs are gone, `rest` and `rest-delete`
/// for what is not Amer's: it asks before it deletes that.
pub(crate) const UNINSTALL: &str = "--amer-uninstall";
/// What the launcher, Native Setup, larp.exe and the add-ons put beside the launcher. Anything else there is the player's.
const FOLDERS: &[&str] = &[
    ".moonshot-staging", "D3D12", "addons", "art", "backup", "bin", "bug-reports", "cache", "crashes", "data", "dlss", "dlssnr", "docs", "fsr", "licenses",
    "logs", "mfg", "mods", "nv-profile", "packages", "packs", "plugins", "profiles", "reports", "rpc", "scripts", "settings-backup", "shader-replace",
    "shaders", "stream", "streamline", "textures", "tools", "vi_emotes", "xess",
];
const FILES: &[&str] = &[
    "lmb.toml", "lmb.toml.bak", "options.ini", "env.ini", "game-dir.txt", "larp.exe", "larp-game-dir.txt", "larp-startup.log", "Launch-Larp.cmd",
    "launch-larp.ps1", "moonshot-setup.json", "shader_tune_table.json", "sga_157_detours.json", "launcher-manifest.json", "launcher-manifest.json.sig",
    "release-manifest.json", "vise.ini", "vise.log", "RTX40MFG-UI.ini",
];
/// The start of names that have a number, a date or an ending in them.
const STARTS: &[&str] =
    &["cache-", "larp_", "larp-", "lmb.toml.", "native_vi", "native-vi", ".launcher", ".lmb", ".larp", ".vise", "vise-", "Kerosene", "xinput1_4.dll", "ViceHook.dll", "vise_core.dll", "Amer-LARP.exe.", ".amer"];
const GAME: [&str; 2] = ["game_scarlett_master.exe", "scarlett.exe"];

fn launcher_dir() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.to_owned())
}

/// The exit code: 0 done, 2 the saves could not be copied and nothing was deleted, 3 something still runs, 4 parts stayed, 5 there are
/// files that are not Amer's.
pub(crate) fn uninstall_main(args: &[OsString]) -> u8 {
    let what = args.first().and_then(|arg| arg.to_str()).unwrap_or("saves");
    let Some(root) = launcher_dir() else { return 4 };
    if what.starts_with("rest") {
        let rest = rest(&root);
        if what == "rest-delete" {
            return if rest.iter().filter(|path| delete(path).is_err()).count() == 0 { 0 } else { 4 };
        }
        return if rest.is_empty() { 0 } else { 5 };
    }
    if running(&root) || launch::ensure_idle(&root).is_err() {
        return 3;
    }
    let downloads = super::downloads();
    match uninstall(&root, var("LOCALAPPDATA").as_deref(), (what != "all").then_some(downloads.as_deref()), &today()) {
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

/// `keep`: the folder for a copy of the saves, if one is wanted.
fn uninstall(root: &Path, local: Option<&Path>, keep: Option<Option<&Path>>, date: &str) -> Result<Vec<String>> {
    if let Some(downloads) = keep {
        let data = root.join("data");
        if data.is_dir() {
            let downloads = downloads.context("Finding your Downloads folder")?;
            export::export(&data, downloads, date).context("Your saves could not be copied to Downloads. Nothing was deleted")?;
        }
    }
    let config = store::load_lmb(root).ok();
    let shaders = config.as_ref().map(|config| frontier::resolve_cache_dir(root, config, local, None));
    // First, while their records are there: TrueKeys gives the game its own file back.
    addons::remove_all(root, &mut |_| ());
    let mut left = Vec::new();
    let mut go = |path: &Path| {
        if let Err(error) = delete(path) {
            left.push(format!("{error:#}"));
        }
    };
    if let Some(shaders) = shaders.map(|source| source.display_path().to_owned()).filter(|dir| dir.is_dir() && !dir.starts_with(root)) {
        if local.is_some_and(|local| shaders.starts_with(local.join(SHADERS))) {
            go(&shaders);
        } else {
            // A folder that the player chose: only what the launcher made there.
            let _ = frontier::clear_cache(&shaders);
            let _ = fs::remove_dir(&shaders); // Only when empty.
        }
    }
    if !GAME.iter().any(|exe| root.join(exe).is_file()) {
        let made = made(root);
        for entry in fs::read_dir(root).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let ours = |list: &[&str]| list.iter().any(|own| own.eq_ignore_ascii_case(&name));
            if ours(FOLDERS) || ours(FILES) || made.contains(&name) || STARTS.iter().any(|start| name.starts_with(start)) {
                go(&entry.path());
            }
        }
    }
    if let Some(local) = local {
        go(&local.join(WEBVIEW));
        let _ = fs::remove_dir(local.join(SHADERS)); // Only when empty.
        // With shaders there that are not Amer's, larp-more-better's own launcher is in use, and the other folder is its own too.
        if !local.join(SHADERS).exists() {
            go(&local.join(LAUNCHER));
        }
    }
    Ok(left)
}

/// The files Native Setup made in `root`, as it noted them.
fn made(root: &Path) -> BTreeSet<String> {
    let note = fs::read(root.join("larp-manifest.json")).ok().and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok());
    let files = note.as_ref().and_then(|note| note["output_sha256"].as_object());
    files.into_iter().flatten().filter_map(|(name, _)| name.split(['/', '\\']).next()).filter(|top| !matches!(*top, "" | "." | "..")).map(str::to_owned).collect()
}

/// What is left beside the launcher and its uninstaller. Nothing where the game itself is, or on the root of a drive.
fn rest(root: &Path) -> Vec<PathBuf> {
    fn game(dir: &Path, deep: usize) -> bool {
        fs::read_dir(dir).into_iter().flatten().flatten().any(|entry| {
            let folder = entry.metadata().is_ok_and(|meta| meta.is_dir() && !export::is_link(&meta));
            GAME.iter().any(|exe| entry.file_name().eq_ignore_ascii_case(exe)) || folder && deep > 0 && game(&entry.path(), deep - 1)
        })
    }
    if root.parent().is_none() || game(root, 3) {
        return Vec::new();
    }
    let own = |name: &OsStr| ["Amer-LARP.exe", "Uninstall.exe"].iter().any(|exe| name.eq_ignore_ascii_case(exe));
    fs::read_dir(root).into_iter().flatten().flatten().filter(|entry| !own(&entry.file_name())).map(|entry| entry.path()).collect()
}

fn today() -> String {
    let now = time::OffsetDateTime::now_utc();
    format!("{:04}-{:02}-{:02}", now.year(), u8::from(now.month()), now.day())
}

/// Ends the add-ons' programs in Amer's folder, and says whether the launcher or the game runs from there.
#[cfg(not(windows))]
fn running(_: &Path) -> bool {
    false
}

#[cfg(windows)]
fn running(root: &Path) -> bool {
    use windows::{
        Win32::{
            Foundation::{CloseHandle, HANDLE},
            System::{
                Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS},
                Threading::{
                    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, QueryFullProcessImageNameW, TerminateProcess,
                },
            },
        },
        core::PWSTR,
    };

    struct Owned(HANDLE);
    impl Drop for Owned {
        fn drop(&mut self) {
            // SAFETY: the handle is ours and is closed once.
            let _ = unsafe { CloseHandle(self.0) };
        }
    }
    let plain = |path: &str| path.trim_start_matches(r"\\?\").replace('/', "\\").to_lowercase();
    let root = plain(&root.to_string_lossy()).trim_end_matches('\\').to_owned() + "\\";
    let mut found = false;
    // SAFETY: plain Win32 calls on handles and buffers that live through them; `dwSize` is set as asked.
    unsafe {
        let Ok(list) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).map(Owned) else { return false };
        let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(list.0, &mut entry).is_ok();
        while more {
            if entry.th32ProcessID != std::process::id()
                && let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE, false, entry.th32ProcessID).map(Owned)
            {
                let mut name = [0u16; 1024];
                let mut len = name.len() as u32;
                if QueryFullProcessImageNameW(process.0, PROCESS_NAME_WIN32, PWSTR(name.as_mut_ptr()), &mut len).is_ok() {
                    let name = plain(&String::from_utf16_lossy(&name[..len as usize]));
                    if let Some(rel) = name.strip_prefix(&root) {
                        if rel.starts_with("rpc\\") || rel.starts_with("addons\\") {
                            let _ = TerminateProcess(process.0, 0);
                        } else if rel != "uninstall.exe" {
                            found = true;
                        }
                    }
                }
            }
            more = Process32NextW(list.0, &mut entry).is_ok();
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(path: PathBuf, body: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }

    fn installed(at: &Path) -> PathBuf {
        let root = at.join("Amer LARP");
        for name in [
            "Amer-LARP.exe", "Uninstall.exe", "holiday.jpg", "lmb.toml", "larp.exe", "larp_runtime.dll", "Bink2Scarlett.dll", "packs/a.txp", "cache-v07/a",
            "bin/dlss/x.dll", "data/amer/settings.json", "data/webview/x", "logs/play.log", "mods/a.asi", ".launcher-textures.lock",
        ] {
            put(root.join(name), "");
        }
        put(root.join("larp-manifest.json"), r#"{"output_sha256":{"Bink2Scarlett.dll":"0","sub/x.dll":"0","../out":"0"}}"#);
        put(root.join("data/7952987A/saves/u/SARC0001/0"), "save");
        put(at.join("Local/LarpLauncher/steam/1/x"), "steam");
        put(at.join("Local/app.zuancrisp.amer-larp/EBWebView/x"), "");
        put(at.join("Local/other/x"), "");
        root
    }

    #[test]
    fn amer_uninstalling_leaves_only_the_players_files_and_a_copy_of_the_saves() {
        let temp = tempfile::tempdir().unwrap();
        let root = installed(temp.path());
        let (local, downloads) = (temp.path().join("Local"), temp.path().join("Downloads"));
        // Without a place for the copy, nothing goes.
        assert!(uninstall(&root, Some(&local), Some(None), "2026-12-30").is_err());
        assert!(root.join("packs/a.txp").is_file() && local.join("LarpLauncher").is_dir());
        assert_eq!(uninstall(&root, Some(&local), Some(Some(&downloads)), "2026-12-30").unwrap(), Vec::<String>::new());
        assert_eq!(names(&root), ["Amer-LARP.exe", "Uninstall.exe", "holiday.jpg"]);
        assert_eq!(names(&local), ["other"]);
        assert_eq!(fs::read_to_string(downloads.join("Amer Backup 2026-12-30/7952987A/saves/u/SARC0001/0")).unwrap(), "save");
        assert_eq!(rest(&root), [root.join("holiday.jpg")]);
        // Those of larp-more-better's own launcher stay: Amer's shaders are beside it.
        let root = installed(&temp.path().join("2"));
        let local = temp.path().join("2/Local");
        put(root.join("lmb.toml"), &format!("[meta]\ncache_dir = {:?}\n", root.join("cache-v07")));
        put(local.join("larp-more-better/cache-v07/x"), "");
        uninstall(&root, Some(&local), None, "2026-12-30").unwrap();
        assert_eq!(names(&local), ["LarpLauncher", "larp-more-better", "other"]);
        put(root.join("a/b/Game_Scarlett_Master.exe"), "");
        assert!(rest(&root).is_empty() && rest(Path::new("/")).is_empty());
    }

    #[test]
    fn amer_in_the_games_folder_takes_nothing_of_the_game() {
        let temp = tempfile::tempdir().unwrap();
        let root = installed(temp.path());
        put(root.join("game_scarlett_master.exe"), "");
        uninstall(&root, None, None, "2026-12-30").unwrap();
        assert!(root.join("data").is_dir() && root.join("packs/a.txp").is_file());
    }

    #[test]
    fn amer_takes_the_launchers_files_over() {
        let temp = tempfile::tempdir().unwrap();
        let root = installed(temp.path());
        take_over(&root, &temp.path().join("Local"));
        assert_eq!(fs::read_to_string(root.join("data/launcher/steam/1/x")).unwrap(), "steam");
        assert_eq!(names(&temp.path().join("Local")), ["LarpLauncher", "other"]);
    }
}
