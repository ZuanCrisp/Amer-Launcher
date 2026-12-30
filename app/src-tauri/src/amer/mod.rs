//! What Amer adds to larp-more-better's launcher. Everything the launcher itself does (settings, play, crash
//! help, mods, updates, PC checks) is larp-more-better's own code, called through `gui/amer.rs`.
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub(crate) mod addons;
pub(crate) mod clean;
pub(crate) mod home;
pub(crate) mod saves;

/// The build number of this release, 0 for one built by hand. A rebuilt release has a higher one.
pub(crate) const BUILD: &str = env!("AMER_BUILD");

/// Amer's own settings, in `data/`, which an update never touches.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct Settings {
    pub(crate) rich_presence: bool,
    pub(crate) kerosene: bool,
    pub(crate) true_keys: bool,
    pub(crate) vi_emotes: bool,
    /// The theme, its own colours and the interface size. Only the window reads them.
    pub(crate) look: Value,
}

pub(crate) fn dir(root: &Path) -> PathBuf {
    root.join("data/amer")
}

pub(crate) fn load(root: &Path) -> Settings {
    fs::read(dir(root).join("settings.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

pub(crate) fn save(root: &Path, settings: &Settings) -> Result<()> {
    write_json(&dir(root).join("settings.json"), settings)
}

/// Writes through a new file, so a full disk or a crash never leaves half of one.
pub(crate) fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let dir = path.parent().context("No folder")?;
    fs::create_dir_all(dir).with_context(|| format!("Creating {}", dir.display()))?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer_pretty(&mut tmp, value)?;
    tmp.persist(path).with_context(|| format!("Writing {}", path.display()))?;
    Ok(())
}

pub(crate) fn save_places() -> saves::find::Places {
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
    saves::find::Places { roaming: var("APPDATA"), local: var("LOCALAPPDATA"), downloads: downloads() }
}

/// The player's Downloads folder.
pub(crate) fn downloads() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use windows::Win32::{
            System::Com::CoTaskMemFree,
            UI::Shell::{FOLDERID_Downloads, KF_FLAG_DEFAULT, SHGetKnownFolderPath},
        };
        unsafe {
            let path = SHGetKnownFolderPath(&FOLDERID_Downloads, KF_FLAG_DEFAULT, None).ok()?;
            let text = path.to_string().ok();
            CoTaskMemFree(Some(path.0.cast()));
            text.map(PathBuf::from)
        }
    }
    #[cfg(not(windows))]
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Downloads"))
}

/// Opens a file, a folder, a web page or a Windows settings page.
pub(crate) fn open(target: &str) -> Result<()> {
    #[cfg(windows)]
    {
        use windows::{
            Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
            core::{HSTRING, PCWSTR, w},
        };
        let code = unsafe {
            ShellExecuteW(None, w!("open"), &HSTRING::from(target), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL)
        };
        anyhow::ensure!(code.0 as usize > 32, "Could not open {target}");
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Command::new("xdg-open").arg(target).spawn().with_context(|| format!("Opening {target}"))?;
        Ok(())
    }
}

/// Shows a file in its folder.
pub(crate) fn reveal(path: &Path) -> Result<()> {
    if cfg!(windows) {
        Command::new("explorer.exe").arg("/select,").arg(path).spawn().context("Could not open the folder")?;
        Ok(())
    } else {
        open(&path.parent().unwrap_or(path).to_string_lossy())
    }
}

/// Runs a program without a console window.
pub(crate) fn quiet(command: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    command
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amer_settings_survive_an_older_or_broken_file() {
        let temp = tempfile::tempdir().unwrap();
        assert_eq!(load(temp.path()), Settings::default());
        let mut settings = Settings { kerosene: true, ..Settings::default() };
        settings.look = serde_json::json!({ "theme": "ocean" });
        save(temp.path(), &settings).unwrap();
        assert_eq!(load(temp.path()), settings);
        fs::write(dir(temp.path()).join("settings.json"), r#"{"trueKeys":true,"later":1}"#).unwrap();
        assert!(load(temp.path()).true_keys);
        fs::write(dir(temp.path()).join("settings.json"), "{").unwrap();
        assert_eq!(load(temp.path()), Settings::default());
    }
}
