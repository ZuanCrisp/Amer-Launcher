//! **Settings → Launcher → Clean install**: deletes what the player ticks. Saves are always copied to Downloads and
//! compared first; if that fails, nothing is deleted. The data and cache folders can be any folder the player chose,
//! so only names that `tequila.exe` or this launcher creates there are ever removed, and links are never followed.
//! Game files and mods added by hand stay.
use std::{
    fs, io,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State, async_runtime};

use super::{STATE_DIR, Settings, export, library, truekeys};
use crate::{
    Launcher, Reply,
    config::Config,
    native, reply,
    saves::{TITLE, linked},
};

/// What `tequila.exe` creates in the cache folder (`Config::cache_subdir` in its source).
const CACHE: [&str; 5] = ["shaders", "pipelines", "images", "dstorage", "native"];

#[derive(Debug, Default, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub(crate) struct Items {
    cache: bool,
    settings: bool,
    mods: bool,
    logs: bool,
    saves: bool,
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub(crate) struct Sizes {
    cache: u64,
    settings: u64,
    mods: u64,
    logs: u64,
    saves: u64,
    /// Where the save backup goes.
    downloads: PathBuf,
}

#[derive(Debug, Default, Serialize)]
pub(crate) struct Outcome {
    freed: u64,
    backup: Option<export::Exported>,
    /// What could not be deleted, and why.
    problems: Vec<String>,
}

struct Places<'a> {
    base: &'a Path,
    /// The folder of `tequila.exe`, when it is chosen.
    root: Option<&'a Path>,
    config: &'a Config,
}

impl Places<'_> {
    fn data(&self) -> Option<&Path> {
        Some(self.config.paths.data_dir.as_path()).filter(|p| p.is_absolute())
    }

    fn cache(&self) -> Vec<PathBuf> {
        let dir = &self.config.paths.cache_dir;
        if dir.is_absolute() { CACHE.iter().map(|name| dir.join(name)).collect() } else { Vec::new() }
    }

    fn settings(&self) -> Vec<PathBuf> {
        self.data().map(|data| data.join(TITLE).join("settings.ini")).into_iter().collect()
    }

    fn logs(&self) -> Vec<PathBuf> {
        let mut out = vec![self.base.join("logs")];
        out.extend(self.data().map(|data| data.join(STATE_DIR).join("downloads")));
        out
    }

    fn saves(&self) -> Vec<PathBuf> {
        self.data().map(|data| data.join(TITLE).join("saves")).into_iter().collect()
    }

    fn mods(&self) -> Vec<PathBuf> {
        self.root.map(library::installed_files).unwrap_or_default()
    }
}

/// Bytes at `path`, without following links.
pub(crate) fn size(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else { return 0 };
    if linked(&meta) {
        return 0;
    }
    if !meta.is_dir() {
        return meta.len();
    }
    under(path)
}

/// A shader cache has a great many files. Windows gives their sizes along with the folder's list; asking for each by its path
/// opens it, which took long enough for the button to seem dead.
fn under(dir: &Path) -> u64 {
    let sizes = fs::read_dir(dir).into_iter().flatten().flatten().map(|entry| match entry.metadata() {
        Ok(meta) if linked(&meta) => 0,
        Ok(meta) if meta.is_dir() => under(&entry.path()),
        Ok(meta) => meta.len(),
        Err(_) => 0,
    });
    sizes.sum()
}

fn total(paths: &[PathBuf]) -> u64 {
    paths.iter().map(|p| size(p)).sum()
}

pub(crate) fn delete(path: &Path) -> Result<()> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e).with_context(|| format!("Checking {}", path.display())),
    };
    ensure!(!linked(&meta), "{} is a link; left alone", path.display());
    let result = if meta.is_dir() { fs::remove_dir_all(path) } else { fs::remove_file(path) };
    result.with_context(|| format!("Deleting {}", path.display()))
}

fn delete_all(paths: &[PathBuf], outcome: &mut Outcome) {
    for path in paths {
        let before = size(path);
        if let Err(error) = delete(path) {
            outcome.problems.push(format!("{error:#}"));
        }
        // (Part of a folder can be gone when one file in it is in use.)
        outcome.freed += before.saturating_sub(size(path));
    }
}

fn remove_mods(places: &Places, outcome: &mut Outcome) {
    let paths = &places.config.paths;
    let files = places.mods();
    let before = total(&files);
    if places.root.is_some() && let Err(error) = library::change(places.config, library::remove) {
        outcome.problems.push(format!("Kerosene, VI Emotes: {error:#}"));
    }
    let mut notes = Vec::new();
    truekeys::apply(false, &paths.game_dir, &paths.data_dir, &paths.bindings, |line| notes.push(line));
    outcome.freed += before.saturating_sub(total(&files));
    // It keeps its record while it is still installed.
    if places.data().is_some_and(|data| data.join(STATE_DIR).join("truekeys.json").exists()) {
        let why = notes.iter().rev().find(|n| n.starts_with("TrueKeys")).cloned();
        outcome.problems.push(why.unwrap_or_else(|| "TrueKeys could not be removed.".to_owned()));
    }
}

/// For the uninstaller: every add-on goes, TrueKeys out of the game's folder too.
pub(crate) fn take_add_ons_out(root: &Path, config: &Config) {
    remove_mods(&Places { base: root, root: Some(root), config }, &mut Outcome::default());
}

/// What the launcher and the game made in the data and cache folders of these settings.
pub(crate) fn made_in(config: &Config) -> Vec<PathBuf> {
    let places = Places { base: Path::new(""), root: None, config };
    let data = places.data().into_iter().flat_map(|dir| [dir.join(TITLE), dir.join(STATE_DIR)]);
    data.chain(places.cache()).collect()
}

/// Defaults, but the folders and the look of the launcher stay, so saves in a folder the player chose are still found.
fn fresh(current: &Config) -> Config {
    Config { paths: current.paths.clone(), theme: current.theme.clone(), ..Config::default() }
}

fn run(places: &Places, items: Items, downloads: &Path, date: &str) -> Result<Outcome> {
    ensure!(items != Items::default(), "Choose what to delete");
    let mut outcome = Outcome::default();
    // Everything that can refuse comes before the first deletion.
    if let Some(data) = places.data() {
        outcome.backup =
            export::export(data, downloads, date).context("Your saves could not be backed up. Nothing was deleted")?;
    }
    if items.settings {
        fresh(places.config).save(places.base).context("Nothing was deleted")?;
        delete_all(&places.settings(), &mut outcome);
    }
    if items.mods {
        super::save(places.base, &Settings::default())?;
        remove_mods(places, &mut outcome);
    }
    if items.cache {
        delete_all(&places.cache(), &mut outcome);
    }
    if items.logs {
        delete_all(&places.logs(), &mut outcome);
    }
    // Without a backup there are no saves either.
    if items.saves && outcome.backup.is_some() {
        delete_all(&places.saves(), &mut outcome);
    }
    Ok(outcome)
}

fn downloads(app: &AppHandle) -> Result<PathBuf> {
    app.path().download_dir().context("Finding your Downloads folder")
}

#[tauri::command]
pub(crate) async fn amer_clean_sizes(app: AppHandle, state: State<'_, Launcher>, config: Config) -> Reply<Sizes> {
    let base = state.base.clone();
    async_runtime::spawn_blocking(move || {
        reply((|| {
            let root = super::root(&config).ok();
            let places = Places { base: &base, root: root.as_deref(), config: &config };
            Ok(Sizes {
                cache: total(&places.cache()),
                settings: total(&places.settings()),
                mods: total(&places.mods()),
                logs: total(&places.logs()),
                saves: total(&places.saves()),
                downloads: downloads(&app)?,
            })
        })())
    })
    .await
    .map_err(|error| error.to_string())?
}

/// The page starts the launcher again afterwards ([`amer_restart`]): what it shows is from before.
#[tauri::command]
pub(crate) async fn amer_clean(
    app: AppHandle,
    state: State<'_, Launcher>,
    config: Config,
    items: Items,
    date: String,
) -> Reply<Outcome> {
    let state = state.inner().clone();
    async_runtime::spawn_blocking(move || {
        reply((|| {
            let _operation = state
                .operations
                .try_lock()
                .map_err(|_| anyhow::anyhow!("Another launcher operation is in progress"))?;
            ensure!(!state.runner.busy(), "Stop the game first");
            ensure!(!native::running(), native::RUNNING);
            let _settings = state.settings_io.lock().unwrap();
            let root = super::root(&config).ok();
            let places = Places { base: &state.base, root: root.as_deref(), config: &config };
            run(&places, items, &downloads(&app)?, &date)
        })())
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub(crate) fn amer_restart(app: AppHandle, state: State<'_, Launcher>) -> Reply<()> {
    if state.runner.busy() {
        return Err("Stop the game first".into());
    }
    state.discord.shutdown();
    app.restart()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(path: PathBuf) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"12345").unwrap();
    }

    #[test]
    fn amer_clean_install_deletes_only_what_is_ticked_and_backs_the_saves_up() {
        let _turn = crate::mods::tests::turn(); // Tequila's tests that change mods take turns too.
        let temp = tempfile::tempdir().unwrap();
        let at = |rel: &str| temp.path().join(rel);
        for rel in [
            "data/7952987A/saves/u/t/SARC0001/0", "data/7952987A/settings.ini", "data/7952987A/own.txt", "cache/shaders/a", "cache/mine.txt",
            "base/logs/launcher.log", "root/mods/mine.asi",
        ] {
            put(at(rel));
        }
        let mut config = Config::default();
        config.paths.data_dir = at("data");
        config.paths.cache_dir = at("cache");
        config.launch.skip_intro = !config.launch.skip_intro;
        let root = at("root");
        let base = at("base");
        fs::write(root.join("tequila.exe"), "").unwrap();
        config.paths.larp_exe = root.join("tequila.exe");
        super::super::save(&base, &Settings { true_keys: true, ..Settings::default() }).unwrap();
        let places = Places { base: &base, root: Some(&root), config: &config };
        assert!(run(&places, Items::default(), &at("down"), "2026-12-28").is_err());
        assert!(!at("down").exists());

        let outcome = run(&places, Items { cache: true, ..Items::default() }, &at("down"), "2026-12-28").unwrap();
        assert_eq!((outcome.freed, outcome.problems.len()), (5, 0));
        assert!(at("down/Amer Backup 2026-12-28/7952987A/saves/u/t/SARC0001/0").is_file());
        assert!(!at("cache/shaders").exists() && at("cache/mine.txt").is_file() && at("base/logs").exists());
        assert!(super::super::load(&base).true_keys);

        let all = Items { cache: true, settings: true, mods: true, logs: true, saves: true };
        let outcome = run(&places, all, &at("down"), "2026-12-28").unwrap();
        assert!(outcome.problems.is_empty(), "{:?}", outcome.problems);
        assert!(at("down/Amer Backup 2026-12-28 (2)").is_dir());
        assert!(!at("data/7952987A/saves").exists() && !at("data/7952987A/settings.ini").exists() && !at("base/logs").exists());
        assert!(at("data/7952987A/own.txt").is_file() && at("root/mods/mine.asi").is_file());
        assert_eq!(super::super::load(&base), Settings::default());
        let saved: Config = serde_json::from_slice(&fs::read(base.join("launcher-config.json")).unwrap()).unwrap();
        assert_eq!((saved.paths, saved.launch), (config.paths.clone(), Config::default().launch));
    }

    #[test]
    fn amer_clean_install_deletes_nothing_when_the_backup_fails() {
        let _turn = crate::mods::tests::turn(); // Tequila's tests that change mods take turns too.
        let temp = tempfile::tempdir().unwrap();
        put(temp.path().join("data/7952987A/saves/u/t/SARC0001/0"));
        put(temp.path().join("cache/shaders/a"));
        put(temp.path().join("down"));
        let mut config = Config::default();
        config.paths.data_dir = temp.path().join("data");
        config.paths.cache_dir = temp.path().join("cache");
        let base = temp.path().join("base");
        let places = Places { base: &base, root: None, config: &config };
        let items = Items { cache: true, saves: true, ..Items::default() };
        assert!(run(&places, items, &temp.path().join("down"), "2026-12-28").is_err());
        assert!(temp.path().join("cache/shaders/a").is_file());
        assert!(temp.path().join("data/7952987A/saves/u/t/SARC0001/0").is_file());
    }
}
