"""Use the official Vodka Continued release description for the Amer release.

  python upstream_notes.py --tag v1.1.2 --out dist [--fallback dist/notes.md]

Writes <out>/notes.md (a few lines of Amer's, then the release description, unchanged) and
<out>/title.txt (the release title with "Vodka Continued" replaced by "Amer [Vodka]").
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


def intro(tag: str, page: str) -> str:
    return f"""**Amer {tag}** is [Vodka Continued {tag[1:]}]({page}/releases/tag/vodka-continued-{tag[1:]}) by ClemEsBot1 and its contributors, which goes on from VODKA 0.9.2 by skuza, with Amer's launcher and add-ons. The game program is their official file.

- **Amer sends no crash reports.** Where the text below mentions **Send a report**, use [Amer's issues](https://github.com/ZuanCrisp/Amer-Launcher/issues) instead.
- Coming from Amer v0.9.2: **Check for updates** in the launcher is enough. Saves, settings and mods stay.
- The file names below are of their own downloads. Amer's are `Amer-Setup.exe`, `amer-win64.zip` and `amer-linux-x86_64.tar.gz`.

---

"""


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--tag", required=True)
    ap.add_argument("--out", type=Path, required=True)
    a = ap.parse_args()
    a.out.mkdir(parents=True, exist_ok=True)
    title = f"Amer [Vodka] {a.tag}"
    # VODKA's own server, not GitHub: never send a GitHub token there.
    headers = {"Accept": "application/json", "User-Agent": "amer-ci"}
    host = os.environ.get("VODKA_HOST") or "https://git.gtahub.st"
    repo = os.environ.get("VODKA_REPO") or "ClemEsBot1/vodka-continued"
    url = f"{host}/api/v1/repos/{repo}/releases/tags/vodka-continued-{a.tag[1:]}"
    try:
        with urllib.request.urlopen(urllib.request.Request(url, headers=headers), timeout=60) as resp:
            release = json.load(resp)
    except Exception as error:  # keep the generated notes rather than fail the release
        print(f"warning: could not read the VODKA {a.tag} release ({error}); keeping the generated notes")
        (a.out / "title.txt").write_text(title, encoding="utf-8")
        return 0
    body = release.get("body") or ""
    if body.strip():
        (a.out / "notes.md").write_text(intro(a.tag, f"{host}/{repo}") + body, encoding="utf-8")
        print(f"notes: VODKA {a.tag} release description ({len(body)} characters)")
    else:
        print("warning: the VODKA release has no description; keeping the generated notes")
    name = (release.get("name") or "").strip()
    if name:
        title = re.sub(r"\b(?:Vodka Continued|VODKA) v?(?=\d)", "Amer [Vodka] v", name)
        if "Amer" not in title:
            title = f"Amer [Vodka] {title}"
    (a.out / "title.txt").write_text(title[:250], encoding="utf-8")
    print(f"title: {title}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
