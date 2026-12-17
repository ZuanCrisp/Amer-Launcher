# GTA VI Discord Rich Presence for Arak Bali Launcher

This folder is the Discord Rich Presence helper that Arak Bali Launcher starts
when **Settings → Game & Launcher → Discord Rich Presence (GTA VI)** is on.
It is based on [michaelpopi1/GTA-VI-Rich-Presence](https://github.com/michaelpopi1/GTA-VI-Rich-Presence)
v1.1.0 (GPL-3.0, see `LICENSE`).

## How it works

1. Turn on the toggle in the launcher and press **Play**.
2. The launcher starts `rpc/arak-rpc.exe` without a window. The helper waits for `vodka.exe`,
   shows the presence on your Discord profile and clears it when you quit.
   It then exits by itself, so nothing keeps running.
3. Discord, Vesktop or Equibop must be open. In Discord, turn on
   **User Settings → Activity Privacy → Share my activity**.

Without VISE the card still shows the session timer, the latest story mission and %
from your saves, and Driving / Flying / Cutscene / On Foot from `play.log`.
For live details (region postcards, vehicles, speed, wanted stars, radio "Listening" mode,
minigames, character icons and the in-game `F4` menu), install
[VISE](https://github.com/letilav0/VISE) next to `vodka.exe` so you have a `scripts` folder,
then copy `rpc/scripts/discord_rpc.luau` into that `scripts` folder.

## Settings (`config.json`)

| Key | Arak Bali value |
| --- | --- |
| `application_id` | `1582940139783458899` (Arak Bali Discord application) |
| `buttons` | `[]` – the upstream "Get GTA VI RPC Mod" and VISE buttons are removed |
| `display.show_button_2` / `button_2_use_runner` | `true` – one runner button |
| `runners.vodka` | **Arak Bali Launcher** → https://github.com/ZuanCrisp/Arak-Bali |
| `runners.larp` | **LarpCity Runner** → https://github.com/ZuanCrisp/Arak-Bali |
| `check_updates` | `false` – the launcher updates this helper |

The helper reloads `config.json` while it runs. An in-app update never overwrites it.
Delete it to get the defaults back.

Test without the game: open a terminal in this folder and run `arak-rpc.exe --test`
(shows a sample card for 15 seconds) or `arak-rpc.exe --status`.

## Discord Developer Portal assets

Upload these under **Rich Presence → Art Assets** of application `1582940139783458899`.
The **name must match exactly** (lowercase). 1024×1024 PNG works for all of them.
A key that is not uploaded just shows no picture; nothing breaks.

| Asset name | Used for |
| --- | --- |
| `runner_arakbali` | Runner logo (file: `discord-assets/runner_arakbali.png`) |
| `gtavi_1` | Large image 1 – Full Logo (default) |
| `gtavi_2` | Large image 2 – VI Logo |
| `gtavi_3` | Large image 3 – Cover Art |
| `gtavi_4` | Large image 4 – Mono VI |
| `region_vice_city` | Region postcard – Vice City |
| `region_leonida_keys` | Region postcard – Leonida Keys |
| `region_grassrivers` | Region postcard – Grassrivers |
| `region_port_gellhorn` | Region postcard – Port Gellhorn |
| `region_ambrosia` | Region postcard – Ambrosia |
| `region_mount_kalaga` | Region postcard – Mount Kalaga |
| `jason` | Character icon – Jason |
| `lucia` | Character icon – Lucia |
| `together` | Character icon – Jason & Lucia |
| `game_tenebrae_lux` | JoySystem cover – Tenebrae Lux |
| `game_street_trash_3` | JoySystem cover – Street Trash 3 |
| `game_time_jackers` | JoySystem cover – Time Jackers |
| `radio_afrobank_fm` | Radio – Afrobank FM |
| `radio_back_country` | Radio – Back Country Radio |
| `radio_the_chamber` | Radio – The Chamber 106.6 |
| `radio_circoloco` | Radio – Circoloco Records Radio |
| `radio_cocoteo_fm` | Radio – Cocoteo FM |
| `radio_dirty_south_classics` | Radio – Dirty South Classics |
| `radio_emotion` | Radio – Emotion 98.3 |
| `radio_flash_fm` | Radio – Flash FM |
| `radio_gloriana_blues` | Radio – Gloriana Blues Radio |
| `radio_honey_fm` | Radio – Honey FM |
| `radio_kaleidoscope` | Radio – Kaleidoscope FM |
| `radio_la_ola` | Radio – Radio La Ola |
| `radio_leonida_jazz` | Radio – Leonida Jazz Radio |
| `radio_mudclub` | Radio – Thrillbilly Mud Club Radio |
| `radio_on_u` | Radio – Radio On-U |
| `radio_stockyard_fm` | Radio – Stockyard FM |
| `radio_symphony_fm` | Radio – Symphony FM |
| `radio_thevault` | Radio – The Vault |
| `radio_the_wipe` | Radio – The Wipe |
| `radio_vcrr` | Radio – VCRR |
| `radio_vice_city_fm` | Radio – Vice City FM |
| `radio_v_rock` | Radio – V-Rock |
| `radio_wktt` | Radio – WKTT |
| `radio_worldwide_fm` | Radio – Worldwide FM |
| `radio_laperle` | Radio – Media Player / The Sniper of La Perle |

Only `runner_arakbali` is included here (original artwork made for Arak Bali).
The game logos, cover art, characters and radio station logos belong to the game's publisher
and are not part of this repository: use your own images for those names.
