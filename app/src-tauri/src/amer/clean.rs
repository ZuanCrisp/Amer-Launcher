//! **Tools → Clean install**: deletes what the player ticks. Saves are always copied to Downloads and compared
//! first; if that fails, nothing is deleted. Only names that the launcher or larp.exe creates are ever removed,
//! and links are never followed. Game files and mods added by hand stay.
use std::{
    fs, io,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use larp_launcher::{frontier, launch, store};
use larp_settings::lmb_config::LmbConfig;
use serde::{Deserialize, Serialize};

use super::{
    addons,
    saves::{TITLE, export},
};

#[derive(Debug, Default, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub(crate) struct Items {
    cache: bool,
    settings: bool,
    mods: bool,
    logs: bool,
    saves: bool,
}

#[derive(Debug, Default, Serialize)]
pub(crate) struct Sizes {
    cache: u64,
    settings: u64,
    mods: u64,
    logs: u64,
    saves: u64,
    downloads: PathBuf,
}

#[derive(Debug, Default, Serialize)]
pub(crate) struct Outcome {
    freed: u64,
    backup: Option<export::Exported>,
    /// What could not be deleted, and why.
    problems: Vec<String>,
}

pub(crate) struct Places<'a> {
    pub(crate) root: &'a Path,
    pub(crate) cache: &'a Path,
    pub(crate) config: &'a LmbConfig,
}

impl Places<'_> {
    fn title(&self) -> PathBuf {
        self.root.join("data").join(TITLE)
    }

    fn settings(&self) -> Vec<PathBuf> {
        let mut out: Vec<_> =
            ["lmb.toml", "options.ini", "env.ini", "settings-backup"].iter().map(|n| self.root.join(n)).collect();
        out.push(self.title().join("settings.ini"));
        out
    }

    fn logs(&self) -> Vec<PathBuf> {
        vec![self.root.join("logs")]
    }

    fn saves(&self) -> Vec<PathBuf> {
        vec![self.title().join("saves")]
    }
}

/// Bytes at `path`, without following links.
fn size(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else { return 0 };
    if export::is_link(&meta) {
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
        Ok(meta) if export::is_link(&meta) => 0,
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
    ensure!(!export::is_link(&meta), "{} is a link; left alone", path.display());
    let result = if meta.is_dir() { fs::remove_dir_all(path) } else { fs::remove_file(path) };
    result.with_context(|| format!("Deleting {}", path.display()))
}

fn delete_all(paths: &[PathBuf], outcome: &mut Outcome) {
    for path in paths {
        let before = size(path);
        if let Err(error) = delete(path) {
            outcome.problems.push(format!("{error:#}"));
        }
        outcome.freed += before.saturating_sub(size(path));
    }
}

pub(crate) fn sizes(places: &Places, downloads: PathBuf) -> Sizes {
    Sizes {
        cache: size(places.cache),
        settings: total(&places.settings()),
        mods: total(&addons::installed(places.root)),
        logs: total(&places.logs()),
        saves: total(&places.saves()),
        downloads,
    }
}

pub(crate) fn run(places: &Places, items: Items, downloads: &Path, date: &str) -> Result<Outcome> {
    ensure!(items != Items::default(), "Choose what to delete");
    launch::ensure_idle(places.root)?;
    let mut outcome = Outcome {
        backup: export::export(&places.root.join("data"), downloads, date)
            .context("Your saves could not be backed up. Nothing was deleted")?,
        ..Outcome::default()
    };
    if items.mods {
        let installed = addons::installed(places.root);
        let before = total(&installed);
        outcome.problems.extend(addons::remove_all(places.root, &mut |line| launch::launcher_log(places.root, &line)));
        outcome.freed += before.saturating_sub(total(&installed));
        let mut settings = super::load(places.root);
        (settings.rich_presence, settings.kerosene, settings.true_keys, settings.vi_emotes) = Default::default();
        super::save(places.root, &settings)?;
    }
    if items.cache && places.cache.is_dir() {
        match frontier::clear_cache(places.cache) {
            Ok(bytes) => outcome.freed += bytes,
            Err(error) => outcome.problems.push(format!("Shader cache: {error:#}")),
        }
    }
    if items.logs {
        delete_all(&places.logs(), &mut outcome);
    }
    if items.settings {
        delete_all(&places.settings(), &mut outcome);
        let settings = super::load(places.root);
        super::save(places.root, &super::Settings { look: Default::default(), ..settings })?;
        // The folders stay chosen, so the game and a moved shader cache are found again.
        let mut fresh = LmbConfig::default();
        fresh.meta.game_dir.clone_from(&places.config.meta.game_dir);
        fresh.meta.cache_dir.clone_from(&places.config.meta.cache_dir);
        fresh.meta.setup_done = places.config.meta.setup_done;
        store::save_lmb(places.root, &fresh, "Clean install")?;
    }
    // Without a backup there are no saves to delete either.
    if items.saves && outcome.backup.is_some() {
        delete_all(&places.saves(), &mut outcome);
    }
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAVE: &str = "7952987A/saves/0009000000000001/00000000-0000-0000-0000-00007952987a/SARC0001/0";

    fn put(path: &Path, body: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }

    fn fixture() -> (tempfile::TempDir, LmbConfig) {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("app");
        put(&root.join("data").join(SAVE), "progress");
        put(&root.join("data/7952987A/settings.ini"), "[picture]");
        put(&root.join("options.ini"), "vsync=on");
        put(&root.join("logs/play.log"), "log");
        put(&root.join("bin/larp.exe"), "engine");
        put(&root.join("mods/mine.asi"), "mine");
        let mut config = LmbConfig::default();
        config.meta.game_dir = "D:\\Games\\GTA VI".into();
        config.meta.setup_done = true;
        store::save_lmb(&root, &config, "test").unwrap();
        (temp, config)
    }

    #[test]
    fn amer_clean_install_backs_up_saves_and_keeps_what_is_not_its_own() {
        let (temp, config) = fixture();
        let (root, cache) = (temp.path().join("app"), temp.path().join("cache-v080-a"));
        let places = Places { root: &root, cache: &cache, config: &config };
        let all = Items { cache: true, settings: true, mods: true, logs: true, saves: true };
        let down = temp.path().join("Downloads");
        let outcome = run(&places, all, &down, "2026-12-24").unwrap();
        assert!(outcome.problems.is_empty(), "{:?}", outcome.problems);
        let backup = outcome.backup.unwrap().path;
        assert_eq!(fs::read_to_string(backup.join(SAVE)).unwrap(), "progress");
        for gone in ["options.ini", "logs", "data/7952987A/saves", "data/7952987A/settings.ini"] {
            assert!(!root.join(gone).exists(), "{gone}");
        }
        assert!(root.join("bin/larp.exe").is_file() && root.join("mods/mine.asi").is_file());
        let fresh = store::load_lmb(&root).unwrap();
        assert_eq!(fresh.meta.game_dir, config.meta.game_dir);
        assert!(fresh.meta.setup_done);
    }

    #[test]
    fn amer_clean_install_deletes_nothing_when_the_backup_fails() {
        let (temp, config) = fixture();
        let root = temp.path().join("app");
        let blocked = temp.path().join("file");
        fs::write(&blocked, "").unwrap();
        let places = Places { root: &root, cache: &temp.path().join("none"), config: &config };
        let error = run(&places, Items { saves: true, logs: true, ..Items::default() }, &blocked, "2026-12-24");
        assert!(format!("{:#}", error.unwrap_err()).contains("Nothing was deleted"));
        assert!(root.join("data").join(SAVE).is_file() && root.join("logs/play.log").is_file());
    }
}
