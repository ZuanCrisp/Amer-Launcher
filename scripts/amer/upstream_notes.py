"""Use the official VODKA release description for the Amer release.

  python upstream_notes.py --tag v0.7.7 --out dist [--fallback dist/notes.md]

Writes <out>/notes.md (the VODKA release description, unchanged) and
<out>/title.txt (the VODKA release title with "VODKA" replaced by "Amer").
If the description cannot be read, the --fallback notes are kept.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys
import urllib.request
from pathlib import Path


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--tag", required=True)
    ap.add_argument("--out", type=Path, required=True)
    a = ap.parse_args()
    a.out.mkdir(parents=True, exist_ok=True)
    title = f"Amer {a.tag}"
    # VODKA's own server, not GitHub: never send a GitHub token there.
    headers = {"Accept": "application/json", "User-Agent": "amer-ci"}
    host = os.environ.get("VODKA_HOST") or "https://git.gtahub.st"
    repo = os.environ.get("VODKA_REPO") or "github/git.vodka.build--skuza--vodka"
    url = f"{host}/api/v1/repos/{repo}/releases/tags/{a.tag}"
    try:
        with urllib.request.urlopen(urllib.request.Request(url, headers=headers), timeout=60) as resp:
            release = json.load(resp)
    except Exception as error:  # keep the generated notes rather than fail the release
        print(f"warning: could not read the VODKA {a.tag} release ({error}); keeping the generated notes")
        (a.out / "title.txt").write_text(title, encoding="utf-8")
        return 0
    body = release.get("body") or ""
    if body.strip():
        (a.out / "notes.md").write_text(body, encoding="utf-8")
        print(f"notes: VODKA {a.tag} release description ({len(body)} characters)")
    else:
        print("warning: the VODKA release has no description; keeping the generated notes")
    name = (release.get("name") or "").strip()
    if name:
        title = re.sub(r"\bVODKA\b", "Amer", name)
        if "Amer" not in title:
            title = f"Amer {title}"
    (a.out / "title.txt").write_text(title[:250], encoding="utf-8")
    print(f"title: {title}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
