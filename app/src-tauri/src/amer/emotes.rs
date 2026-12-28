//! Amer Tequila: optional VI Emotes (emote wheel), on VISE.
//!
//! VI Emotes (skicarver522/VI-Emotes, MIT code) needs VISE (letilav0/VISE,
//! MIT), the script extender it runs on. `trainer/vise/` beside the launcher
//! holds the official, unmodified VISE runner bundle; VISE's own installer
//! (`Install-VISE.cmd /install <folder> --menu=…`) puts it beside tequila.exe,
//! with Kerosene through VISE when the Kerosene trainer is on too.
//!
//! The VI Emotes package itself (its music and dance clips) is not part of
//! Amer's release: the first time the player plays with **VI Emotes** on,
//! the launcher downloads the release pinned in `trainer/vi-emotes/pin.json`
//! from VI Emotes' own GitHub release, checks its SHA-256 and unpacks it beside
//! tequila.exe, the way its README describes.
//!
//! The switch only starts and stops them. Off gives the three files that start VISE
//! another name ([`park`]), so nothing of it loads, and leaves the rest in place; on
//! gives the names back. So the package is downloaded once. Only **Clean install**
//! deletes ([`uninstall`]). `amer/vi-emotes.json` in the data folder records what
//! was installed. Every outcome goes to the launcher log; nothing blocks play.

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::STATE_DIR;

/// The official VISE runner bundle, unpacked, beside the launcher.
const VISE_DIR: &str = "trainer/vise";
/// The official Kerosene release beside it, for VISE's installer in place of the older
/// one inside the bundle. Only packaged when VISE provides everything it needs.
const VISE_KEROSENE: &str = "trainer/vise-kerosene.zip";
/// The pinned VI Emotes release (metadata only) beside the launcher.
const PIN: &str = "trainer/vi-emotes/pin.json";
const STATE: &str = "vi-emotes.json";
/// Player settings VI Emotes reads at every emote: never overwritten once there.
const KEEP: [&str; 1] = ["plugins/vi-emotes-pose.ini"];
/// What starts VISE, the one tequila.exe loads first. Nothing in `plugins/` or `scripts/` runs without them.
/// The core goes last: it shows whether the others still have to go ([`vise_present`]).
const STARTERS: [&str; 3] = ["xinput1_4.dll", "ViceHook.dll", "vise_core.dll"];
/// Their ending while VI Emotes is off. Not `.off`: that is the player's own choice in **Mods**.
const PARKED: &str = ".amer-off";
/// What VISE needs for VI Emotes. One missing (deleted by hand) and its installer runs again.
const NEEDED: [&str; 7] = [
    "xinput1_4.dll",
    "vise_core.dll",
    "ViceHook.dll",
    "plugins/vise-luau.asi",
    "plugins/vise-menu.asi",
    "scripts/lib/menu_bridge.luau",
    "profiles/1.0.2.1.json",
];
/// Kerosene as VISE's installer places it, and where VISE keeps a plugin that is off.
const KEROSENE: &str = "plugins/Kerosene.asi";
const KEROSENE_OFF: &str = "plugins/.disabled/Kerosene.asi";
/// What VISE's installer records beside tequila.exe.
const VISE_RECORD: &str = ".vise-install-manifest.json";

#[derive(Debug, Deserialize)]
struct Pin {
    repo: String,
    version: String,
    asset: String,
    sha256: String,
    size: u64,
}

#[derive(Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct State {
    /// The folder holding tequila.exe that VISE and VI Emotes went into.
    root: PathBuf,
    /// The `--menu` VISE was installed with: `kerosene` or `vise`.
    vise_menu: String,
    /// The VISE (and Kerosene) release installed; missing before Amer recorded it.
    #[serde(default)]
    vise_build: String,
    /// The VI Emotes release unpacked, empty before it is.
    version: String,
    /// The files VI Emotes put there, relative to `root`, with their SHA-256.
    files: BTreeMap<String, String>,
}

fn launcher_dir() -> Result<PathBuf> {
    let exe = std::env::current_exe().context("cannot locate the launcher")?;
    Ok(exe.parent().context("cannot locate the launcher folder")?.to_owned())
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
            fs::write(&path, serde_json::to_vec_pretty(state)?).with_context(|| format!("Writing {}", path.display()))
        }
        None if path.exists() => fs::remove_file(&path).with_context(|| format!("Removing {}", path.display())),
        None => Ok(()),
    }
}

/// Every file VI Emotes put beside tequila.exe, for **Clean install** to size.
pub(crate) fn installed_files(data_dir: &Path) -> Vec<PathBuf> {
    read_state(&data_dir.join(STATE_DIR))
        .map(|state| state.files.keys().map(|rel| state.root.join(rel)).collect())
        .unwrap_or_default()
}

/// Whether VISE is in `root` (its core beside tequila.exe).
pub(crate) fn vise_present(root: &Path) -> bool {
    root.join("vise_core.dll").is_file()
}

fn named(root: &Path, rel: &str, end: &str) -> PathBuf {
    root.join(format!("{rel}{end}"))
}

/// Whether a file is there, also where the player turned it off in **Mods**.
fn there(root: &Path, rel: &str) -> bool {
    let (dir, name) = rel.rsplit_once('/').unwrap_or(("", rel));
    ["", ".off", ".disabled"].iter().any(|end| named(root, rel, end).is_file())
        || root.join(dir).join(".disabled").join(name).is_file()
}

/// Whether the VISE in `root` came from this launcher, for when its record is gone:
/// VISE's installer writes down the folder it ran from.
fn installed_by_amer(root: &Path) -> bool {
    let Ok(text) = fs::read_to_string(root.join(VISE_RECORD)) else { return false };
    serde_json::from_str::<serde_json::Value>(text.trim_start_matches('\u{feff}'))
        .is_ok_and(|record| Some(record["bundle_name"].as_str().unwrap_or_default()) == VISE_DIR.rsplit('/').next())
}

/// Stops VISE from loading. Returns how many files got another name.
fn park(root: &Path) -> Result<usize> {
    if !vise_present(root) {
        return Ok(0); // off already: the names can be the Kerosene trainer's now
    }
    let mut parked = 0;
    for rel in STARTERS {
        let (on, off) = (root.join(rel), named(root, rel, PARKED));
        if on.is_file() {
            fs::rename(&on, &off).with_context(|| format!("Turning off {} (is the game still running?)", on.display()))?;
            parked += 1;
        }
    }
    Ok(parked)
}

/// Undoes [`park`]. A file that took the name since then stays, and the answer is `false`: VISE's installer sorts that out.
fn unpark(root: &Path) -> Result<bool> {
    let mut all = true;
    for rel in STARTERS {
        let (on, off) = (root.join(rel), named(root, rel, PARKED));
        if !off.is_file() {
            continue;
        }
        if on.exists() {
            fs::remove_file(&off).with_context(|| format!("Removing {}", off.display()))?;
            all = false;
        } else {
            fs::rename(&off, &on).with_context(|| format!("Turning on {}", on.display()))?;
        }
    }
    Ok(all)
}

/// Turns the Kerosene that runs through VISE on or off.
fn switch_kerosene(root: &Path, on: bool) -> Result<()> {
    let (active, off) = (root.join(KEROSENE), root.join(KEROSENE_OFF));
    let (from, to) = if on { (off, active) } else { (active, off) };
    if from.is_file() {
        if let Some(dir) = to.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::rename(&from, &to).with_context(|| format!("Moving {}", from.display()))?;
    }
    Ok(())
}

/// Starts (`enabled`) or stops VISE and VI Emotes beside tequila.exe (`root`) for this
/// play session, and installs them the first time. `kerosene`: the Kerosene trainer
/// toggle, which then runs through VISE.
pub(crate) fn apply(enabled: bool, kerosene: bool, root: &Path, data_dir: &Path, mut note: impl FnMut(String)) {
    let result = if enabled {
        turn_on(kerosene, root, data_dir, &mut note)
    } else {
        turn_off(root, data_dir, &mut note)
    };
    if let Err(error) = result {
        note(format!("VI Emotes: {error:#}. {}", if enabled { FAILED } else { "It may still load." }));
    }
}

/// How a line ends that says VI Emotes could not be started.
pub(crate) const FAILED: &str = "Playing without it.";

fn turn_off(root: &Path, data_dir: &Path, note: &mut impl FnMut(String)) -> Result<()> {
    let state = read_state(&data_dir.join(STATE_DIR));
    let ours = state.is_some() || installed_by_amer(root);
    let mut parked = 0;
    for dir in state.iter().map(|s| s.root.as_path()).filter(|dir| *dir != root).chain(ours.then_some(root)) {
        parked += park(dir)?;
    }
    if parked > 0 {
        note("VI Emotes is off: VISE and VI Emotes do not start. Their files stay, so turning it on again downloads nothing.".to_owned());
    } else if vise_present(root) && !ours {
        note("VI Emotes is off. The VISE beside tequila.exe is not from Amer, so it stays on.".to_owned());
    }
    Ok(())
}

fn turn_on(kerosene: bool, root: &Path, data_dir: &Path, note: &mut impl FnMut(String)) -> Result<()> {
    anyhow::ensure!(cfg!(windows), "VI Emotes is only bundled for Windows");
    let dir = state_dir(data_dir)?;
    let mut state = match read_state(&dir) {
        Some(s) if s.root == root => s,
        Some(old) => move_here(old, root, &dir, note)?,
        None => State::default(),
    };
    let own = unpark(root)?;
    switch_kerosene(root, true)?;
    // Kerosene stays installed once it was, and is only switched.
    let with_kerosene = kerosene || state.vise_menu == "kerosene";
    let menu = if with_kerosene { "kerosene" } else { "vise" };
    // A newer Amer brings a newer VISE or Kerosene: VISE's installer upgrades in place, and repairs.
    let build = vise_build(&launcher_dir()?, with_kerosene)?;
    let whole = own && NEEDED.iter().chain(with_kerosene.then_some(&KEROSENE)).all(|rel| there(root, rel));
    if state.vise_menu != menu || state.vise_build != build || !whole {
        note("VI Emotes: installing VISE, which it runs on.".to_owned());
        vise_installer(&["/install", &format!("--menu={menu}")], root, note)?;
        state.root = root.to_owned();
        state.vise_menu = menu.to_owned();
        state.vise_build = build;
        write_state(&dir, Some(&state))?;
    }
    if !kerosene {
        switch_kerosene(root, false)?;
    }
    let pin = read_pin()?;
    let complete = state.version == pin.version && state.files.keys().all(|rel| root.join(rel).is_file());
    if !complete {
        let zip = download(&pin, &dir, note)?;
        note(format!("VI Emotes {}: unpacking.", pin.version));
        let unpacked = unpack(&zip, root, &state.files);
        let _ = fs::remove_file(&zip);
        state.files = unpacked?;
        state.version = pin.version.clone();
        write_state(&dir, Some(&state))?;
        note(format!("VI Emotes {}: {} files in place.", pin.version, state.files.len()));
    }
    note(format!(
        "VI Emotes is on: hold B (or D-pad left + R3) in the game for the emote wheel. Settings: Insert → Extensions & Custom Menus → VI Emotes.{}",
        if kerosene { " Kerosene runs through VISE (F4)." } else { "" }
    ));
    Ok(())
}

/// The player uses another folder now: VI Emotes' files come along, so they are not downloaded again.
fn move_here(old: State, root: &Path, dir: &Path, note: &mut impl FnMut(String)) -> Result<State> {
    let mut state = State { root: root.to_owned(), version: old.version.clone(), files: old.files.clone(), ..State::default() };
    for (rel, sha) in &old.files {
        let (from, to) = (old.root.join(rel), root.join(rel));
        if to.is_file() || !matches!(file_sha256(&from), Ok(Some(now)) if &now == sha) {
            continue;
        }
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).with_context(|| format!("Creating {}", parent.display()))?;
        }
        fs::copy(&from, &to).with_context(|| format!("Copying {}", from.display()))?;
    }
    if !state.files.keys().all(|rel| root.join(rel).is_file()) {
        state.version.clear();
    }
    remove(old, dir, note)?;
    write_state(dir, Some(&state))?;
    Ok(state)
}

/// Deletes VISE and VI Emotes, for **Clean install**.
pub(crate) fn uninstall(root: &Path, data_dir: &Path, mut note: impl FnMut(String)) {
    let result = (|| -> Result<()> {
        let dir = state_dir(data_dir)?;
        match read_state(&dir) {
            Some(state) => remove(state, &dir, &mut note),
            None if installed_by_amer(root) => {
                remove(State { root: root.to_owned(), ..State::default() }, &dir, &mut note)
            }
            None => Ok(()),
        }
    })();
    if let Err(error) = result {
        note(format!("VI Emotes: {error:#}."));
    }
}

fn remove(state: State, dir: &Path, note: &mut impl FnMut(String)) -> Result<()> {
    let root = &state.root;
    if root.is_dir() {
        unpark(root)?;
        switch_kerosene(root, true)?;
    }
    let mut kept = 0;
    let mut parents = std::collections::BTreeSet::new();
    for (rel, sha) in &state.files {
        let path = root.join(rel);
        match file_sha256(&path) {
            Ok(Some(now)) if &now == sha => {
                fs::remove_file(&path).with_context(|| format!("Removing {}", path.display()))?;
            }
            Ok(Some(_)) => kept += 1,
            _ => {}
        }
        let mut parent = Path::new(rel).parent();
        while let Some(p) = parent.filter(|p| !p.as_os_str().is_empty()) {
            parents.insert(p.to_owned());
            parent = p.parent();
        }
    }
    // Deepest first; only folders left empty go.
    let mut parents: Vec<_> = parents.into_iter().collect();
    parents.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
    for p in parents {
        let _ = fs::remove_dir(root.join(p));
    }
    if root.is_dir() && vise_present(root) && cfg!(windows) {
        vise_installer(&["/uninstall"], root, note)?;
    }
    write_state(dir, None)?;
    note(format!(
        "VI Emotes: its files and VISE are removed{}.",
        if kept > 0 { format!(" ({kept} file(s) you changed were kept)") } else { String::new() }
    ));
    Ok(())
}

fn read_pin() -> Result<Pin> {
    let path = launcher_dir()?.join(PIN);
    let pin: Pin = serde_json::from_slice(&fs::read(&path).with_context(|| {
        format!("{} is missing. Reinstall Amer from its release", path.display())
    })?)?;
    anyhow::ensure!(
        pin.sha256.len() == 64
            && pin.asset.ends_with(".zip")
            && pin.asset.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
            && pin.repo.split('/').count() == 2,
        "{} is not valid",
        path.display()
    );
    Ok(pin)
}

/// Names the bundled VISE release, and with `kerosene` the Kerosene it installs.
fn vise_build(launcher: &Path, kerosene: bool) -> Result<String> {
    #[derive(Deserialize)]
    struct Bundle {
        version: String,
    }
    let path = launcher.join(VISE_DIR).join("vise-bundle.json");
    let bytes = fs::read(&path)
        .with_context(|| format!("{} is missing. Reinstall Amer from its release", path.display()))?;
    let bundle: Bundle = serde_json::from_slice(&bytes).with_context(|| format!("Reading {}", path.display()))?;
    let own = if kerosene { file_sha256(&launcher.join(VISE_KEROSENE))? } else { None };
    Ok(match own {
        Some(sha) => format!("{}+kerosene-{}", bundle.version, &sha[..12]),
        None => bundle.version,
    })
}

/// Runs VISE's own installer (from the bundled runner bundle) on `root`, without a window.
fn vise_installer(args: &[&str], root: &Path, note: &mut impl FnMut(String)) -> Result<()> {
    let bundle = launcher_dir()?.join(VISE_DIR);
    let script = bundle.join("Install-VISE.cmd");
    anyhow::ensure!(
        script.is_file() && bundle.join("vise_core.dll").is_file() && bundle.join("xinput1_4.dll").is_file(),
        "the bundled VISE in {} is incomplete. Reinstall Amer from its release",
        bundle.display()
    );
    let mut command = std::process::Command::new("cmd.exe");
    command.current_dir(&bundle);
    #[cfg(not(windows))]
    let _ = root; // only Windows runs it
    let kerosene = launcher_dir()?.join(VISE_KEROSENE);
    if kerosene.is_file() {
        // The installer's own setting for a local Kerosene archive; it only reads it with a Kerosene menu.
        command.env("VISE_KEROSENE_ZIP", &kerosene);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // With /s, cmd takes the outer quotes off and leaves the rest, so folders with spaces work.
        let mut line = std::ffi::OsString::from("\"");
        for part in [script.as_os_str(), args[0].as_ref(), root.as_os_str()].into_iter().chain(args[1..].iter().map(|a| a.as_ref())) {
            line.push("\"");
            line.push(part);
            line.push("\" ");
        }
        line.push("\"");
        command.args(["/d", "/s", "/c"]).raw_arg(line);
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let output = command.output().context("Starting VISE's installer")?;
    let text = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    for line in lines.iter().rev().take(6).rev() {
        note(format!("VISE: {line}"));
    }
    match output.status.code() {
        Some(0) => Ok(()),
        Some(4) if args[0] == "/uninstall" => Ok(()),
        Some(3) => anyhow::bail!("VISE's installer says the game is still running; close it and press Play again"),
        code => {
            let err = String::from_utf8_lossy(&output.stderr);
            let detail = err.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("see the lines above");
            anyhow::bail!("VISE's installer failed (exit code {}): {detail}", code.unwrap_or(-1))
        }
    }
}

fn file_sha256(path: &Path) -> Result<Option<String>> {
    let mut file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error).with_context(|| format!("Reading {}", path.display())),
    };
    let mut hasher = Sha256::new();
    std::io::copy(&mut file, &mut hasher)?;
    Ok(Some(format!("{:x}", hasher.finalize())))
}

/// GitHub release downloads only, over HTTPS, to the end of their redirects.
fn allowed_host(url: &reqwest::Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && matches!(
            url.host_str(),
            Some("github.com" | "objects.githubusercontent.com" | "release-assets.githubusercontent.com")
        )
}

/// Downloads the pinned release into the data folder and checks its SHA-256.
fn download(pin: &Pin, dir: &Path, note: &mut impl FnMut(String)) -> Result<PathBuf> {
    let downloads = dir.join("downloads");
    fs::create_dir_all(&downloads).with_context(|| format!("Creating {}", downloads.display()))?;
    let zip = downloads.join(&pin.asset);
    if file_sha256(&zip)?.as_deref() == Some(pin.sha256.as_str()) {
        return Ok(zip);
    }
    let url = format!("https://github.com/{}/releases/download/{}/{}", pin.repo, pin.version, pin.asset);
    note(format!(
        "VI Emotes {}: downloading {} MB from github.com/{} (first time only; the game starts when it is done).",
        pin.version,
        pin.size / 1_000_000,
        pin.repo
    ));
    let client = reqwest::blocking::Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() < 5 && allowed_host(attempt.url()) {
                attempt.follow()
            } else {
                attempt.error("unexpected download redirect")
            }
        }))
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(60 * 60))
        .user_agent("Amer-Launcher")
        .build()?;
    let mut response = client.get(&url).send().and_then(|r| r.error_for_status()).context("Downloading VI Emotes")?;
    let part = downloads.join(format!("{}.part", pin.asset));
    let mut out = fs::File::create(&part).with_context(|| format!("Creating {}", part.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    let (mut done, mut shown) = (0u64, 0u64);
    loop {
        let n = response.read(&mut buf).context("Downloading VI Emotes")?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])?;
        hasher.update(&buf[..n]);
        done += n as u64;
        anyhow::ensure!(done <= pin.size, "the download is larger than the pinned release");
        if done * 20 / pin.size.max(1) > shown {
            shown = done * 20 / pin.size.max(1);
            note(format!("VI Emotes: {} of {} MB", done / 1_000_000, pin.size / 1_000_000));
        }
    }
    out.flush()?;
    drop(out);
    let sha = format!("{:x}", hasher.finalize());
    if sha != pin.sha256 {
        let _ = fs::remove_file(&part);
        anyhow::bail!("the download does not match the pinned SHA-256; nothing was installed");
    }
    fs::rename(&part, &zip).with_context(|| format!("Saving {}", zip.display()))?;
    Ok(zip)
}

/// Plain relative names only: no `..`, no drive or root, no Win32 aliases.
fn safe_relative(rel: &str) -> bool {
    !rel.is_empty()
        && !rel.starts_with('/')
        && rel.split('/').all(|part| {
            !part.is_empty()
                && part != "."
                && part != ".."
                && !part.ends_with('.')
                && !part.ends_with(' ')
                && part.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b' ' | b'(' | b')' | b'\''))
        })
}

/// Unpacks the release beside tequila.exe. Only `plugins/`, `scripts/` and `vi_emotes/`
/// are accepted, as its README lays out. Returns every file written with its SHA-256.
fn unpack(zip: &Path, root: &Path, before: &BTreeMap<String, String>) -> Result<BTreeMap<String, String>> {
    let mut archive = zip::ZipArchive::new(fs::File::open(zip)?).context("Opening the VI Emotes package")?;
    let mut files = BTreeMap::new();
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name().replace('\\', "/");
        if entry.is_dir() {
            continue;
        }
        anyhow::ensure!(
            safe_relative(&name)
                && ["plugins/", "scripts/", "vi_emotes/"].iter().any(|top| name.starts_with(top))
                && !name.to_ascii_lowercase().starts_with("plugins/vise")
                && !name.to_ascii_lowercase().ends_with(".dll"),
            "unexpected file in the VI Emotes package: {name}"
        );
        let dest = root.join(&name);
        // Keep the player's own tuning file.
        if KEEP.contains(&name.as_str()) && dest.is_file() {
            if let Some(sha) = file_sha256(&dest)? {
                if before.get(&name) != Some(&sha) {
                    continue;
                }
            }
        }
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).with_context(|| format!("Creating {}", parent.display()))?;
        }
        let mut out = fs::File::create(&dest).with_context(|| format!("Writing {}", dest.display()))?;
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; 1 << 16];
        loop {
            let n = entry.read(&mut buf)?;
            if n == 0 {
                break;
            }
            out.write_all(&buf[..n])?;
            hasher.update(&buf[..n]);
        }
        files.insert(name, format!("{:x}", hasher.finalize()));
    }
    anyhow::ensure!(files.contains_key("plugins/vi-emotes-pose.asi"), "the VI Emotes package has no plugins/vi-emotes-pose.asi");
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(root: &Path, files: &[&str]) {
        for rel in files {
            let path = root.join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, format!("vise {rel}")).unwrap();
        }
    }

    fn record(data: &Path, root: &Path) {
        let state = State { root: root.to_owned(), vise_menu: "vise".into(), ..State::default() };
        write_state(&data.join(STATE_DIR), Some(&state)).unwrap();
    }

    #[test]
    fn amer_off_only_stops_vise_and_on_brings_it_back() {
        let dir = tempfile::tempdir().unwrap();
        let (root, data) = (dir.path().join("Amer"), dir.path().join("data"));
        put(&root, &NEEDED);
        put(&root, &["plugins/vi-emotes-pose.asi", "scripts/vi_emotes.luau", KEROSENE]);
        record(&data, &root);
        let mut notes = Vec::new();
        apply(false, false, &root, &data, |line| notes.push(line));
        assert!(notes[0].contains("downloads nothing"), "{notes:?}");
        assert!(STARTERS.iter().all(|rel| !root.join(rel).exists() && named(&root, rel, PARKED).is_file()));
        assert!(root.join("plugins/vi-emotes-pose.asi").is_file() && root.join("scripts/vi_emotes.luau").is_file());
        // The Kerosene trainer puts its own loader there. Another Play with VI Emotes off leaves it alone.
        fs::write(root.join("xinput1_4.dll"), "kerosene").unwrap();
        apply(false, false, &root, &data, |line| panic!("{line}"));
        assert_eq!(fs::read(root.join("xinput1_4.dll")).unwrap(), b"kerosene");
        fs::remove_file(root.join("xinput1_4.dll")).unwrap();
        assert!(unpark(&root).unwrap());
        assert!(NEEDED.iter().all(|rel| fs::read_to_string(root.join(rel)).unwrap() == format!("vise {rel}")));
        // A loader that stayed: VISE's installer has to run.
        park(&root).unwrap();
        fs::write(root.join("xinput1_4.dll"), "other").unwrap();
        assert!(!unpark(&root).unwrap());
        assert!(!named(&root, "xinput1_4.dll", PARKED).exists());
        switch_kerosene(&root, false).unwrap();
        assert!(!root.join(KEROSENE).exists() && there(&root, KEROSENE));
        switch_kerosene(&root, true).unwrap();
        assert!(root.join(KEROSENE).is_file());
    }

    #[test]
    fn amer_off_also_stops_a_vise_whose_record_is_gone_but_not_the_players_own() {
        let dir = tempfile::tempdir().unwrap();
        let (root, data) = (dir.path().join("Amer"), dir.path().join("data"));
        put(&root, &NEEDED);
        fs::write(root.join(VISE_RECORD), r#"{"bundle_name": "VISE-Runner-Bundle-1.0.0-windows-x64"}"#).unwrap();
        let mut notes = Vec::new();
        apply(false, false, &root, &data, |line| notes.push(line));
        assert!(vise_present(&root) && notes[0].contains("not from Amer"), "{notes:?}");
        fs::write(root.join(VISE_RECORD), "\u{feff}{\"bundle_name\": \"vise\"}").unwrap();
        apply(false, false, &root, &data, |_| ());
        assert!(!vise_present(&root));
    }

    #[test]
    fn amer_another_folder_takes_the_files_along() {
        let dir = tempfile::tempdir().unwrap();
        let (old, root, data) = (dir.path().join("old"), dir.path().join("new"), dir.path().join("data"));
        put(&old, &["scripts/vi_emotes.luau"]);
        let sha = file_sha256(&old.join("scripts/vi_emotes.luau")).unwrap().unwrap();
        let mut state = State { root: old.clone(), version: "v1".into(), ..State::default() };
        state.files.insert("scripts/vi_emotes.luau".into(), sha);
        let moved = move_here(state, &root, &data, &mut |_| ()).unwrap();
        assert_eq!((moved.version.as_str(), moved.root.as_path()), ("v1", root.as_path()));
        assert!(root.join("scripts/vi_emotes.luau").is_file() && !old.join("scripts/vi_emotes.luau").exists());
    }

    #[test]
    fn amer_only_plain_relative_names_are_safe() {
        assert!(safe_relative("scripts/vi_emotes/rdr/6foot7foot/loop.wav"));
        assert!(safe_relative("vi_emotes/ui/fn/fonts/Burbank Big.otf"));
        for bad in ["../tequila.exe", "/abs", "scripts//x", "scripts/x.", "C:/x", "scripts/x:stream", "a/./b"] {
            assert!(!safe_relative(bad), "{bad}");
        }
    }

    #[test]
    fn amer_a_newer_vise_or_kerosene_changes_the_recorded_build() {
        let dir = tempfile::tempdir().unwrap();
        let bundle = dir.path().join(VISE_DIR);
        assert!(vise_build(dir.path(), true).is_err());
        fs::create_dir_all(&bundle).unwrap();
        fs::write(bundle.join("vise-bundle.json"), r#"{"version":"0.9.7","platform":"windows-x64"}"#).unwrap();
        assert_eq!(vise_build(dir.path(), true).unwrap(), "0.9.7");
        fs::write(dir.path().join(VISE_KEROSENE), "a").unwrap();
        let first = vise_build(dir.path(), true).unwrap();
        assert!(first.starts_with("0.9.7+kerosene-"), "{first}");
        assert_eq!(vise_build(dir.path(), false).unwrap(), "0.9.7");
        fs::write(dir.path().join(VISE_KEROSENE), "b").unwrap();
        assert_ne!(vise_build(dir.path(), true).unwrap(), first);
        // Installed before the build was recorded: upgraded once.
        let old: State = serde_json::from_str(r#"{"root":"x","viseMenu":"kerosene","version":"v2","files":{}}"#).unwrap();
        assert_eq!(old.vise_build, "");
    }

    #[test]
    fn amer_downloads_stay_on_github() {
        for good in [
            "https://github.com/a/b/releases/download/v1/x.zip",
            "https://objects.githubusercontent.com/x",
            "https://release-assets.githubusercontent.com/x",
        ] {
            assert!(allowed_host(&reqwest::Url::parse(good).unwrap()), "{good}");
        }
        for bad in ["http://github.com/x", "https://example.com/x", "https://github.com:444/x"] {
            assert!(!allowed_host(&reqwest::Url::parse(bad).unwrap()), "{bad}");
        }
    }

    #[test]
    fn amer_unpack_takes_the_readme_layout_and_keeps_a_changed_ini() {
        let dir = tempfile::tempdir().unwrap();
        let zip_path = dir.path().join("e.zip");
        {
            let mut w = zip::ZipWriter::new(fs::File::create(&zip_path).unwrap());
            let opts = zip::write::SimpleFileOptions::default();
            for (name, body) in [
                ("plugins/vi-emotes-pose.asi", "asi"),
                ("plugins/vi-emotes-pose.ini", "default"),
                ("scripts/vi_emotes.luau", "lua"),
            ] {
                w.start_file(name, opts).unwrap();
                w.write_all(body.as_bytes()).unwrap();
            }
            w.finish().unwrap();
        }
        let root = dir.path().join("root");
        let first = unpack(&zip_path, &root, &BTreeMap::new()).unwrap();
        assert_eq!(first.len(), 3);
        fs::write(root.join("plugins/vi-emotes-pose.ini"), "mine").unwrap();
        let second = unpack(&zip_path, &root, &first).unwrap();
        assert_eq!(fs::read_to_string(root.join("plugins/vi-emotes-pose.ini")).unwrap(), "mine");
        assert!(!second.contains_key("plugins/vi-emotes-pose.ini"));
    }
}
