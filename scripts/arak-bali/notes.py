"""Write release notes: Arak Bali header + the upstream CHANGELOG section for the tag."""

from __future__ import annotations

import argparse
import re
from pathlib import Path


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--tag", required=True)
    ap.add_argument("--changelog", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    a = ap.parse_args()
    version = a.tag.lstrip("v")
    text = a.changelog.read_text(encoding="utf-8")
    m = re.search(rf"^## {re.escape(version)}\b.*?(?=^## |\Z)", text, re.S | re.M)
    upstream = m.group(0).strip() if m else f"See the upstream {a.tag} release."
    notes = f"""# Arak Bali Launcher {a.tag}

Based on the official VODKA {a.tag} release by skuza ([skuza-oss/vodka](https://github.com/skuza-oss/vodka/releases/tag/{a.tag})).
`vodka.exe` and `shader-replace` are the official files, unchanged. Only the launcher is rebuilt.

**Arak Bali changes**
- Launcher renamed to **Arak Bali Launcher** (`arak-bali-launcher.exe`), new icon.
- Updates come from this repository (ZuanCrisp/Arak-Bali).
- Donation and community buttons removed from the sidebar.
- New toggle **Settings → Game & Launcher → Discord Rich Presence (GTA VI)** (off by default). It starts the bundled,
  unmodified [michaelpopi1/GTA-VI-Rich-Presence](https://github.com/michaelpopi1/GTA-VI-Rich-Presence) v1.1.0
  (`rpc/gta6_rpc.exe`) with the game and stops it when the game exits.

**Install**: download `arak-bali-win64.zip` and `SHA256SUMS.txt`, check the hash with
`Get-FileHash -Algorithm SHA256 .\\arak-bali-win64.zip`, extract to a writable folder and run `arak-bali-launcher.exe`.

---

<details><summary>Upstream VODKA changelog</summary>

{upstream}

</details>
"""
    a.out.write_text(notes, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
