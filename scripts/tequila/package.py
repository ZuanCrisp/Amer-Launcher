#!/usr/bin/env python3
"""Packs Amer Tequila: Tequila's official files, Amer's launcher in place of its launcher, and the add-ons.

  package.py --work <folder from releases.py fetch> --launcher <tequila-launcher.exe> --build N --out <folder>
  package.py --check kerosene|truekeys <zip>             would this add-on release fit? For update-pins.sh.
  package.py --compare <official folder> <our folder>    is every official file still the same? For verify-release.sh.

Every official file goes in byte for byte, tequila.exe and native/ included. Only tequila-launcher.exe is left out.
The add-ons are the official releases, unpacked as they are, in trainer/. Nothing of them runs before it is turned on.
"""
import argparse
import hashlib
import json
import re
import shutil
import sys
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LAUNCHER = "Amer-Tequila.exe"
ZIP = "Amer-Tequila-win64.zip"
ITS_LAUNCHER = "tequila-launcher.exe"
SAFE = re.compile(r"[A-Za-z0-9_.() -]+")
NEEDED = {
    "kerosene": {"bin/xinput1_4.dll", "mods/ViceHook.dll", "mods/Kerosene.asi", "licenses/Kerosene-LICENSE.txt"},
    "truekeys": {"truekeys.exe", "truekeys.dll", "LICENSE.txt", "THIRD-PARTY.txt"},
}
EMOTES = "trainer/vi-emotes/pin.json"


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def add(name, archive, to):
    """Unpacks an add-on's official ZIP, without its top folder when it has one."""
    with zipfile.ZipFile(archive) as zipped:
        names = [n for n in zipped.namelist() if not n.endswith("/")]
        tops = {n.split("/", 1)[0] for n in names}
        cut = 1 if len(tops) == 1 and all("/" in n for n in names) else 0
        files = {n.split("/", cut)[-1]: n for n in names}
        for rel in files:
            if any(not SAFE.fullmatch(p) or (p.startswith(".")) or p.endswith((".", " ")) for p in rel.split("/")):
                sys.exit(f"unexpected file in {name}: {rel}")
        if missing := NEEDED[name] - set(files):
            sys.exit(f"{name} is missing {sorted(missing)}")
        for rel, entry in files.items():
            out = to / rel
            out.parent.mkdir(parents=True, exist_ok=True)
            out.write_bytes(zipped.read(entry))
    return len(files)


def changed(official, ours):
    """The official files that are missing or different in our package, and how many there are."""
    names = {p.relative_to(official).as_posix() for p in official.rglob("*") if p.is_file()} - {ITS_LAUNCHER}
    place = lambda n: ours / ("README-Tequila.md" if n == "README.md" else n)
    return sorted(n for n in names if not place(n).is_file() or sha(official / n) != sha(place(n))), len(names)


def notes(info, build):
    """Amer's few lines, then Tequila's own as they are."""
    tag, page = info["tag"], f"https://github.com/recompdev/tequila/releases/tag/{info['tag']}"
    body = info["notes"].strip()
    if len(body) > 90_000:
        body = body[:90_000].rsplit("\n", 1)[0] + f"\n\n[Read the rest]({page})"
    return f"""**Amer [Tequila] {tag}**: [Tequila {tag}]({page}) by recompdev and its contributors, with Amer's launcher in blue. Everything that runs the game is Tequila's official file, unchanged.

| Download | |
| --- | --- |
| **Amer-Tequila-Setup.exe** | Installs for your Windows user, no administrator needed |
| **Amer-Tequila-win64.zip** | Unpack into a folder of its own, not the game's, and start `{LAUNCHER}` |

Tequila is made for NVIDIA RTX cards and needs your own copy of the game. Already have Amer Tequila? Click the version at the top right of the launcher. Settings and saves of Tequila are used as they are; saves from Amer (VODKA) come over with **PC Setup → Import from VK**.

Kerosene, TrueKeys and VI Emotes are on the **Mods** page, off until you turn them on. VISE is Tequila's own.

---

## What's new in Tequila {tag}

{body}

<!-- amer-build: {build} -->
"""


def main():
    if sys.argv[1:2] == ["--compare"]:
        bad, count = changed(Path(sys.argv[2]), Path(sys.argv[3]))
        sys.exit(f"not Tequila's own: {bad[:5]}" if bad or not count else None)
    if sys.argv[1:2] == ["--check"]:
        with tempfile.TemporaryDirectory() as folder:
            print(f"{add(sys.argv[2], Path(sys.argv[3]), Path(folder))} files")
        return
    parser = argparse.ArgumentParser()
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--launcher", type=Path, required=True)
    parser.add_argument("--build", default="0")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    official, stage = args.work / "official", args.work / "stage"
    info = json.loads((args.work / "dl/release.json").read_text(encoding="utf-8"))
    if missing := [n for n in ("tequila.exe", ITS_LAUNCHER, "native/tequila_native.dll", "README.md") if not (official / n).is_file()]:
        sys.exit(f"error: the official package has another layout: no {', '.join(missing)}")
    # The launcher compares this with the one in tequila.exe.
    launcher = args.launcher.read_bytes()
    if info["build_id"].encode() not in launcher:
        sys.exit(f"error: the launcher was not built for {info['build_id']}: TEQUILA_BUILD_ID is wrong")
    shutil.rmtree(stage, ignore_errors=True)
    shutil.copytree(official, stage)
    (stage / ITS_LAUNCHER).unlink()
    (stage / LAUNCHER).write_bytes(launcher)
    (stage / "README.md").rename(stage / "README-Tequila.md")
    shutil.copy2(ROOT / "README.md", stage / "README.md")
    for name in NEEDED:
        print(f"{name}: {add(name, args.work / 'dl' / f'{name}.zip', stage / 'trainer' / name)} files in trainer/{name}/")
    pin = ROOT / "addons/vi-emotes/pin.json"
    if not {"repo", "version", "asset", "sha256", "size"} <= set(json.loads(pin.read_text())):
        sys.exit("error: addons/vi-emotes/pin.json is incomplete")
    (stage / EMOTES).parent.mkdir(parents=True)
    shutil.copy2(pin, stage / EMOTES)
    if bad := changed(official, stage)[0]:
        sys.exit(f"error: not Tequila's own files any more: {bad[:5]}")

    args.out.mkdir(parents=True, exist_ok=True)
    target, names = args.out / ZIP, []
    with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED, compresslevel=6) as zipped:
        for path in sorted(p for p in stage.rglob("*") if p.is_file()):
            name = path.relative_to(stage).as_posix()
            if any(not SAFE.fullmatch(p) for p in name.split("/")):
                sys.exit(f"error: unexpected package name {name}")
            zipped.write(path, name)
            names.append(name)
    # The uninstaller removes exactly what the installer put there, then the folders this leaves empty.
    windows = lambda name: '"$INSTDIR\\' + name.replace("/", "\\") + '"'
    folders = {"/".join(n.split("/")[:i]) for n in names for i in range(1, n.count("/") + 1)}
    # (The launcher goes last of all: it does the rest of the work.)
    lines = [f"Delete {windows(n)}" for n in names if n != LAUNCHER] + [f"RMDir {windows(f)}" for f in sorted(folders, key=lambda f: (-f.count("/"), f))]
    (args.out / "uninstall-files.nsh").write_text("\n".join(lines) + "\n", encoding="ascii")
    (args.out / "title.txt").write_text(f"Amer [Tequila] {info['tag']}", encoding="utf-8")
    (args.out / "notes.md").write_text(notes(info, args.build), encoding="utf-8", newline="\n")
    size = target.stat().st_size
    if size > 256 << 20:  # MAX_RELEASE_ZIP in Tequila's updater.rs
        sys.exit("error: the package is larger than the launcher's Update takes")
    print(f"{ZIP}: {len(names)} files, {size / 1e6:.1f} MB")


if __name__ == "__main__":
    main()
