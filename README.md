<p align="center"><img src="docs/amer-logo.png" width="128" alt="Amer Vodka"></p>

<p align="center">
  <a href="https://github.com/ZuanCrisp/Amer-Launcher/tree/main">Amer Launcher</a>:
  <b>🔴 Vodka</b> ·
  <a href="https://github.com/ZuanCrisp/Amer-Launcher/tree/lmb">🟣 Larp</a> ·
  <a href="https://github.com/ZuanCrisp/Amer-Launcher/tree/tequila">🔵 Tequila</a>
</p>

# Amer [Vodka]

**Maintainer: [ZuanCrisp](https://github.com/ZuanCrisp)**

> [!NOTE]
> From **v1.1.2** on, Amer is built on [Vodka Continued](https://git.gtahub.st/ClemEsBot1/vodka-continued), which goes on from VODKA v0.9.2
> after skuza stopped. If you have Amer v0.9.2, **Check for updates** in the launcher is enough.

Amer is a rebranded build of **[Vodka Continued](https://git.gtahub.st/ClemEsBot1/vodka-continued)** by ClemEsBot1 and its
contributors, the maintained version of VODKA by skuza (a Windows D3D12 Xbox Series compatibility layer and desktop launcher), with GTA VI Discord Rich Presence and the
Kerosene trainer built in, and on Windows TrueKeys (native keyboard and mouse) and VI Emotes (emote wheel).
**The game runs exactly as with Vodka Continued**: `vodka.exe` (their `vodka-continued.exe`) and `shader-replace` are the
official files of the matching release. The only change in it is the name and logo on the F9 and F10 panels. Data only, no
code ([`scripts/amer/overlay_title.py`](scripts/amer/overlay_title.py)).
The launcher is rebuilt.

![Play](docs/play.webp)

**This repository and its releases contain no game files, game code, game assets, saves or caches.**
Supply your own copy of the title. Not affiliated with the game's developer or publisher. Amer is an
independent fan build: it is not made, endorsed or supported by skuza, ClemEsBot1 or the contributors, so please report
Amer problems here, not to them.

## Privacy

Amer sends nothing about you. The crash reports that Vodka Continued's own launcher can send are not in Amer's. The game itself can only
reach your own PC: the program blocks every other connection it tries. The launcher goes online to look for updates here on GitHub, and
to download what you ask for: runtimes, VI Emotes, Iron Man, updates of your mods. Discord Rich Presence talks to Discord while it is on.

## Credits

All the hard work, the program that makes the game run, is theirs: skuza's VODKA ([Ko-fi](https://ko-fi.com/skuza)), and since then
[Vodka Continued](https://git.gtahub.st/ClemEsBot1/vodka-continued) by ClemEsBot1 and its contributors.

## What is different from Vodka Continued

| | Vodka Continued | Amer |
| --- | --- | --- |
| Launcher | `vodka-continued-launcher.exe` | `Amer.exe` (Linux: `amer-launcher`), new name and icon |
| Runtime (`vodka.exe`, `shader-replace`) | official | **the same official files**; only F9 and F10 show AMER and the wine glass logo |
| Logo and themes | theirs, 6 themes | Amer wine glass, black and maroon by default, 9 themes |
| Updates | git.gtahub.st | this repository, so the launcher always matches the bundled runtime |
| Data folder (saves, `settings.ini`, shader cache, launcher settings) | `%APPDATA%\app.skuza.vodka` | **beside `Amer.exe`**: one folder for everything. Data in the old folder is found, and moved there when you say so |
| Uninstalling | the program | everything, with a copy of your saves in Downloads if you want one |
| Discord Rich Presence | – | **Settings → Game → General → Discord Rich Presence (GTA VI)** |
| Trainer / mod menu | – | **Settings → Game → General → Kerosene trainer (mod menu)**, F4 in game |
| Native keyboard and mouse (Windows) | VODKA's own keyboard mode | optional **Settings → Game → General → TrueKeys**, with **Key bindings** to remap |
| Emote wheel (Windows) | – | optional **Settings → Game → General → VI Emotes**, on VISE (downloaded on first Play) |
| Iron Man suit (Windows) | – | optional **Settings → Game → General → Iron Man (VIronMan)**, on VISE (downloaded on first Play). Not tested with this runner yet |
| Clean install | – | **System → Health → Clean install**: deletes the ticked caches, settings, mods, logs and saves; saves are copied to Downloads and verified first |
| Updates and other versions | Vodka Continued's releases | Amer's releases, with the same **Stable** and **Beta** choice under the version number |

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

Iron Man is [VIronMan](https://github.com/ApolloVulpez/VIronMan) by ApolloVulpez, also on VISE. It is **closed source** and not part of
Amer's releases: with the switch on, the first Play downloads the pinned release from its author's page (19 MB) and checks its SHA-256.
**Pick the arc reactor in the game's weapon wheel first** (hold **Tab** or **LB**, the slot with the binoculars). Without it, the suit button does nothing. Then:

| | Keyboard and mouse | Controller |
| --- | --- | --- |
| Suit on / off | **U** | **D-pad down + R3** |
| Take off / land | double tap **Space**, or **O** | double tap jump, or **RB + D-pad down** |
| Weapon wheel, aim, fire | **Tab**, right and left mouse | **LB**, **LT**, **RT** |
| Scanner | **P** | **D-pad right + R3** |
| Helmet display | **F7** | not set |

These are Amer's, because VIronMan's own are taken: N is the horn, L3 + R3 is Focus, F8 is a camera switch of the runner, and LB + RB and R3 belong to VISE and VI Emotes.
**Settings → Game → Iron Man → Buttons and help** changes them, says when a button is taken, and tells whether the mod ran in the last game.
The rest is in `plugins/VIronMan.ini`, beside `vodka.exe`, and a file you changed is kept.

## Downloads

Every [release](https://github.com/ZuanCrisp/Amer-Launcher/releases) called **Amer [Vodka]** has these files:

| File | |
| --- | --- |
| `Amer-Setup.exe` | Windows installer, per user, no administrator rights |
| `amer-win64.zip` | Windows portable: extract and run `Amer.exe` |
| `amer-linux-x86_64.tar.gz` | Linux (only when that release has one) |
| `SHA256SUMS.txt` | hashes, e.g. `Get-FileHash -Algorithm SHA256 .\amer-win64.zip` |

Requirements and game setup are the same as Vodka Continued: see [its README](https://git.gtahub.st/ClemEsBot1/vodka-continued).

## Building releases

"VODKA" below is Vodka Continued.

Everything runs in one workflow, **Amer Vodka** (`.github/workflows/Amer-Vodka.yml`), started by hand: Actions → Amer Vodka → Run
workflow. It brings everything up to date by itself. A run with nothing new builds nothing.

- It follows Vodka Continued: every stable release from v1.1.2 on, plus its newest pre-release while it is ahead of the
  newest stable one. Nothing is deleted: older releases stay available.
- For a new VODKA release it ports the newest `patches/<tag>.patch` (three-way merge + launcher UI tests). If the
  launcher changed too much, it opens an issue instead, and the current releases stay.
- The add-ons (Rich Presence, Kerosene, TrueKeys, VISE, VI Emotes) move to their newest official release, checked
  against the project's own SHA-256 list where there is one.
- A published release is never replaced, unless the box for building the newest version again is ticked. The launcher offers such a
  rebuild of the version it already is as an update.
- Release descriptions are Vodka Continued's own after a few lines of Amer's; titles say Amer [Vodka].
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
| skuza and VODKA contributors | VODKA: the runtime and launcher Amer is built on, and all of the work that makes the game run |
| [michaelpopi1](https://github.com/michaelpopi1/GTA-VI-Rich-Presence) | GTA VI Discord Rich Presence |
| [ACDevkit and the Kerosene contributors](https://github.com/ACDevkit/Kerosene) | Kerosene trainer (built on [ViceHook](https://github.com/0x000NULL/vicehook)) |
| [FiveNine](https://github.com/FiveNine/truekeys) and ClearW0lf | TrueKeys native keyboard and mouse, and its bindings editor |
| [letilav0](https://github.com/letilav0/VISE) and [skicarver522](https://github.com/skicarver522/VI-Emotes) | VISE script extender, VI Emotes |
| [ApolloVulpez](https://github.com/ApolloVulpez/VIronMan) | VIronMan (Iron Man) |

## License

GPL-3.0, like VODKA and GTA-VI-Rich-Presence. See [LICENSE](LICENSE); the Rich Presence license ships as
`rpc/LICENSE` in every release. Kerosene is MIT-licensed; its license and third-party notices ship unchanged in
`trainer/kerosene/licenses/`. TrueKeys is GPL-3.0; its license and third-party notices ship unchanged as
`trainer/truekeys/LICENSE.txt` and `THIRD-PARTY.txt`. VISE is MIT; its licenses ship unchanged in
`trainer/vise/licenses/`. VODKA is a fork of larp by larpcity.
