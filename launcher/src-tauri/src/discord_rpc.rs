//! Arak Bali Launcher: optional GTA VI Discord Rich Presence.
//!
//! The helper is `rpc/arak-rpc.exe` beside the launcher, built from
//! michaelpopi1/GTA-VI-Rich-Presence (GPL-3.0) with its data files and
//! `rpc/config.json`. The launcher only starts it when the player turns on
//! **Discord Rich Presence (GTA VI)** and plays. The helper finds the game
//! process on its own, clears the presence when the game closes and then
//! exits (`--exit-with-game`), so nothing keeps running after a session.

use std::path::PathBuf;

/// Folder beside the launcher that holds the helper and its data.
pub(crate) const HELPER_DIR: &str = "rpc";
/// Helper executable inside [`HELPER_DIR`].
pub(crate) const HELPER_EXE: &str = "arak-rpc.exe";

fn helper_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    Some(exe.parent()?.join(HELPER_DIR))
}

/// Starts the presence helper for one play session. Every outcome is
/// reported through `note` (the launcher log); a failure never blocks play.
pub(crate) fn start(mut note: impl FnMut(String)) {
    let Some(dir) = helper_dir() else {
        note("Discord Rich Presence: cannot locate the launcher folder; skipped.".to_owned());
        return;
    };
    let exe = dir.join(HELPER_EXE);
    if !exe.is_file() {
        note(format!(
            "Discord Rich Presence is on, but {} is missing. Reinstall Arak Bali Launcher from its release ZIP.",
            exe.display()
        ));
        return;
    }
    spawn(exe, dir, note);
}

#[cfg(windows)]
fn spawn(exe: PathBuf, dir: PathBuf, mut note: impl FnMut(String)) {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    // No console window for the helper.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let result = Command::new(&exe)
        .arg("--exit-with-game")
        .arg("--config-file")
        .arg(dir.join("config.json"))
        .current_dir(&dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
    match result {
        // The helper exits by itself after the game closes; do not wait on it.
        Ok(child) => note(format!("Discord Rich Presence (GTA VI) started (pid {})", child.id())),
        Err(error) => note(format!("Discord Rich Presence could not start {}: {error}", exe.display())),
    }
}

#[cfg(not(windows))]
fn spawn(_exe: PathBuf, _dir: PathBuf, mut note: impl FnMut(String)) {
    note(
        "Discord Rich Presence helper is bundled for Windows only. On Linux run rpc/gta6_rpc.py with python3 instead."
            .to_owned(),
    );
}
