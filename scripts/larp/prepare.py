#!/usr/bin/env python3
"""Puts Amer LARP's launcher into larp-more-better's source, ready for cargo.

  prepare.py --source <larp-more-better checkout> [--version v0.8.1]

Copies app/ to launcher/apps/amer, copies larp-more-better's own launcher code beside it, and changes the few
names below. Nothing of larp-more-better's behaviour is changed. Every rule finds its place by name: a rule that
finds nothing stops the build where Update or the game would be wrong, and is a warning elsewhere.
"""
import argparse
import re
import shutil
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
EXE = "Amer-LARP.exe"
NAME = "Amer LARP"
RELEASES = "https://github.com/ZuanCrisp/Amer-Launcher/releases"
API = "https://api.github.com/repos/ZuanCrisp/Amer-Launcher/releases?per_page=100"
warnings = []


def rule(path, what, pattern, new, needed=True, count=0):
    """Replaces `pattern` in `path`. Running it twice changes nothing."""
    text = path.read_text(encoding="utf-8")
    after, n = re.subn(pattern, new, text, count=count)
    if n:
        path.write_text(after, encoding="utf-8")
    elif not re.search(re.escape(new) if isinstance(new, str) and "\\" not in new else r"(?!)", text):
        message = f"{path.name}: {what} not found"
        if needed:
            sys.exit(f"error: {message}. larp-more-better changed it: see 'When a run fails' in AGENTS.md")
        warnings.append(message)


def lit(text):
    return lambda _match: text


def names(launcher):
    """The launcher's file name, its updates and its shortcuts. In the library and in the copied window code."""
    src = launcher / "src"
    changed = 0
    for path in src.rglob("*.rs"):
        text = path.read_text(encoding="utf-8")
        after = text.replace('lower == "larp-launcher.exe"', f'lower == "{EXE.lower()}"')
        after = after.replace("larp-launcher.exe", EXE)
        if after != text:
            path.write_text(after, encoding="utf-8")
            changed += 1
    if not changed and EXE not in (src / "lib.rs").read_text(encoding="utf-8"):
        sys.exit("error: larp-launcher.exe is not named anywhere: Update would replace the wrong file")

    # Every .exe beside the launcher that is not larp's own is taken for the game: not Amer's, not its uninstaller's.
    rule(src / "discover.rs", "the list of programs that are not the game",
         r'(fn is_runtime_exe\(name: &str\) -> bool \{\s*let lower = name\.to_ascii_lowercase\(\);\s*)lower\.starts_with\("larp"\)',
         lambda m: f'{m[1]}["larp", "amer", "uninstall", ".lmb-", "gta6_rpc", "truekeys"].iter().any(|own| lower.starts_with(own))')

    updater = src / "updater.rs"
    rule(updater, "the release address", r'(pub const DEFAULT_RELEASE_API: &str =\s*)"[^"]*"', lambda m: f'{m[1]}"{API}"')
    rule(updater, "the second release address", r'(pub const DEFAULT_FALLBACK_RELEASE_API: Option<&str> =\s*)option_env!\([^)]*\)',
         lambda m: f'{m[1]}None')
    rule(updater, "the releases page", r'(pub const DEFAULT_RELEASES_PAGE: &str =\s*)"[^"]*"',
         lambda m: f'{m[1]}"{RELEASES}"')
    text = updater.read_text(encoding="utf-8")
    if "amer_release" not in text:
        # Only this edition's tags, and a release that was built again.
        rule(updater, "the release tag", r'let ver = parse_engine_version\(&tag\)', lit("let ver = amer_release(&tag).and_then(parse_engine_version)"))
        rule(updater, "the version comparison", r'if latest_ver > cur_ver \{',
             lit("if latest_ver > cur_ver || (latest_ver == cur_ver && amer_rebuilt(&info.notes)) {"))
        text = updater.read_text(encoding="utf-8")
        updater.write_text(text + HELPERS, encoding="utf-8")
    steam = src / "steam_shortcut.rs"
    for path in [steam, *sorted(src.rglob("*.rs"))]:
        text = path.read_text(encoding="utf-8")
        after = text.replace("LMB Launcher", NAME)
        if after != text:
            path.write_text(after, encoding="utf-8")


HELPERS = '''
/// `larp-v0.8.1` is v0.8.1. The same repository has the releases of Amer on VODKA (`v0.9.2`): never an update.
fn amer_release(tag: &str) -> Option<&str> {
    tag.trim().strip_prefix("larp-").filter(|v| v.starts_with('v'))
}

/// Whether these notes are of a newer build of the installed version (`<!-- amer-build: N -->`).
fn amer_rebuilt(notes: &str) -> bool {
    let own = option_env!("AMER_BUILD").and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
    let build = notes
        .split_once("<!-- amer-build:")
        .and_then(|(_, rest)| rest.split_once("-->"))
        .and_then(|(n, _)| n.trim().parse::<u64>().ok());
    own > 0 && build.is_some_and(|n| n > own)
}

#[cfg(test)]
mod amer_tests {
    use super::*;

    const RELEASES: &str = r#"[
        {"tag_name":"v0.9.2","assets":[{"name":"amer-win64.zip","browser_download_url":"https://x/amer-win64.zip"}]},
        {"tag_name":"larp-v0.8.2","body":"<!-- amer-build: 7 -->","assets":[
            {"name":"Amer-LARP-win64.zip","browser_download_url":"https://x/Amer-LARP-win64.zip"},
            {"name":"SHA256SUMS.txt","browser_download_url":"https://x/SHA256SUMS.txt"}]}
    ]"#;

    struct Fixed;

    impl HttpClient for Fixed {
        fn get_bytes(&self, url: &str, _max: usize) -> Result<Vec<u8>> {
            assert!(url.starts_with("https://api.github.com/repos/ZuanCrisp/Amer-Launcher/"));
            Ok(RELEASES.as_bytes().to_vec())
        }
    }

    fn check(installed: &str) -> UpdateStatus {
        check_for_updates(installed, DEFAULT_RELEASE_API, DEFAULT_FALLBACK_RELEASE_API, &Fixed).unwrap()
    }

    #[test]
    fn amer_update_never_offers_the_other_launcher() {
        let UpdateStatus::UpdateAvailable(info) = check("v0.8.1") else { panic!("no update") };
        assert_eq!((info.tag.as_str(), info.asset_name.as_deref()), ("larp-v0.8.2", Some("Amer-LARP-win64.zip")));
        assert!(matches!(check("v0.8.3"), UpdateStatus::UpToDate(_)));
        assert!(matches!(check("v0.8.2"), UpdateStatus::UpToDate(_)), "a build by hand is never rebuilt");
    }

    /// With AMER_ZIP, a real package: Update must take every file of it, and leave the player's alone.
    #[test]
    fn amer_update_takes_the_real_package() {
        let Some(zip) = std::env::var_os("AMER_ZIP") else { return };
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("app");
        for (rel, body) in [("bin/larp.exe", "old"), ("Amer-LARP.exe", "old"), ("lmb.toml", "[meta]\n"), ("data/7952987A/saves/x", "save"), ("mods/mine.asi", "mine")] {
            fs::create_dir_all(root.join(rel).parent().unwrap()).unwrap();
            fs::write(root.join(rel), body).unwrap();
        }
        let bytes = fs::read(zip).unwrap();
        let report = apply_staged_update(&root, &bytes, None).unwrap();
        let count = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap().file_names().filter(|n| !n.ends_with('/')).count();
        assert_eq!((report.files_updated, report.preserved_paths.len()), (count, 0));
        assert!(fs::read(root.join("Amer-LARP.exe")).unwrap().len() > 1 << 20);
        assert_eq!(fs::read(root.join("data/7952987A/saves/x")).unwrap(), b"save");
        assert_eq!(fs::read(root.join("mods/mine.asi")).unwrap(), b"mine");
    }
}
'''


def folders(launcher):
    """Everything in the launcher's own folder. The shader cache is larp-more-better's own "beside the launcher", where nothing is in
    its folder in %LOCALAPPDATA% yet; the page offers to move what is there."""
    rule(launcher / "src/lib.rs", "the launcher's own files", r"(pub fn state_dir\(\) -> Result<PathBuf> \{\n)", lambda m: m[1] + """    #[cfg(windows)]
    if let Some(root) = std::env::current_exe().ok().and_then(|exe| Some(exe.parent()?.to_owned())) {
        return Ok(root.join("data").join("launcher"));
    }
""", count=1)
    rule(launcher / "src/frontier.rs", "the shader folder", r"(fn managed_cache_dir\(root: &Path, cfg: &LmbConfig, local_app_data: Option<&Path>\) -> PathBuf \{\n)",
         lambda m: m[1] + '    let local_app_data = local_app_data.filter(|local| local.join("larp-more-better").is_dir());\n', count=1)


def without_tests(text):
    """larp-more-better's tests of its launcher stay with its launcher: they need its own window."""
    out, skip = [], False
    for line in text.splitlines(keepends=True):
        if not skip and re.match(r"#\[(?:cfg\((?:all\()?test\b.*|test)\]?", line):
            skip = True
            continue
        if skip:
            # The item ends with a closing brace, or a semicolon, at the start of a line.
            skip = not (line.startswith("}") or re.match(r"(?:pub )?mod \w+;", line))
            continue
        out.append(line)
    return "".join(out)


def window(launcher, app):
    """larp-more-better's launcher state and command line, with Amer's window in place of its own."""
    src = app / "src"
    shutil.copy2(launcher / "src/gui.rs", src / "gui.rs")
    for path in (launcher / "src/gui").glob("*.rs"):
        if path.name not in ("smoke.rs", "tests.rs", "combinatorial_tests.rs"):
            shutil.copy2(path, src / "gui" / path.name)
    shutil.copy2(launcher / "src/main.rs", src / "main.rs")
    gui = src / "gui.rs"
    rule(gui, "the module list", r"\nmod achievements_view;\n", lit("\npub(crate) mod amer;\nmod achievements_view;\n"), count=1)
    for path in [gui, src / "main.rs", *(src / "gui").glob("*.rs")]:
        if path.name != "amer.rs":
            path.write_text(without_tests(path.read_text(encoding="utf-8")), encoding="utf-8")
    rule(gui, "the release page", r'(const RELEASES: &str =\s*)"[^"]*"', lambda m: f'{m[1]}"{RELEASES}"')
    rule(src / "gui/paint.rs", "the NVIDIA line", r"\n    fn heap_line\(", lit("\n    pub(super) fn heap_line("))
    main = src / "main.rs"
    rule(main, "the window module", r"#\[cfg\(windows\)\]\s*mod window;", lit("mod amer;\nmod window;"))
    rule(main, "the window's start",
         r"#\[cfg\(windows\)\]\s*\{\s*window::run\(root\)\s*\}\s*#\[cfg\(not\(windows\)\)\]\s*\{\s*self_test\(\)\s*\}",
         lit("window::run(root)"))
    rule(main, "the uninstaller's way in", r"\nfn main\(\) -> ExitCode \{\n", lit("""
fn main() -> ExitCode {
    if env::args_os().nth(1).as_deref() == Some(amer::home::UNINSTALL.as_ref()) {
        let args: Vec<_> = env::args_os().skip(2).collect();
        return amer::home::uninstall_main(&args).into();
    }
"""), count=1)
    rule(main, "the start of the game", r"(?s)(?<!\|\| )launch::play_with_options\((root,[^()]*(?:\([^()]*\)[^()]*)*)\)",
         lambda m: f"amer::addons::play(root, || launch::play_with_options({m[1]}))")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--version", default="")
    args = parser.parse_args()
    apps = args.source.resolve() / "launcher/apps"
    launcher, app = apps / "larp-launcher", apps / "amer"
    if not (launcher / "src/gui.rs").is_file():
        sys.exit(f"error: no larp-more-better launcher in {args.source}")
    # An earlier copy goes, but not cargo's work in it.
    if app.exists():
        for path in app.iterdir():
            if path.name != "target":
                shutil.rmtree(path) if path.is_dir() else path.unlink()
    shutil.copytree(REPO / "app/src-tauri", app, dirs_exist_ok=True, ignore=shutil.ignore_patterns("target", "gen"))
    shutil.copytree(REPO / "app/ui", app / "ui")
    names(launcher)
    folders(launcher)
    window(launcher, app)
    version = args.version.lstrip("v")
    if version:
        if not re.fullmatch(r"\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?", version):
            sys.exit(f"error: unexpected version {args.version}")
        rule(app / "Cargo.toml", "the version", r'(?m)^version = "[^"]*"', lit(f'version = "{version}"'), count=1)
        rule(app / "Cargo.lock", "the version", r'(name = "amer-larp"\nversion = )"[^"]*"', lambda m: f'{m[1]}"{version}"', needed=False)
        # Windows shows this one; it has no room for a suffix.
        rule(app / "tauri.conf.json", "the version", r'"version": "[^"]*"', lit(f'"version": "{version.split("-")[0]}"'), count=1)
    # Buttons that a new larp-more-better has and Amer's window does not show.
    known = set((REPO / "scripts/larp/buttons.txt").read_text(encoding="utf-8").split())
    new = [n for n in re.findall(r"(?m)^const ([A-Z][A-Z0-9_]*): u32 =", (app / "src/gui.rs").read_text(encoding="utf-8")) if n not in known]
    if new:
        print(f"::notice::larp-more-better has buttons that Amer does not show yet: {', '.join(new)}. See AGENTS.md, 'A new LMB release'.")
    for message in warnings:
        print(f"::warning::{message}")
    print(f"Amer LARP {version or '(version unchanged)'} is ready in {app}")


if __name__ == "__main__":
    main()
