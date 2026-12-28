//! What Amer adds to Tequila's launcher: the add-ons, **Clean install** and its own settings. The update channel is
//! in `update.rs`, a part of `updater.rs`. Tequila's own files only get a line that calls this one
//! (`scripts/tequila/prepare.py`), so a new Tequila release seldom needs a change here.

use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};

use crate::{Launcher, Reply, config::Config, process, reply};

pub(crate) mod clean;
mod emotes;
mod export;
mod kerosene;
mod services;
mod truekeys;

/// The folder in the data folder with what the add-ons record.
const STATE_DIR: &str = "amer";

/// The switches on the Mods page. All are off until the player turns them on. In a file of its own beside
/// `launcher-config.json`: Tequila's own launcher, which shares that folder, would drop what it does not know.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct Settings {
    pub(crate) kerosene: bool,
    pub(crate) true_keys: bool,
    pub(crate) vi_emotes: bool,
}

fn file(base: &Path) -> PathBuf {
    base.join("amer.json")
}

pub(crate) fn load(base: &Path) -> Settings {
    fs::read(file(base)).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default()
}

pub(crate) fn save(base: &Path, settings: &Settings) -> Result<()> {
    fs::create_dir_all(base).with_context(|| format!("Creating {}", base.display()))?;
    let mut new = tempfile::NamedTempFile::new_in(base)?;
    serde_json::to_writer_pretty(&mut new, settings)?;
    new.persist(file(base)).with_context(|| format!("Writing {}", file(base).display()))?;
    Ok(())
}

/// Starts or stops the add-ons, right before the game starts and on its own thread: the first VI Emotes start
/// downloads. Every outcome is a line in the log, and no add-on stops the game.
pub(crate) fn before_play(base: &Path, config: &Config, root: &Path, mut note: impl FnMut(String)) {
    let settings = load(base);
    let paths = &config.paths;
    truekeys::apply(settings.true_keys, &paths.game_dir, &paths.data_dir, &paths.bindings, &mut note);
    if settings.vi_emotes {
        // Kerosene then runs through VISE (its installer puts it in plugins/), so ours steps aside.
        kerosene::apply(false, root, &mut note);
        emotes::apply(true, settings.kerosene, root, &paths.data_dir, &mut note);
    } else {
        emotes::apply(false, false, root, &paths.data_dir, &mut note);
        kerosene::apply(settings.kerosene, root, &mut note);
    }
}

/// Shows the lines the player waits for, or should know about, on the page. All of them are in the log.
pub(crate) fn tell(app: &AppHandle, line: &str) {
    if line.starts_with("VI Emotes") || line.ends_with("Playing without TrueKeys.") {
        let _ = app.emit("amer-note", (line, line.ends_with(emotes::FAILED) || line.ends_with("Playing without TrueKeys.")));
    }
}

#[tauri::command(async)]
pub(crate) fn amer_settings(state: State<'_, Launcher>) -> Settings {
    load(&state.base)
}

/// Saves a switch. A program of an add-on that is now off stops at once, also during a game; its files change with
/// the next Play.
#[tauri::command(async)]
pub(crate) fn amer_save(state: State<'_, Launcher>, settings: Settings) -> Reply<()> {
    let _lock = state.settings_io.lock().unwrap();
    reply(save(&state.base, &settings))?;
    services::stop_unused(&settings);
    Ok(())
}

/// TrueKeys' own window, on its Bindings page.
#[tauri::command(async)]
pub(crate) fn amer_truekeys_editor(state: State<'_, Launcher>, config: Config) -> Reply<()> {
    let enabled = load(&state.base).true_keys;
    reply(truekeys::open_editor(enabled, &config.paths.game_dir, &config.paths.data_dir))
}

/// The folder of `tequila.exe`, where mods go.
fn root(config: &Config) -> Result<PathBuf> {
    process::runtime_dir(&config.paths.larp_exe)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amer_settings_survive_an_older_or_broken_file() {
        let temp = tempfile::tempdir().unwrap();
        let base = temp.path().join("new");
        assert_eq!(load(&base), Settings::default());
        let settings = Settings { kerosene: true, ..Settings::default() };
        save(&base, &settings).unwrap();
        assert_eq!(load(&base), settings);
        fs::write(file(&base), r#"{"trueKeys":true,"later":1}"#).unwrap();
        assert!(load(&base).true_keys);
        fs::write(file(&base), "{").unwrap();
        assert_eq!(load(&base), Settings::default());
    }

    /// What the page gets at its start, for the pictures of `scripts/tequila/mockup/shots.cjs`.
    #[test]
    fn amer_dump() {
        let Some(to) = std::env::var_os("AMER_DUMP") else { return };
        let boot = crate::Bootstrap {
            app_version: crate::updater::CURRENT_VERSION.to_owned(),
            config: Config::initial(Path::new("/amer")),
            config_path: PathBuf::from("launcher-config.json"),
            default_launch: crate::LaunchOptions::default(),
            definitions: crate::settings::definitions(),
            notice: None,
        };
        fs::write(to, serde_json::to_vec_pretty(&boot).unwrap()).unwrap();
    }

    #[test]
    fn amer_leaves_a_game_without_add_ons_as_it_is() {
        let temp = tempfile::tempdir().unwrap();
        let (base, root) = (temp.path().join("base"), temp.path().join("tequila"));
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("xinput1_4.dll"), "the player's").unwrap();
        let mut config = Config::default();
        config.paths.data_dir = temp.path().join("data");
        let mut lines = Vec::new();
        before_play(&base, &config, &root, |line| lines.push(line));
        assert!(lines.is_empty(), "{lines:?}");
        assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
    }
}
