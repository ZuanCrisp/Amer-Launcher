#!/usr/bin/env python3
"""larp-more-better's releases: which ones Amer LARP still has to build, and their files.

  releases.py plan  [--tag v0.8.1] [--rebuild] --published <file with this repository's tags>
  releases.py fetch --tag v0.8.1 --work <folder>

`plan` prints the releases to build as JSON for the workflow. `fetch` puts the source in <folder>/source, the official
package in <folder>/official and the pinned add-ons in <folder>/dl, each checked against its published SHA-256.
Nothing here sends a token anywhere: larp-more-better's own server comes first, its GitHub mirror second.
"""
import argparse
import datetime
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import time
import urllib.request
import zipfile
from pathlib import Path

REPO = os.environ.get("LMB_REPO", "larp-more-better/larp-more-better")
HOSTS = [os.environ.get("LMB_HOST", "https://git.gtahub.st"), "https://github.com"]
FIRST = "v0.8.1"  # Amer LARP starts here.
ROOT = Path(__file__).resolve().parents[2]
TAG = re.compile(r"v\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?")


def get(url, to=None):
    """Downloads with a few more tries: a release server that is busy for a minute must not fail the run."""
    for attempt in range(5):
        try:
            request = urllib.request.Request(url, headers={"User-Agent": "Amer-LARP-build"})
            with urllib.request.urlopen(request, timeout=120) as answer:
                if to is None:
                    return answer.read()
                with open(to, "wb") as out:
                    shutil.copyfileobj(answer, out, 1 << 20)
                return None
        except OSError as error:
            code = getattr(error, "code", None)
            if attempt == 4 or code in (401, 403, 404):
                raise
            time.sleep(5 * (attempt + 1))


def api(host, path):
    base = "https://api.github.com/repos" if host == "https://github.com" else f"{host}/api/v1/repos"
    return json.loads(get(f"{base}/{REPO}/{path}"))


def anywhere(what, read):
    problems = []
    for host in HOSTS:
        try:
            return host, read(host)
        except (OSError, ValueError, KeyError, SystemExit) as error:
            problems.append(f"{host}: {error}")
    sys.exit(f"error: {what} could not be read. " + " | ".join(problems))


def number(tag):
    return tuple(int(n) for n in tag[1:].split("-")[0].split("."))


def package_parts(release):
    """The full package: one ZIP, or its numbered parts in order. Never the "dropin" one, which is an upgrade only."""
    version = re.escape(release["tag_name"][1:])
    names = {a["name"]: a["browser_download_url"] for a in release["assets"]}
    whole = [n for n in names if re.fullmatch(rf"LarpMoreBetter-v?{version}\.zip", n, re.I)]
    parts = sorted(n for n in names if re.fullmatch(rf"LarpMoreBetter-v?{version}\.zip\.\d{{3}}", n, re.I))
    if parts != [n for i, n in enumerate(parts, 1) if n.endswith(f".{i:03}")]:
        parts = []
    sums = [n for n in names if n.upper().endswith("SHA256SUMS.TXT")]
    chosen = whole[:1] or parts
    return ([(n, names[n]) for n in chosen], names[sums[0]]) if chosen and sums else (None, None)


def choose(releases, tag, rebuild, published):
    """The tags to build, oldest first, and the newest stable one."""
    done = [r for r in releases if not r.get("draft") and TAG.fullmatch(r["tag_name"]) and package_parts(r)[0]]
    when = lambda r: datetime.datetime.fromisoformat(r["published_at"].replace("Z", "+00:00"))
    stable = sorted((r for r in done if not r["prerelease"] and "-" not in r["tag_name"]), key=lambda r: number(r["tag_name"]))
    if not stable:
        raise ValueError("no finished release")
    newest = stable[-1]
    if rebuild and not tag:
        sys.exit("error: 'rebuild' replaces a published release, so name that one release in 'tag'")
    if tag:
        if not any(r["tag_name"] == tag for r in done):
            sys.exit(f"error: larp-more-better has no finished release called '{tag}'. Tags look like v0.8.1")
        targets = [tag]
    else:
        targets = [r["tag_name"] for r in stable if number(r["tag_name"]) >= number(FIRST)]
        # A hotfix or a preview, while it is newer than the newest stable release.
        early = sorted((r for r in done if r not in stable and when(r) > when(newest)), key=when)
        targets += [r["tag_name"] for r in early[-1:]]
    build = [t for t in targets if rebuild or f"larp-{t}" not in published]
    return build, newest["tag_name"]


def plan(args):
    published = Path(args.published).read_text().split()
    _, releases = anywhere("larp-more-better's releases", lambda host: [r for page in (1, 2) for r in api(host, f"releases?limit=50&per_page=50&page={page}")])
    build, newest = choose(releases, args.tag, args.rebuild, published)
    out = {"newest": newest, "matrix": [{"tag": t, "pre": "-" in t, "latest": t == newest} for t in build]}
    print(json.dumps(out))


def sha(path):
    digest = hashlib.sha256()
    with open(path, "rb") as file:
        while block := file.read(1 << 20):
            digest.update(block)
    return digest.hexdigest()


def listed(text):
    return {name.strip().lstrip("*"): h.lower() for h, name in (l.split(None, 1) for l in text.splitlines() if l.strip())}


def official(host, tag, work):
    release = api(host, f"releases/tags/{tag}")
    parts, sums_url = package_parts(release)
    if not parts:
        raise ValueError(f"{tag} has no complete package")
    sums = listed(get(sums_url).decode("utf-8-sig"))
    target = work / "dl/larp.zip"
    with open(target, "wb") as out:
        for name, url in parts:
            piece = work / "dl" / name
            get(url, piece)
            if sums.get(name) != sha(piece):
                raise ValueError(f"{name} does not match larp-more-better's SHA-256 list")
            with open(piece, "rb") as file:
                shutil.copyfileobj(file, out, 1 << 20)
            piece.unlink()
    whole = re.sub(r"\.\d{3}$", "", parts[0][0])
    if sums.get(whole, sha(target)) != sha(target):
        raise ValueError(f"{whole} does not match larp-more-better's SHA-256 list")
    return release


def unpack(archive, to):
    """One top folder is taken off; a name that leads out of `to` stops the build."""
    with zipfile.ZipFile(archive) as zipped:
        names = [n for n in zipped.namelist() if not n.endswith("/")]
        tops = {n.split("/", 1)[0] for n in names}
        cut = 1 if len(tops) == 1 and all("/" in n for n in names) else 0
        for name in names:
            rel = name.split("/", cut)[-1]
            if "\\" in rel or ":" in rel or any(p in ("", ".", "..") for p in rel.split("/")):
                sys.exit(f"error: unexpected file {name} in {archive.name}")
            out = to / rel
            out.parent.mkdir(parents=True, exist_ok=True)
            with zipped.open(name) as source, open(out, "wb") as file:
                shutil.copyfileobj(source, file, 1 << 20)


def fetch(args):
    tag, work = args.tag, args.work.resolve()
    if not TAG.fullmatch(tag):
        sys.exit(f"error: unexpected tag {tag}")
    for name in ("source", "official"):
        shutil.rmtree(work / name, ignore_errors=True)
    (work / "dl").mkdir(parents=True, exist_ok=True)
    host, release = anywhere(f"the package of {tag}", lambda host: official(host, tag, work))
    unpack(work / "dl/larp.zip", work / "official")
    (work / "dl/larp.zip").unlink()
    package = work / "official"
    sums = listed((package / "bin/SHA256SUMS.txt").read_text(encoding="utf-8-sig"))
    wrong = [n for n, h in sums.items() if not (package / n).is_file() or sha(package / n) != h]
    if wrong or "bin/larp.exe" not in sums:
        sys.exit(f"error: the package does not match its own list: {wrong[:5]}")
    if json.loads((package / "bin/version.json").read_text())["version"].lstrip("v") != tag[1:]:
        sys.exit(f"error: the package is not {tag}")

    def clone(host):
        shutil.rmtree(work / "source", ignore_errors=True)
        url = f"{host}/{REPO}.git"
        done = subprocess.run(["git", "clone", "-q", "--depth", "1", "--branch", tag, url, str(work / "source")])
        if done.returncode:
            raise ValueError(f"git clone ended with {done.returncode}")
    anywhere(f"the source of {tag}", clone)
    commit = subprocess.run(["git", "-C", str(work / "source"), "rev-parse", "HEAD"], capture_output=True, text=True, check=True).stdout.strip()

    for name in ("rpc", "kerosene", "truekeys"):
        pin = json.loads((ROOT / "addons" / name / "pin.json").read_text())
        file = work / "dl" / f"{name}.zip"
        get(f"https://github.com/{pin['repo']}/releases/download/{pin['version']}/{pin['asset']}", file)
        if sha(file) != pin["sha256"]:
            sys.exit(f"error: {pin['asset']} is not the pinned release: see addons/{name}/pin.json")
    info = {"tag": tag, "host": host, "commit": commit, "title": release.get("name") or tag, "notes": release.get("body") or ""}
    (work / "dl/release.json").write_text(json.dumps(info), encoding="utf-8")
    print(f"larp-more-better {tag} ({commit[:7]}) from {host}: {len(sums)} official files checked")


def main():
    parser = argparse.ArgumentParser()
    sub = parser.add_subparsers(dest="action", required=True)
    planning = sub.add_parser("plan")
    planning.add_argument("--tag", default="")
    planning.add_argument("--rebuild", action="store_true")
    planning.add_argument("--published", required=True)
    fetching = sub.add_parser("fetch")
    fetching.add_argument("--tag", required=True)
    fetching.add_argument("--work", type=Path, required=True)
    args = parser.parse_args()
    {"plan": plan, "fetch": fetch}[args.action](args)


if __name__ == "__main__":
    main()
