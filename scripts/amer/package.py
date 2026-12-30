"""Repackage an official Vodka Continued release folder as amer-win64.zip.

The official shader-replace and support files stay byte-for-byte as published,
and the game program too, except its name (vodka.exe) and the F9 and F10 panels' title and logo data
(both by prepare.py, the latter with overlay_title.py). Only the launcher is swapped for "Amer.exe" and the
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
import struct
import sys
import tempfile
import zipfile
from pathlib import Path

# Files of the official michaelpopi1/GTA-VI-Rich-Presence Windows release (v1.1.0).
LAUNCHER = "Amer.exe"
RPC_FILES = {"gta6_rpc.exe", "config.json", "map_regions.json", "places.json", "radio_tracks.json",
             "vehicles.json", "LICENSE", "README.md", "install.cmd", "uninstall.cmd",
             "scripts/discord_rpc.luau"}
# The Kerosene release goes in whole; the launcher installs these on Play when the toggle is on.
TRAINER_DIR = "trainer/kerosene"
TRAINER_REQUIRED = {"bin/xinput1_4.dll", "mods/ViceHook.dll", "mods/Kerosene.asi", "licenses/Kerosene-LICENSE.txt"}
SAFE_NAME = re.compile(r"[A-Za-z0-9_.-]+")
TRUEKEYS_DIR = "trainer/truekeys"
VISE_DIR = "trainer/vise"
VISE_REQUIRED = {"Install-VISE.cmd", "xinput1_4.dll", "vise_core.dll", "ViceHook.dll", "vise-bundle.json", "SHA256SUMS.txt"}
EMOTES_PIN = "trainer/vi-emotes/pin.json"
# The official Kerosene zip for VISE's installer (VISE_KEROSENE_ZIP), in place of the older one in its bundle.
VISE_KEROSENE = "trainer/vise-kerosene.zip"


def pe_symbols(data: bytes, kind: str) -> dict[str, set[str]]:
    """The export names (kind "exports", under "") or the imports per DLL (kind "imports") of an x64 PE file."""
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    if data[pe:pe + 4] != b"PE\0\0" or struct.unpack_from("<H", data, pe + 24)[0] != 0x20B:
        raise ValueError("not an x64 PE file")
    count, opt = struct.unpack_from("<H", data, pe + 6)[0], struct.unpack_from("<H", data, pe + 20)[0]
    sections = [struct.unpack_from("<IIII", data, pe + 24 + opt + 40 * i + 8) for i in range(count)]

    def at(rva: int) -> int:
        for size, start, raw_size, raw in sections:
            if start <= rva < start + max(size, raw_size):
                return raw + rva - start
        raise ValueError("bad address")

    def name(rva: int) -> str:
        o = at(rva)
        return data[o:data.index(b"\0", o)].decode("latin-1")

    def directory(i: int) -> int:
        return struct.unpack_from("<I", data, pe + 24 + 112 + 8 * i)[0]

    if kind == "exports":
        table = at(directory(0))
        n, names = struct.unpack_from("<I", data, table + 24)[0], at(struct.unpack_from("<I", data, table + 32)[0])
        return {"": {name(struct.unpack_from("<I", data, names + 4 * i)[0]) for i in range(n)}}
    out: dict[str, set[str]] = {}
    # Normal imports, then delay-loaded ones: (directory, entry size, DLL name, name table).
    for index, step, dll_at, table_at in ((1, 20, 12, 0), (13, 32, 4, 16)):
        if not directory(index):
            continue
        entry = at(directory(index))
        while dll := struct.unpack_from("<I", data, entry + dll_at)[0]:
            thunk = at(struct.unpack_from("<I", data, entry + table_at)[0] or struct.unpack_from("<I", data, entry + 16)[0])
            wanted = out.setdefault(name(dll).lower(), set())
            while value := struct.unpack_from("<Q", data, thunk)[0]:
                wanted.add(f"#{value & 0xFFFF}" if value >> 63 else name(value + 2))
                thunk += 8
            entry += step
    return out


def add_vise_kerosene(zip_path: Path, stage: Path) -> str:
    """Add the Kerosene zip for VISE when VISE's ViceHook.dll has every function this Kerosene needs."""
    with zipfile.ZipFile(zip_path) as z:
        wanted = pe_symbols(z.read("mods/Kerosene.asi"), "imports").get("vicehook.dll", set())
    missing = wanted - pe_symbols((stage / VISE_DIR / "ViceHook.dll").read_bytes(), "exports")[""]
    if missing or not wanted:
        return f"not used through VISE, its bundled one stays (missing: {', '.join(sorted(missing)[:5]) or 'no ViceHook imports'})"
    shutil.copyfile(zip_path, stage / VISE_KEROSENE)
    return f"used through VISE too ({len(wanted)} ViceHook functions, all present)"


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


def add_rpc(zip_path: Path, dest: Path) -> int:
    """Unpack the official Rich Presence zip byte for byte into dest; returns the file count."""
    with zipfile.ZipFile(zip_path) as z:
        names = {n for n in z.namelist() if not n.endswith("/")}
        # From v1.1.1 the helper is a PyInstaller folder build: its runtime sits in _internal/.
        internal = {n for n in names if n.startswith("_internal/")}
        if names - internal != RPC_FILES or any(
                n.count("/") != 1 or not SAFE_NAME.fullmatch(n.split("/")[1]) for n in internal):
            sys.exit(f"unexpected Rich Presence release layout: {sorted((names - internal) ^ RPC_FILES)}")
        for n in sorted(names):
            out = dest / n
            out.parent.mkdir(parents=True, exist_ok=True)
            out.write_bytes(z.read(n))
    return len(names)


def main() -> int:
    # package.py --check rpc|kerosene|truekeys|vise <zip>: would this add-on release fit? For update-pins.sh.
    if sys.argv[1:2] == ["--check"]:
        add = {"rpc": add_rpc, "kerosene": add_trainer, "truekeys": add_truekeys, "vise": add_vise}[sys.argv[2]]
        with tempfile.TemporaryDirectory() as folder:
            print(f"{add(Path(sys.argv[3]), Path(folder))} files")
        return 0

    ap = argparse.ArgumentParser()
    ap.add_argument("--stage", type=Path, required=True, help="extracted official vodka-continued-win64.zip, after prepare.py")
    ap.add_argument("--launcher", type=Path, required=True)
    ap.add_argument("--tag", required=True, help="the release, such as v1.1.4")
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
    old = stage / "vodka-continued-launcher.exe"
    if old.exists():
        old.unlink()
    # Vodka Continued's own builds can send crash reports to its developers. Amer's must not know the address.
    if b"workers.dev" in a.launcher.read_bytes():
        sys.exit("this launcher can send crash reports: build it without VODKA_REPORT_URL")
    # An installed launcher takes no update without this: "The download is not Amer v1.1.4".
    if f"VODKA-CONTINUED-RELEASE:{a.tag.removeprefix('v')};".encode() not in a.launcher.read_bytes():
        sys.exit(f"this launcher does not say that it is {a.tag}, so no launcher would update to it (RELEASE_MARK in updater/amer.rs)")
    shutil.copy2(a.launcher, stage / LAUNCHER)

    if (stage / "README.md").exists():
        shutil.move(stage / "README.md", stage / "README-VODKA.md")
    shutil.copy2(a.readme, stage / "README.md")

    # The Rich Presence release goes in unchanged, byte for byte.
    add_rpc(a.rpc_zip, stage / "rpc")

    count = add_trainer(a.kerosene_zip, stage / TRAINER_DIR)
    print(f"Kerosene trainer: {count} files under {TRAINER_DIR}/")
    count = add_truekeys(a.truekeys_zip, stage / TRUEKEYS_DIR)
    print(f"TrueKeys: {count} files under {TRUEKEYS_DIR}/")
    count = add_vise(a.vise_zip, stage / VISE_DIR)
    print(f"VISE: {count} files under {VISE_DIR}/")
    print(f"Kerosene {add_vise_kerosene(a.kerosene_zip, stage)}")
    pin = json.loads(a.emotes_pin.read_text())
    if not all(k in pin for k in ("repo", "version", "asset", "sha256", "size")):
        sys.exit("vi-emotes/pin.json is incomplete")
    (stage / EMOTES_PIN).parent.mkdir(parents=True, exist_ok=True)
    (stage / EMOTES_PIN).write_bytes(a.emotes_pin.read_bytes())

    a.out.mkdir(parents=True, exist_ok=True)
    zpath = a.out / "amer-win64.zip"
    files = sorted(p for p in stage.rglob("*") if p.is_file())
    with zipfile.ZipFile(zpath, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for p in files:
            # Forward slashes, relative names: what the launcher's updater accepts.
            z.write(p, p.relative_to(stage).as_posix())

    with zipfile.ZipFile(zpath) as z:
        names = set(z.namelist())
    if (stage / VISE_KEROSENE).is_file() and VISE_KEROSENE not in names:
        sys.exit(f"zip is missing {VISE_KEROSENE}")
    for required in ["vodka.exe", LAUNCHER, "rpc/gta6_rpc.exe", "rpc/config.json",
                     *(f"{TRAINER_DIR}/{n}" for n in sorted(TRAINER_REQUIRED)),
                     *(f"{TRUEKEYS_DIR}/{n}" for n in sorted(TRUEKEYS_REQUIRED)),
                     *(f"{VISE_DIR}/{n}" for n in sorted(VISE_REQUIRED)), EMOTES_PIN]:
        if required not in names:
            sys.exit(f"zip is missing {required}")
    if any(n.startswith("vodka-continued") for n in names) or any("\\" in n for n in names):
        sys.exit("zip layout is wrong")

    # The installer's uninstaller removes exactly the files this package installs.
    lines = []
    for n in sorted(names):
        if not re.fullmatch(r"[A-Za-z0-9_. /-]+", n) or ".." in n:
            sys.exit(f"unexpected package name: {n}")
        if n == LAUNCHER:
            continue  # last of all: it does the rest of the work
        lines.append('Delete "$INSTDIR\\' + n.replace("/", "\\") + '"')
    if "shader-replace/nvidia-od" in {n.rsplit("/", 1)[0] for n in names}:
        lines.append('RMDir "$INSTDIR\\shader-replace\\nvidia-od"')
    if any(n.startswith("native/") for n in names):
        lines.append('RMDir "$INSTDIR\\native"')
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
