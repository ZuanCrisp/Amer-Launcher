"""Repackage the official vodka-continued-linux-x86_64.tar.gz as amer-linux-x86_64.tar.gz.

shader-replace stays byte-for-byte as published; the game program too, except its name (vodka.exe, also in
the Linux scripts that start it) and the F9 and F10 panels' title and logo data (overlay_title.py).
The native launcher is swapped for amer-launcher and the official Linux
release of GTA VI Rich Presence is added, unchanged, under rpc/, and the official
Kerosene trainer release (larp/Vodka zip, the same files Kerosene ships for Wine and
Proton), unchanged, under trainer/kerosene/.
"""

from __future__ import annotations

import argparse
import importlib.util
import gzip
import io
import sys
import re
import tarfile
import time
import zipfile
from pathlib import Path

TOP = "amer"
LAUNCHER = "amer-launcher"
RPC_FILES = {"gta6_rpc.py", "config.json", "map_regions.json", "places.json", "radio_tracks.json",
             "vehicles.json", "LICENSE", "README.md", "install.sh", "uninstall.sh",
             "scripts/discord_rpc.luau"}
TRAINER_DIR = "trainer/kerosene"
TRAINER_REQUIRED = {"bin/xinput1_4.dll", "mods/ViceHook.dll", "mods/Kerosene.asi", "licenses/Kerosene-LICENSE.txt"}
SAFE_NAME = re.compile(r"[A-Za-z0-9_.-]+")


def add(out: tarfile.TarFile, name: str, data: bytes, mode: int, mtime: int) -> None:
    info = tarfile.TarInfo(f"{TOP}/{name}")
    info.size, info.mode, info.mtime = len(data), mode, mtime
    out.addfile(info, io.BytesIO(data))


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream", type=Path, required=True, help="official vodka-continued-linux-x86_64.tar.gz")
    ap.add_argument("--launcher", type=Path, required=True, help="native Amer launcher")
    ap.add_argument("--rpc-tar", type=Path, required=True, help="official gta6-discord-rpc-linux.tar.gz")
    ap.add_argument("--kerosene-zip", type=Path, required=True, help="official Kerosene-<version>-larp.zip")
    ap.add_argument("--readme", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    a = ap.parse_args()

    files: dict[str, tuple[bytes, int, int]] = {}
    with tarfile.open(a.upstream, "r:gz") as src:
        for m in src.getmembers():
            if not m.isfile():
                continue
            top, _, rel = m.name.partition("/")
            if top != "vodka" or not rel or ".." in rel.split("/"):
                sys.exit(f"unexpected upstream entry {m.name}")
            data = src.extractfile(m).read()
            files[rel] = (data, m.mode, m.mtime)
    if "vodka-continued.exe" not in files or "vodka-continued-launcher" not in files:
        sys.exit("upstream archive is missing vodka-continued.exe or vodka-continued-launcher")
    files["vodka.exe"] = files.pop("vodka-continued.exe")
    for name in [n for n in files if n.startswith("linux/") and n.endswith(".sh")]:
        data, mode, mtime = files[name]
        files[name] = (data.replace(b"vodka-continued.exe", b"vodka.exe"), mode, mtime)
    spec = importlib.util.spec_from_file_location("overlay_title", Path(__file__).with_name("overlay_title.py"))
    overlay_title = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(overlay_title)
    exe, mode, mtime = files["vodka.exe"]
    files["vodka.exe"] = (overlay_title.rename(exe), mode, mtime)
    print("F9 and F10 say AMER in vodka.exe")
    old_mtime = files["vodka-continued-launcher"][2]
    del files["vodka-continued-launcher"]
    if "README.md" in files:
        files["README-VODKA.md"] = files.pop("README.md")
    files["README.md"] = (a.readme.read_bytes(), 0o644, old_mtime)
    files[LAUNCHER] = (a.launcher.read_bytes(), 0o755, old_mtime)

    seen = set()
    with tarfile.open(a.rpc_tar, "r:gz") as rpc:
        for m in rpc.getmembers():
            if not m.isfile():
                continue
            rel = m.name[2:] if m.name.startswith("./") else m.name
            seen.add(rel)
            files[f"rpc/{rel}"] = (rpc.extractfile(m).read(), m.mode, m.mtime)
    if seen != RPC_FILES:
        sys.exit(f"unexpected Rich Presence release layout: {sorted(seen ^ RPC_FILES)}")

    with zipfile.ZipFile(a.kerosene_zip) as z:
        names = [i for i in z.infolist() if not i.is_dir()]
        for info in names:
            parts = info.filename.split("/")
            if any(not SAFE_NAME.fullmatch(p) or p.startswith(".") or p.endswith(".") for p in parts):
                sys.exit(f"unexpected Kerosene release entry: {info.filename}")
            mode = 0o755 if info.filename.endswith(".sh") else 0o644
            files[f"{TRAINER_DIR}/{info.filename}"] = (z.read(info), mode, int(time.mktime(info.date_time + (0, 0, -1))))
        missing = TRAINER_REQUIRED - {i.filename for i in names}
        if missing:
            sys.exit(f"unexpected Kerosene release layout, missing {sorted(missing)}")

    a.out.parent.mkdir(parents=True, exist_ok=True)
    with open(a.out, "wb") as raw, gzip.GzipFile(fileobj=raw, mode="wb", mtime=0) as gz, \
            tarfile.open(fileobj=gz, mode="w", format=tarfile.USTAR_FORMAT) as out:
        dirs = sorted({str(Path(n).parent) for n in files if "/" in n})
        root = tarfile.TarInfo(TOP); root.type = tarfile.DIRTYPE; root.mode = 0o755
        out.addfile(root)
        for d in dirs:
            for i in range(1, d.count("/") + 2):
                part = "/".join(d.split("/")[:i])
                if part in out.getnames() or f"{TOP}/{part}" in out.getnames():
                    continue
                info = tarfile.TarInfo(f"{TOP}/{part}"); info.type = tarfile.DIRTYPE; info.mode = 0o755
                out.addfile(info)
        for name in sorted(files):
            data, mode, mtime = files[name]
            add(out, name, data, mode, mtime)

    with tarfile.open(a.out, "r:gz") as check:
        names = check.getnames()
    for required in [f"{TOP}/vodka.exe", f"{TOP}/{LAUNCHER}", f"{TOP}/rpc/gta6_rpc.py", f"{TOP}/linux/run.sh",
                     *(f"{TOP}/{TRAINER_DIR}/{n}" for n in sorted(TRAINER_REQUIRED))]:
        if required not in names:
            sys.exit(f"archive is missing {required}")
    print(f"{a.out} {a.out.stat().st_size} bytes, {len(names)} entries")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
