//! What Amer adds to Tequila's launcher: the add-ons, **Clean install** and its own settings. The update channel is
//! in `update.rs`, a part of `updater.rs`, and the add-ons go in through Tequila's Mod Manager by `library.rs`, a part of
//! `mods/library.rs`. Tequila's own files only get a line that calls this one (`scripts/tequila/prepare.py`), so a new
//! Tequila release seldom needs a change here.

use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State, async_runtime};

use crate::{Launcher, Reply, config::Config, mods::library::amer as library, native, process, reply};

pub(crate) mod clean;
mod emotes;
mod export;
pub(crate) mod home;
mod old;
mod services;
mod truekeys;
/// Written by `prepare.py`: the version of the bundled Kerosene.
mod version;

/// The folder in the data folder with what the add-ons record.
const STATE_DIR: &str = "amer";
/// The official Kerosene release beside the launcher.
const KEROSENE_DIR: &str = "trainer/kerosene";
/// How a line ends that says an add-on could not be started.
const FAILED: &str = "Playing without it.";

/// Amer's own switches. In a file of its own beside `launcher-config.json`: Tequila's own launcher, which shares that
/// folder, would drop what it does not know. Kerosene and VI Emotes are switched in Tequila's Mod Manager; their fields
/// are from v0.8.1, and only read to bring them over.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct Settings {
    pub(crate) true_keys: bool,
    #[serde(skip_serializing)]
    kerosene: bool,
}

/// The add-ons as the page shows them.
#[derive(Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Shown {
    kerosene: bool,
    vi_emotes: bool,
    true_keys: bool,
    /// VI Emotes is on the disk: turning it on downloads nothing.
    vi_emotes_here: bool,
}

fn launcher_dir() -> Result<PathBuf> {
    let exe = std::env::current_exe().context("cannot locate the launcher")?;
    Ok(exe.parent().context("cannot locate the launcher folder")?.to_owned())
}

fn bundle() -> Result<PathBuf> {
    Ok(launcher_dir()?.join(KEROSENE_DIR))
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

/// Right before the game starts, on its own thread: TrueKeys, which goes into the game folder, and a look at whether
/// Kerosene still stands where VISE lets it load. Every outcome is a line in the log, and no add-on stops the game.
pub(crate) fn before_play(base: &Path, config: &Config, mut note: impl FnMut(String)) {
    let settings = load(base);
    let paths = &config.paths;
    truekeys::apply(settings.true_keys, &paths.game_dir, &paths.data_dir, &paths.bindings, &mut note);
    let root = root(config).ok();
    if root.is_some_and(|root| library::is_on(&root, library::KEROSENE)) {
        let settled = bundle().and_then(|from| library::change(config, |root| library::settle(root, &from, version::KEROSENE)));
        match settled {
            Ok(()) => note("Kerosene trainer is on: press F4 (or RB + d-pad left) in the game.".to_owned()),
            Err(error) => note(format!("Kerosene trainer: {error:#}. {FAILED}")),
        }
    }
}

/// Shows the lines the player waits for, or should know about, on the page. All of them are in the log.
pub(crate) fn tell(app: &AppHandle, line: &str) {
    let failed = line.ends_with(FAILED) || line.ends_with("Playing without TrueKeys.");
    if failed || line.starts_with("VI Emotes") {
        let _ = app.emit("amer-note", (line, failed));
    }
}

/// The folder of `tequila.exe`, where mods go.
fn root(config: &Config) -> Result<PathBuf> {
    process::runtime_dir(&config.paths.larp_exe)
}

fn shown(base: &Path, root: Option<&Path>) -> Shown {
    let on = |id| root.is_some_and(|root| library::is_on(root, id));
    Shown {
        kerosene: on(library::KEROSENE),
        vi_emotes: on(library::EMOTES),
        true_keys: load(base).true_keys,
        vi_emotes_here: root.and_then(|root| library::version(root, library::EMOTES)).is_some_and(|v| emotes::read_pin().is_ok_and(|pin| pin.version == v)),
    }
}

/// Runs `job` as Tequila runs its own changes: not beside another one, and not during a game.
fn alone<T>(state: &Launcher, job: impl FnOnce() -> Result<T>) -> Result<T> {
    let _operation =
        state.operations.try_lock().map_err(|_| anyhow::anyhow!("Another launcher operation is in progress"))?;
    ensure!(!state.runner.busy() && !native::running(), "Close the game before changing mods");
    job()
}

/// What Amer Tequila v0.8.1 installed goes over to Tequila's Mod Manager.
fn bring_over(app: &AppHandle, state: &Launcher, config: &Config) {
    let Ok(at) = root(config) else { return };
    if !old::there(&at, &config.paths.data_dir) {
        return;
    }
    let done = alone(state, || {
        let found = library::change(config, |root| old::take_out(root, &config.paths.data_dir))?;
        if found.kerosene && load(&state.base).kerosene {
            let from = bundle()?;
            library::change(config, |root| library::kerosene(root, &from, version::KEROSENE, true))?;
        }
        old::drop_bundle();
        Ok(found)
    });
    let line = match done {
        Ok(found) if found.emotes => "VI Emotes: Tequila now has VISE itself. Turn VI Emotes on again to install it there.".to_owned(),
        Ok(_) => return,
        Err(error) => format!("Bringing Amer's add-ons over: {error:#}"),
    };
    let _ = app.emit("amer-note", (line, true));
}

#[tauri::command]
pub(crate) async fn amer_settings(app: AppHandle, state: State<'_, Launcher>, config: Config) -> Reply<Shown> {
    let state = state.inner().clone();
    async_runtime::spawn_blocking(move || {
        bring_over(&app, &state, &config);
        shown(&state.base, root(&config).ok().as_deref())
    })
    .await
    .map_err(|error| error.to_string())
}

/// Turns one add-on on or off. Kerosene and VI Emotes change at once, TrueKeys with the next Play; its window closes at once.
#[tauri::command]
pub(crate) async fn amer_switch(app: AppHandle, state: State<'_, Launcher>, config: Config, addon: String, on: bool) -> Reply<Shown> {
    let state = state.inner().clone();
    async_runtime::spawn_blocking(move || {
        reply((|| {
            match addon.as_str() {
                "trueKeys" => {
                    let _lock = state.settings_io.lock().unwrap();
                    let settings = Settings { true_keys: on, ..load(&state.base) };
                    save(&state.base, &settings)?;
                    services::stop_unused(&settings);
                }
                "kerosene" => alone(&state, || {
                    let from = bundle()?;
                    library::change(&config, |root| library::kerosene(root, &from, version::KEROSENE, on))
                })?,
                "viEmotes" if !on => alone(&state, || library::change(&config, library::emotes_off))?,
                "viEmotes" => alone(&state, || {
                    let (from, pin, at) = (bundle()?, emotes::read_pin()?, root(&config)?);
                    let mut package = None;
                    if library::version(&at, library::EMOTES).as_ref() != Some(&pin.version) {
                        let folder = crate::config::data_dir(&config.paths.data_dir)?.join(STATE_DIR);
                        package = Some(emotes::download(&pin, &folder, &mut |line| {
                            let _ = app.emit("amer-note", (line, false));
                        })?);
                        let _ = app.emit("amer-note", ("VI Emotes: putting it in place. This takes a few minutes.", false));
                    }
                    library::change(&config, |root| library::emotes(root, &from, package.as_deref(), &pin.version))?;
                    if let Some(zip) = package {
                        let _ = fs::remove_file(zip);
                    }
                    Ok(())
                })?,
                _ => anyhow::bail!("Unknown add-on {addon}"),
            }
            Ok(shown(&state.base, root(&config).ok().as_deref()))
        })())
    })
    .await
    .map_err(|error| error.to_string())?
}

/// TrueKeys' own window, on its Bindings page.
#[tauri::command(async)]
pub(crate) fn amer_truekeys_editor(state: State<'_, Launcher>, config: Config) -> Reply<()> {
    let enabled = load(&state.base).true_keys;
    reply(truekeys::open_editor(enabled, &config.paths.game_dir, &config.paths.data_dir))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amer_settings_survive_an_older_or_broken_file() {
        let temp = tempfile::tempdir().unwrap();
        let base = temp.path().join("new");
        assert_eq!(load(&base), Settings::default());
        let settings = Settings { true_keys: true, ..Settings::default() };
        save(&base, &settings).unwrap();
        assert_eq!(load(&base), settings);
        fs::write(file(&base), r#"{"kerosene":true,"trueKeys":true,"viEmotes":true,"later":1}"#).unwrap();
        assert!(load(&base).true_keys && load(&base).kerosene);
        save(&base, &load(&base)).unwrap();
        assert!(load(&base).true_keys && !load(&base).kerosene, "v0.8.1's switches are not kept");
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
            playtime: Default::default(),
            auto_play: false,
        };
        fs::write(to, serde_json::to_vec_pretty(&boot).unwrap()).unwrap();
    }

    #[test]
    fn amer_leaves_a_game_without_add_ons_as_it_is() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("tequila");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("tequila.exe"), "").unwrap();
        fs::write(root.join("xinput1_4.dll"), "the player's").unwrap();
        let mut config = Config::default();
        config.paths.data_dir = temp.path().join("data");
        config.paths.larp_exe = root.join("tequila.exe");
        let mut lines = Vec::new();
        before_play(&temp.path().join("base"), &config, |line| lines.push(line));
        assert!(lines.is_empty(), "{lines:?}");
        assert_eq!(fs::read_dir(&root).unwrap().count(), 2);
        assert_eq!(shown(temp.path(), Some(&root)), Shown::default());
    }
}
