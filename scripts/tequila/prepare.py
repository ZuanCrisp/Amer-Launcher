#!/usr/bin/env python3
"""Turns a clean checkout of Tequila into Amer Tequila's launcher.

  prepare.py --source <Tequila's source> --version v0.8.1

app/ holds what is Amer's own. Here it is copied in, and Tequila's own files get the few changes they need: a call into
Amer's code, the names, and the colours. Every change is a rule that looks for one text, so it still fits when Tequila
changes the lines around it. A rule that is `needed` stops the build when it finds nothing: without it Update would
take another edition's release, or the page would not start. The others only warn, and Tequila's text stays there.

The runner is not built here, and nothing here changes it: package.py takes the official files.

The identifier stays Tequila's ("app.tequila.launcher") on purpose. It names the folder with the settings, saves, shader
cache and logs (%APPDATA%\\app.tequila.launcher), so Amer Tequila goes on with what the player has.
"""
import argparse
import colorsys
import json
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
APP = ROOT / "app"
RUST = "src-tauri/src"
REPO = "ZuanCrisp/Amer-Launcher"
LAUNCHER = "Amer-Tequila.exe"
ZIP = "Amer-Tequila-win64.zip"
# Tequila's pink, and the blue it becomes. Everything else in that hue follows by `blue`.
PINK, BLUE = "#ff74be", "#3d9bff"


def warn(text):
    print(f"::warning::{text}")


def read(path):
    return path.read_bytes().decode("utf-8")


def write(path, text):
    path.write_bytes(text.encode("utf-8"))


def rule(path, pattern, new, needed=True, count=None):
    """Replaces every match in one file. `new` is the text itself, or a function that gets the match."""
    text = read(path) if path.is_file() else ""
    changed, found = re.subn(pattern, new if callable(new) else lambda _: new, text)
    if not found or (count and found != count):
        problem = f"{path.name}: {found} matches for {pattern}"
        if needed:
            sys.exit(f"error: {problem}")
        return warn(f"{problem}; Tequila's stays there")
    write(path, changed)


def updater(launcher):
    """Update takes Amer Tequila's releases, and knows the files of its package."""
    file = launcher / RUST / "updater.rs"
    rule(file, r'pub const OFFICIAL_REPO: &str = "[^"]+"', f'pub const OFFICIAL_REPO: &str = "{REPO}"', count=1)
    rule(file, r'pub const ASSET_NAME: &str = "[^"]+"', f'pub const ASSET_NAME: &str = "{ZIP}"', count=1)
    rule(file, r"\btequila-win64\.zip\b", ZIP)
    rule(file, r"\btequila-launcher\.exe\b", LAUNCHER)
    rule(file, r"TEQUILA-Launcher/", "Amer-Tequila/")
    rule(file, r"github\.com(:8443)?/recompdev/tequila\b", lambda m: f"github.com{m[1] or ''}/{REPO}", needed=False)
    rule(file, r'"README\.md"(?=\s*\|)', '"README.md" | "README-Tequila.md"', count=1)
    # The add-ons' official releases, beside the launcher.
    rule(file, r'(\("scripts" \| "licenses" \| "docs")(, Some\(_\)\) => Some\(clean\))', lambda m: f'{m[1]} | "trainer"{m[2]}', count=1)
    # Tequila also offers test builds of another repository. Here "Allow dev updates" is Amer's own previews, off by default.
    rule(file, r"\n    check_sources\(allow_dev_updates && PINNED_REPO\.is_none\(\), check_source\)\n\}", "\n    amer::check(allow_dev_updates)\n}", count=1)
    rule(file, r"(\npub fn list_releases\(allow_dev_updates: bool\) -> Result<Vec<ReleaseEntry>> \{\n)[\s\S]*?\n\}\n", lambda m: m[1] + "    amer::list(allow_dev_updates)\n}\n", count=1)
    rule(file, r"validate_release_request\(&tag, &asset_url, &checksums_url, allow_dev_updates\)\?;", "amer::chosen(&tag, &asset_url, &checksums_url)?;\n    let _ = allow_dev_updates;", count=1)
    rule(launcher / RUST / "config.rs", r"allow_dev_updates: true,", "allow_dev_updates: false,", count=1)
    for name, test in (("config.rs", "dev_updates_default_on_and_round_trip"), ("main.rs", "dev_updates_are_allowed_unless_switched_off_or_unreadable")):
        rule(launcher / RUST / name, rf"(#\[test\]\n)( *fn {test}\b)", lambda m: f'{m[1]}#[ignore = "Amer: off by default"]\n{m[2]}', needed=False)
    rule(launcher / "src/controls.ts", r"(key: 'allowDevUpdates',\s*label: )'[^']*'(,\s*description: )'[^']*'",
         lambda m: f"{m[1]}'Pre-releases'{m[2]}'Also offer previews of Amer Tequila. They can be unstable.'", needed=False)
    text = read(file)
    write(file, text.rstrip() + '\n\n#[path = "amer/update.rs"]\nmod amer;\n')


def rust(launcher):
    code = launcher / RUST
    shutil.copytree(APP / RUST / "amer", code / "amer", dirs_exist_ok=True)
    main = code / "main.rs"
    rule(main, r"\nmod audio;", "\nmod amer;\nmod audio;", count=1)
    commands = ["amer_settings", "amer_switch", "amer_truekeys_editor", "clean::amer_clean_sizes", "clean::amer_clean", "clean::amer_restart",
                "home::amer_home_status", "home::amer_home_move"]
    rule(main, r"\n( +)bootstrap,\n", lambda m: m[0] + "".join(f"{m[1]}amer::{c},\n" for c in commands), count=1)
    rule(main, r'(\n +)\("bmc", ', lambda m: f'{m[1]}("amer", "https://github.com/{REPO}"),{m[1]}("tequila", "https://github.com/recompdev/tequila"),{m[0]}', count=1)
    # Everything stands in the launcher's own folder (amer/home.rs), and the uninstaller asks the launcher to clean up.
    rule(main, r"\n( +)app\.path\(\)\.app_config_dir\(\)\?\n", lambda m: f"\n{m[1]}amer::home::usual(&std::env::current_exe()?, app.path().app_config_dir()?)\n", count=1)
    rule(main, r"\n( +)let webview_data = base\.join\(\"webview\"\);", lambda m: f"\n{m[1]}amer::home::finish(&base);{m[0]}", count=1)
    rule(main, r"\n    let play = wants_play\(std::env::args_os\(\)\);", lambda m: """
    if std::env::args_os().nth(1).as_deref() == Some(amer::home::UNINSTALL.as_ref()) {
        let args: Vec<_> = std::env::args_os().skip(2).collect();
        std::process::exit(amer::home::uninstall_main(&args));
    }""" + m[0], count=1)
    rule(main, r'\.title\("TEQUILA"\)', '.title("Amer Tequila")', needed=False)
    config = code / "config.rs"
    rule(config, r'(\n +)n\.eq_ignore_ascii_case\("tequila-launcher\.exe"\)', lambda m: f'{m[0]}{m[1]}    || n.eq_ignore_ascii_case("{LAUNCHER}")', count=1)
    rule(config, r"launcher itself \(tequila-launcher\.exe\)", f"launcher itself ({LAUNCHER})", needed=False)
    process = code / "process.rs"
    rule(process, r"is set to tequila-launcher\.exe", f"is set to {LAUNCHER}", needed=False)
    # The add-ons start with the game, on the thread that watches it. TrueKeys may have come or gone with that.
    rule(process, r"(\n        let runner = self\.clone\(\);)(\n)", lambda m: f"{m[1]}\n        let base = base.to_owned();{m[2]}", count=1)
    rule(process, r"\n( +)let named = if kind == Kind::Play && [^\n]*\n", lambda m: "\n" + "\n".join(m[1] + line for line in [
        "if kind == Kind::Play {",
        "    crate::amer::before_play(&base, &config, |line| {",
        "        crate::amer::tell(&output.app, &line);",
        "        output.note(line);",
        "    });",
        "    let own = std::env::var_os(RAW_MOUSE_THREAD);",
        "    if !apply_truekeys_compat(&mut first, kind, &config.paths.game_dir, own.as_deref()) && own.is_none() {",
        "        first.env_remove(RAW_MOUSE_THREAD);",
        "    }",
        "}",
    ]) + m[0], count=1)
    # The add-ons go in through the Mod Manager.
    write(code / "amer/version.rs", f'pub(crate) const KEROSENE: &str = "{json.loads(read(ROOT / "addons/kerosene/pin.json"))["version"]}";\n')
    library = code / "mods/library.rs"
    text = read(library)
    if "\nmod assets;" not in text:
        sys.exit("error: library.rs is not the Mod Manager that amer/library.rs is for")
    write(library, text.replace("\nmod assets;", '\nmod assets;\n#[path = "../amer/library.rs"]\npub(crate) mod amer;', 1))
    for file in (library, code / "mods/library/assets.rs"):
        write(file, take_turns(read(file)))
    # The panels in the game get this theme's accent.
    rule(process, rf'(\("accent", "|accent=){PINK}', lambda m: m[1] + BLUE, needed=False)
    # Discord's name and picture of the game stay Tequila's, so its file is asked for them, not one that is not there.
    discord = code / "discord_rpc.rs"
    rule(discord, r"\bupdater::REPO\b", '"recompdev/tequila"', count=1)
    rule(discord, r"\bprocess, updater,", "process,", count=1)
    cargo = launcher / "src-tauri/Cargo.toml"
    rule(cargo, r'(\nwindows = \{[^\n]*features = \[)', lambda m: m[1] + '"Win32_System_Threading", "Win32_System_Diagnostics_ToolHelp", "Win32_System_Registry", ', count=1)
    rule(launcher / "src-tauri/build.rs", r'(    println!\("cargo:rerun-if-env-changed=TEQUILA_BUILD_ID"\);)', lambda m: m[1] + '\n    println!("cargo:rerun-if-env-changed=AMER_BUILD");', count=1)
    window = launcher / "src-tauri/tauri.conf.json"
    rule(window, r'"(productName|title)": "TEQUILA"', lambda m: f'"{m[1]}": "Amer Tequila"', needed=False)
    rule(window, r'"backgroundColor": "#[0-9a-f]{6}"', '"backgroundColor": "#060d20"', needed=False)
    for name in ("icon.ico", "icon.png"):  # the second one only for a build on Linux
        shutil.copy2(APP / "src-tauri/icons" / name, launcher / "src-tauri/icons" / name)


def page(launcher):
    src = launcher / "src"
    for name in ("cinema-stage.jpg", "hero-banner.jpg", "amer-logo.png", "amer-icon.svg", "trophy.png"):
        shutil.copy2(APP / "ui/assets" / name, src / "assets" / name)
    for name in ("amer.ts", "amer-name.ts", "amer.css", "splash.ts"):
        shutil.copy2(APP / "ui" / name, src / name)
    for gone in ("logo3d.ts", "assets/tequila-logo.png"):
        (src / gone).unlink(missing_ok=True)
    rule(launcher / "index.html", r"<title>[^<]*</title>", "<title>Amer Tequila</title>", needed=False)

    main = src / "main.ts"
    # (?no-inline: a small picture would go into the code as data:, which the window's security rule does not show.)
    rule(main, r"(import tequilaLogoUrl from ')\./assets/tequila-logo\.png'", lambda m: f"{m[1]}./assets/amer-logo.png'\nimport amerIconUrl from './assets/amer-icon.svg?no-inline'\nimport {{ amerClean, startAmer }} from './amer'", count=1)
    rule(main, r'title="Tequila — Home">\s*<img class="brand-logo-img"[^>]*>\s*<span class="brand-logo-fallback">[^<]*</span>',
         'title="Amer Tequila — Home" data-no-i18n>\n            <img class="amer-mark" src="${amerIconUrl}" alt="" draggable="false" />\n'
         '            <b class="amer-name">AMER</b><span class="edition">TEQUILA</span>', count=1)
    rule(main, r'alt="Tequila"', 'alt="Amer Tequila"', needed=False)
    # The header keeps to the launcher itself. Tequila's own links are under About, with the credits.
    rule(main, r'\s*<button type="button" class="top-(?:fluxer|bmc)-btn"[\s\S]*?</button>', "", needed=False)
    rule(main, r"(\n  const frameEl = el\('app-frame'\))", lambda m: "\n  startAmer({ config: () => config, busy: () => isBusyProcess() || gameRuns(), notice: setNotice, esc, formatBytes, setLaunch: setLaunchOptionValue, modsChanged: () => void modsPage.refresh() })" + m[1], count=1)
    rule(main, r"\$\{renderAbout\(\)\}`", "${amerClean()}\n      ${renderAbout()}`", count=1)
    rule(main, r'<span data-no-i18n>Tequila v(\$\{esc\(boot\?\.appVersion \|\| packageVersion\)\})</span>', lambda m:
         f'<span data-no-i18n>Amer Tequila v{m[1]}</span> <button type="button" class="link-btn" data-action="open-link" data-link="amer">GitHub</button>', needed=False)
    rule(main, r"\['Tequila', 'recompdev", "['Tequila engine', 'recompdev", needed=False)
    rule(main, r"(\nconst CREDITS: \[string, string\]\[\] = \[)", lambda m: f"{m[1]}\n  ['Launcher look and add-ons', 'Amer (ZuanCrisp)'],", needed=False)
    rule(main, r'(<div class="about-credits">\$\{credits\}</div>)', lambda m: m[1] + '\n        <p class="about-credit">The game runs on Tequila, unchanged. If you like it, support its makers:\n'
         '          <button type="button" class="link-btn" data-action="open-link" data-link="tequila" data-no-i18n>Tequila on GitHub</button> ·\n'
         '          <button type="button" class="link-btn" data-action="open-link" data-link="bmc">Buy me a coffee</button></p>', needed=False)
    rule(main, r"Default: Sunset\.", "Default: Amer Blue.", needed=False)

    mods = src / "mods/mods.ts"
    rule(mods, r"\nimport strings from '\./strings\.json'", "\nimport { amerAddons } from '../amer'\nimport strings from './strings.json'", count=1)
    rule(mods, r"\$\{renderCallouts\(\)\}\$\{renderPreview\(\)\}<div class=\"v-list\">",
         "${renderCallouts()}${renderPreview()}${section === 'Installed' ? amerAddons() : ''}<div class=\"v-list\">", count=1)

    # The one place all texts go through, after the translation.
    i18n = src / "i18n.ts"
    rule(i18n, r"\ntype Locale = ", "\nimport { amerName } from './amer-name'\n\ntype Locale = ", count=1)
    rule(i18n, r"\btranslateString\(state\.source\)", "amerName(translateString(state.source), state.source)", count=2)


def runtimes(launcher):
    """The uninstaller has to know every folder that the launcher downloads a runtime into (amer/home.rs)."""
    source, home = launcher / RUST / "runtimes.rs", launcher / RUST / "amer/home.rs"
    code = read(source).split("#[cfg(test)]\nmod tests")[0] if source.is_file() else ""
    folders = sorted({name for name in re.findall(r'\bfolder: "([A-Za-z0-9_-]+)[/"]', code)})
    if not folders:
        warn("runtimes.rs names no folder any more: the uninstaller asks about new ones")
    text = read(home).replace("const RUNTIMES: &[&str] = &[];", "const RUNTIMES: &[&str] = &[" + ", ".join(f'"{f}"' for f in folders) + "];")
    write(home, text)


def languages(launcher):
    """Amer's own texts. One that is not translated yet shows in English."""
    texts = json.loads(read(APP / "ui/texts.json"))
    for file in sorted((launcher / "src/locales/tequila").glob("*.ts")):
        text = read(file)
        quoted = lambda value: json.dumps(value, ensure_ascii=False)
        language = "pt-BR" if file.stem == "pt-PT" else file.stem
        lines = "".join(f"  {quoted(key)}: {quoted(words[language])},\n" for key, words in texts.items()
                        if language in words and f"\n  {quoted(key)}: " not in text)
        text, found = re.subn(r"(?m)^export default \{\n", lambda m: m[0] + lines, text, count=1)
        if not found:
            sys.exit(f"error: {file.name}: no 'export default {{'")
        write(file, text.replace("Default: Sunset.\"", "Default: Amer Blue.\""))


def blue(red, green, blue_):
    """Pink, magenta and violet become blue, as light and as strong as they were. Other hues stay."""
    hue, light, strong = colorsys.rgb_to_hls(red / 255, green / 255, blue_ / 255)
    degrees = hue * 360
    if strong < 0.12 or not 234 <= degrees <= 345:
        return red, green, blue_
    turned = 222 - (degrees - 245) * 0.14
    return tuple(round(c * 255) for c in colorsys.hls_to_rgb(turned / 360, light, min(1, strong)))


def colours(launcher):
    target = tuple(int(BLUE[i:i + 2], 16) for i in (1, 3, 5))
    source = tuple(int(PINK[i:i + 2], 16) for i in (1, 3, 5))
    warm = {(0xff, 0xb3, 0x47): (0x6f, 0xd0, 0xff), (0xff, 0xc9, 0x7a): (0xa6, 0xe0, 0xff)}  # the gold end of the pink gradients
    turn = lambda rgb: target if rgb == source else warm.get(rgb) or blue(*rgb)

    def hexadecimal(match):
        return "#%02x%02x%02x" % turn(tuple(int(match[1][i:i + 2], 16) for i in (0, 2, 4)))

    def function(match):
        red, green, blue_ = turn((int(match[2]), int(match[4]), int(match[6])))
        return f"{match[1]}{red}{match[3]}{green}{match[5]}{blue_}"

    def turned(text):
        text = re.sub(r"#([0-9a-fA-F]{6})\b(?![0-9a-fA-F])", hexadecimal, text)
        return re.sub(r"(rgba?\(\s*)(\d+)([ ,]+)(\d+)([ ,]+)(\d+)", function, text)

    for file in sorted((launcher / "src").rglob("*.css")):
        if file.name != "amer.css":
            write(file, turned(read(file)))
    palette = launcher / "src/palette.ts"
    preset = r"id: 'sunset',(?:(?!\bid: ')[\s\S])*?tokens: \{[^}]*\}"
    rule(palette, preset, lambda m: turned(m[0]), count=1)
    rule(palette, r"(id: 'sunset',[\s\S]*?name: ')[^']*(',\s*tagline: ')[^']*'", lambda m: f"{m[1]}Amer Blue{m[2]}Night blue glass & a clear blue light'", needed=False)
    if BLUE not in read(palette) or PINK in "".join(read(f) for f in (launcher / "src").rglob("*.css")):
        sys.exit("error: the theme is not blue: did Tequila rename 'sunset' or change its pink?")


def take_turns(text: str) -> str:
    """Tequila's tests that change mods take turns, because a second change at the same time is refused. Some that hold
    the same lock do not, and then another test fails now and then."""
    tests = re.split(r"(?=^    #\[test\]\n)", text, flags=re.M)
    for i, test in enumerate(tests[1:], 1):
        if re.search(r"\b(?:prepare|session)\(", test) and "turn()" not in test:
            tests[i] = re.sub(r"^(    fn [^\n]*\{\n)", r"\1        let _turn = crate::mods::tests::turn();\n", test, count=1, flags=re.M)
    return "".join(tests)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--version", required=True)
    args = parser.parse_args()
    launcher = args.source / "launcher"
    if (launcher / RUST / "amer").exists():
        sys.exit("error: this source is prepared already. Start from a clean checkout")
    version = args.version.lstrip("v")
    if json.loads(read(launcher / "package.json"))["version"] != version:
        sys.exit(f"error: the source is not {args.version}")
    updater(launcher)
    rust(launcher)
    runtimes(launcher)
    page(launcher)
    languages(launcher)
    colours(launcher)
    print(f"Amer Tequila v{version}: {launcher}")


if __name__ == "__main__":
    main()
