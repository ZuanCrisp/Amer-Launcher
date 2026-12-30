"""Write release notes: Amer header + the upstream CHANGELOG section for the tag."""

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
    upstream = m.group(0).strip() if m else f"See the release of Vodka Continued {version}."
    notes = f"""# Amer {a.tag}

Based on the official release of [Vodka Continued](https://git.gtahub.st/ClemEsBot1/vodka-continued/releases/tag/vodka-continued-{version}) by ClemEsBot1, which goes on from VODKA by skuza.
`vodka.exe` (their `vodka-continued.exe`) and `shader-replace` are the official files; the only change in it is the name and logo on the F9 and F10 panels (data only, no code). The launcher is rebuilt and sends no crash reports.
Maintained by [ZuanCrisp](https://github.com/ZuanCrisp). Not made or supported by either of them.

**Amer changes**
- Launcher renamed to **Amer** (`Amer.exe`, Linux: `amer-launcher`), new icon.
- Updates come from this repository (ZuanCrisp/Amer-Launcher).
- New toggle **Settings → Game → General → Discord Rich Presence (GTA VI)** (off by default). It starts the bundled,
  unmodified [michaelpopi1/GTA-VI-Rich-Presence](https://github.com/michaelpopi1/GTA-VI-Rich-Presence) {a.rpc_version}
  (`rpc/`) with the game and stops it when the game exits.
- Optional **Kerosene trainer** (story-mode mod menu, F4 in game) and, on Windows, **TrueKeys** (native keyboard and
  mouse, [FiveNine/truekeys](https://github.com/FiveNine/truekeys)) with a **Key bindings** editor and **VI Emotes**
  (emote wheel on VISE; its package is downloaded from [VI-Emotes](https://github.com/skicarver522/VI-Emotes) on first
  Play); all off by default.
- New on Windows, off by default: **Iron Man** ([VIronMan](https://github.com/ApolloVulpez/VIronMan) by ApolloVulpez, closed
  source). It is not in this download: the launcher fetches it from its author's page on first Play. Not tested with this
  runner yet.

**Downloads**
- `Amer-Setup.exe`: per-user Windows installer (no administrator rights), installs to `%LOCALAPPDATA%\\Amer`.
- `amer-win64.zip`: portable Windows build. Extract to a writable folder and run `Amer.exe`.
- `amer-linux-x86_64.tar.gz`: Linux build (see `linux/README.md` inside).
- Check any download against `SHA256SUMS.txt`, for example `Get-FileHash -Algorithm SHA256 .\\amer-win64.zip`.

---

<details><summary>Changelog of Vodka Continued</summary>

{upstream}

</details>
"""
    a.out.write_text(notes, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
