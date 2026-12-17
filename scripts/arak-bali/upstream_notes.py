"""Use the official VODKA release description for the Arak Bali release.

  python upstream_notes.py --tag v0.7.7 --out dist [--fallback dist/notes.md]

Writes <out>/notes.md (the VODKA release description, unchanged) and
<out>/title.txt (the VODKA release title with "VODKA" replaced by "Arak Bali").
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
    title = f"Arak Bali {a.tag}"
    headers = {"Accept": "application/vnd.github+json", "User-Agent": "arak-bali-ci"}
    if token := os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN"):
        headers["Authorization"] = f"Bearer {token}"
    url = f"https://api.github.com/repos/skuza-oss/vodka/releases/tags/{a.tag}"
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
        title = re.sub(r"\bVODKA\b", "Arak Bali", name)
        if "Arak Bali" not in title:
            title = f"Arak Bali {title}"
    (a.out / "title.txt").write_text(title[:250], encoding="utf-8")
    print(f"title: {title}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
