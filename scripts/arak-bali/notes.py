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
    ap.add_argument("--rpc-version", default="v1.1.0")
    a = ap.parse_args()
    version = a.tag.lstrip("v")
    text = a.changelog.read_text(encoding="utf-8")
    m = re.search(rf"^## {re.escape(version)}\b.*?(?=^## |\Z)", text, re.S | re.M)
    upstream = m.group(0).strip() if m else f"See the upstream {a.tag} release."
    notes = f"""# Arak Bali {a.tag}

Based on the official VODKA {a.tag} release by skuza ([skuza-oss/vodka](https://github.com/skuza-oss/vodka/releases/tag/{a.tag})).
`vodka.exe` and `shader-replace` are the official files; the only change in `vodka.exe` is the F9 overlay's title and logo (VODKA → ARAK, V → the Arak Bali gate; data only, no code). The launcher is rebuilt.
Maintained by [ZuanCrisp](https://github.com/ZuanCrisp). Not made or supported by skuza; please support VODKA: [Ko-fi](https://ko-fi.com/skuza) · [Fluxer](https://fluxer.gg/KWtkSeP9).

**Arak Bali changes**
- Launcher renamed to **Arak Bali** (`Arak Bali.exe`, Linux: `arak-bali-launcher`), new icon.
- Updates come from this repository (ZuanCrisp/Arak-Bali).
- New toggle **Settings → Game → General → Discord Rich Presence (GTA VI)** (off by default). It starts the bundled,
  unmodified [michaelpopi1/GTA-VI-Rich-Presence](https://github.com/michaelpopi1/GTA-VI-Rich-Presence) {a.rpc_version}
  (`rpc/`) with the game and stops it when the game exits.
- Optional **Kerosene trainer** (story-mode mod menu, F4 in game) and, on Windows, **TrueKeys** (native keyboard and
  mouse, [FiveNine/truekeys](https://github.com/FiveNine/truekeys)) with a **Key bindings** editor and **VI Emotes**
  (emote wheel on VISE; its package is downloaded from [VI-Emotes](https://github.com/skicarver522/VI-Emotes) on first
  Play); all off by default.

**Downloads**
- `Arak-Bali-Setup.exe`: per-user Windows installer (no administrator rights), installs to `%LOCALAPPDATA%\\Arak Bali`.
- `arak-bali-win64.zip`: portable Windows build. Extract to a writable folder and run `Arak Bali.exe`.
- `arak-bali-linux-x86_64.tar.gz`: Linux build (see `linux/README.md` inside).
- Check any download against `SHA256SUMS.txt`, for example `Get-FileHash -Algorithm SHA256 .\\arak-bali-win64.zip`.

---

<details><summary>Upstream VODKA changelog</summary>

{upstream}

</details>
"""
    a.out.write_text(notes, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
