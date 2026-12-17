"""Apply the Arak Bali names to tauri.conf.json of an upstream VODKA checkout.

Kept out of patches/*.patch on purpose: these lines sit next to the version
number, which changes every release, so a patch hunk there would never port
cleanly to a new tag.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

REPLACEMENTS = [
    (r'"productName":\s*"VODKA"', '"productName": "Arak Bali Launcher"'),
    (r'"identifier":\s*"app\.skuza\.vodka"', '"identifier": "id.zuancrisp.arakbali"'),
    (r'"title":\s*"VODKA"', '"title": "Arak Bali Launcher"'),
]


def main() -> int:
    conf = Path(sys.argv[1]) / "launcher" / "src-tauri" / "tauri.conf.json"
    text = conf.read_text(encoding="utf-8")
    for pattern, replacement in REPLACEMENTS:
        text, count = re.subn(pattern, replacement, text)
        already = replacement in text
        if count == 0 and not already:
            sys.exit(f"{conf}: no match for {pattern}")
    conf.write_text(text, encoding="utf-8")
    print(f"branded {conf}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
