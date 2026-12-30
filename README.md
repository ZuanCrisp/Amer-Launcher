<p align="center"><img src="docs/logo.png" width="420" alt="Amer Tequila"></p>

<p align="center">
  <a href="https://github.com/ZuanCrisp/Amer-Launcher/tree/main">Amer Launcher</a>:
  <a href="https://github.com/ZuanCrisp/Amer-Launcher/tree/vodka">🔴 Vodka</a> ·
  <a href="https://github.com/ZuanCrisp/Amer-Launcher/tree/lmb">🟣 Larp</a> ·
  <b>🔵 Tequila</b>
</p>

# Amer [Tequila]

**Maintainer: [ZuanCrisp](https://github.com/ZuanCrisp)**

Amer's launcher, in blue, for **[Tequila](https://github.com/recompdev/tequila)** by recompdev and its contributors. The game runs
exactly as with Tequila: `tequila.exe`, its native version and its shaders are the official files, unchanged and checked by SHA-256.

![Play](docs/home.png)

**This repository and its releases contain no game files, saves or caches.** Bring your own copy of the game. Amer is an
independent fan build, not made or supported by Tequila or the game's makers. Problems with Amer belong
[here](https://github.com/ZuanCrisp/Amer-Launcher/issues), not with them.

## Download

From [Releases](https://github.com/ZuanCrisp/Amer-Launcher/releases), the ones called **Amer [Tequila]**:

| File | |
| --- | --- |
| `Amer-Tequila-Setup.exe` | Installs for your Windows user, without administrator rights |
| `Amer-Tequila-win64.zip` | Unpack into a folder of its own and start `Amer-Tequila.exe` |

Windows 10 or 11, 64-bit. Tequila is made for NVIDIA RTX cards. The files are not signed, so Windows may say "Unknown publisher". Do
not unpack it into the game's folder or over another Amer.

## The first start

1. **PC Setup** opens. Choose the game's folder; `tequila.exe` is found by itself.
2. Install what is missing under **Runtimes**.
3. Press **Prepare Shaders**, or **Play**.

Already played? **PC Setup** brings your saves and settings over: **Import from VK** reads Amer [Vodka], and
**Saves** takes any other folder. They are copied, and yours are backed up first.

**Experimental: Native PC renderer** on the Play page makes a Windows program from your own copy of the game. It needs about 10 GB free,
and its first start can take half an hour or more.

## What Amer adds

- The look, the name and the opening. **Settings → Game & Paths** has Tequila's other colour themes too.
- **Mods → Amer add-ons.** All off until you turn them on, and turning one off keeps its files. They are the official, unmodified releases:

  | | |
  | --- | --- |
  | [Kerosene](https://github.com/ACDevkit/Kerosene) | Story-mode mod menu: F4, or RB + D-pad left |
  | [VI Emotes](https://github.com/skicarver522/VI-Emotes) | 157 dances and emotes: hold B, or D-pad left + R3. Downloaded from its own release when you turn it on, about 600 MB. Runs on [VISE](https://github.com/letilav0/VISE), which Tequila has built in |
  | [TrueKeys](https://github.com/FiveNine/truekeys) | The game's own keyboard and mouse controls, with key icons |

  They are made for Tequila's relatives, and their authors have not played them with Tequila yet. If the game does not start, turn them off.
- **Settings → Game & Paths → Clean install** deletes what you tick, after copying your saves to Downloads and checking the copy.
- **Updates** come from this page. Click the version at the top right. Previews are offered only with **Settings → Game & Paths → Pre-releases** on. **Settings → Advanced → Switch Version** goes back to an earlier one. An update keeps your saves, settings and mods.

## Good to know

- The panels inside the game (F1, F9 and F10) are Tequila's own and say so.
- **One folder.** Settings, saves, shaders, logs and mods stand beside `Amer-Tequila.exe`. Data that is still in `%APPDATA%\app.tequila.launcher` is found, and moved there when you say so.
- **Uninstalling** removes all of it, with a copy of your saves in Downloads if you want one. Your game folder is not touched.

## Privacy

Amer sends nothing about you. The launcher goes online for updates here on GitHub, and for what you ask it to download: runtimes, mods,
VI Emotes. Its report of a problem is a file on your own PC. Discord Rich Presence is off until you turn it on. The game's own network
calls are answered on your PC, as in Tequila.

## Thanks and licence

The hard work is that of [Tequila](https://github.com/recompdev/tequila)'s makers and of the projects it stands on, which
`ATTRIBUTION.md` in the package lists. If you like it, [support them](https://buymeacoffee.com/recompdev). All of it, and Amer, is under
the [GPL-3.0](LICENSE). The add-ons keep their own licences, which are in the package.
