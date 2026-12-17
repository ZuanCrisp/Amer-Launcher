"""Repackage an official VODKA release folder as arak-bali-win64.zip.

The official vodka.exe, shader-replace and support files stay byte-for-byte
as published. Only the launcher is swapped for "Arak Bali.exe" and the
official GTA VI Discord Rich Presence release is added, unchanged, under rpc/.
"""

from __future__ import annotations

import argparse
import hashlib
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


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--stage", type=Path, required=True, help="extracted official vodka-win64.zip")
    ap.add_argument("--launcher", type=Path, required=True)
    ap.add_argument("--rpc-zip", type=Path, required=True, help="official gta6-discord-rpc-windows-x64.zip")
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
        if names != RPC_FILES:
            sys.exit(f"unexpected Rich Presence release layout: {sorted(names ^ RPC_FILES)}")
        for n in sorted(names):
            dest = rpc / n
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(z.read(n))

    a.out.mkdir(parents=True, exist_ok=True)
    zpath = a.out / "arak-bali-win64.zip"
    files = sorted(p for p in stage.rglob("*") if p.is_file())
    with zipfile.ZipFile(zpath, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for p in files:
            # Forward slashes, relative names: what the launcher's updater accepts.
            z.write(p, p.relative_to(stage).as_posix())

    with zipfile.ZipFile(zpath) as z:
        names = set(z.namelist())
    for required in ["vodka.exe", LAUNCHER, "rpc/gta6_rpc.exe", "rpc/config.json"]:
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
    (a.out / "uninstall-files.nsh").write_text("\n".join(lines) + "\n", encoding="ascii")

    digest = hashlib.sha256(zpath.read_bytes()).hexdigest()
    print(f"{zpath} {zpath.stat().st_size} bytes, {len(names)} files, sha256 {digest}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
