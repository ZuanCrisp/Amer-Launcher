//! Amer's add-ons in Tequila's Mod Manager. A child of its `mods/library.rs`, so that the checks, the journal and the
//! switches are Tequila's: here is only what goes in. Turning one off there or here leaves its files in the library.
//!
//! Kerosene goes into `mods/` with its own `ViceHook.dll`, as its INSTALL.txt says, and is loaded from there by both
//! engines. While VISE is on it is a plugin of VISE instead, without that file: VISE brings its own, and a second one can
//! crash the game. [`settle`] moves it when VISE was switched.

use super::*;

pub(crate) const KEROSENE: &str = "kerosene";
pub(crate) const EMOTES: &str = "vi-emotes";
const VISE: &str = "vise";
const HOST: &str = "ViceHook.dll";

/// Runs one change of the mods of `config`, as the Mods page does: one at a time, after an unfinished one is undone.
pub(crate) fn change<T>(config: &Config, run: impl FnOnce(&Path) -> Result<T>) -> Result<T> {
    let (done, _) = super::super::exclusive(config, |dir| {
        install::check_writable(dir)?;
        let root = root_of(dir)?;
        recover(root)?;
        run(root)
    })?;
    Ok(done)
}

/// Whether an add-on is installed by the manager and on.
pub(crate) fn is_on(root: &Path, id: &str) -> bool {
    read(root).is_ok_and(|l| l.packages.get(id).is_some_and(|p| p.enabled && !p.manual))
}

/// The version of an add-on that the manager has, on or off.
pub(crate) fn version(root: &Path, id: &str) -> Option<String> {
    read(root).ok()?.packages.get(id).filter(|p| !p.manual).map(|p| p.version.clone())
}

fn vise_is_on(l: &Library) -> bool {
    // (One that the player put there by hand has no package of that name, only its plugins.)
    l.packages.get(VISE).map_or_else(
        || l.packages.values().any(|p| p.manual && p.enabled && p.files.keys().any(|f| install::same(f, "plugins/vise-luau.asi"))),
        |p| p.enabled,
    )
}

fn release(id: &str, name: &str, version: &str) -> Release {
    Release { id: id.into(), name: name.into(), version: version.into(), url: String::new(), sha256: String::new() }
}

/// Every file below `dir`, relative to it, with `/`.
fn below(dir: &Path) -> Result<Vec<String>> {
    let (mut out, mut pending) = (Vec::new(), vec![dir.to_owned()]);
    while let Some(at) = pending.pop() {
        for entry in fs::read_dir(&at).with_context(|| format!("Reading {}", at.display()))? {
            let path = entry?.path();
            if path.is_dir() {
                pending.push(path);
            } else {
                out.push(path.strip_prefix(dir)?.to_str().context("Unexpected file name")?.replace('\\', "/"));
            }
        }
    }
    out.sort();
    Ok(out)
}

/// Where the files of Kerosene's release go: (its own place, ours).
fn layout(root: &Path, from: &Path, vise: bool) -> Result<Vec<(String, String)>> {
    let native = vise && root.join("native/vise_core.dll").is_file();
    let mut out = Vec::new();
    for rel in below(from)? {
        let file = install::file_part(&rel);
        // (Its own updater and read-me files: the manager keeps programs out, and Amer brings the updates.)
        let other = install::is_document(file) || install::has_extension(file, install::PROGRAMS) || install::has_extension(file, &["sh"]);
        if other || vise && install::same(&rel, HOST) {
            continue;
        }
        if vise {
            out.push((rel.clone(), format!("plugins/{rel}")));
        }
        let place = match (vise, native) {
            (false, _) => format!("mods/{rel}"),
            (true, true) => format!("native/plugins/{rel}"),
            (true, false) => continue,
        };
        out.push((rel, place));
    }
    Ok(out)
}

/// Puts the bundled Kerosene in the library, laid out for VISE or for itself. `bundle` is its unpacked official release.
fn put_kerosene(root: &Path, bundle: &Path, version: &str, vise: bool) -> Result<()> {
    let from = bundle.join("mods");
    ensure!(
        from.join("Kerosene.asi").is_file() && from.join(HOST).is_file(),
        "The bundled Kerosene in {} is incomplete. Install Amer Tequila again",
        bundle.display()
    );
    let old = current(root)?;
    let before = old.packages.get(KEROSENE);
    ensure!(!before.is_some_and(|p| p.manual), "Kerosene is installed by hand already. Remove that one first");
    let mut files = Files::new();
    for (rel, place) in layout(root, &from, vise)? {
        policy(&place)?;
        files.insert(place, remember(root, &from.join(&rel))?);
    }
    let mut new = old.clone();
    let package = Package {
        id: KEROSENE.into(),
        title: "Kerosene".into(),
        version: version.into(),
        enabled: before.is_none_or(|p| p.enabled),
        manual: false,
        defaults: files.iter().filter(|(rel, _)| install::has_extension(rel, &["ini"])).map(|(rel, hash)| (rel.clone(), hash.clone())).collect(),
        files,
    };
    if let Some(before) = new.packages.insert(KEROSENE.into(), package) {
        new.previous.insert(KEROSENE.into(), before);
    }
    new.last = KEROSENE.into();
    apply(root, &old, &mut new, &Set::new())?;
    // The player's own files, such as the menu's settings, go along.
    let (gone, here) = if vise { ("mods/Kerosene", "plugins/Kerosene") } else { ("plugins/Kerosene", "mods/Kerosene") };
    let mut places = vec![here.to_owned()];
    if vise && root.join("native/vise_core.dll").is_file() {
        places.push(format!("native/{here}"));
    }
    for rel in below(&root.join(gone)).unwrap_or_default() {
        for place in &places {
            let to = root.join(place).join(&rel);
            if !to.exists() && let Some(folder) = to.parent() {
                fs::create_dir_all(folder)?;
                fs::copy(root.join(gone).join(&rel), &to)?;
            }
        }
    }
    Ok(())
}

/// Whether Kerosene stands where it loads: with VISE as its plugin, also for the native version once VISE is there.
fn stands(root: &Path, p: &Package, vise: bool) -> bool {
    let has = |place: &str| p.files.keys().any(|f| install::same(f, place));
    has("plugins/Kerosene.asi") == vise
        && (!vise || !root.join("native/vise_core.dll").is_file() || has("native/plugins/Kerosene.asi"))
}

fn switch(root: &Path, id: &str, on: bool) -> Result<()> {
    if current(root)?.packages.get(id).is_some_and(|p| p.enabled != on) {
        action(root, "toggle", id, "")?;
    }
    Ok(())
}

/// Turns Kerosene on, from the release beside the launcher, or off.
pub(crate) fn kerosene(root: &Path, bundle: &Path, version: &str, on: bool) -> Result<()> {
    let l = current(root)?;
    let there = l.packages.get(KEROSENE);
    if !on {
        return switch(root, KEROSENE, false);
    }
    let vise = vise_is_on(&l);
    if !there.is_some_and(|p| !p.manual && p.version == version && stands(root, p, vise)) {
        put_kerosene(root, bundle, version, vise)?;
    }
    switch(root, KEROSENE, true)
}

/// Moves Kerosene when VISE was turned on or off, or a newer Amer brings a newer one. For every start of the game.
pub(crate) fn settle(root: &Path, bundle: &Path, version: &str) -> Result<()> {
    if is_on(root, KEROSENE) { kerosene(root, bundle, version, true) } else { Ok(()) }
}

/// VISE, which VI Emotes runs on: Tequila's own switch for it. `get` is Tequila's download.
fn with_vise(root: &Path, bundle: &Path, get: impl FnOnce() -> Result<()>) -> Result<()> {
    let l = current(root)?;
    if vise_is_on(&l) {
        return Ok(());
    }
    ensure!(
        !l.packages.get("vicehook").is_some_and(|p| !p.manual),
        "VISE brings its own ViceHook. Remove ViceHook under Installed first"
    );
    (if l.packages.contains_key(VISE) { switch(root, VISE, true) } else { get() }).context("Turning VISE on")?;
    let version = l.packages.get(KEROSENE).filter(|p| !p.manual).map(|p| p.version.clone());
    version.map_or(Ok(()), |version| settle(root, bundle, &version))
}

/// Turns VI Emotes on, with VISE. `package` is its downloaded official ZIP; none when this version is there already.
pub(crate) fn emotes(root: &Path, bundle: &Path, package: Option<&Path>, version: &str) -> Result<()> {
    with_vise(root, bundle, || action(root, "install", VISE, "").map(|_| ()))?;
    if let Some(zip) = package {
        let done = add(root, &[zip.to_owned()], true, Some(&release(EMOTES, "VI Emotes", version)))?;
        ensure!(done.conflicts.is_empty(), "VI Emotes is there already");
    }
    switch(root, EMOTES, true)
}

pub(crate) fn emotes_off(root: &Path) -> Result<()> {
    switch(root, EMOTES, false)
}

fn objects(root: &Path) -> Vec<PathBuf> {
    let folder = root.join("ModLibrary/objects");
    below(&folder).unwrap_or_default().into_iter().map(|rel| folder.join(rel)).collect()
}

/// What Amer's add-ons take on the disk, in their places and in the library.
pub(crate) fn installed_files(root: &Path) -> Vec<PathBuf> {
    let Ok(l) = read(root) else { return Vec::new() };
    let ours = |id: &str| l.packages.get(id).filter(|p| !p.manual);
    let mut out = Set::new();
    for (rel, h) in [KEROSENE, EMOTES].into_iter().filter_map(ours).flat_map(|p| &p.files) {
        out.insert(root.join(rel));
        if h.len() == 64 {
            out.insert(root.join(format!("ModLibrary/objects/{}/{h}", &h[..2])));
        }
    }
    out.into_iter().filter(|p| p.is_file()).collect()
}

/// Takes Kerosene and VI Emotes out for good, for **Clean install**: also from the history, and what only they used in
/// the library. VISE stays, it is Tequila's.
pub(crate) fn remove(root: &Path) -> Result<()> {
    let mut any = false;
    for id in [EMOTES, KEROSENE] {
        if current(root)?.packages.get(id).is_some_and(|p| !p.manual) {
            action(root, "remove", id, "")?;
            any = true;
        }
    }
    if !any {
        return Ok(());
    }
    let mut l = read(root)?;
    for id in [EMOTES, KEROSENE] {
        l.previous.remove(id);
        if let Some(good) = &mut l.good {
            good.remove(id);
        }
    }
    save(root, STATE, &l)?;
    let used: Set<&str> = [Some(&l.packages), Some(&l.previous), l.good.as_ref()]
        .into_iter()
        .flatten()
        .flat_map(|packages| packages.values())
        .flat_map(|p| p.files.values().map(String::as_str))
        .collect();
    for path in objects(root) {
        if !path.file_name().and_then(|n| n.to_str()).is_some_and(|name| used.contains(name)) {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(root: &Path, rel: &str, body: &[u8]) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }

    /// A Kerosene as its release is laid out, and an installed VISE.
    fn bundle(root: &Path, mark: &str) -> PathBuf {
        let dir = root.join("bundle");
        put(&dir, "mods/Kerosene.asi", &pe::sample::dll(&["ViceHook.dll"]));
        put(&dir, "mods/ViceHook.dll", &pe::sample::dll(&["KERNEL32.dll"]));
        put(&dir, "mods/Kerosene/items.txt", mark.as_bytes());
        dir
    }

    fn vise(root: &Path, scratch: &Path) -> Result<()> {
        let dir = scratch.join("vise");
        put(&dir, "vise_core.dll", &pe::sample::dll(&["KERNEL32.dll"]));
        put(&dir, "ViceHook.dll", &pe::sample::dll(&["KERNEL32.dll", "vise_core.dll"]));
        put(&dir, "plugins/vise-luau.asi", &pe::sample::vise());
        add(root, &[dir], true, Some(&release(VISE, "VISE Runner", "1"))).map(|_| ())
    }

    fn files(root: &Path) -> Vec<String> {
        below(root).unwrap().into_iter().filter(|f| !f.starts_with("ModLibrary/")).collect()
    }

    #[test]
    fn amer_kerosene_is_only_switched_off_and_follows_vise() {
        let (temp, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let root = root.path();
        let from = bundle(temp.path(), "one");
        kerosene(root, &from, "1", true).unwrap();
        assert_eq!(files(root), ["mods/Kerosene.asi", "mods/Kerosene/items.txt", "mods/ViceHook.dll"]);
        assert!(is_on(root, KEROSENE));
        kerosene(root, &from, "1", false).unwrap();
        assert!(!is_on(root, KEROSENE) && !root.join("mods/Kerosene.asi").exists() && !root.join("mods/ViceHook.dll").exists());
        assert_eq!(version(root, KEROSENE).as_deref(), Some("1"));
        kerosene(root, &from, "1", true).unwrap();
        assert!(root.join("mods/Kerosene.asi").is_file());

        // VISE brings its own ViceHook.dll: Kerosene gives its own up and becomes a plugin, with the player's settings.
        put(root, "mods/Kerosene/settings.ini", b"mine");
        with_vise(root, &from, || vise(root, temp.path())).unwrap();
        assert!(root.join("plugins/Kerosene.asi").is_file() && root.join("plugins/Kerosene/items.txt").is_file());
        assert!(root.join("native/vise_core.dll").is_file() && root.join("native/plugins/Kerosene.asi").is_file());
        assert!(!root.join("mods/Kerosene.asi").exists() && !root.join("mods/ViceHook.dll").exists() && root.join("vise_core.dll").is_file());
        assert_eq!(fs::read(root.join("plugins/Kerosene/settings.ini")).unwrap(), b"mine");
        assert!(is_on(root, KEROSENE) && is_on(root, VISE));
        // Turned off on the Mods page: at the next start Kerosene stands on its own again.
        action(root, "toggle", VISE, "").unwrap();
        settle(root, &from, "1").unwrap();
        assert!(root.join("mods/Kerosene.asi").is_file() && root.join("mods/ViceHook.dll").is_file());
        assert!(!root.join("plugins/Kerosene.asi").exists() && !root.join("native/plugins/Kerosene.asi").exists());
        // And on again there, or with VI Emotes.
        action(root, "toggle", VISE, "").unwrap();
        settle(root, &from, "1").unwrap();
        assert!(root.join("native/plugins/Kerosene.asi").is_file() && !root.join("mods/Kerosene.asi").exists());
        action(root, "toggle", VISE, "").unwrap();
        with_vise(root, &from, || bail!("nothing to download")).unwrap();
        assert!(root.join("native/plugins/Kerosene.asi").is_file() && is_on(root, VISE));
    }

    #[test]
    fn amer_kerosene_is_updated_with_amer_and_keeps_its_place_when_vise_fails() {
        let (temp, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let root = root.path();
        let from = bundle(temp.path(), "one");
        kerosene(root, &from, "1", true).unwrap();
        assert!(with_vise(root, &from, || bail!("no network")).is_err());
        assert!(root.join("mods/Kerosene.asi").is_file() && root.join("mods/ViceHook.dll").is_file());
        let from = bundle(temp.path(), "one");
        settle(root, &from, "2").unwrap();
        assert_eq!(version(root, KEROSENE).as_deref(), Some("2"));
        // Off stays off.
        kerosene(root, &from, "2", false).unwrap();
        settle(root, &from, "3").unwrap();
        assert!(!is_on(root, KEROSENE) && files(root).iter().all(|f| !f.ends_with(".asi")));
    }

    #[test]
    fn amer_leaves_a_kerosene_that_the_player_put_there() {
        let (temp, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let root = root.path();
        let from = bundle(temp.path(), "one");
        let own = pe::sample::dll(&["USER32.dll"]);
        put(root, "mods/Kerosene.asi", &own);
        assert!(kerosene(root, &from, "1", true).is_err());
        assert_eq!(fs::read(root.join("mods/Kerosene.asi")).unwrap(), own);
        assert!(!is_on(root, KEROSENE));
    }

    #[test]
    fn amer_clean_install_takes_its_add_ons_out_of_the_library_too() {
        let (temp, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let root = root.path();
        let from = bundle(temp.path(), "one");
        vise(root, temp.path()).unwrap();
        let before = objects(root).len();
        kerosene(root, &from, "1", true).unwrap();
        assert!(installed_files(root).len() >= 4);
        remove(root).unwrap();
        assert!(installed_files(root).is_empty() && version(root, KEROSENE).is_none());
        assert_eq!(objects(root).len(), before);
        assert!(is_on(root, VISE));
        remove(root).unwrap();
    }

    /// The real releases, on the build machine: AMER_KEROSENE is the unpacked bundle, AMER_EMOTES the ZIP (it can be left
    /// out). VISE is downloaded by Tequila's own code.
    #[test]
    #[ignore = "needs the real add-ons and the network"]
    fn amer_real_add_ons_go_in() {
        let from = PathBuf::from(std::env::var_os("AMER_KEROSENE").unwrap());
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        kerosene(root, &from, "real", true).unwrap();
        for rel in below(&from.join("mods")).unwrap().iter().filter(|f| f.starts_with("Kerosene/") && !f.contains("icense")) {
            let at = root.join("mods").join(rel);
            // (The manager leaves out read-me files and programs, such as Kerosene's own updater.)
            assert!(at.is_file() || install::is_document(install::file_part(rel)) || install::has_extension(rel, install::PROGRAMS) || rel.ends_with(".sh"), "{rel}");
        }
        let zip = std::env::var_os("AMER_EMOTES").map(PathBuf::from);
        match &zip {
            Some(zip) => emotes(root, &from, Some(zip), "real").unwrap(),
            None => with_vise(root, &from, || action(root, "install", VISE, "").map(|_| ())).unwrap(),
        }
        for rel in ["plugins/Kerosene.asi", "native/plugins/Kerosene.asi", "vise_core.dll", "ViceHook.dll", "native/vise_core.dll"] {
            assert!(root.join(rel).is_file(), "{rel}");
        }
        assert!(!root.join("mods/Kerosene.asi").exists() && !root.join("mods/ViceHook.dll").exists());
        if zip.is_some() {
            assert!(root.join("plugins/vi-emotes-pose.asi").is_file() && root.join("scripts/vi_emotes.luau").is_file());
            emotes_off(root).unwrap();
            assert!(!root.join("plugins/vi-emotes-pose.asi").exists() && version(root, EMOTES).is_some());
        }
    }
}
