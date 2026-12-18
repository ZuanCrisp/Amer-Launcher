//! Arak Bali Launcher: optional ApexSenseBridge "Force continuous activation".
//!
//! ApexSenseBridge (ReynArts/ApexSenseBridge) presents a Flydigi APEX
//! controller as a virtual DualSense. It needs its own installer (drivers,
//! one-time administrator rights), so Arak Bali does not ship it: when the
//! player turns on **ApexSenseBridge: Force continuous activation** and plays,
//! the launcher starts the installed Tray as
//! `ApexSenseBridgeTray.exe --force-always-on`, the documented start option
//! that turns on Force continuous activation for that run only (it is never
//! written to ApexSenseBridge's settings). The game then finds the virtual
//! DualSense already plugged in.
//!
//! A Tray that is already running ignores the option (ApexSenseBridge's own
//! rule), so the launcher then only says so in the log. The Tray it starts
//! keeps running after the game, like one started by hand: exit it from its
//! tray icon, which unhides the physical controller cleanly. Every outcome
//! goes to the launcher log; nothing blocks play.

/// The Tray program inside an ApexSenseBridge installation.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) const TRAY_EXE: &str = "ApexSenseBridgeTray.exe";
/// ApexSenseBridge's start option for Force continuous activation.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) const FORCE_ON: &str = "--force-always-on";
/// The folder its installer uses under Program Files.
#[cfg_attr(not(windows), allow(dead_code))]
const INSTALL_DIR: &str = "ApexSenseBridge";

/// Where the installer puts the Tray, from Program Files variables.
#[cfg_attr(not(windows), allow(dead_code))]
fn candidates(vars: &[Option<std::ffi::OsString>]) -> Vec<std::path::PathBuf> {
    let mut out: Vec<std::path::PathBuf> = Vec::new();
    for dir in vars.iter().flatten() {
        let path = std::path::Path::new(dir).join(INSTALL_DIR).join(TRAY_EXE);
        if !out.contains(&path) {
            out.push(path);
        }
    }
    out
}

/// True when the lower-case process list already has a Tray.
#[cfg_attr(not(windows), allow(dead_code))]
fn tray_running(processes: &[String]) -> bool {
    let name = TRAY_EXE.to_ascii_lowercase();
    processes.iter().any(|p| *p == name)
}

/// Starts ApexSenseBridge with Force continuous activation before the game.
#[cfg(windows)]
pub(crate) fn start(mut note: impl FnMut(String)) {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};

    let vars = ["ProgramW6432", "ProgramFiles", "ProgramFiles(x86)"].map(std::env::var_os);
    let paths = candidates(&vars);
    let Some(tray) = paths.iter().find(|p| p.is_file()).cloned() else {
        note(format!(
            "ApexSenseBridge: {TRAY_EXE} was not found ({}). Install ApexSenseBridge with its Setup, or turn this option off.",
            paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ")
        ));
        return;
    };
    if tray_running(&crate::platform::checks::processes()) {
        note(
            "ApexSenseBridge is already running, so it ignores the start option. Turn on Force continuous activation in its window, or exit it from its tray icon before Play.".to_owned(),
        );
        return;
    }
    // A detached GUI process of its own: it outlives this play session.
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    let result = Command::new(&tray)
        .arg(FORCE_ON)
        .current_dir(tray.parent().unwrap_or(std::path::Path::new(".")))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP)
        .spawn();
    match result {
        Ok(child) => {
            note(format!(
                "ApexSenseBridge started with Force continuous activation (pid {}). It keeps running after the game: exit it from its tray icon when you finish.",
                child.id()
            ));
            // ApexSenseBridge asks for 1 to 2 seconds before the game starts,
            // so the virtual DualSense is plugged in from the first frame.
            std::thread::sleep(std::time::Duration::from_secs(3));
        }
        Err(error) => note(format!("ApexSenseBridge could not start {}: {error}", tray.display())),
    }
}

#[cfg(not(windows))]
pub(crate) fn start(mut note: impl FnMut(String)) {
    note("ApexSenseBridge runs on Windows only; the option is skipped.".to_owned());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;

    #[test]
    fn looks_in_program_files_once_each() {
        let vars = [
            Some(OsString::from("C:\\Program Files")),
            Some(OsString::from("C:\\Program Files")),
            None,
            Some(OsString::from("C:\\Program Files (x86)")),
        ];
        let found = candidates(&vars);
        assert_eq!(found.len(), 2);
        assert!(found[0].ends_with(std::path::Path::new("ApexSenseBridge").join(TRAY_EXE)));
    }

    #[test]
    fn sees_a_running_tray_by_its_image_name() {
        let list = |names: &[&str]| names.iter().map(|n| n.to_ascii_lowercase()).collect::<Vec<_>>();
        assert!(tray_running(&list(&["explorer.exe", "ApexSenseBridgeTray.exe"])));
        assert!(!tray_running(&list(&["apexsensebridge.exe", "vodka.exe"])));
    }

    #[test]
    fn uses_the_documented_start_option() {
        assert_eq!(FORCE_ON, "--force-always-on");
        assert_eq!(TRAY_EXE, "ApexSenseBridgeTray.exe");
    }
}
