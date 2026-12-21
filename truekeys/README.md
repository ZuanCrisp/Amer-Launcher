# TrueKeys in Arak Bali

[TrueKeys](https://github.com/FiveNine/truekeys) by FiveNine (GPL-3.0) gives the game native keyboard and mouse
controls: each key sends the game's own control action for what you are doing (on foot, aiming, driving, flying,
menus) instead of a pretend controller, the mouse turns the camera inside the game, and button prompts show
keycaps.

Arak Bali ships the official, unmodified Windows release pinned in [`pin.json`](pin.json) (`truekeys.exe` and
`truekeys.dll`) under `trainer/truekeys/`.

- **Settings → Game → General → TrueKeys (native keyboard and mouse)**, off by default.
- On **Play** the launcher runs TrueKeys' own installer on the game folder, as its README describes for VODKA:
  `truekeys.exe --install <game folder> --vodka`. That replaces the game's FidelityFX loader with TrueKeys (the
  original is kept beside it), writes `truekeys.ini` and turns VODKA's own keyboard mode off. VODKA already routes
  the mouse through the game window when it finds TrueKeys.
- **Key bindings** (next to the toggle) opens TrueKeys' own app on the Bindings tab: change keys, swap them,
  presets. Saved changes apply within a second while the game runs (`[native]` keys after the game closes).
- Turning it off runs `truekeys.exe --uninstall <game folder>`: the game's files and VODKA's keyboard mode come back.
  Your `truekeys.ini` is kept in `%APPDATA%\app.skuza.vodka\data\arak-bali\` and put back the next time.
- TrueKeys supports **one build of the game** (checked by SHA-256). With another build its installer refuses, the
  launcher log says so, and the game starts without it.
- Windows only.

Problems with TrueKeys itself: [FiveNine/truekeys issues](https://github.com/FiveNine/truekeys/issues). Problems
with how Arak Bali starts it: this repository.
