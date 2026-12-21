# VI Emotes in Arak Bali

[VI Emotes](https://github.com/skicarver522/VI-Emotes) adds a Fortnite-style emote wheel with 157 dances and
emotes (with music), group emotes, a conga line and party mode. It runs on
[VISE](https://github.com/letilav0/VISE) (MIT), the script extender.

- **Settings → Game → General → VI Emotes (emote wheel)**, off by default. Windows only.
- Arak Bali ships the official VISE runner bundle pinned in [`../vise/pin.json`](../vise/pin.json), unchanged, under
  `trainer/vise/`. On **Play** the launcher runs VISE's own installer beside `vodka.exe`
  (`Install-VISE.cmd /install <folder> --menu=vise`, or `--menu=kerosene` when the Kerosene trainer is on too, so
  Kerosene runs through VISE).
- **VI Emotes itself is not in Arak Bali's release.** Its package contains music and animation clips that belong to
  others, so Arak Bali only ships its pin ([`pin.json`](pin.json)). The first time you play with it on, the launcher
  downloads that exact release (about 600 MB) from VI Emotes' own GitHub release, checks its SHA-256 and unpacks it
  beside `vodka.exe` as its README describes. Later plays start right away.
- In game: hold **B** (controller: **D-pad left + R3**) for the wheel. Settings: **Insert → Extensions & Custom
  Menus → VI Emotes**.
- Turning it off removes the VI Emotes files (files you changed are kept) and runs VISE's uninstaller.
- VI Emotes and VISE support the game build `1.0.2.1`.

Problems with VI Emotes or VISE themselves: their own issue trackers. Problems with how Arak Bali installs them:
this repository.
