#!/usr/bin/env python3
"""Tequila's releases: which ones Amer Tequila still has to build, and their files.

  releases.py plan  [--tag v0.8.1] [--rebuild] --published <file with this repository's tags>
  releases.py fetch --tag v0.8.1 --work <folder>

`plan` prints the releases to build as JSON for the workflow. `fetch` puts the source in <folder>/source, the official
package in <folder>/official and the pinned add-ons in <folder>/dl, each checked against its published SHA-256.
Tequila is made on GitHub (recompdev/tequila), and GTAHub keeps a copy of it. Both are read, and a release counts when
it is complete in one of them. Nothing here sends a token anywhere.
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

# Where Tequila lives: the place and its name there. If it moves, change it here.
HOSTS = {"https://github.com": "recompdev/tequila", "https://git.gtahub.st": "github/recompdev--tequila"}
ZIP, SUMS = "tequila-win64.zip", "SHA256SUMS.txt"
FIRST = "v0.8.1"  # The first one Amer Tequila was made for.
ROOT = Path(__file__).resolve().parents[2]
TAG = re.compile(r"v\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?")
BUILD_ID = re.compile(rb"TEQUILA-BUILD-ID:([0-9a-f]{12}-\d{14});")


def get(url, to=None):
    """Downloads with a few more tries: a release server that is busy for a minute must not fail the run."""
    for attempt in range(5):
        try:
            request = urllib.request.Request(url, headers={"User-Agent": "Amer-Tequila-build"})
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
    return json.loads(get(f"{base}/{HOSTS[host]}/{path}"))


def without_api(host, tag):
    """A release as the API gives it, from its files: GitHub turns away the API of busy build machines."""
    base = f"{host}/{HOSTS[host]}/releases/download/{tag}"
    try:
        names = [*listed(get(f"{base}/{SUMS}").decode("utf-8-sig")), SUMS]
    except OSError as error:
        raise ValueError(f"{tag} has no files") from error
    return {"tag_name": tag, "name": tag, "draft": False, "prerelease": "-" in tag, "published_at": "1970-01-01T00:00:00Z",
            "body": "", "assets": [{"name": n, "browser_download_url": f"{base}/{n}"} for n in names]}


def read_release(host, tag):
    try:
        return api(host, f"releases/tags/{tag}")
    except (OSError, ValueError):
        return without_api(host, tag)


def read_releases(host):
    try:
        return [r for page in (1, 2) for r in api(host, f"releases?limit=50&per_page=50&page={page}")]
    except (OSError, ValueError):
        lines = subprocess.run(["git", "ls-remote", "--tags", "--refs", f"{host}/{HOSTS[host]}.git"], capture_output=True, text=True, timeout=120)
        tags = [line.rsplit("/", 1)[-1] for line in lines.stdout.splitlines()]
        if lines.returncode or not tags:
            raise
        found = []
        for tag in tags:
            if TAG.fullmatch(tag) and number(tag) >= number(FIRST):
                try:
                    found.append(without_api(host, tag))
                except ValueError:
                    pass  # tagged, not released yet
        return found


def anywhere(what, read):
    problems = []
    for host in HOSTS:
        try:
            return host, read(host)
        except (OSError, ValueError, KeyError, SystemExit) as error:
            problems.append(f"{host}: {error}")
    sys.exit(f"error: {what} could not be read. " + " | ".join(problems))


def everywhere():
    """The releases of both places, each tag once: from the first place that has its whole package."""
    found, problems = {}, []
    for host in HOSTS:
        try:
            for release in read_releases(host):
                have = found.get(release["tag_name"])
                if have is None or (not package_parts(have) and package_parts(release)):
                    found[release["tag_name"]] = release
        except (OSError, ValueError, KeyError) as error:
            problems.append(f"{host}: {error}")
    if not found:
        sys.exit("error: Tequila's releases could not be read. " + " | ".join(problems))
    for problem in problems:
        print(f"warning: only the other place was read. {problem}", file=sys.stderr)
    return list(found.values())


def typed(tag):
    """What the maintainer typed: v0.9.0, 0.9.0, tequila-v0.9.0 or a whole title such as "Tequila v0.9.0"."""
    tag = tag.strip()
    match = re.search(r"(?<![\w.])(?:tequila-)?v?(\d+\.\d+\.\d+(?:-[0-9A-Za-z][0-9A-Za-z.-]*)?)(?![\w.])", tag)
    return f"v{match[1]}" if match else tag


def number(tag):
    return tuple(int(n) for n in tag[1:].split("-")[0].split("."))


def package_parts(release):
    """The address of the package and of its SHA-256 list, or None when one is missing."""
    names = {a["name"]: a["browser_download_url"] for a in release["assets"]}
    return (names[ZIP], names[SUMS]) if ZIP in names and SUMS in names else None


def choose(releases, tag, rebuild, published):
    """The tags to build, oldest first, and the newest stable one."""
    done = [r for r in releases if not r.get("draft") and TAG.fullmatch(r["tag_name"]) and package_parts(r)]
    when = lambda r: datetime.datetime.fromisoformat(r["published_at"].replace("Z", "+00:00"))
    stable = sorted((r for r in done if not r["prerelease"] and "-" not in r["tag_name"]), key=lambda r: number(r["tag_name"]))
    if not stable:
        raise ValueError("no finished release")
    newest = stable[-1]
    if rebuild and not tag:
        sys.exit("error: 'rebuild' replaces a published release, so name that one release in 'tag'")
    if tag:
        if not any(r["tag_name"] == tag for r in done):
            sys.exit(f"error: Tequila has no finished release called '{tag}'. Tags look like v0.8.1")
        if number(tag) < number(FIRST):
            sys.exit(f"error: {tag} cannot be built any more: Amer Tequila needs Tequila {FIRST} or newer")
        targets = [tag]
    else:
        targets = [r["tag_name"] for r in stable if number(r["tag_name"]) >= number(FIRST)]
        # A hotfix or a preview, while it is newer than the newest stable release.
        early = sorted((r for r in done if r not in stable and when(r) > when(newest)), key=when)
        early = [r for r in early if number(r["tag_name"]) >= number(newest["tag_name"])]
        targets += [r["tag_name"] for r in early[-1:]]
    build = [t for t in targets if rebuild or f"tequila-{t}" not in published]
    return build, newest["tag_name"]


def plan(args):
    published = Path(args.published).read_text().split()
    build, newest = choose(everywhere(), typed(args.tag), args.rebuild, published)
    out = {"newest": newest, "matrix": [{"tag": t, "pre": "-" in t} for t in build]}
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
    release = read_release(host, tag)
    found = package_parts(release)
    if not found:
        raise ValueError(f"{tag} has no complete package")
    get(found[0], work / "dl/tequila.zip")
    if listed(get(found[1]).decode("utf-8-sig")).get(ZIP) != sha(work / "dl/tequila.zip"):
        raise ValueError(f"{ZIP} does not match Tequila's SHA-256 list")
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


def changes(package, tag):
    """What is new in this version: its part of the CHANGELOG.md in the package."""
    text = (package / "CHANGELOG.md").read_text(encoding="utf-8-sig") if (package / "CHANGELOG.md").is_file() else ""
    match = re.search(rf"(?ms)^## v?{re.escape(tag[1:])}\b[^\n]*\n(.*?)(?=^## |\Z)", text)
    return match[1].strip().removesuffix("---").strip() if match else ""


def fetch(args):
    tag, work = args.tag, args.work.resolve()
    if not TAG.fullmatch(tag):
        sys.exit(f"error: unexpected tag {tag}")
    for name in ("source", "official"):
        shutil.rmtree(work / name, ignore_errors=True)
    (work / "dl").mkdir(parents=True, exist_ok=True)
    host, release = anywhere(f"the package of {tag}", lambda host: official(host, tag, work))
    package = work / "official"
    unpack(work / "dl/tequila.zip", package)
    (work / "dl/tequila.zip").unlink()
    ids = set(BUILD_ID.findall((package / "tequila.exe").read_bytes())) if (package / "tequila.exe").is_file() else set()
    if len(ids) != 1:
        sys.exit(f"error: the package has no tequila.exe with one build ID: {sorted(ids)}")
    build_id = ids.pop().decode()

    def clone(host):
        shutil.rmtree(work / "source", ignore_errors=True)
        url = f"{host}/{HOSTS[host]}.git"
        done = subprocess.run(["git", "clone", "-q", "--depth", "1", "--branch", tag, url, str(work / "source")])
        if done.returncode:
            raise ValueError(f"git clone ended with {done.returncode}")
    anywhere(f"the source of {tag}", clone)
    commit = subprocess.run(["git", "-C", str(work / "source"), "rev-parse", "HEAD"], capture_output=True, text=True, check=True).stdout.strip()
    if not commit.startswith(build_id[:12]):
        print(f"::warning::Tequila built {tag} from {build_id[:12]}, and its tag is at {commit[:12]}. The launcher comes from the tag")

    for name in ("kerosene", "truekeys", "vise"):
        pin = json.loads((ROOT / "addons" / name / "pin.json").read_text())
        file = work / "dl" / f"{name}.zip"
        get(f"https://github.com/{pin['repo']}/releases/download/{pin['version']}/{pin['asset']}", file)
        if sha(file) != pin["sha256"]:
            sys.exit(f"error: {pin['asset']} is not the pinned release: see addons/{name}/pin.json")
    info = {"tag": tag, "commit": commit, "build_id": build_id, "title": release.get("name") or tag,
            "notes": changes(package, tag) or release.get("body") or ""}
    (work / "dl/release.json").write_text(json.dumps(info), encoding="utf-8")
    print(f"Tequila {tag} ({commit[:7]}, build {build_id}) from {host}: {sum(p.is_file() for p in package.rglob('*'))} official files")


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
