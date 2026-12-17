# GTA VI Discord Rich Presence in Arak Bali Launcher

Arak Bali Launcher ships the **official, unmodified** Windows release of
[michaelpopi1/GTA-VI-Rich-Presence](https://github.com/michaelpopi1/GTA-VI-Rich-Presence)
(v1.1.0, GPL-3.0) in the `rpc/` folder of `arak-bali-win64.zip`. The release workflow downloads
`gta6-discord-rpc-windows-x64.zip` and checks its pinned SHA-256 before packaging.

Because nothing is changed, the presence uses Michael's own Discord application
(`1581823566062686361`) with all of its art (logos, region postcards, 25 radio station logos,
characters, JoySystem covers, runner logos) and his default buttons. There is nothing to upload
to the Discord Developer Portal.

## How the launcher uses it

- **Settings → Game & Launcher → Discord Rich Presence (GTA VI)** (off by default).
- On **Play** the launcher starts `rpc/gta6_rpc.exe --config-file rpc/config.json` without a window
  and stops it when the game exits. Discord clears the card when the helper stops.
- Discord, Vesktop or Equibop must be open, with **Activity Privacy → Share my activity** on.
- For live details (region, vehicle, wanted stars, radio, minigames, `F4` menu) install
  [VISE](https://github.com/letilav0/VISE) next to `vodka.exe` and copy `rpc/scripts/discord_rpc.luau`
  into its `scripts` folder. Without VISE the card shows the timer, the latest mission from your saves
  and Driving / Flying / On Foot from `play.log`.
- `rpc/config.json` is your own copy: the launcher's updater never overwrites it.
  Do not run `rpc/install.cmd` as well, or a second copy starts with Windows.

## Updating to a newer Rich Presence release

Change `RPC_VERSION` and `RPC_SHA256` in `.github/workflows/build-release.yml`
(`Get-FileHash -Algorithm SHA256 gta6-discord-rpc-windows-x64.zip`) and run the release workflow.
