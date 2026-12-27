#!/usr/bin/env python3
"""Packs Amer LARP: larp-more-better's official files, Amer's launcher in place of its launcher, and the add-ons.

  package.py --work <folder from releases.py fetch> --launcher <amer-larp.exe> --build N --out <folder>
  package.py --check rpc|kerosene|truekeys <zip>     would this add-on release fit? For update-pins.sh.

Every official file goes in byte for byte. Left out are larp-launcher.exe and recomplauncher.json, with which another
program would put larp-more-better's launcher back; bin/SHA256SUMS.txt lists what is really in the package.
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
SAFE = re.compile(r"[A-Za-z0-9_.() -]+")
NEEDED = {
    "rpc": {"gta6_rpc.exe", "config.json", "LICENSE"},
    "kerosene": {"mods/Kerosene.asi", "mods/ViceHook.dll", "licenses/Kerosene-LICENSE.txt"},
    "truekeys": {"truekeys.exe", "truekeys.dll", "LICENSE.txt"},
}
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


def main():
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
    own = {p.relative_to(official).as_posix(): sha(p) for p in official.rglob("*") if p.is_file()}
    if "larp-launcher.exe" not in own or "bin/larp.exe" not in own:
        sys.exit("error: the official package has another layout: no larp-launcher.exe or bin/larp.exe")

    (stage / "larp-launcher.exe").unlink()
    (stage / "recomplauncher.json").unlink(missing_ok=True)
    shutil.copy2(args.launcher, stage / LAUNCHER)
    # A start script that names the old launcher would find nothing.
    named = [n for n in own if n.lower().endswith((".cmd", ".bat", ".ps1")) and "larp-launcher.exe" in (official / n).read_text("utf-8", "replace")]
    for name in named:
        path = stage / name
        path.write_bytes(path.read_bytes().replace(b"larp-launcher.exe", LAUNCHER.encode()))
    (stage / "README.txt").rename(stage / "README-larp-more-better.txt") if (stage / "README.txt").is_file() else None
    shutil.copy2(ROOT / "README.md", stage / "README.md")
    shutil.copy2(ROOT / "LICENSE", stage / "LICENSE")
    for name, place in PLACE.items():
        print(f"{name}: {add(name, args.work / 'dl' / f'{name}.zip', stage / place)} files in {place}/")
    pin = ROOT / "addons/vi-emotes/pin.json"
    if set(json.loads(pin.read_text())) < {"repo", "version", "asset", "sha256", "size"}:
        sys.exit("error: addons/vi-emotes/pin.json is incomplete")
    (stage / "addons/vi-emotes").mkdir(parents=True)
    shutil.copy2(pin, stage / "addons/vi-emotes/pin.json")

    sums = stage / "bin/SHA256SUMS.txt"
    files = sorted(p for p in stage.rglob("*") if p.is_file() and p != sums)
    sums.write_text("".join(f"{sha(p)}  {p.relative_to(stage).as_posix()}\n" for p in files), encoding="utf-8", newline="\n")
    # What was official still is.
    changed = {*named, "bin/SHA256SUMS.txt", "larp-launcher.exe", "recomplauncher.json", "README.txt"}
    for name, digest in own.items():
        if name not in changed and sha(stage / name) != digest:
            sys.exit(f"error: {name} is not larp-more-better's own file any more")

    args.out.mkdir(parents=True, exist_ok=True)
    target, names = args.out / ZIP, []
    with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED, compresslevel=6) as zipped:
        for path in [*files, sums]:
            name = path.relative_to(stage).as_posix()
            if any(not SAFE.fullmatch(p) for p in name.split("/")):
                sys.exit(f"error: unexpected package name {name}")
            zipped.write(path, name)
            names.append(name)
    # The uninstaller removes exactly what the installer put there, then the folders this leaves empty.
    windows = lambda name: '"$INSTDIR\\' + name.replace("/", "\\") + '"'
    folders = {"/".join(n.split("/")[:i]) for n in names for i in range(1, n.count("/") + 1)}
    lines = [f"Delete {windows(n)}" for n in sorted(names)] + [f"RMDir {windows(f)}" for f in sorted(folders, key=lambda f: (-f.count("/"), f))]
    (args.out / "uninstall-files.nsh").write_text("\n".join(lines) + "\n", encoding="ascii")

    info = json.loads((args.work / "dl/release.json").read_text(encoding="utf-8"))
    (args.out / "title.txt").write_text(f"Amer LARP {info['tag']}", encoding="utf-8")
    (args.out / "notes.md").write_text(notes(info, args.build), encoding="utf-8", newline="\n")
    print(f"{ZIP}: {len(names)} files, {target.stat().st_size / 1e6:.1f} MB")


def notes(info, build):
    """Amer's few lines, then larp-more-better's own notes as they are, with its download advice left to it."""
    tag, page = info["tag"], f"https://git.gtahub.st/larp-more-better/larp-more-better/releases/tag/{info['tag']}"
    body = info["notes"].strip()
    if len(body) > 90_000:
        body = body[:90_000].rsplit("\n", 1)[0] + f"\n\n[Read the rest]({page})"
    return f"""**Amer LARP {tag}**: [larp-more-better {tag}]({page}) with Amer's launcher. The runner, `larp.exe`, is larp-more-better's official file.

| Download | |
| --- | --- |
| **Amer-LARP-Setup.exe** | Installs for your Windows user, no administrator needed |
| **Amer-LARP-win64.zip** | Unpack anywhere and start `{LAUNCHER}` |

Already have Amer LARP? Use **Check for updates** in the launcher. Saves from Amer on VODKA, larp or larp-more-better: open **Saves**; they are found there or with **Pick folder**.

---

## What's new in larp-more-better {tag}

The file names and steps below are about larp-more-better's own downloads.

{body}

<!-- amer-build: {build} -->
"""


if __name__ == "__main__":
    main()
