//! Arak Bali Launcher: optional GTA VI Discord Rich Presence.
//!
//! `rpc/` beside the launcher holds the official, unmodified release of
//! michaelpopi1/GTA-VI-Rich-Presence (GPL-3.0): `gta6_rpc.exe`, its data
//! files and its own `config.json` (its Discord application, buttons and
//! assets). The launcher only starts it when the player turns on
//! **Discord Rich Presence (GTA VI)** and plays, and stops it when the game
//! exits, so nothing keeps running after a session.

use std::path::PathBuf;
use std::process::Child;

/// Folder beside the launcher that holds the helper and its data.
pub(crate) const HELPER_DIR: &str = "rpc";
/// The helper's official entry point inside [`HELPER_DIR`]: the Windows
/// release ships `gta6_rpc.exe`, the Linux release `gta6_rpc.py`.
#[cfg(windows)]
pub(crate) const HELPER_EXE: &str = "gta6_rpc.exe";
#[cfg(not(windows))]
pub(crate) const HELPER_EXE: &str = "gta6_rpc.py";

/// The helper for one play session. Dropping it stops the helper; Discord
/// clears the presence when the helper's connection closes.
pub(crate) struct Session(Option<Child>);

impl Drop for Session {
    fn drop(&mut self) {
        if let Some(mut child) = self.0.take() {
            // Already gone (closed by hand, or exited) is fine.
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn helper_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    Some(exe.parent()?.join(HELPER_DIR))
}

/// Starts the presence helper for one play session. Every outcome is
/// reported through `note` (the launcher log); a failure never blocks play.
pub(crate) fn start(mut note: impl FnMut(String)) -> Session {
    let Some(dir) = helper_dir() else {
        note("Discord Rich Presence: cannot locate the launcher folder; skipped.".to_owned());
        return Session(None);
    };
    let exe = dir.join(HELPER_EXE);
    if !exe.is_file() {
        note(format!(
            "Discord Rich Presence is on, but {} is missing. Reinstall Arak Bali Launcher from its release ZIP.",
            exe.display()
        ));
        return Session(None);
    }
    Session(spawn(exe, dir, note))
}

#[cfg(windows)]
fn spawn(exe: PathBuf, dir: PathBuf, mut note: impl FnMut(String)) -> Option<Child> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    // No console window for the helper.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let result = Command::new(&exe)
        .arg("--config-file")
        .arg(dir.join("config.json"))
        .current_dir(&dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
    match result {
        Ok(child) => {
            note(format!("Discord Rich Presence (GTA VI) started (pid {})", child.id()));
            Some(child)
        }
        Err(error) => {
            note(format!("Discord Rich Presence could not start {}: {error}", exe.display()));
            None
        }
    }
}

#[cfg(not(windows))]
fn spawn(_exe: PathBuf, dir: PathBuf, mut note: impl FnMut(String)) -> Option<Child> {
    // The Linux release is the official gta6_rpc.py, run with the system python3.
    use std::process::{Command, Stdio};
    let script = dir.join("gta6_rpc.py");
    let result = Command::new("python3")
        .arg(&script)
        .arg("--config-file")
        .arg(dir.join("config.json"))
        .current_dir(&dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    match result {
        Ok(child) => {
            note(format!("Discord Rich Presence (GTA VI) started (pid {})", child.id()));
            Some(child)
        }
        Err(error) => {
            note(format!("Discord Rich Presence needs python3 to run {}: {error}", script.display()));
            None
        }
    }
}
