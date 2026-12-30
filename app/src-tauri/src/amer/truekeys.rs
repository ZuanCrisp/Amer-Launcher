//! Amer Tequila: optional TrueKeys (native keyboard and mouse controls).
//!
//! `trainer/truekeys/` beside the launcher holds the official, unmodified
//! Windows release of FiveNine/truekeys (GPL-3.0): `truekeys.exe` (its
//! installer and key bindings editor) and `truekeys.dll`. When the player
//! turns on **TrueKeys** and plays, the launcher runs TrueKeys' own installer
//! on the game folder, the way its README describes for Tequila:
//! `truekeys.exe --install <game folder> --vodka`. That puts its plug-in in
//! place of the game's FidelityFX loader (the original is kept beside it),
//! writes or upgrades `truekeys.ini` and switches Tequila's own keyboard mode
//! off (`Enabled = 0` in `bindings.ini`). Tequila already routes the mouse
//! through the game window when it finds TrueKeys.
//!
//! Turning it off runs `truekeys.exe --uninstall <game folder>`, which puts
//! the game's files and Tequila's keyboard mode back. TrueKeys' uninstall also
//! deletes `truekeys.ini`, so the player's key bindings are kept first in the
//! launcher's data folder and put back the next time TrueKeys is turned on.
//! Only an install this launcher made is ever removed
//! (`amer/truekeys.json` in the data folder records the game folder).
//! Every outcome goes to the launcher log; nothing blocks play.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use super::STATE_DIR;

/// Folder beside the launcher that holds the official TrueKeys release.
pub(crate) const BUNDLE_DIR: &str = "trainer/truekeys";
const EXE: &str = "truekeys.exe";
const INI: &str = "truekeys.ini";
/// TrueKeys keeps the game's own FidelityFX loader under this name while it is installed.
const LOADER_ORIGINAL: &str = "amd_fidelityfx_loader_xbox_original.dll";
const STATE: &str = "truekeys.json";
const SAVED_INI: &str = "truekeys.ini";
/// TrueKeys' mark on a Tequila bindings line it switched off (its `vodka.rs`).
const NOTE: &str = "# truekeys; before: ";
const UNSET: &str = "not set";

#[derive(Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct State {
    /// The game folder this launcher installed TrueKeys into.
    game_dir: PathBuf,
}

fn bundle_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    Some(exe.parent()?.join(BUNDLE_DIR))
}

fn state_dir(data_dir: &Path) -> Result<PathBuf> {
    Ok(crate::config::data_dir(data_dir)?.join(STATE_DIR))
}

fn read_state(dir: &Path) -> Option<State> {
    fs::read(dir.join(STATE)).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok())
}

fn write_state(dir: &Path, state: Option<&State>) -> Result<()> {
    let path = dir.join(STATE);
    match state {
        Some(state) => {
            fs::create_dir_all(dir).with_context(|| format!("Creating {}", dir.display()))?;
            fs::write(&path, serde_json::to_vec_pretty(state)?)
                .with_context(|| format!("Writing {}", path.display()))
        }
        None if path.exists() => fs::remove_file(&path).with_context(|| format!("Removing {}", path.display())),
        None => Ok(()),
    }
}

/// Installs (`enabled`) or removes TrueKeys in the game folder for this play
/// session. `bindings` is Tequila's key bindings file setting (empty: default).
pub(crate) fn apply(enabled: bool, game_dir: &Path, data_dir: &Path, bindings: &Path, mut note: impl FnMut(String)) {
    let result = (|| -> Result<()> {
        let dir = state_dir(data_dir)?;
        let installed = read_state(&dir);
        if !enabled {
            if let Some(state) = installed {
                remove(&state.game_dir, &dir, bindings, &mut note)?;
            }
            return Ok(());
        }
        anyhow::ensure!(
            !game_dir.as_os_str().is_empty() && game_dir.is_dir(),
            "choose the game folder in Settings → Launcher → Folders first"
        );
        // Turned on for another game folder: take it out of the old one first.
        if let Some(state) = installed.filter(|s| s.game_dir != game_dir) {
            remove(&state.game_dir, &dir, bindings, &mut note)?;
        }
        install(game_dir, &dir, &mut note)
    })();
    if let Err(error) = result {
        note(format!("TrueKeys: {error:#}. Playing without TrueKeys."));
    }
}

fn install(game_dir: &Path, dir: &Path, note: &mut impl FnMut(String)) -> Result<()> {
    let exe = bundled_exe()?;
    // The player's key bindings from the last time TrueKeys was on; its installer upgrades them.
    let ini = game_dir.join(INI);
    let saved = dir.join(SAVED_INI);
    if !ini.exists() && saved.is_file() {
        fs::copy(&saved, &ini).with_context(|| format!("Putting your key bindings back in {}", ini.display()))?;
        note("TrueKeys: your key bindings are back from the last time TrueKeys was on.".to_owned());
    }
    run(&exe, &["--install".as_ref(), game_dir.as_os_str(), "--vodka".as_ref()], note)?;
    write_state(dir, Some(&State { game_dir: game_dir.to_owned() }))?;
    note("TrueKeys is on: keyboard and mouse use the game's own controls. Change keys with TrueKeys key bindings in Settings.".to_owned());
    Ok(())
}

fn remove(game_dir: &Path, dir: &Path, bindings: &Path, note: &mut impl FnMut(String)) -> Result<()> {
    if game_dir.is_dir() {
        // TrueKeys' uninstall deletes truekeys.ini: keep the player's key bindings first.
        let ini = game_dir.join(INI);
        if ini.is_file() {
            fs::create_dir_all(dir).with_context(|| format!("Creating {}", dir.display()))?;
            fs::copy(&ini, dir.join(SAVED_INI))
                .with_context(|| format!("Keeping your key bindings from {}", ini.display()))?;
        }
        if ini.is_file() || game_dir.join(LOADER_ORIGINAL).exists() {
            run(&bundled_exe()?, &["--uninstall".as_ref(), game_dir.as_os_str()], note)?;
        }
    }
    // A bindings file chosen in Settings: TrueKeys switches Tequila's mode off there itself
    // at the first start, and only puts the game folder's back. Put this one back too.
    if !bindings.as_os_str().is_empty() && bindings != game_dir.join("bindings.ini") {
        if let Ok(text) = fs::read_to_string(bindings) {
            if let Some(back) = switch_back(&text) {
                fs::write(bindings, back).with_context(|| format!("Writing {}", bindings.display()))?;
            }
        }
    }
    write_state(dir, None)?;
    note("TrueKeys is off: the game's files and Tequila's keyboard and mouse are back. Your key bindings are kept for next time.".to_owned());
    Ok(())
}

/// The bindings file with TrueKeys' switched-off line put back as it was
/// (the same rule as TrueKeys' own `vodka::switch_back`); `None` when it has none.
fn switch_back(text: &str) -> Option<String> {
    if !text.contains(NOTE) {
        return None;
    }
    let bom = if text.starts_with('\u{FEFF}') { "\u{FEFF}" } else { "" };
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out = bom.to_owned();
    for line in text[bom.len()..].lines() {
        match line.split_once(NOTE) {
            Some((_, before)) if before.trim() == UNSET => {}
            Some((_, before)) => {
                out.push_str(before);
                out.push_str(eol);
            }
            None => {
                out.push_str(line);
                out.push_str(eol);
            }
        }
    }
    Some(out)
}

fn bundled_exe() -> Result<PathBuf> {
    anyhow::ensure!(cfg!(windows), "TrueKeys is only bundled for Windows");
    let bundle = bundle_dir().context("cannot locate the launcher folder")?;
    let exe = bundle.join(EXE);
    anyhow::ensure!(
        exe.is_file() && bundle.join("truekeys.dll").is_file(),
        "the bundled TrueKeys in {} is incomplete. Reinstall Amer from its release",
        bundle.display()
    );
    Ok(exe)
}

/// Runs TrueKeys' installer without a window and passes its report to the log.
fn run(exe: &Path, args: &[&std::ffi::OsStr], note: &mut impl FnMut(String)) -> Result<()> {
    let mut command = std::process::Command::new(exe);
    command.args(args).current_dir(exe.parent().unwrap_or(Path::new(".")));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let output = command.output().with_context(|| format!("Starting {}", exe.display()))?;
    for line in String::from_utf8_lossy(&output.stdout).lines().filter(|l| !l.trim().is_empty()) {
        note(format!("TrueKeys: {}", line.trim_end()));
    }
    let errors = String::from_utf8_lossy(&output.stderr);
    let error = errors.lines().map(|l| l.trim().trim_start_matches("error: ")).find(|l| !l.is_empty());
    anyhow::ensure!(output.status.success(), "{}", error.unwrap_or("its installer failed"));
    Ok(())
}

/// Opens TrueKeys' own app (Bindings tab: change keys, presets) on the game folder.
/// Installs TrueKeys first when it is on and not in the game folder yet.
pub(crate) fn open_editor(enabled: bool, game_dir: &Path, data_dir: &Path) -> Result<()> {
    anyhow::ensure!(enabled, "Turn on TrueKeys first.");
    anyhow::ensure!(
        !game_dir.as_os_str().is_empty() && game_dir.is_dir(),
        "Choose the game folder in Settings → Launcher → Folders first."
    );
    let exe = bundled_exe()?;
    if !game_dir.join(INI).is_file() {
        let mut lines = Vec::new();
        install(game_dir, &state_dir(data_dir)?, &mut |line| lines.push(line))?;
    }
    // The app remembers its game folder in truekeys-data/settings.ini beside it; start it there.
    let data = exe.with_file_name("truekeys-data");
    let settings = data.join("settings.ini");
    let text = fs::read_to_string(&settings).unwrap_or_default();
    let folder = text
        .lines()
        .filter_map(|l| l.trim().split_once('='))
        .find(|(k, _)| k.trim() == "game_folder")
        .map(|(_, v)| v.trim().to_owned());
    if folder.as_deref().is_none_or(str::is_empty) {
        let mut lines: Vec<String> =
            text.lines().filter(|l| !l.trim_start().starts_with("game_folder")).map(str::to_owned).collect();
        lines.push(format!("game_folder = {}", game_dir.display()));
        fs::create_dir_all(&data).with_context(|| format!("Creating {}", data.display()))?;
        fs::write(&settings, lines.join("\n") + "\n").with_context(|| format!("Writing {}", settings.display()))?;
    }
    std::process::Command::new(&exe)
        .current_dir(exe.parent().unwrap_or(Path::new(".")))
        .spawn()
        .with_context(|| format!("Starting {}", exe.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amer_switch_back_restores_the_line_truekeys_changed() {
        let off = "\u{FEFF}Enabled = 0  # truekeys; before: Enabled = 1\r\nSensitivity = 0.2\r\n";
        assert_eq!(switch_back(off).unwrap(), "\u{FEFF}Enabled = 1\r\nSensitivity = 0.2\r\n");
        let added = "Enabled = 0  # truekeys; before: not set\nA = Enter\n";
        assert_eq!(switch_back(added).unwrap(), "A = Enter\n");
        assert_eq!(switch_back("Enabled = 0\n"), None);
    }

    #[test]
    fn amer_state_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let state = State { game_dir: PathBuf::from("C:/Games/GTA6") };
        write_state(dir.path(), Some(&state)).unwrap();
        assert_eq!(read_state(dir.path()), Some(state));
        write_state(dir.path(), None).unwrap();
        assert_eq!(read_state(dir.path()), None);
    }
}
