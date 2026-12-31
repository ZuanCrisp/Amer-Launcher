"""Give a patched Vodka Continued checkout Amer's names, links and texts: python brand.py <checkout>

Everything here is a plain replacement, done by rule at build time instead of by patches/*.patch, because
VODKA keeps changing the lines around it: a rule still fits where a patch no longer applies.
It runs after the patch. Running it again changes nothing, so it also fits older patches, which have
these changes in them.

The identifier stays VODKA's ("app.skuza.vodka") on purpose: it names the launcher's
data folder (%APPDATA%\\app.skuza.vodka: launcher-config.json, data\\ with the saves and
settings.ini, cache\\ with the shader cache, logs\\), so Amer uses the same saves,
settings and shader cache as VODKA, and Kerosene finds the game folder there.
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

RUST = "src-tauri/src"

# File names, in every source file. The launcher itself and its updater depend on them.
# config.rs keeps the launchers' names: it refuses them as a core.
NAMES = [  # also as written inside a regular expression: vodka-continued-win64\.zip
    (r"(?<![\w-])vodka-continued-launcher(?=\\?\.exe)", "Amer"),
    (r"(?<![\w-])vodka-continued-win64(?=\\?\.zip)", "amer-win64"),
    (r"(?<![\w-])vodka-continued-linux-x86_64(?=\\?\.tar)", "amer-linux-x86_64"),
    # Their game program goes into the package under VODKA's name (prepare.py): launchers of Amer v0.9.2 take
    # no other one from an update, and a player's driver settings and firewall rules are for that name.
    (r"(?<![\w-])vodka-continued(?=\\?\.exe)", "vodka"),
    (r"(?<![\w-])vodka-continued(?=\+)", "vodka"),  # in a report: vodka+10cee5b
    # One product word in keys, translations and messages. src/i18n.ts shows it as Amer.
    (r"(?<![A-Za-z])Vodka Continued(?![A-Za-z])", "VODKA"),  # no \b: letters of other scripts can follow
    # The project's page, and where a report goes: Amer's are on GitHub.
    (r"(?<![A-Za-z])GTA Hub(?![A-Za-z])", "GitHub"),
]
CORE = NAMES[3:6]

# (file, pattern, replacement, needed). A needed one that fits nowhere stops the build: without it Update
# would break, or a player's bug report would go to VODKA. The others are only words: they give a warning.
RULES = [
    ("src-tauri/tauri.conf.json", r'"productName":\s*"Vodka Continued"', '"productName": "Amer Launcher"', True),
    ("src-tauri/tauri.conf.json", r'"title":\s*"Vodka Continued"', '"title": "Amer Launcher"', True),
    (f"{RUST}/main.rs", r'\("releases", "https://[^"]+"\)', '("releases", "https://github.com/ZuanCrisp/Amer-Launcher/releases")', True),
    (f"{RUST}/main.rs", r'\("project", "https://[^"]+"\)', '("project", "https://github.com/ZuanCrisp/Amer-Launcher")', False),
    # vodka.exe is the program's present name here, not an earlier one to move away from.
    (f"{RUST}/config.rs", r'\["larp\.exe", "vodka\.exe"(?:, "VODKA\.EXE")?\]', '["larp.exe"]', True),
    (f"{RUST}/config.rs", r'\["missing\.exe", "larp\.exe", "vodka\.exe"\]', '["missing.exe", "larp.exe"]', False),
    ("src/pages/benchmark.ts", r"· VODKA \$\{esc\(run", "· Amer ${esc(run", False),
    ("src/pages/benchmark/report.ts", r"text\('VODKA'", "text('Amer'", False),
    ("src/pages/benchmark/report.ts", r"`VODKA \$\{run", "`Amer ${run", False),
    (f"{RUST}/diagnostics.rs", r'"https://[^"?]+/issues/new\?', '"https://github.com/ZuanCrisp/Amer-Launcher/issues/new?', True),
    (f"{RUST}/diagnostics/tests.rs", r'"/[\w-]+/vodka-continued/issues/new"', '"/ZuanCrisp/Amer-Launcher/issues/new"', False),
    (f"{RUST}/diagnostics/tests.rs", r'(?<=Some\()"git\.gtahub\.st"', '"github.com"', False),
    (f"{RUST}/platform/windows/checks.rs", r'"Vodka-Continued\.exe"', '"Vodka.exe"', False),
    (f"{RUST}/instance/startup.rs", r"\bVODKA\b", "Amer", False),
    (f"{RUST}/platform/linux/desktop.rs", r"Open vodka-continued-launcher from", "Open amer-launcher from", False),
    (f"{RUST}/platform/windows/desktop.rs", r'"VODKA could not open', '"Amer Launcher could not open', False),
    (f"{RUST}/platform/windows/desktop.rs", r'"VODKA Launcher"', '"Amer Launcher"', False),
    (f"{RUST}/platform/windows/shortcut.rs", r'"VODKA\.lnk"', '"Amer.lnk"', False),
    (f"{RUST}/platform/windows/shortcut.rs", r'"VODKA \(quick play\)\.lnk"', '"Amer (quick play).lnk"', False),
    (f"{RUST}/platform/windows/shortcut.rs", r'"Play VODKA"', '"Play Amer"', False),
]


# Amer's default theme, black and maroon, in place of VODKA's `ember` (black and orange).
# The overlays get the same colours from EMBER in the patch's src-tauri/src/amer/mod.rs.
THEME = {
    "bg": "#0b0708",
    "bg-elevated": "#140c0e",
    "surface": "#1d1114",
    "surface-hover": "#28171b",
    "border": "#2e1b20",
    "border-strong": "#4a2a32",
    "fg": "#f7efed",
    "fg-muted": "#b5a0a1",
    "fg-subtle": "#7d6668",
    "accent": "#b91c3f",
    "accent-fg": "#fff4f2",
    "ok": "#4ade80",
    "warn": "#fbbf24",
    "danger": "#ff8a5c",
}
TAGLINE = "Black & deep maroon"
# The evening sky behind the header and on Play, in the same colours.
SKY = {
    "glow": "#d4284f",
    "sky-top": "#14070a",
    "sky-mid": "#4d0f20",
    "sky-low": "#a31c3b",
    "sky-end": "#e0563f",
    "sun": "#ff9a78",
    "cloud": "#7d1a33",
    "town": "#2b0c15",
    "lit": "#ffb38a",
    "sea": "#3f0d1b",
    "night": "#0b0708",
    "nearer": "#160a0e",
    "day": "#fff4f2",
}

# The wine glass (brand/wine_glyph.py), in VODKA's own logo box, for the preview on the Graphics page.
GLASS = (
    "M636 634Q649 799 758 804L764 844Q760 854 714 877L861 856Q811 847 804 838L798 798Q902 764 869 601"
    "L849 603L855 659Q816 683 787 630L768 558Q815 604 780 613Q744 614 768 558L787 630Q772 699 729 695"
    "Q688 693 668 716L655 631Z"
)
HEX = "#[0-9a-fA-F]{6}"

# The badge beside the name in the header. It has the look of Amer LARP's, in this theme's colours.
EDITION = "VODKA"
EDITION_STYLE = """/* Amer: the edition, beside the name. */
.brand .edition {
  margin-inline-start: -3px;
  padding: 4px 7px 3px;
  border-radius: 5px;
  background: color-mix(in srgb, var(--accent) 34%, var(--night));
  box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 80%, transparent);
  color: var(--day);
  font: 800 10.5px/1 var(--font-sans);
  letter-spacing: 0.07em;
  white-space: nowrap;
}
.top.icon-links .brand .edition {
  display: none;
}
"""


def warn(text: str) -> None:
    print(f"::warning::{text}")


def names(launcher: Path) -> None:
    seen = ""
    for folder, kinds in ((RUST, {".rs"}), ("src", {".ts"}), ("tests", {".mjs"})):
        for path in sorted((launcher / folder).rglob("*")):
            if path.suffix not in kinds:
                continue
            text = new = path.read_bytes().decode("utf-8")
            for pattern, name in CORE if path == launcher / RUST / "config.rs" else NAMES:
                new = re.sub(pattern, name, new)
            if new != text:
                path.write_bytes(new.encode("utf-8"))
            if folder == RUST and "updater" in path.as_posix():
                seen += new
    for name in ("Amer.exe", "amer-win64.zip"):
        if name not in seen:
            sys.exit(f"the updater does not know {name}: did VODKA rename its own file?")


    # The launcher's tests compare its texts with the runner's own descriptions.
    described = launcher.parent / "crates/larp-game/src/settings.rs"
    text = described.read_bytes().decode("utf-8")
    for pattern, name in CORE:
        text = re.sub(pattern, name, text)
    described.write_bytes(text.encode("utf-8"))
    # The scripts that start the game on Linux, as package_linux.py packs them. The launcher's tests run them.
    for path in (launcher.parent / "linux").glob("*.sh"):
        path.write_bytes(path.read_bytes().replace(b"vodka-continued.exe", b"vodka.exe"))


def rules(launcher: Path) -> None:
    for file, pattern, new, needed in RULES:
        path = launcher / file
        text = path.read_bytes().decode("utf-8") if path.is_file() else ""
        changed, count = re.subn(pattern, lambda _: new, text)
        if count:
            path.write_bytes(changed.encode("utf-8"))
        elif new not in text:
            if needed:
                sys.exit(f"{path}: nothing matches {pattern}")
            warn(f"{file}: nothing matches {pattern}; VODKA's text stays there")


def swap(path: Path, pattern: str, new, needed: bool = False) -> None:
    """Replaces every match in one file; `new` gets the match and may give it back as it was."""
    text = path.read_bytes().decode("utf-8") if path.is_file() else ""
    pattern = re.compile(pattern)
    changed, count = pattern.subn(new, text)
    if count:
        path.write_bytes(changed.encode("utf-8"))
    elif needed:
        sys.exit(f"{path}: nothing matches {pattern.pattern}")
    else:
        warn(f"{path.name}: nothing matches {pattern.pattern}; VODKA's look stays there")


def logo(launcher: Path) -> None:
    # The header, the start screen and the window all show this one file.
    icon = launcher / "public/brand/icon.svg"
    if not icon.is_file():
        sys.exit(f"{icon} is gone: where is the logo now?")
    icon.write_bytes((Path(__file__).parent / "brand/icon.svg").read_bytes())
    swap(launcher / "index.html", r"(<title>)(?:Vodka Continued|Amer Launcher)<", r"\1Amer Launcher<")
    swap(launcher / "index.html", r'(class="boot-splash-word"[^>]*>)(?:Vodka Continued|AMER)<', r"\1AMER<", needed=True)
    # The name, and which Amer this is beside it: the maintainer's two editions are told apart by it (the other says LARP).
    swap(launcher / "src/shell.ts", r'(class="brand-mark"[^>]*><b[^>]*>)(?:VODKA|AMER)</b>(?:<span class="edition"[^>]*>[^<]*</span>)?',
         rf'\1AMER</b><span class="edition" translate="no" data-tauri-drag-region>{EDITION}</span>', needed=True)
    style = launcher / "src/redesign.css"
    text = style.read_bytes().decode("utf-8")
    if EDITION_STYLE not in text:
        style.write_bytes((text.rstrip() + "\n\n" + EDITION_STYLE).encode("utf-8"))
    swap(launcher / "src/pages/settings/graphics-top.ts", r"(const letter = ')[^']*'", rf"\1{GLASS}'")


def theme(launcher: Path) -> None:
    def colours(name_pattern: str):
        """Sets the colour in group 3 when group 2 names a token of ours. A token VODKA adds keeps its own."""
        return re.compile(name_pattern), lambda m: m[1] + THEME.get(m[2], m[3]) + m[4]

    def block(pattern: str, inner) -> object:
        find, new = inner
        return pattern, lambda m: find.sub(new, m[0])

    THEME.update(SKY)
    swap(launcher / "src/theme.css", *block(r':root\[data-theme="ember"\] \{[^}]*\}', colours(rf"(--([\w-]+):\s*)({HEX})(;)")), needed=True)
    # The start screen names its colours itself, for the moment before the theme is there.
    swap(launcher / "public/boot-splash.css", *colours(rf"(var\(--([\w-]+), )({HEX})(\))"))
    for name in SKY:
        del THEME[name]
    ember = r"id: 'ember',(?:(?!\bid: ')[\s\S])*?tokens: \{[^}]*\}"
    swap(launcher / "src/palette.ts", *block(ember, colours(rf"('?([\w-]+)'?:\s*')({HEX})(')")), needed=True)
    swap(launcher / "src/palette.ts", r"(id: 'ember',(?:(?!\bid: ')[\s\S])*?tagline: ')[^']*'", rf"\1{TAGLINE}'")
    # What shows while the theme is still loading, and in an exported report.
    fallback = colours(rf"(var\(--([\w-]+), )({HEX})(\))")
    swap(launcher / "public/boot-splash.css", *fallback)
    swap(launcher / "public/boot-splash.css", rf"(html, body \{{[^}}]*background: ){HEX}", rf"\g<1>{THEME['bg']}")
    swap(launcher / "src/pages/benchmark/report.ts", *colours(rf"(token\('--([\w-]+)', ')({HEX})(')"))
    # The Windows title bar: COLORREF, 0x00BBGGRR.
    r, g, b = (THEME["bg"][i:i + 2] for i in (1, 3, 5))
    swap(launcher / RUST / "window_state.rs", r'("ember" => )0x[0-9a-f_]+', rf"\g<1>0x00{b}_{g}{r}")
    swap(launcher / RUST / "window_state.rs", r'(\("ember", )\[0x..(?:, 0x..){2}\]', rf"\g<1>[0x{r}, 0x{g}, 0x{b}]")
    # The overlays: the list in amer/mod.rs, and what VODKA's own test expects to be sent.
    overlay = launcher / RUST / "amer" / "mod.rs"
    if overlay.is_file():
        sent = dict(re.findall(rf'\("([\w-]+)", "({HEX})"\)', overlay.read_text(encoding="utf-8")))
        if sent != THEME:
            sys.exit(f"{overlay}: EMBER is not THEME in brand.py")
    sent = [f"{name}={THEME[name]}" for name in sorted(THEME)]
    swap(launcher / RUST / "process/tests_contract.rs", r'"ember(?:;(?!accent=#abcdef)[^";]*)*(;accent=#abcdef)?"',
         lambda m: '"' + ";".join(["ember", *(s for s in sent if not (m[1] and s.startswith("accent=")))]) + (m[1] or "") + '"')


def runtimes(launcher: Path) -> None:
    """The uninstaller has to know every folder that the launcher downloads a runtime into (amer/home.rs)."""
    source, home = launcher / RUST / "runtimes.rs", launcher / RUST / "amer/home.rs"
    if not home.is_file():
        return
    code = (lambda p: p.read_bytes().decode('utf-8'))(source).split("#[cfg(test)]\nmod tests")[0] if source.is_file() else ""
    folders = sorted({name for name in re.findall(r'\bfolder: "([A-Za-z0-9_-]+)[/"]', code)})
    if not folders:
        warn("runtimes.rs names no folder any more: the uninstaller asks about new ones")
    text = (lambda p: p.read_bytes().decode('utf-8'))(home).replace("const RUNTIMES: &[&str] = &[];", "const RUNTIMES: &[&str] = &[" + ", ".join(f'"{f}"' for f in folders) + "];")
    home.write_bytes(text.encode("utf-8"))


def locales(launcher: Path) -> None:
    """Adds Amer's own texts to every language file. One that is not translated yet shows in English."""
    texts = json.loads((Path(__file__).parent / "locales.json").read_text(encoding="utf-8"))
    for path in sorted((launcher / "src" / "locales").glob("*.ts")):
        catalog = path.read_bytes().decode("utf-8")
        lines = missing = ""
        for key, words in texts.items():
            quoted = json.dumps(key, ensure_ascii=False)
            if f"\n  {quoted}: " in catalog:
                continue
            missing = missing or ("" if path.stem in words else key)
            lines += f"  {quoted}: {json.dumps(words.get(path.stem, key), ensure_ascii=False)},\n"
        changed, count = re.subn(r"(?m)^export default \{\n", lambda m: m[0] + lines, catalog, count=1)
        if not count:
            sys.exit(f"{path}: no 'export default {{'")
        if missing:
            warn(f"scripts/amer/locales.json has no {path.stem} for some texts, such as {missing!r}: they show in English")
        path.write_bytes(changed.encode("utf-8"))


def main() -> int:
    launcher = Path(sys.argv[1]) / "launcher"
    names(launcher)
    rules(launcher)
    logo(launcher)
    theme(launcher)
    locales(launcher)
    runtimes(launcher)
    print(f"branded {launcher}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
