<p align="center"><img src="docs/arak-bali-logo.png" width="128" alt="Arak Bali"></p>

# Arak Bali

**Maintainer: [ZuanCrisp](https://github.com/ZuanCrisp)**

Arak Bali is a rebranded build of **[VODKA](https://github.com/skuza-oss/vodka)** by skuza
(a Windows D3D12 Xbox Series compatibility layer and desktop launcher), with GTA VI Discord Rich Presence built in.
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
| Sidebar | Fluxer and Ko-fi buttons | removed |
| Discord Rich Presence | – | **Settings → Game & Launcher → Discord Rich Presence (GTA VI)** |

Discord Rich Presence is the official, unmodified release of
[michaelpopi1/GTA-VI-Rich-Presence](https://github.com/michaelpopi1/GTA-VI-Rich-Presence)
(radio Listening mode, 160 regions, 323 vehicles, JoySystem covers, runner button) with its own Discord
application and art, so nothing needs uploading. The launcher only adds the on/off toggle and starts and stops it
with the game. Details: [rpc/README.md](rpc/README.md).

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

- **`auto-update.yml`** runs every 6 hours (or Actions → Auto update → Run workflow). It makes sure the newest two
  VODKA releases exist here with the current set of files and builds any that are missing or outdated, the newest
  as Latest. When skuza publishes a new VODKA release it first ports the newest `patches/<tag>.patch` to it
  (three-way merge + launcher UI tests) and commits `patches/<new tag>.patch`; if the launcher changed too much for an
  automatic port, it opens an issue instead and the current release stays. When Michael publishes a new Rich
  Presence release it updates `rpc/pin.json` and rebuilds the newest release.
- **Release descriptions** are the official VODKA release descriptions, unchanged; titles say Arak Bali instead of VODKA.
- **Only two releases are kept**: the newest and the one before it. Publishing v0.7.8 as Latest deletes v0.7.6
  (release and tag), leaving v0.7.7 and v0.7.8. Change `KEEP_RELEASES` in `build-release.yml` to keep more.
- **`build-release.yml`** builds and publishes one tag (Actions → Run workflow → tag). A push to `main` builds
  v0.7.6 and v0.7.7 as a check without publishing.

## Repository layout

| Path | Contents |
| --- | --- |
| everything from VODKA | VODKA v0.7.7 source with the Arak Bali launcher changes applied |
| `patches/<tag>.patch` | the launcher changes for each upstream tag (what CI applies) |
| `rpc/pin.json` | the pinned official Rich Presence release and its SHA-256 |
| `scripts/arak-bali/` | prepare, port, brand, packaging, installer and release-notes scripts |
| `.github/workflows-upstream-archive/` | VODKA's own workflows, disabled |

## Contributors

| | Role |
| --- | --- |
| [ZuanCrisp](https://github.com/ZuanCrisp) | Maintainer: Arak Bali concept, branding and releases |
| Claude (Anthropic) | Launcher patches, release and auto-update workflows |
| [skuza](https://github.com/skuza-oss/vodka) and VODKA contributors | VODKA, the runtime and launcher Arak Bali is built on |
| [michaelpopi1](https://github.com/michaelpopi1/GTA-VI-Rich-Presence) | GTA VI Discord Rich Presence |

## License

GPL-3.0, like VODKA and GTA-VI-Rich-Presence. See [LICENSE](LICENSE); the Rich Presence license ships as
`rpc/LICENSE` in every release. VODKA is a fork of larp by larpcity.
