<p align="center"><img src="docs/arak-bali-logo.png" width="128" alt="Arak Bali Launcher"></p>

# Arak Bali Launcher

Arak Bali Launcher is a rebranded build of **[VODKA](https://github.com/skuza-oss/vodka)** by skuza
(a Windows D3D12 Xbox Series compatibility layer and desktop launcher), with GTA VI Discord Rich Presence built in.

**This repository and its release ZIP contain no game files, game code, game assets, saves or caches.**
Supply your own copy of the title. Not affiliated with the game's developer or publisher, or with skuza.

## What is different from VODKA

| | VODKA | Arak Bali Launcher |
| --- | --- | --- |
| Launcher | `vodka-launcher.exe` | `arak-bali-launcher.exe`, new name and icon |
| Runtime (`vodka.exe`, `shader-replace`) | official | **the same official files, unchanged** |
| Updates | skuza-oss/vodka + mirror | this repository only |
| Sidebar | Fluxer and Ko-fi buttons | removed |
| Discord Rich Presence | – | **Settings → Game & Launcher → Discord Rich Presence (GTA VI)** |

Discord Rich Presence is the official, unmodified release of
[michaelpopi1/GTA-VI-Rich-Presence](https://github.com/michaelpopi1/GTA-VI-Rich-Presence) v1.1.0
(radio Listening mode, 160 regions, 323 vehicles, JoySystem covers, runner button) with its own Discord
application and art, so nothing needs uploading. The launcher only adds the on/off toggle and starts and stops it
with the game. Details: [rpc/README.md](rpc/README.md).

## Install (Windows 10/11 x64)

1. Open [Releases](https://github.com/ZuanCrisp/Arak-Bali/releases/latest) and download `arak-bali-win64.zip` and `SHA256SUMS.txt`.
2. Check the hash: `Get-FileHash -Algorithm SHA256 .\arak-bali-win64.zip` must match `SHA256SUMS.txt`.
3. Extract to a writable folder outside the game folder and run `arak-bali-launcher.exe`.
4. Follow the VODKA requirements and setup in [README-VODKA.md](README-VODKA.md) (GPU, runtimes, game folder).

Optional: turn on **Discord Rich Presence (GTA VI)** in **Settings → Game & Launcher**. Discord must be open.

## Repository layout

| Path | Contents |
| --- | --- |
| everything from VODKA | VODKA v0.7.7 source with the Arak Bali launcher changes applied |
| `patches/<tag>.patch` | the launcher changes for each upstream tag (what CI applies) |
| `rpc/` | notes on the bundled Rich Presence release (downloaded by CI, SHA-256 pinned) |
| `scripts/arak-bali/` | packaging and release-notes scripts |
| `.github/workflows/build-release.yml` | builds and publishes a release (Actions → Run workflow → tag) |
| `.github/workflows/cleanup-old-releases.yml` | one-time removal of the old Larp mirror releases, tags and branches |
| `.github/workflows-upstream-archive/` | VODKA's own workflows, disabled |

## Build a release

Actions → **Build Arak Bali release** → Run workflow → enter the upstream tag (for example `v0.7.7`).
The workflow clones skuza-oss/vodka at that tag, applies `patches/<tag>.patch`, downloads the official
`vodka-win64.zip` (SHA-256 checked), builds only the launcher (paired with the official `vodka.exe` build ID),
adds the official Rich Presence release under `rpc/`, then publishes `arak-bali-win64.zip` and `SHA256SUMS.txt`.
A new upstream tag needs its own `patches/<tag>.patch` first.

## License

GPL-3.0, like VODKA and GTA-VI-Rich-Presence. See [LICENSE](LICENSE); the Rich Presence license ships as `rpc/LICENSE` in the release ZIP.
Credits: VODKA by skuza and contributors, larp by larpcity, GTA VI Rich Presence by michaelpopi1.
