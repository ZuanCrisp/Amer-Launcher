# Kerosene trainer in Arak Bali Launcher

Arak Bali ships the **official, unmodified** release of [ACDevkit/Kerosene](https://github.com/ACDevkit/Kerosene)
(MIT, copyright ACDevkit and the Kerosene contributors; the version pinned in `trainer/pin.json`, now v0.13.0-alpha)
in the `trainer/kerosene/` folder of every release: the `Kerosene-<version>-larp.zip` that Kerosene publishes for
larp and its forks, Vodka included. The release workflow checks its SHA-256 against `trainer/pin.json` and against
Kerosene's own published SHA-256 list before packaging.

Kerosene is a story-mode mod menu: player options (god mode, wanted level, super jump, noclip, cash...), model
changer, wardrobe, every weapon with Customize Weapons, 327 vehicles with a mod shop, spawner, teleport, time and
weather, Spooner, sandbox toys, search and favorites, in 9 languages. Full list: Kerosene's
[README](https://github.com/ACDevkit/Kerosene#features). It never touches online play.

## How the launcher uses it

- **Settings → Game & Launcher → Kerosene trainer (mod menu)** (off by default).
- On **Play** with the toggle on, the launcher installs Kerosene the way Kerosene's `INSTALL.txt` describes for Vodka:
  `bin\xinput1_4.dll` beside `vodka.exe` and the `mods` folder (`ViceHook.dll`, `Kerosene.asi`, `Kerosene\`) next to
  it. VODKA's own mods loader loads `mods\ViceHook.dll` as well, as it does for any ViceHook install.
- In the game press **F4** (or **RB + d-pad left** on a pad). Under Vodka Kerosene also uses F3 (clean recording),
  F2 (Ghost Observer), F11 (noclip), F12 (first person) and F1 (Spooner); change them in the menu under
  **Settings → Hotkeys**.
- With the toggle off, the next **Play** removes `xinput1_4.dll`, `mods\ViceHook.dll` and `mods\Kerosene.asi` again.
  `mods\Kerosene\` (with Kerosene's own `settings.ini`) stays, so your settings come back when you turn it on.

Only files the launcher installed and that are still unchanged are replaced or removed; it records them in
`mods\Kerosene\arak-bali-installed.json`. It never touches:

- a Kerosene you installed or updated yourself (for example with Kerosene's `update.bat`): the launcher keeps it and
  says so in the log;
- VISE's own `xinput1_4.dll` (with `vise_core.dll` beside `vodka.exe`, Kerosene loads through the mods folder instead);
- a file you turned off in **Mods** (`.off` / `.disabled`);
- `ViceHook.dll` and `xinput1_4.dll` while other ViceHook plugins (`.asi`) are in `mods`.

Known limit: Kerosene's **Vehicle Pictures** finds the game folder through VODKA's own launcher settings. With Arak
Bali, set `game_folder=` in `mods\Kerosene\settings.ini` if the menu says the picture store was not found.

## Updating to a newer Kerosene release

Automatic: the Arak Bali workflow updates `trainer/pin.json` when Kerosene publishes a release with a larp zip and a
SHA-256 list that matches it, and rebuilds the newest release. By hand: change `version`, `asset`, `sums` and
`sha256` in `trainer/pin.json` and run the release workflow.
