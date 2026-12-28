<p align="center"><img src="docs/logo.png" width="112" alt="Amer LARP"></p>

# Amer LARP

**Maintainer: [ZuanCrisp](https://github.com/ZuanCrisp)**

Amer's launcher for **[larp-more-better](https://github.com/larp-more-better/larp-more-better)**. The game runs exactly as with
larp-more-better: everything that makes and runs it is its official files, unchanged and checked by SHA-256.
Amer brings the launcher around it.

![Home](docs/home.png)

**This repository and its releases contain no game files, saves or caches.** Bring your own copy of the game. Amer is an
independent fan build, not made or supported by larp-more-better or the game's makers. Problems with Amer belong
[here](https://github.com/ZuanCrisp/Amer-Launcher/issues), not with them.

## Download

From [Releases](https://github.com/ZuanCrisp/Amer-Launcher/releases), the ones called **Amer [Larp]**:

| File | |
| --- | --- |
| `Amer-LARP-Setup.exe` | Installs for your Windows user, without administrator rights |
| `Amer-LARP-win64.zip` | Unpack anywhere and start `Amer-LARP.exe` |

Windows 10 or 11, 64-bit. The files are not signed, so Windows may say "Unknown publisher". Use a folder of its own: do not
unpack it over Amer on VODKA or over larp-more-better.

## The first start

From v0.9 on, larp-more-better makes the game's files on your own PC, from the title files you own. Open **Native Setup**, choose the
folder with those files and press **Prepare to play**. It needs about 65 GB free on the drive where Amer LARP is, takes a while, and can be
paused. You do it once. After an update from Amer LARP v0.8.1 you can keep playing that version's game until the setup is done.

## What it does

| Page | |
| --- | --- |
| **Home** | Play, Native Setup, quality presets, your trophies, and a check of your PC with one-click fixes |
| **Graphics, Display & HDR, Overlay & HUD, Experimental, Pre-Launch** | Every setting of larp-more-better, with search |
| **Controls** | The settings, and **Button layout**: what each controller button does, with keys you can change |
| **Mods** | Amer's add-ons, VISE, and your own mods. Drop files anywhere in the window |
| **Tools** | Saves, shader cache, snapshots, Steam and desktop shortcuts, bug reports, themes, Clean install |

- **Saves.** Saves of Amer on VODKA, larp and larp-more-better are found by themselves. For anything else, **Pick folder**: any
  folder around the saves will do. Your own saves are backed up before every import and restore, and Undo brings them back.
- **Check for updates** is at the bottom left of the window. An update keeps your saves, settings and mods.
- **Clean install** deletes what you tick, after copying your saves to Downloads and checking the copy.
- **Themes.** Violet by default, nine more, and your own colours in Palette Studio.

## Add-ons

All off until you turn them on. They are the official, unmodified releases.

| | |
| --- | --- |
| [Discord Rich Presence](https://github.com/michaelpopi1/GTA-VI-Rich-Presence) | Your region, vehicle and radio station on Discord |
| [Kerosene](https://github.com/ACDevkit/Kerosene) | Story-mode mod menu: F4, or RB + D-pad left |
| [TrueKeys](https://github.com/FiveNine/truekeys) | The game's own keyboard and mouse controls, with key icons |
| [VI Emotes](https://github.com/skicarver522/VI-Emotes) | 157 dances and emotes, downloaded from its own release when you turn it on |
| [VISE](https://github.com/letilav0/VISE) | Script and plugin loader, installed by larp-more-better's own code |

## Good to know

- The menus inside the game (F9 and F10) are larp-more-better's own and say so.
- `larp.exe` has no setting to swap controller buttons. Use Steam Input for that. Keyboard keys can be changed in **Button layout**.
- The launcher is in English.

## Amer on VODKA

It is complete at v0.9.2 and lives on the branch [`vodka`](https://github.com/ZuanCrisp/Amer-Launcher/tree/vodka), with its own README and
releases. Both can be installed side by side.

**Amer Tequila**, the blue one, is built on [Tequila](https://github.com/recompdev/tequila) and lives on the branch
[`tequila`](https://github.com/ZuanCrisp/Amer-Launcher/tree/tequila).

## Thanks and licence

The runner and the launcher's engine are the work of the
[larp-more-better](https://git.gtahub.st/larp-more-better/larp-more-better) contributors. The look comes from Amer's earlier launcher,
which grew out of [VODKA](https://git.gtahub.st/skuza/vodka) by skuza. All of it, and Amer, is under the
[GPL-3.0](LICENSE). The add-ons keep their own licences, which are in the package.

To build it or change it, start with [AGENTS.md](AGENTS.md).
