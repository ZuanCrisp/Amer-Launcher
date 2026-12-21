"""Repackage an official VODKA release folder as arak-bali-win64.zip.

The official shader-replace and support files stay byte-for-byte as published,
and vodka.exe too except the F9 overlay's title and logo data (VODKA -> ARAK, V -> gate,
done by prepare.py with overlay_title.py). Only the launcher is swapped for "Arak Bali.exe" and the
official GTA VI Discord Rich Presence release is added, unchanged, under rpc/,
and the official Kerosene trainer release (larp/Vodka zip), unchanged, under trainer/kerosene/,
and the official TrueKeys Windows release, unchanged, under trainer/truekeys/.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import shutil
import sys
import zipfile
from pathlib import Path

# Files of the official michaelpopi1/GTA-VI-Rich-Presence Windows release (v1.1.0).
LAUNCHER = "Arak Bali.exe"
RPC_FILES = {"gta6_rpc.exe", "config.json", "map_regions.json", "places.json", "radio_tracks.json",
             "vehicles.json", "LICENSE", "README.md", "install.cmd", "uninstall.cmd",
             "scripts/discord_rpc.luau"}
# The Kerosene release goes in whole; the launcher installs these on Play when the toggle is on.
TRAINER_DIR = "trainer/kerosene"
TRAINER_REQUIRED = {"bin/xinput1_4.dll", "mods/ViceHook.dll", "mods/Kerosene.asi", "licenses/Kerosene-LICENSE.txt"}
SAFE_NAME = re.compile(r"[A-Za-z0-9_.-]+")
TRUEKEYS_DIR = "trainer/truekeys"
VISE_DIR = "trainer/vise"
VISE_REQUIRED = {"Install-VISE.cmd", "xinput1_4.dll", "vise_core.dll", "vise-bundle.json", "SHA256SUMS.txt"}
EMOTES_PIN = "trainer/vi-emotes/pin.json"


def add_vise(zip_path: Path, dest: Path) -> int:
    """Unpack the official VISE-Runner-Bundle-<v>-windows-x64.zip (one top folder) byte for byte into dest,
    checked against the bundle's own SHA256SUMS.txt."""
    with zipfile.ZipFile(zip_path) as z:
        names = [n for n in z.namelist() if not n.endswith("/")]
        tops = {n.split("/", 1)[0] for n in names}
        if len(tops) != 1 or any("/" not in n for n in names):
            sys.exit("unexpected VISE bundle layout")
        files = {n.split("/", 1)[1]: n for n in names}
        for rel in files:
            parts = rel.split("/")
            if any(not SAFE_NAME.fullmatch(p) or p.endswith(".") or (p.startswith(".") and p != ".disabled") for p in parts):
                sys.exit(f"unexpected VISE bundle entry: {rel}")
        missing = VISE_REQUIRED - set(files)
        if missing:
            sys.exit(f"VISE bundle is missing {sorted(missing)}")
        sums = {}
        for line in z.read(files["SHA256SUMS.txt"]).decode("utf-8").splitlines():
            if line.strip():
                h, rel = line.split(None, 1)
                sums[rel.strip().lstrip("*")] = h.lower()
        for rel, n in files.items():
            data = z.read(n)
            if rel != "SHA256SUMS.txt" and sums.get(rel) not in (None, hashlib.sha256(data).hexdigest()):
                sys.exit(f"VISE bundle file {rel} does not match its SHA256SUMS.txt")
            out = dest / rel
            out.parent.mkdir(parents=True, exist_ok=True)
            out.write_bytes(data)
        for rel in ("xinput1_4.dll", "vise_core.dll", "Install-VISE.cmd"):
            if rel not in sums:
                sys.exit(f"VISE bundle SHA256SUMS.txt does not list {rel}")
    return len(files)
TRUEKEYS_REQUIRED = {"truekeys.exe", "truekeys.dll", "LICENSE.txt", "THIRD-PARTY.txt"}


def add_truekeys(zip_path: Path, dest: Path) -> int:
    """Unpack the official truekeys-<version>-windows.zip (one top folder) byte for byte into dest."""
    with zipfile.ZipFile(zip_path) as z:
        names = [n for n in z.namelist() if not n.endswith("/")]
        tops = {n.split("/", 1)[0] for n in names}
        if len(tops) != 1 or any(n.count("/") != 1 for n in names):
            sys.exit(f"unexpected TrueKeys release layout: {sorted(names)}")
        files = {n.split("/", 1)[1]: n for n in names}
        if set(files) != TRUEKEYS_REQUIRED:
            sys.exit(f"unexpected TrueKeys release files: {sorted(files)}")
        dest.mkdir(parents=True, exist_ok=True)
        for rel, n in files.items():
            (dest / rel).write_bytes(z.read(n))
    return len(files)


def add_trainer(zip_path: Path, dest: Path) -> int:
    """Unpack the official Kerosene zip byte for byte into dest; returns the file count."""
    with zipfile.ZipFile(zip_path) as z:
        names = [n for n in z.namelist() if not n.endswith("/")]
        for n in names:
            parts = n.split("/")
            if any(not SAFE_NAME.fullmatch(p) or p.startswith(".") or p.endswith(".") for p in parts):
                sys.exit(f"unexpected Kerosene release entry: {n}")
        missing = TRAINER_REQUIRED - set(names)
        if missing:
            sys.exit(f"unexpected Kerosene release layout, missing {sorted(missing)}")
        for n in names:
            out = dest / n
            out.parent.mkdir(parents=True, exist_ok=True)
            out.write_bytes(z.read(n))
    return len(names)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--stage", type=Path, required=True, help="extracted official vodka-win64.zip")
    ap.add_argument("--launcher", type=Path, required=True)
    ap.add_argument("--rpc-zip", type=Path, required=True, help="official gta6-discord-rpc-windows-x64.zip")
    ap.add_argument("--kerosene-zip", type=Path, required=True, help="official Kerosene-<version>-larp.zip")
    ap.add_argument("--truekeys-zip", type=Path, required=True, help="official truekeys-<version>-windows.zip")
    ap.add_argument("--vise-zip", type=Path, required=True, help="official VISE-Runner-Bundle-<version>-windows-x64.zip")
    ap.add_argument("--emotes-pin", type=Path, required=True, help="vi-emotes/pin.json (the launcher downloads VI Emotes)")
    ap.add_argument("--readme", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    a = ap.parse_args()

    stage = a.stage
    if not (stage / "vodka.exe").is_file():
        sys.exit("stage has no vodka.exe")
    old = stage / "vodka-launcher.exe"
    if old.exists():
        old.unlink()
    shutil.copy2(a.launcher, stage / LAUNCHER)

    if (stage / "README.md").exists():
        shutil.move(stage / "README.md", stage / "README-VODKA.md")
    shutil.copy2(a.readme, stage / "README.md")

    # The Rich Presence release goes in unchanged, byte for byte.
    rpc = stage / "rpc"
    with zipfile.ZipFile(a.rpc_zip) as z:
        names = {n for n in z.namelist() if not n.endswith("/")}
        # From v1.1.1 the helper is a PyInstaller folder build: its runtime sits in _internal/.
        internal = {n for n in names if n.startswith("_internal/")}
        if names - internal != RPC_FILES or any(
                n.count("/") != 1 or not SAFE_NAME.fullmatch(n.split("/")[1]) for n in internal):
            sys.exit(f"unexpected Rich Presence release layout: {sorted((names - internal) ^ RPC_FILES)}")
        for n in sorted(names):
            dest = rpc / n
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(z.read(n))

    count = add_trainer(a.kerosene_zip, stage / TRAINER_DIR)
    print(f"Kerosene trainer: {count} files under {TRAINER_DIR}/")
    count = add_truekeys(a.truekeys_zip, stage / TRUEKEYS_DIR)
    print(f"TrueKeys: {count} files under {TRUEKEYS_DIR}/")
    count = add_vise(a.vise_zip, stage / VISE_DIR)
    print(f"VISE: {count} files under {VISE_DIR}/")
    pin = json.loads(a.emotes_pin.read_text())
    if not all(k in pin for k in ("repo", "version", "asset", "sha256", "size")):
        sys.exit("vi-emotes/pin.json is incomplete")
    (stage / EMOTES_PIN).parent.mkdir(parents=True, exist_ok=True)
    (stage / EMOTES_PIN).write_bytes(a.emotes_pin.read_bytes())

    a.out.mkdir(parents=True, exist_ok=True)
    zpath = a.out / "arak-bali-win64.zip"
    files = sorted(p for p in stage.rglob("*") if p.is_file())
    with zipfile.ZipFile(zpath, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for p in files:
            # Forward slashes, relative names: what the launcher's updater accepts.
            z.write(p, p.relative_to(stage).as_posix())

    with zipfile.ZipFile(zpath) as z:
        names = set(z.namelist())
    for required in ["vodka.exe", LAUNCHER, "rpc/gta6_rpc.exe", "rpc/config.json",
                     *(f"{TRAINER_DIR}/{n}" for n in sorted(TRAINER_REQUIRED)),
                     *(f"{TRUEKEYS_DIR}/{n}" for n in sorted(TRUEKEYS_REQUIRED)),
                     *(f"{VISE_DIR}/{n}" for n in sorted(VISE_REQUIRED)), EMOTES_PIN]:
        if required not in names:
            sys.exit(f"zip is missing {required}")
    if "vodka-launcher.exe" in names or any("\\" in n for n in names):
        sys.exit("zip layout is wrong")

    # The installer's uninstaller removes exactly the files this package installs.
    lines = []
    for n in sorted(names):
        if not re.fullmatch(r"[A-Za-z0-9_. /-]+", n) or ".." in n:
            sys.exit(f"unexpected package name: {n}")
        lines.append('Delete "$INSTDIR\\' + n.replace("/", "\\") + '"')
    if "shader-replace/nvidia-od" in {n.rsplit("/", 1)[0] for n in names}:
        lines.append('RMDir "$INSTDIR\\shader-replace\\nvidia-od"')
    if any(n.startswith("rpc/_internal/") for n in names):
        lines.append('RMDir "$INSTDIR\\rpc\\_internal"')
    # The trainer's folders, deepest first, then trainer\ itself (only when empty).
    tdirs = {"/".join(n.split("/")[:i]) for n in names if n.startswith("trainer/") for i in range(1, n.count("/") + 1)}
    for d in sorted(tdirs, key=lambda d: (-d.count("/"), d)):
        lines.append('RMDir "$INSTDIR\\' + d.replace("/", "\\") + '"')
    (a.out / "uninstall-files.nsh").write_text("\n".join(lines) + "\n", encoding="ascii")

    digest = hashlib.sha256(zpath.read_bytes()).hexdigest()
    print(f"{zpath} {zpath.stat().st_size} bytes, {len(names)} files, sha256 {digest}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
