<p align="center"><img src="docs/arak-bali-logo.png" width="128" alt="Arak Bali"></p>

# Arak Bali

**Maintainer: [ZuanCrisp](https://github.com/ZuanCrisp)**

Arak Bali is a rebranded build of **[VODKA](https://github.com/skuza-oss/vodka)** by skuza
(a Windows D3D12 Xbox Series compatibility layer and desktop launcher), with GTA VI Discord Rich Presence and the
Kerosene trainer built in.
**The game runs exactly as with VODKA**: `vodka.exe` and `shader-replace` are the official files of the
matching VODKA release, unchanged. Only the launcher is rebuilt.

**This repository and its releases contain no game files, game code, game assets, saves or caches.**
Supply your own copy of the title. Not affiliated with the game's developer or publisher, or with skuza.

## What is different from VODKA

| | VODKA | Arak Bali |
| --- | --- | --- |
| Launcher | `vodka-launcher.exe` | `Arak Bali.exe` (Linux: `arak-bali-launcher`), new name and icon |
| Runtime (`vodka.exe`, `shader-replace`) | official | **the same official files, unchanged** |
| Updates | skuza-oss/vodka + mirror | this repository only |
| Data folder (saves, `settings.ini`, shader cache, launcher settings) | `%APPDATA%\app.skuza.vodka` | **the same folder**: switching from VODKA keeps everything |
| Sidebar | Fluxer and Ko-fi buttons | removed |
| Discord Rich Presence | – | **Settings → Game & Launcher → Discord Rich Presence (GTA VI)** |
| Trainer / mod menu | – | **Settings → Game & Launcher → Kerosene trainer (mod menu)**, F4 in game |
| Flydigi APEX as DualSense | – | **Settings → Game & Launcher → ApexSenseBridge: Force continuous activation** (Windows) |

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

For Flydigi APEX controllers used as a DualSense through
[ApexSenseBridge](https://github.com/ReynArts/ApexSenseBridge), turn on
**ApexSenseBridge: Force continuous activation** (off by default, Windows only). On **Play** the launcher starts
your installed ApexSenseBridge as `ApexSenseBridgeTray.exe --force-always-on`, ApexSenseBridge's own start option
for Force continuous activation (that run only, never saved), and waits 3 seconds so the game finds the virtual
DualSense from the first frame. ApexSenseBridge is not bundled: install it with its own Setup (it needs its
drivers). It must not be running already, since a running Tray ignores the option; the launcher log says so.
ApexSenseBridge stays open after the game: exit it from its tray icon, which unhides the controller cleanly.

## Downloads

Every [release](https://github.com/ZuanCrisp/Arak-Bali/releases/latest) has the same set of files as VODKA:

| Arak Bali | VODKA | |
| --- | --- | --- |
| `Arak-Bali-Setup.exe` | `VODKA-Setup.exe` | Windows installer, per user, no administrator rights |
| `arak-bali-win64.zip` | `vodka-win64.zip` | Windows portable: extract and run `Arak Bali.exe` |
| `arak-bali-linux-x86_64.tar.gz` | `vodka-linux-x86_64.tar.gz` | Linux (only when that VODKA release has one; v0.7.6 has none) |
| `SHA256SUMS.txt` | `SHA256SUMS.txt` | hashes, e.g. `Get-FileHash -Algorithm SHA256 .\arak-bali-win64.zip` |

Requirements and game setup are the same as VODKA: see [README-VODKA.md](README-VODKA.md).

## Automatic updates

Everything runs in one workflow, **Arak Bali** (`.github/workflows/arak-bali.yml`), every 6 hours or by hand
(Actions → Arak Bali → Run workflow):

- It makes sure the newest two VODKA releases exist here with the current set of files and builds any that are
  missing or outdated, the newest as Latest.
- When skuza publishes a new VODKA release it first ports the newest `patches/<tag>.patch` to it (three-way merge +
  launcher UI tests) and commits `patches/<new tag>.patch`. If the launcher changed too much for an automatic port,
  it opens an issue instead and the current release stays.
- When Michael publishes a new Rich Presence release it updates `rpc/pin.json` and rebuilds the newest release.
- When Kerosene publishes a new release (checked against Kerosene's own SHA-256 list) it updates `trainer/pin.json`
  and rebuilds the newest release.
- **Only two releases are kept**: publishing v0.7.8 as Latest deletes v0.7.6 (release and tag), leaving v0.7.7 and
  v0.7.8. Change `KEEP_RELEASES` in the workflow to keep more.
- **Release descriptions** are the official VODKA release descriptions, unchanged; titles say Arak Bali instead of VODKA.
- Run it by hand with a tag to build only that release, or tick **Rebuild** to rebuild releases that are up to date.

## Repository layout

| Path | Contents |
| --- | --- |
| everything from VODKA | VODKA v0.7.7 source with the Arak Bali launcher changes applied |
| `patches/<tag>.patch` | the launcher changes for each upstream tag (what CI applies) |
| `rpc/pin.json` | the pinned official Rich Presence release and its SHA-256 |
| `trainer/pin.json` | the pinned official Kerosene release and its SHA-256 |
| `scripts/arak-bali/` | prepare, port, brand, packaging, installer and release-notes scripts |
| `.github/workflows-upstream-archive/` | VODKA's own workflows, disabled |

## Contributors

| | Role |
| --- | --- |
| [ZuanCrisp](https://github.com/ZuanCrisp) | Maintainer: Arak Bali concept, branding and releases |
| Claude (Anthropic) | Launcher patches, release and auto-update workflows |
| [skuza](https://github.com/skuza-oss/vodka) and VODKA contributors | VODKA, the runtime and launcher Arak Bali is built on |
| [michaelpopi1](https://github.com/michaelpopi1/GTA-VI-Rich-Presence) | GTA VI Discord Rich Presence |
| [ACDevkit and the Kerosene contributors](https://github.com/ACDevkit/Kerosene) | Kerosene trainer (built on [ViceHook](https://github.com/0x000NULL/vicehook)) |

## License

GPL-3.0, like VODKA and GTA-VI-Rich-Presence. See [LICENSE](LICENSE); the Rich Presence license ships as
`rpc/LICENSE` in every release. Kerosene is MIT-licensed; its license and third-party notices ship unchanged in
`trainer/kerosene/licenses/`. VODKA is a fork of larp by larpcity.
