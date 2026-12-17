"""Repackage an official VODKA release folder as arak-bali-win64.zip.

The official vodka.exe, shader-replace and support files stay byte-for-byte
as published. Only the launcher is swapped for arak-bali-launcher.exe and the
GTA VI Discord Rich Presence helper is added under rpc/.
"""

from __future__ import annotations

import argparse
import hashlib
import shutil
import sys
import zipfile
from pathlib import Path

RPC_FILES = ["gta6_rpc.py", "config.json", "map_regions.json", "places.json",
             "radio_tracks.json", "vehicles.json", "LICENSE", "README.md"]


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--stage", type=Path, required=True, help="extracted official vodka-win64.zip")
    ap.add_argument("--launcher", type=Path, required=True)
    ap.add_argument("--rpc-exe", type=Path, required=True)
    ap.add_argument("--rpc-src", type=Path, required=True)
    ap.add_argument("--readme", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    a = ap.parse_args()

    stage = a.stage
    if not (stage / "vodka.exe").is_file():
        sys.exit("stage has no vodka.exe")
    old = stage / "vodka-launcher.exe"
    if old.exists():
        old.unlink()
    shutil.copy2(a.launcher, stage / "arak-bali-launcher.exe")

    if (stage / "README.md").exists():
        shutil.move(stage / "README.md", stage / "README-VODKA.md")
    shutil.copy2(a.readme, stage / "README.md")

    rpc = stage / "rpc"
    (rpc / "scripts").mkdir(parents=True, exist_ok=True)
    shutil.copy2(a.rpc_exe, rpc / "arak-rpc.exe")
    for name in RPC_FILES:
        shutil.copy2(a.rpc_src / name, rpc / name)
    shutil.copy2(a.rpc_src / "scripts" / "discord_rpc.luau", rpc / "scripts" / "discord_rpc.luau")

    a.out.mkdir(parents=True, exist_ok=True)
    zpath = a.out / "arak-bali-win64.zip"
    files = sorted(p for p in stage.rglob("*") if p.is_file())
    with zipfile.ZipFile(zpath, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for p in files:
            # Forward slashes, relative names: what the launcher's updater accepts.
            z.write(p, p.relative_to(stage).as_posix())

    with zipfile.ZipFile(zpath) as z:
        names = set(z.namelist())
    for required in ["vodka.exe", "arak-bali-launcher.exe", "rpc/arak-rpc.exe", "rpc/config.json"]:
        if required not in names:
            sys.exit(f"zip is missing {required}")
    if "vodka-launcher.exe" in names or any("\\" in n for n in names):
        sys.exit("zip layout is wrong")

    digest = hashlib.sha256(zpath.read_bytes()).hexdigest()
    (a.out / "SHA256SUMS.txt").write_text(f"{digest}  arak-bali-win64.zip\n", encoding="ascii", newline="\n")
    print(f"{zpath} {zpath.stat().st_size} bytes, {len(names)} files, sha256 {digest}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
