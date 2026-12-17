# GTA VI Discord Rich Presence in Arak Bali Launcher

Arak Bali ships the **official, unmodified** Windows and Linux releases of
[michaelpopi1/GTA-VI-Rich-Presence](https://github.com/michaelpopi1/GTA-VI-Rich-Presence)
(GPL-3.0; the version pinned in `rpc/pin.json`, now v1.1.0) in the `rpc/` folder of every release. The release workflow downloads
`gta6-discord-rpc-windows-x64.zip` (Windows ZIP and installer) and `gta6-discord-rpc-linux.tar.gz`
(Linux, run with the system `python3`) and checks the SHA-256 pinned in `rpc/pin.json` before packaging.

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

Automatic: the Arak Bali workflow updates `rpc/pin.json`. By hand: change `version` and `sha256` in `rpc/pin.json`
(`Get-FileHash -Algorithm SHA256 gta6-discord-rpc-windows-x64.zip`) and run the release workflow.
