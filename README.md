<p align="center"><img src="docs/amer-logo.png" width="128" alt="Amer"></p>

# Amer

**Maintainer: [ZuanCrisp](https://github.com/ZuanCrisp)**

> [!NOTE]
> **Archived.** Amer on VODKA is complete at [v0.9.2](https://github.com/ZuanCrisp/Amer-Launcher/releases/tag/v0.9.2) and no longer follows
> new VODKA releases. Its releases stay available. The current edition is
> [Amer LARP](https://github.com/ZuanCrisp/Amer-Launcher/tree/lmb), for larp-more-better.

Amer is a rebranded build of **[VODKA](https://git.gtahub.st/skuza/vodka)** by skuza
(a Windows D3D12 Xbox Series compatibility layer and desktop launcher), with GTA VI Discord Rich Presence and the
Kerosene trainer built in, and on Windows TrueKeys (native keyboard and mouse) and VI Emotes (emote wheel).
**The game runs exactly as with VODKA**: `vodka.exe` and `shader-replace` are the official files of the
matching VODKA release. The only change in `vodka.exe` is the F9 performance overlay's brand: its title VODKA → AMER
(five bytes of one text string) and its V logo → the Amer wine glass (one table of logo coordinates). Data only, no
code ([`scripts/amer/overlay_title.py`](scripts/amer/overlay_title.py)).
The launcher is rebuilt.

**This repository and its releases contain no game files, game code, game assets, saves or caches.**
Supply your own copy of the title. Not affiliated with the game's developer or publisher. Amer is an
independent fan build: it is not made, endorsed or supported by skuza or the VODKA contributors, so please report
Amer problems here, not to VODKA.

## Support VODKA

All the hard work, the runtime that makes the game run, is VODKA's. If Amer is useful to you, please support
skuza: [☕ Ko-fi](https://ko-fi.com/skuza) · [💬 VODKA on Fluxer](https://fluxer.gg/KWtkSeP9).

## What is different from VODKA

| | VODKA | Amer |
| --- | --- | --- |
| Launcher | `vodka-launcher.exe` | `Amer.exe` (Linux: `amer-launcher`), new name and icon |
| Runtime (`vodka.exe`, `shader-replace`) | official | **the same official files**; only the F9 overlay shows AMER and the wine glass logo |
| Logo and themes | VODKA "V", 6 themes | Amer wine glass, black and maroon by default, 9 themes (VODKA 0.8's six plus Zinc, Chalk and Ink from 0.7) |
| Updates | git.gtahub.st + mirrors | this repository, so the launcher always matches the bundled runtime |
| Data folder (saves, `settings.ini`, shader cache, launcher settings) | `%APPDATA%\app.skuza.vodka` | **the same folder**: switching from VODKA keeps everything |
| Discord Rich Presence | – | **Settings → Game → General → Discord Rich Presence (GTA VI)** |
| Trainer / mod menu | – | **Settings → Game → General → Kerosene trainer (mod menu)**, F4 in game |
| Native keyboard and mouse (Windows) | VODKA's own keyboard mode | optional **Settings → Game → General → TrueKeys**, with **Key bindings** to remap |
| Emote wheel (Windows) | – | optional **Settings → Game → General → VI Emotes**, on VISE (downloaded on first Play) |
| Clean install | – | **System → Health → Clean install**: deletes the ticked caches, settings, mods, logs and saves; saves are copied to Downloads and verified first |
| Pre-release updates | stable only | stable by default; tick **Pre-releases** beside *Check for updates* to be offered release candidates too |

Discord Rich Presence is the official, unmodified release of
[michaelpopi1/GTA-VI-Rich-Presence](https://github.com/michaelpopi1/GTA-VI-Rich-Presence)
(radio Listening mode, 160 regions, 323 vehicles, JoySystem covers, runner button) with its own Discord
application and art, so nothing needs uploading. The launcher only adds the on/off toggle and starts and stops it
with the game. Details: [rpc/README.md](rpc/README.md).

The trainer is the official, unmodified release of [ACDevkit/Kerosene](https://github.com/ACDevkit/Kerosene)
(MIT), the all-in-one story-mode mod menu: god mode, 327 vehicles with a mod shop, every weapon, the whole wardrobe,
model changer, teleport to 1,414 places, time and weather, spawner, Spooner and 24 sandbox toys, in 9 languages.
Turn it on, press **Play**, then press **F4** (or **RB + d-pad left**) in the game. Story mode only.
Details: [trainer/README.md](trainer/README.md).

TrueKeys is the official, unmodified Windows release of [FiveNine/truekeys](https://github.com/FiveNine/truekeys)
(GPL-3.0): every key sends the game's own control action for what you are doing (on foot, aiming, driving, flying,
menus) instead of a pretend controller, and button prompts show keycaps. Turn it on and press **Play**: the launcher
runs TrueKeys' own installer on the game folder (it switches VODKA's keyboard mode off while it is on). **Key
bindings** next to the toggle opens TrueKeys' editor. TrueKeys supports one build of the game only.
Details: [truekeys/README.md](truekeys/README.md).

VI Emotes ([skicarver522/VI-Emotes](https://github.com/skicarver522/VI-Emotes)) adds an emote wheel with 157 dances
and emotes with music, on [VISE](https://github.com/letilav0/VISE) (MIT), which Amer bundles. VI Emotes' own
package (music and animation clips that belong to others) is **not** in Amer's releases: the launcher downloads
the pinned release from VI Emotes' GitHub the first time you play with it on, and checks its SHA-256.
Details: [vi-emotes/README.md](vi-emotes/README.md).

## Downloads

Every [release](https://github.com/ZuanCrisp/Amer-Launcher/releases/latest) has the same set of files as VODKA:

| Amer | VODKA | |
| --- | --- | --- |
| `Amer-Setup.exe` | `VODKA-Setup.exe` | Windows installer, per user, no administrator rights |
| `amer-win64.zip` | `vodka-win64.zip` | Windows portable: extract and run `Amer.exe` |
| `amer-linux-x86_64.tar.gz` | `vodka-linux-x86_64.tar.gz` | Linux (only when that VODKA release has one) |
| `SHA256SUMS.txt` | `SHA256SUMS.txt` | hashes, e.g. `Get-FileHash -Algorithm SHA256 .\amer-win64.zip` |

Requirements and game setup are the same as VODKA: see [README-VODKA.md](README-VODKA.md).

## Building releases

Everything runs in one workflow, **Amer** (`.github/workflows/Amer-Vodka.yml`), started by hand: Actions → Amer → Run
workflow. Leave both fields as they are to bring everything up to date. A run with nothing new builds nothing.

- It follows VODKA: every stable release from v0.8.0 on, plus VODKA's newest pre-release while it is ahead of the
  newest stable one. The newest stable one is Latest. Nothing is deleted: older releases stay available.
- For a new VODKA release it ports the newest `patches/<tag>.patch` (three-way merge + launcher UI tests). If the
  launcher changed too much, it opens an issue instead, and the current releases stay.
- The add-ons (Rich Presence, Kerosene, TrueKeys, VISE, VI Emotes) move to their newest official release, checked
  against the project's own SHA-256 list where there is one.
- A release published before its patch, an add-on or the packaging last changed is built again, so every release above
  gets the newest add-ons. The launcher offers such a rebuild of the version it already is as an update.
- Release descriptions are VODKA's own, unchanged apart from an invisible build number; titles say Amer.
- **Tag** builds one VODKA release only. **Rebuild** builds it even if it is up to date.
- When a step fails, an issue has the failing step and the end of its log. [AGENTS.md](AGENTS.md) says how to fix it,
  for people and AI agents.

## Repository layout

| Path | Contents |
| --- | --- |
| everything from VODKA | VODKA v0.7.7 source with the Amer launcher changes applied (for reference; releases use the patches) |
| `patches/<tag>.patch` | the launcher changes for each upstream tag (what CI applies) |
| `rpc/pin.json` | the pinned official Rich Presence release and its SHA-256 |
| `trainer/pin.json` | the pinned official Kerosene release and its SHA-256 |
| `truekeys/pin.json` | the pinned official TrueKeys release and its SHA-256 |
| `vise/pin.json`, `vi-emotes/pin.json` | the pinned VISE bundle (shipped) and VI Emotes release (downloaded by the launcher) |
| `scripts/amer/` | build, port, packaging, installer, release-notes and developer scripts |
| `AGENTS.md` | how to maintain Amer, for people and AI agents (`AGENTS-VODKA.md` is VODKA's own guide) |
| `.github/workflows-upstream-archive/` | VODKA's own workflows, disabled |

## Contributors

| | Role |
| --- | --- |
| [ZuanCrisp](https://github.com/ZuanCrisp) | Maintainer: Amer concept, branding and releases |
| Claude (Anthropic) | Launcher patches, release and auto-update workflows |
| [skuza](https://git.gtahub.st/skuza/vodka) and VODKA contributors | VODKA: the runtime and launcher Amer is built on, and all of the work that makes the game run |
| [michaelpopi1](https://github.com/michaelpopi1/GTA-VI-Rich-Presence) | GTA VI Discord Rich Presence |
| [ACDevkit and the Kerosene contributors](https://github.com/ACDevkit/Kerosene) | Kerosene trainer (built on [ViceHook](https://github.com/0x000NULL/vicehook)) |
| [FiveNine](https://github.com/FiveNine/truekeys) and ClearW0lf | TrueKeys native keyboard and mouse, and its bindings editor |
| [letilav0](https://github.com/letilav0/VISE) and [skicarver522](https://github.com/skicarver522/VI-Emotes) | VISE script extender, VI Emotes |

## License

GPL-3.0, like VODKA and GTA-VI-Rich-Presence. See [LICENSE](LICENSE); the Rich Presence license ships as
`rpc/LICENSE` in every release. Kerosene is MIT-licensed; its license and third-party notices ship unchanged in
`trainer/kerosene/licenses/`. TrueKeys is GPL-3.0; its license and third-party notices ship unchanged as
`trainer/truekeys/LICENSE.txt` and `THIRD-PARTY.txt`. VISE is MIT; its licenses ship unchanged in
`trainer/vise/licenses/`. VODKA is a fork of larp by larpcity.
