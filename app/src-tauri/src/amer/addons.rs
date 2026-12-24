//! Amer's add-ons: official, unmodified releases, pinned by SHA-256 when Amer is packaged, off by default.
//!
//! `rpc/` beside the launcher holds Discord Rich Presence (GPL-3.0), and `addons/` holds Kerosene (MIT) and
//! TrueKeys (GPL-3.0), each with its licence, and VI Emotes' pin only: its music and dances are other people's, so they come from
//! its own GitHub release. VISE, which VI Emotes needs, is installed by larp-more-better itself.
//!
//! Only files that Amer installed and that are unchanged since are ever replaced or removed. A record in
//! `data/amer` holds their SHA-256. Every outcome goes to the launcher's log; no add-on stops the game.
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};

use anyhow::{Context, Result, bail, ensure};
use larp_launcher::{discover, launch, store};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::{Settings, dir, quiet, write_json};

type Files = BTreeMap<String, String>;

fn bundle(root: &Path, name: &str) -> PathBuf {
    root.join("addons").join(name)
}

/// The game folder the player chose, or the one the launcher finds.
fn game_dir(root: &Path) -> Option<PathBuf> {
    let game = discover::game(root, &discover::steam_roots(), &discover::xbox_roots())?;
    game.parent().map(Path::to_owned)
}

/// Runs one game session with the add-ons that are on. Every way to play comes here: the Play button, the
/// Steam shortcut and `--play`.
pub(crate) fn play(root: &Path, run: impl FnOnce() -> Result<i32>) -> Result<i32> {
    let clean = store::load_lmb(root).is_ok_and(|cfg| cfg.mods.clean_launch);
    let settings = super::load(root);
    // Never while another game of this installation runs: its files are in use.
    let session = if launch::ensure_idle(root).is_ok() {
        before(root, &settings, clean, &mut |line| launch::launcher_log(root, &line))
    } else {
        None
    };
    let code = run();
    drop(session);
    code
}

fn before(root: &Path, settings: &Settings, clean: bool, note: &mut dyn FnMut(String)) -> Option<Session> {
    if clean {
        note("Clean Session: Amer's add-ons are left out.".into());
        return None;
    }
    report("Kerosene", kerosene(root, settings.kerosene, note), note);
    report("TrueKeys", truekeys(root, settings.true_keys, game_dir(root), note), note);
    if settings.vi_emotes && !emotes_ready(root) {
        note("VI Emotes is on but not downloaded yet. Turn it on again in Mods. Playing without it.".into());
    }
    if !settings.rich_presence {
        return None;
    }
    match rich_presence(root) {
        Ok(session) => {
            note("Discord Rich Presence started.".into());
            Some(session)
        }
        Err(error) => {
            note(format!("Discord Rich Presence: {error:#}. Playing without it."));
            None
        }
    }
}

fn report(name: &str, result: Result<()>, note: &mut dyn FnMut(String)) {
    if let Err(error) = result {
        note(format!("{name}: {error:#}. Playing without it."));
    }
}

// ---- files ----

fn sha256(path: &Path) -> Result<Option<String>> {
    let mut file = match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => fs::File::open(path)?,
        Ok(_) => bail!("{} is not a plain file", path.display()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e).with_context(|| format!("Checking {}", path.display())),
    };
    let mut hash = Sha256::new();
    io::copy(&mut file, &mut hash)?;
    Ok(Some(format!("{:x}", hash.finalize())))
}

fn read_json<T: for<'a> Deserialize<'a> + Default>(path: &Path) -> T {
    fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// Plain relative names only: no `..`, no drive, no name that Windows reads as another.
fn plain_name(rel: &str) -> bool {
    !rel.is_empty()
        && rel.split('/').all(|part| {
            !part.is_empty()
                && !part.starts_with(' ')
                && !part.ends_with(['.', ' '])
                && part.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-. ()'".contains(&b))
        })
}

/// Every file below `dir`, relative to it, with `/`.
fn listed(dir: &Path) -> Result<Vec<String>> {
    let (mut out, mut pending) = (Vec::new(), vec![dir.to_owned()]);
    while let Some(at) = pending.pop() {
        for entry in fs::read_dir(&at).with_context(|| format!("Reading {}", at.display()))? {
            let (entry, path) = entry.map(|e| (e.file_type(), e.path()))?;
            if entry?.is_dir() {
                pending.push(path);
                continue;
            }
            let rel = path.strip_prefix(dir)?.to_str().context("Unexpected file name")?.replace('\\', "/");
            ensure!(plain_name(&rel), "Unexpected file {rel}");
            out.push(rel);
        }
    }
    out.sort();
    Ok(out)
}

fn copy(from: &Path, to: &Path) -> Result<()> {
    let dir = to.parent().context("No folder")?;
    fs::create_dir_all(dir).with_context(|| format!("Creating {}", dir.display()))?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    io::copy(&mut fs::File::open(from).with_context(|| format!("Opening {}", from.display()))?, &mut tmp)?;
    tmp.persist(to).with_context(|| format!("Writing {}", to.display()))?;
    Ok(())
}

/// Deletes the recorded files that are unchanged, then the folders this leaves empty. Returns how many it kept.
fn forget(root: &Path, files: &Files) -> Result<usize> {
    let mut kept = 0;
    let mut folders = std::collections::BTreeSet::new();
    for (rel, sha) in files {
        ensure!(plain_name(rel), "Unexpected file {rel} in the record");
        let path = root.join(rel);
        match sha256(&path) {
            Ok(Some(now)) if now == *sha => {
                fs::remove_file(&path).with_context(|| format!("Removing {}", path.display()))?
            }
            Ok(None) => {}
            _ => kept += 1,
        }
        folders.extend(Path::new(rel).ancestors().skip(1).filter(|p| p.components().count() > 1).map(Path::to_owned));
    }
    for folder in folders.iter().rev() {
        let _ = fs::remove_dir(root.join(folder)); // Only when empty.
    }
    Ok(kept)
}

/// What Amer's add-ons put beside larp.exe, for **Clean install** to size.
pub(crate) fn installed(root: &Path) -> Vec<PathBuf> {
    ["kerosene.json", "vi-emotes.json"]
        .iter()
        .flat_map(|name| read_json::<Installed>(&dir(root).join(name)).files.into_keys())
        .filter(|rel| plain_name(rel))
        .map(|rel| root.join(rel))
        .collect()
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Installed {
    version: String,
    files: Files,
}

// ---- Discord Rich Presence ----

/// The helper for one session. Discord clears the presence when it stops.
pub(crate) struct Session(Child);

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn rich_presence(root: &Path) -> Result<Session> {
    // Beside the launcher itself: it looks for the game's data, logs and scripts one folder up.
    let bundle = root.join("rpc");
    let exe = bundle.join("gta6_rpc.exe");
    ensure!(exe.is_file(), "{} is missing. Install Amer LARP again", exe.display());
    // The player's copy of its settings, out of the way of updates.
    let config = dir(root).join("discord-rpc.json");
    if !config.is_file() {
        copy(&bundle.join("config.json"), &config)?;
    }
    let mut command = Command::new(&exe);
    command.arg("--config-file").arg(&config).current_dir(&bundle);
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    Ok(Session(quiet(&mut command).spawn().with_context(|| format!("Starting {}", exe.display()))?))
}

// ---- Kerosene ----

/// Installs or removes Kerosene, the way its INSTALL.txt says for larp-more-better: `mods\` beside the
/// launcher, without a loader. While VISE is on it goes in VISE's `bin\plugins` instead, without its own
/// ViceHook.dll, which VISE brings itself: a second one can crash the game.
fn kerosene(root: &Path, on: bool, note: &mut dyn FnMut(String)) -> Result<()> {
    let record = dir(root).join("kerosene.json");
    let before: Installed = read_json(&record);
    if !on {
        if !before.files.is_empty() {
            let kept = forget(root, &before.files)?;
            fs::remove_file(&record)?;
            note(format!("Kerosene is off. Its settings stay{}.", changed(kept)));
        }
        return Ok(());
    }
    let source = bundle(root, "kerosene").join("mods");
    ensure!(source.join("Kerosene.asi").is_file(), "{} is incomplete. Install Amer LARP again", source.display());
    let vise = root.join("bin/vise_core.dll").is_file() && root.join("bin/xinput1_4.dll").is_file();
    let to = if vise { "bin/plugins" } else { "mods" };
    let mut now = Installed::default();
    let mut own = Vec::new();
    for rel in listed(&source)?.into_iter().filter(|rel| !(vise && rel == "ViceHook.dll")) {
        let dest = format!("{to}/{rel}");
        let path = root.join(&dest);
        // Turned off in Mods: it stays off.
        if ["off", "disabled"].iter().any(|ext| root.join(format!("{dest}.{ext}")).exists()) {
            own.push(dest);
            continue;
        }
        let want = sha256(&source.join(&rel))?.context("Unreadable release")?;
        match sha256(&path)? {
            Some(have) if have == want => {}
            Some(have) if before.files.get(&dest) != Some(&have) => {
                own.push(dest);
                continue;
            }
            _ => copy(&source.join(&rel), &path)?,
        }
        now.files.insert(dest, want);
    }
    // From the other place, or no longer in the release.
    let old: Files = before.files.into_iter().filter(|(rel, _)| !now.files.contains_key(rel)).collect();
    if !old.is_empty() {
        let from = if vise { "mods/Kerosene" } else { "bin/plugins/Kerosene" };
        bring_settings(&root.join(from), &root.join(to).join("Kerosene"), &old, from);
        forget(root, &old)?;
    }
    write_json(&record, &now)?;
    note(format!("Kerosene is on, in {to}. Press F4 (or RB + D-pad left) in the game."));
    if !own.is_empty() {
        note(format!("Kerosene: your own files stay as they are: {}", own.join(", ")));
    }
    Ok(())
}

/// The player's own files (menu settings, saved outfits) follow Kerosene to its new folder.
fn bring_settings(from: &Path, to: &Path, ours: &Files, prefix: &str) {
    for rel in listed(from).unwrap_or_default() {
        if !ours.contains_key(&format!("{prefix}/{rel}")) && !to.join(&rel).exists() {
            let _ = copy(&from.join(&rel), &to.join(&rel));
        }
    }
}

fn changed(kept: usize) -> String {
    if kept > 0 { format!(", and {kept} file(s) you changed") } else { String::new() }
}

// ---- TrueKeys ----

const KEYS: &str = "truekeys.ini";

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Keys {
    /// The game folder Amer installed TrueKeys into.
    game: PathBuf,
}

/// Runs TrueKeys' own installer on the game folder, or its uninstaller. The player's keys are kept in
/// `data/amer`, because its uninstaller deletes them. larp.exe gives way to TrueKeys by itself.
fn truekeys(root: &Path, on: bool, game: Option<PathBuf>, note: &mut dyn FnMut(String)) -> Result<()> {
    let record = dir(root).join("truekeys.json");
    let installed: Keys = read_json(&record);
    let old = Some(installed.game).filter(|g| !g.as_os_str().is_empty());
    let game = if on { Some(game.context("Choose the game folder first")?) } else { None };
    if let Some(old) = old.filter(|old| Some(old) != game.as_ref()) {
        let ini = old.join(KEYS);
        if ini.is_file() {
            copy(&ini, &dir(root).join(KEYS)).context("Keeping your keys")?;
            run_truekeys(root, "--uninstall", &old, note)?;
        }
        fs::remove_file(&record)?;
        note("TrueKeys is off: the game's own files are back. Your keys are kept for next time.".into());
    }
    let Some(game) = game else { return Ok(()) };
    let kept = dir(root).join(KEYS);
    if !game.join(KEYS).exists() && kept.is_file() {
        copy(&kept, &game.join(KEYS))?;
    }
    run_truekeys(root, "--install", &game, note)?;
    write_json(&record, &Keys { game })?;
    note("TrueKeys is on: keyboard and mouse use the game's own controls.".into());
    Ok(())
}

fn truekeys_exe(root: &Path) -> Result<PathBuf> {
    ensure!(cfg!(windows), "TrueKeys needs Windows");
    let exe = bundle(root, "truekeys").join("truekeys.exe");
    ensure!(exe.is_file(), "{} is missing. Install Amer LARP again", exe.display());
    Ok(exe)
}

fn run_truekeys(root: &Path, action: &str, game: &Path, note: &mut dyn FnMut(String)) -> Result<()> {
    let exe = truekeys_exe(root)?;
    let mut command = Command::new(&exe);
    command.arg(action).arg(game).current_dir(exe.parent().unwrap_or(root));
    let output = quiet(&mut command).output().with_context(|| format!("Starting {}", exe.display()))?;
    for line in String::from_utf8_lossy(&output.stdout).lines().filter(|l| !l.trim().is_empty()) {
        note(format!("TrueKeys: {}", line.trim_end()));
    }
    let errors = String::from_utf8_lossy(&output.stderr);
    let error = errors.lines().map(|l| l.trim().trim_start_matches("error: ")).find(|l| !l.is_empty());
    ensure!(output.status.success(), "{}", error.unwrap_or("its installer failed"));
    Ok(())
}

/// TrueKeys' own window, on its Bindings page.
pub(crate) fn truekeys_editor(root: &Path, game: Option<PathBuf>) -> Result<()> {
    let game = game.context("Choose the game folder first")?;
    if !game.join(KEYS).is_file() {
        launch::ensure_idle(root)?;
        truekeys(root, true, Some(game.clone()), &mut |line| launch::launcher_log(root, &line))?;
    }
    let exe = truekeys_exe(root)?;
    // It remembers its game folder beside itself. An update of Amer leaves that file alone too.
    let data = exe.with_file_name("truekeys-data").join("settings.ini");
    let text = fs::read_to_string(&data).unwrap_or_default();
    let known = |line: &&str| line.split_once('=').is_some_and(|(k, v)| k.trim() == "game_folder" && !v.trim().is_empty());
    if !text.lines().any(|line| known(&line)) {
        fs::create_dir_all(data.parent().context("No folder")?)?;
        fs::write(&data, format!("{}\ngame_folder = {}\n", text.trim_end(), game.display()))?;
    }
    Command::new(&exe).current_dir(exe.parent().unwrap_or(root)).spawn().context("Opening TrueKeys")?;
    Ok(())
}

// ---- VI Emotes ----

#[derive(Debug, Deserialize)]
pub(crate) struct Pin {
    repo: String,
    version: String,
    asset: String,
    sha256: String,
    pub(crate) size: u64,
}

/// The player's tuning of VI Emotes.
const TUNING: &str = "bin/plugins/vi-emotes-pose.ini";

pub(crate) fn emotes_pin(root: &Path) -> Result<Pin> {
    let path = bundle(root, "vi-emotes").join("pin.json");
    let bytes = fs::read(&path).with_context(|| format!("{} is missing. Install Amer LARP again", path.display()))?;
    let pin: Pin = serde_json::from_slice(&bytes)?;
    let name = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b));
    ensure!(
        pin.sha256.len() == 64
            && name(&pin.version)
            && name(&pin.asset)
            && pin.repo.split('/').count() == 2
            && pin.repo.split('/').all(name),
        "{} is not valid",
        path.display()
    );
    Ok(pin)
}

/// Whether the pinned release is in place.
pub(crate) fn emotes_ready(root: &Path) -> bool {
    let now: Installed = read_json(&dir(root).join("vi-emotes.json"));
    !now.files.is_empty()
        && emotes_pin(root).is_ok_and(|pin| pin.version == now.version)
        && now.files.keys().all(|rel| root.join(rel).is_file())
}

/// Puts VI Emotes in place from its release, which `get` downloads.
pub(crate) fn emotes_install(root: &Path, get: impl FnOnce(&str, usize) -> Result<Vec<u8>>) -> Result<()> {
    let pin = emotes_pin(root)?;
    let url = format!("https://github.com/{}/releases/download/{}/{}", pin.repo, pin.version, pin.asset);
    let bytes = get(&url, usize::try_from(pin.size)? + 1).context("Downloading VI Emotes")?;
    let sha = format!("{:x}", Sha256::digest(&bytes));
    ensure!(sha == pin.sha256, "The VI Emotes download is not the pinned release. Nothing was installed");
    launch::ensure_idle(root)?;
    let record = dir(root).join("vi-emotes.json");
    let before: Installed = read_json(&record);
    let mut now = Installed { version: pin.version, files: Files::new() };
    let mut archive = zip::ZipArchive::new(io::Cursor::new(bytes)).context("Opening VI Emotes")?;
    let mut names = Vec::new();
    for i in 0..archive.len() {
        let entry = archive.by_index(i)?;
        let name = entry.name().replace('\\', "/");
        let lower = name.to_ascii_lowercase();
        ensure!(
            entry.is_dir()
                || (plain_name(&name)
                    && ["plugins/", "scripts/", "vi_emotes/"].iter().any(|top| lower.starts_with(top))
                    && !lower.starts_with("plugins/vise")
                    && !lower.ends_with(".dll")),
            "Unexpected file in VI Emotes: {name}"
        );
        names.push((!entry.is_dir()).then_some(name));
    }
    ensure!(names.iter().flatten().any(|n| n == "plugins/vi-emotes-pose.asi"), "VI Emotes is incomplete");
    // Recorded as it goes: what a failed install left behind can still be removed.
    let result = (|| -> Result<()> {
        for (i, name) in names.iter().enumerate() {
            let Some(name) = name else { continue };
            let rel = format!("bin/{name}");
            let path = root.join(&rel);
            if rel == TUNING && sha256(&path)?.is_some_and(|have| before.files.get(&rel) != Some(&have)) {
                continue;
            }
            let dir = path.parent().context("No folder")?;
            fs::create_dir_all(dir).with_context(|| format!("Creating {}", dir.display()))?;
            let mut out = tempfile::NamedTempFile::new_in(dir)?;
            let (mut entry, mut hash, mut buf) = (archive.by_index(i)?, Sha256::new(), vec![0; 1 << 16]);
            loop {
                let n = entry.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                out.write_all(&buf[..n])?;
                hash.update(&buf[..n]);
            }
            out.persist(&path).with_context(|| format!("Writing {}", path.display()))?;
            now.files.insert(rel, format!("{:x}", hash.finalize()));
        }
        Ok(())
    })();
    if result.is_err() {
        now.version.clear();
        now.files.extend(before.files.iter().map(|(k, v)| (k.clone(), v.clone())).filter(|(k, _)| k != TUNING));
    } else {
        let gone = before.files.into_iter().filter(|(rel, _)| !now.files.contains_key(rel)).collect();
        forget(root, &gone)?;
    }
    write_json(&record, &now)?;
    result
}

/// Removes VI Emotes. VISE stays: the player may use it for other mods.
pub(crate) fn emotes_remove(root: &Path) -> Result<usize> {
    let record = dir(root).join("vi-emotes.json");
    let now: Installed = read_json(&record);
    if now.files.is_empty() {
        return Ok(0);
    }
    let kept = forget(root, &now.files)?;
    fs::remove_file(record)?;
    Ok(kept)
}

/// Takes every add-on out again, for **Clean install**. Returns what could not be removed.
pub(crate) fn remove_all(root: &Path, note: &mut dyn FnMut(String)) -> Vec<String> {
    let mut problems = Vec::new();
    let results = [
        ("Kerosene", kerosene(root, false, note)),
        ("TrueKeys", truekeys(root, false, None, note)),
        ("VI Emotes", emotes_remove(root).map(|_| ())),
    ];
    for (name, result) in results {
        if let Err(error) = result {
            problems.push(format!("{name}: {error:#}"));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(root: &Path, rel: &str, body: &str) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }

    fn text(root: &Path, rel: &str) -> Option<String> {
        fs::read_to_string(root.join(rel)).ok()
    }

    fn release(root: &Path, version: &str) {
        put(root, "addons/kerosene/mods/Kerosene.asi", version);
        put(root, "addons/kerosene/mods/ViceHook.dll", "hook");
        put(root, "addons/kerosene/mods/Kerosene/items.txt", "items");
    }

    fn apply(root: &Path, on: bool) -> Vec<String> {
        let mut lines = Vec::new();
        kerosene(root, on, &mut |line| lines.push(line)).unwrap();
        lines
    }

    #[test]
    fn amer_kerosene_goes_in_mods_and_leaves_only_the_players_files() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        release(root, "one");
        apply(root, true);
        assert_eq!(text(root, "mods/Kerosene.asi").as_deref(), Some("one"));
        assert_eq!(text(root, "mods/ViceHook.dll").as_deref(), Some("hook"));
        put(root, "mods/Kerosene/settings.ini", "mine");
        release(root, "two");
        apply(root, true);
        assert_eq!(text(root, "mods/Kerosene.asi").as_deref(), Some("two"));
        apply(root, false);
        assert_eq!(listed(&root.join("mods")).unwrap(), ["Kerosene/settings.ini"]);
        assert!(apply(root, false).is_empty());
    }

    #[test]
    fn amer_kerosene_follows_vise_with_its_settings() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        release(root, "one");
        apply(root, true);
        put(root, "mods/Kerosene/settings.ini", "mine");
        put(root, "bin/vise_core.dll", "vise");
        put(root, "bin/xinput1_4.dll", "vise");
        apply(root, true);
        assert_eq!(text(root, "bin/plugins/Kerosene.asi").as_deref(), Some("one"));
        assert_eq!(text(root, "bin/plugins/Kerosene/settings.ini").as_deref(), Some("mine"));
        assert!(!root.join("bin/plugins/ViceHook.dll").exists());
        assert!(!root.join("mods/Kerosene.asi").exists() && !root.join("mods/ViceHook.dll").exists());
        // VISE turned off again.
        fs::rename(root.join("bin/xinput1_4.dll"), root.join("bin/xinput1_4.dll.off")).unwrap();
        apply(root, true);
        assert!(root.join("mods/ViceHook.dll").exists() && !root.join("bin/plugins/Kerosene.asi").exists());
    }

    #[test]
    fn amer_never_touches_a_kerosene_the_player_installed() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        release(root, "bundled");
        put(root, "mods/Kerosene.asi", "their own");
        put(root, "mods/ViceHook.dll.disabled", "off");
        let lines = apply(root, true);
        assert!(lines[1].contains("mods/Kerosene.asi") && lines[1].contains("mods/ViceHook.dll"), "{lines:?}");
        assert!(!root.join("mods/ViceHook.dll").exists());
        apply(root, false);
        assert_eq!(text(root, "mods/Kerosene.asi").as_deref(), Some("their own"));
    }

    fn package(files: &[(&str, &str)]) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
        for (name, body) in files {
            zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(body.as_bytes()).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    fn pin(root: &Path, version: &str, bytes: &[u8]) {
        let pin = serde_json::json!({ "repo": "a/b", "version": version, "asset": "e.zip",
            "sha256": format!("{:x}", Sha256::digest(bytes)), "size": bytes.len() });
        put(root, "addons/vi-emotes/pin.json", &pin.to_string());
    }

    #[test]
    fn amer_vi_emotes_installs_only_the_pinned_release() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let one = package(&[("plugins/vi-emotes-pose.asi", "1"), ("plugins/vi-emotes-pose.ini", "x"), ("scripts/old.luau", "o")]);
        pin(root, "v1", &one);
        assert!(emotes_install(root, |_, _| Ok(b"something else".to_vec())).is_err());
        assert!(!root.join("bin").exists() && !emotes_ready(root));
        emotes_install(root, |url, _| {
            assert_eq!(url, "https://github.com/a/b/releases/download/v1/e.zip");
            Ok(one.clone())
        })
        .unwrap();
        assert!(emotes_ready(root));
        put(root, TUNING, "tuned");
        let two = package(&[("plugins/vi-emotes-pose.asi", "2"), ("plugins/vi-emotes-pose.ini", "y"), ("scripts/new.luau", "n")]);
        pin(root, "v2", &two);
        assert!(!emotes_ready(root), "a newer Amer brings a newer pin");
        emotes_install(root, |_, _| Ok(two.clone())).unwrap();
        assert_eq!(text(root, "bin/plugins/vi-emotes-pose.asi").as_deref(), Some("2"));
        assert_eq!(text(root, TUNING).as_deref(), Some("tuned"));
        assert!(!root.join("bin/scripts/old.luau").exists());
        put(root, "bin/scripts/mine.luau", "mine");
        emotes_remove(root).unwrap();
        assert_eq!(listed(&root.join("bin")).unwrap(), ["plugins/vi-emotes-pose.ini", "scripts/mine.luau"]);
    }

    #[test]
    fn amer_vi_emotes_refuses_a_package_with_anything_else() {
        for bad in ["larp.exe", "plugins/x.dll", "../lmb.toml", "plugins/vise-core.asi", "scripts/a:b"] {
            let temp = tempfile::tempdir().unwrap();
            let bytes = package(&[("plugins/vi-emotes-pose.asi", "1"), (bad, "bad")]);
            pin(temp.path(), "v1", &bytes);
            assert!(emotes_install(temp.path(), |_, _| Ok(bytes.clone())).is_err(), "{bad}");
            assert!(!temp.path().join("bin").exists(), "{bad}");
        }
    }
}
