"""Prepare one Amer build on a CI runner (Windows or Linux).

  python prepare.py --tag v0.7.7 --kind windows|linux --repo <amer checkout> --work <dir>

1. Clone VODKA (git.gtahub.st/skuza/vodka) at the tag into <work>/upstream, apply
   patches/<tag>.patch (without tauri.conf.json) and brand tauri.conf.json.
2. Download the official VODKA package for the platform and its SHA256SUMS.txt,
   check the hash and unpack it into <work>/stage (Windows ZIP) or keep the tarball (Linux).
3. Download the official GTA VI Rich Presence package pinned in rpc/pin.json and check it.
   Download the official Kerosene trainer release pinned in trainer/pin.json and check it
   against the pin and Kerosene's own published SHA-256 list. Windows: download the official
   TrueKeys release pinned in truekeys/pin.json and the official VISE runner bundle pinned in
   vise/pin.json, and check them. (VI Emotes itself is not downloaded here: the launcher fetches
   the release pinned in vi-emotes/pin.json on the player's PC.)
4. Read the build ID from the official vodka.exe so the launcher can be paired with it.
5. Windows: rebrand the F9 overlay in the unpacked vodka.exe (overlay_title.py: title VODKA -> AMER,
   V logo -> Amer wine glass; data only, no code). Linux does it in package_linux.py.

Writes TAG, SOURCE_COMMIT, VODKA_BUILD_ID, RPC_VERSION and TRAINER_VERSION to $GITHUB_ENV when set.
"""

from __future__ import annotations

import argparse
import hashlib
import http.client
import json
import os
import re
import subprocess
import sys
import tarfile
import time
import urllib.error
import urllib.request
import zipfile
from pathlib import Path

# The workflow sets both; the defaults are for running this by hand.
UPSTREAM = f"{os.environ.get('VODKA_HOST') or 'https://git.gtahub.st'}/{os.environ.get('VODKA_REPO') or 'github/git.vodka.build--skuza--vodka'}"
# skuza's own v0.9.2, noted while skuza/vodka was up: its commit and packages. A copy that differs is refused.
ORIGINAL = {
    "v0.9.2": {
        "commit": "330ec3044bb28214297d22537148ecd81efd78fd",
        "windows": "8661734d7297ecf32f295c882f81f193d0ed5b208aa2a840608133d46a92fb3c",
        "linux": "5b596f2f89f71d0484621c9241eb1c0679089f4ed9fe825c3e7cc9c7d041fe1f",
    },
}
OFFICIAL = {"windows": "vodka-win64.zip", "linux": "vodka-linux-x86_64.tar.gz"}


def run(*cmd: str, cwd: Path | None = None) -> str:
    print("+", " ".join(cmd), flush=True)
    return subprocess.run(cmd, cwd=cwd, check=True, text=True, capture_output=True).stdout.strip()


def download(url: str, dest: Path) -> Path:
    print(f"download {url}", flush=True)
    req = urllib.request.Request(url, headers={"User-Agent": "amer-ci"})
    for attempt in range(1, 5):
        try:
            with urllib.request.urlopen(req, timeout=300) as resp, open(dest, "wb") as out:
                while chunk := resp.read(1 << 20):
                    out.write(chunk)
            return dest
        except (OSError, http.client.HTTPException) as error:
            # A missing file will not appear by asking again; a dropped connection or a busy server may recover.
            if attempt == 4 or (isinstance(error, urllib.error.HTTPError) and error.code < 500 and error.code != 429):
                raise
            print(f"  {error}; trying again", flush=True)
            time.sleep(5 * attempt)
    raise AssertionError("unreachable")


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        while chunk := f.read(1 << 20):
            h.update(chunk)
    return h.hexdigest()


def build_ids(data: bytes) -> set[str]:
    return {m.decode() for m in re.findall(rb"VODKA-BUILD-ID:([0-9A-Za-z._-]+);", data)}


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--tag", required=True)
    ap.add_argument("--kind", choices=sorted(OFFICIAL), required=True)
    ap.add_argument("--repo", type=Path, required=True)
    ap.add_argument("--work", type=Path, required=True)
    a = ap.parse_args()
    if not re.fullmatch(r"v\d+\.\d+\.\d+(-[0-9A-Za-z.]+)?", a.tag):
        sys.exit("tag must look like v1.2.3 or v1.2.3-rc.1")
    repo, work = a.repo.resolve(), a.work.resolve()
    work.mkdir(parents=True, exist_ok=True)
    dl = work / "dl"
    dl.mkdir(exist_ok=True)

    # VODKA does not publish a Linux package for every release (v0.7.6 has none);
    # Amer then ships the same set as VODKA: no Linux package either.
    base = f"{UPSTREAM}/releases/download/{a.tag}"
    name = OFFICIAL[a.kind]
    if a.kind == "linux":
        try:
            # Opened and closed unread: not every server answers HEAD for release files.
            urllib.request.urlopen(urllib.request.Request(f"{base}/{name}", headers={"User-Agent": "amer-ci"}),
                                   timeout=60).close()
        except urllib.error.HTTPError as error:
            if error.code != 404:
                raise
            print(f"VODKA {a.tag} has no {name}; skipping the Linux package.")
            if path := os.environ.get("GITHUB_ENV"):
                with open(path, "a", encoding="utf-8") as f:
                    f.write("SKIP=1\n")
            return 0

    # 1. Source with the Amer patch.
    patch = repo / "patches" / f"{a.tag}.patch"
    if not patch.is_file():
        sys.exit(f"No patches/{a.tag}.patch. The Amer workflow ports the newest patch to new tags.")
    upstream = work / "upstream"
    run("git", "-c", "advice.detachedHead=false", "clone", "--depth", "1", "--branch", a.tag,
        f"{UPSTREAM}.git", str(upstream))
    run("git", "apply", "--whitespace=nowarn", "--exclude=launcher/src-tauri/tauri.conf.json", str(patch), cwd=upstream)
    run(sys.executable, "-I", str(repo / "scripts" / "amer" / "brand.py"), str(upstream))
    commit = run("git", "rev-parse", "HEAD", cwd=upstream)
    original = ORIGINAL.get(a.tag, {})
    if original.get("commit", commit) != commit:
        sys.exit(f"{UPSTREAM} has another {a.tag} than skuza's: {commit}")

    # 2. Official VODKA package.
    pkg = download(f"{base}/{name}", dl / name)
    sums = download(f"{base}/SHA256SUMS.txt", dl / "SHA256SUMS.txt").read_text()
    want = next((l.split()[0] for l in sums.splitlines() if l.strip().endswith(name)), None)
    if not want or want.lower() != sha256(pkg):
        sys.exit(f"{name} SHA-256 does not match the official SHA256SUMS.txt")
    if original.get(a.kind, want.lower()) != want.lower():
        sys.exit(f"{UPSTREAM} has another {name} for {a.tag} than skuza's")
    if a.kind == "windows":
        with zipfile.ZipFile(pkg) as z:
            z.extractall(work / "stage")
        core = (work / "stage" / "vodka.exe").read_bytes()
    else:
        with tarfile.open(pkg, "r:gz") as t:
            core = t.extractfile("vodka/vodka.exe").read()
    ids = build_ids(core)
    if len(ids) != 1:
        sys.exit(f"expected one build ID in vodka.exe, found {sorted(ids)}")
    build_id = ids.pop()
    print(f"official vodka.exe build ID {build_id}")
    if a.kind == "windows":
        subprocess.run([sys.executable, "-I", str(repo / "scripts" / "amer" / "overlay_title.py"),
                        str(work / "stage" / "vodka.exe")], check=True)

    # 3. Official GTA VI Rich Presence package.
    pin = json.loads((repo / "rpc" / "pin.json").read_text())
    rpc = pin[a.kind]
    rpc_pkg = download(f"https://github.com/{pin['repo']}/releases/download/{pin['version']}/{rpc['asset']}",
                       dl / rpc["asset"])
    if sha256(rpc_pkg) != rpc["sha256"].lower():
        sys.exit(f"{rpc['asset']} {pin['version']} SHA-256 does not match rpc/pin.json")

    # Official Kerosene trainer release (the zip Kerosene publishes for larp and Vodka).
    trainer = json.loads((repo / "trainer" / "pin.json").read_text())
    tbase = f"https://github.com/{trainer['repo']}/releases/download/{trainer['version']}"
    tzip = download(f"{tbase}/{trainer['asset']}", dl / "kerosene-larp.zip")
    tsums = download(f"{tbase}/{trainer['sums']}", dl / "kerosene-SHA256SUMS.txt").read_text()
    tlisted = next((l.split()[0].lower() for l in tsums.splitlines()
                    if len(l.split()) == 2 and l.split()[1].lstrip("*") == trainer["asset"]), None)
    tsha = sha256(tzip)
    if tsha != trainer["sha256"].lower() or tlisted != tsha:
        sys.exit(f"{trainer['asset']} SHA-256 does not match trainer/pin.json and Kerosene's SHA-256 list")

    env = {"TAG": a.tag, "SOURCE_COMMIT": commit, "VODKA_BUILD_ID": build_id, "RPC_VERSION": pin["version"],
           "TRAINER_VERSION": trainer["version"]}

    # Official TrueKeys release (Windows only), pinned in truekeys/pin.json.
    if a.kind == "windows":
        tk = json.loads((repo / "truekeys" / "pin.json").read_text())
        tkzip = download(f"https://github.com/{tk['repo']}/releases/download/{tk['version']}/{tk['asset']}",
                         dl / "truekeys-windows.zip")
        if sha256(tkzip) != tk["sha256"].lower():
            sys.exit(f"{tk['asset']} SHA-256 does not match truekeys/pin.json")
        env["TRUEKEYS_VERSION"] = tk["version"]
        # Official VISE runner bundle (VI Emotes runs on it), pinned in vise/pin.json.
        vs = json.loads((repo / "vise" / "pin.json").read_text())
        vzip = download(f"https://github.com/{vs['repo']}/releases/download/{vs['version']}/{vs['asset']}",
                        dl / "vise-windows.zip")
        if sha256(vzip) != vs["sha256"].lower():
            sys.exit(f"{vs['asset']} SHA-256 does not match vise/pin.json")
        env["VISE_VERSION"] = vs["version"]
    if path := os.environ.get("GITHUB_ENV"):
        with open(path, "a", encoding="utf-8") as f:
            f.writelines(f"{k}={v}\n" for k, v in env.items())
    print(json.dumps(env))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
