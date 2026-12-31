#!/usr/bin/env python3
"""Packs Amer LARP: larp-more-better's official files, Amer's launcher in place of its launcher, and the add-ons.

  package.py --work <folder from releases.py fetch> --launcher <amer-larp.exe> --build N --out <folder>
  package.py --check rpc|kerosene|truekeys <zip>     would this add-on release fit? For update-pins.sh.
  package.py --compare <official folder> <our folder>     is every official file still the same? For verify-release.sh.

Every official file goes in byte for byte. Left out are larp-launcher.exe and recomplauncher.json, with which another
program would put larp-more-better's launcher back. release-manifest.json lists what is really in the package: the
launcher copies by that list when it moves an installation, and Update compares with it.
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
LAUNCHER = "Amer-LARP.exe"
ZIP = "Amer-LARP-win64.zip"
MANIFEST = "release-manifest.json"
SAFE = re.compile(r"[A-Za-z0-9_.() -]+")
NEEDED = {
    "rpc": {"gta6_rpc.exe", "config.json", "LICENSE"},
    "kerosene": {"mods/Kerosene.asi", "mods/ViceHook.dll", "licenses/Kerosene-LICENSE.txt"},
    "truekeys": {"truekeys.exe", "truekeys.dll", "LICENSE.txt"},
}
# Of the official files, what is left out or written anew here.
OWN = {"larp-launcher.exe", "recomplauncher.json", "README.txt", MANIFEST, "bin/SHA256SUMS.txt"}
PLACE = {"rpc": "rpc", "kerosene": "addons/kerosene", "truekeys": "addons/truekeys"}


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
            if any(not SAFE.fullmatch(p) or p.startswith(".") or p.endswith((".", " ")) for p in rel.split("/")):
                sys.exit(f"unexpected file in {name}: {rel}")
        if missing := NEEDED[name] - set(files):
            sys.exit(f"{name} is missing {sorted(missing)}")
        for rel, entry in files.items():
            out = to / rel
            out.parent.mkdir(parents=True, exist_ok=True)
            out.write_bytes(zipped.read(entry))
    return len(files)


def starters(official):
    """Start scripts that name the old launcher, which would find nothing."""
    return {p.relative_to(official).as_posix() for p in official.rglob("*") if p.suffix.lower() in {".cmd", ".bat", ".ps1"} and "larp-launcher.exe" in p.read_text("utf-8", "replace")}


def changed(official, ours):
    names = {p.relative_to(official).as_posix() for p in official.rglob("*") if p.is_file()} - OWN - starters(official)
    return sorted(n for n in names if not (ours / n).is_file() or sha(official / n) != sha(ours / n)), len(names)


def main():
    if sys.argv[1:2] == ["--compare"]:
        bad, count = changed(Path(sys.argv[2]), Path(sys.argv[3]))
        sys.exit(f"not larp-more-better's own: {bad[:5]}" if bad or not count else None)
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
    shutil.rmtree(stage, ignore_errors=True)
    shutil.copytree(official, stage)
    if missing := [n for n in ("larp-launcher.exe", MANIFEST, "tools/larp-convert.exe") if not (official / n).is_file()]:
        sys.exit(f"error: the official package has another layout: no {', '.join(missing)}")

    (stage / "larp-launcher.exe").unlink()
    (stage / "recomplauncher.json").unlink(missing_ok=True)
    shutil.copy2(args.launcher, stage / LAUNCHER)
    for name in starters(official):
        path = stage / name
        path.write_bytes(path.read_bytes().replace(b"larp-launcher.exe", LAUNCHER.encode()))
    (stage / "README.txt").rename(stage / "README-larp-more-better.txt") if (stage / "README.txt").is_file() else None
    shutil.copy2(ROOT / "README.md", stage / "README.md")
    for name, place in PLACE.items():
        print(f"{name}: {add(name, args.work / 'dl' / f'{name}.zip', stage / place)} files in {place}/")
    pin = ROOT / "addons/vi-emotes/pin.json"
    if set(json.loads(pin.read_text())) < {"repo", "version", "asset", "sha256", "size"}:
        sys.exit("error: addons/vi-emotes/pin.json is incomplete")
    (stage / "addons/vi-emotes").mkdir(parents=True)
    shutil.copy2(pin, stage / "addons/vi-emotes/pin.json")

    manifest = stage / MANIFEST
    files = sorted(p for p in stage.rglob("*") if p.is_file() and p != manifest)
    data = json.loads(manifest.read_text(encoding="utf-8-sig"))
    data["files"] = {p.relative_to(stage).as_posix(): {"sha256": sha(p), "size": p.stat().st_size} for p in files}
    manifest.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8", newline="\n")
    # What was official still is.
    if bad := changed(official, stage)[0]:
        sys.exit(f"error: not larp-more-better's own files any more: {bad[:5]}")

    args.out.mkdir(parents=True, exist_ok=True)
    target, names = args.out / ZIP, []
    with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED, compresslevel=6) as zipped:
        for path in [*files, manifest]:
            name = path.relative_to(stage).as_posix()
            if any(not SAFE.fullmatch(p) for p in name.split("/")):
                sys.exit(f"error: unexpected package name {name}")
            zipped.write(path, name)
            names.append(name)
    # The uninstaller removes exactly what the installer put there, then the folders this leaves empty.
    windows = lambda name: '"$INSTDIR\\' + name.replace("/", "\\") + '"'
    folders = {"/".join(n.split("/")[:i]) for n in names for i in range(1, n.count("/") + 1)}
    # (The launcher goes last of all: it does the rest of the work.)
    lines = [f"Delete {windows(n)}" for n in sorted(names) if n != "Amer-LARP.exe"] + [f"RMDir {windows(f)}" for f in sorted(folders, key=lambda f: (-f.count("/"), f))]
    (args.out / "uninstall-files.nsh").write_text("\n".join(lines) + "\n", encoding="ascii")

    info = json.loads((args.work / "dl/release.json").read_text(encoding="utf-8"))
    (args.out / "title.txt").write_text(f"Amer [Larp] {info['tag']}", encoding="utf-8")
    (args.out / "notes.md").write_text(notes(info, args.build), encoding="utf-8", newline="\n")
    print(f"{ZIP}: {len(names)} files, {target.stat().st_size / 1e6:.1f} MB")


def notes(info, build):
    """Amer's few lines, then larp-more-better's own notes as they are, with its download advice left to it."""
    tag, page = info["tag"], f"{info['host']}/larp-more-better/larp-more-better/releases/tag/{info['tag']}"
    body = info["notes"].strip()
    if len(body) > 90_000:
        body = body[:90_000].rsplit("\n", 1)[0] + f"\n\n[Read the rest]({page})"
    return f"""**Amer [Larp] {tag}**: [larp-more-better {tag}]({page}) with Amer's launcher. Everything that makes and runs the game is larp-more-better's official file.

| Download | |
| --- | --- |
| **Amer-LARP-Setup.exe** | Installs for your Windows user, no administrator needed |
| **Amer-LARP-win64.zip** | Unpack anywhere and start `{LAUNCHER}` |

**The first start takes a while.** From v0.9 on, larp-more-better makes the game's files on your PC, from the title files you own. Put Amer LARP on a drive with about 65 GB free, then follow **Native Setup** in the launcher. You can pause it.

Already have Amer LARP? Use **Check for updates** in the launcher. Saves from Amer on VODKA, larp or larp-more-better: open **Saves**; they are found there or with **Pick folder**.

---

## What's new in larp-more-better {tag}

The file names and steps below are about larp-more-better's own downloads.

{body}

<!-- amer-build: {build} -->
"""


if __name__ == "__main__":
    main()
