# Working on Amer LARP

Guide for any AI agent (or person) maintaining this branch. `CLAUDE.md` points here.

## What this is

[ZuanCrisp](https://github.com/ZuanCrisp)'s launcher for [larp-more-better](https://git.gtahub.st/larp-more-better/larp-more-better) (LMB, GPL-3.0).
From v0.9 on LMB makes the game, `larp.exe`, on the player's PC (**Native Setup**), with its official tools, which we ship unchanged. The launcher is LMB's own launcher code with another window: Amer's.
Branch `lmb`. The other editions are the branches `vodka` (Amer [Vodka], on Vodka Continued) and `tequila` (Amer [Tequila]), each with its own workflow, guide
and README. `main` is the front page.

## Rules

1. **Never change what the runner does.** Every official file goes into the package byte for byte; `package.py` checks it.
2. **Never disturb the other editions.** Do not touch their branches or releases from here. Our tags are `larp-v0.9.1`, never `v0.9.1`: that
   one is theirs. "Latest" stays with the edition that has it
   (the maintainer moved it to Vodka on 2026-12-30): a build here only moves it from one of ours to a newer one. Old launchers of Amer on VODKA (v0.9.x) look there for updates. They never install our files.
3. **LMB's launcher code is used, not copied by hand.** It comes from LMB's source at each build. Do not fork its behaviour here.
4. **Add-ons are official and unmodified**, pinned by SHA-256 in `addons/*/pin.json`, and off by default. VI Emotes contains other people's
   music and animations: ship only its pin.
5. Do not rename the repository, `Amer-LARP.exe`, `Amer-LARP-win64.zip` or `SHA256SUMS.txt`: installed launchers look for them.
6. Be kind to LMB, VODKA and the add-ons in public text. Credit them. Never send a GitHub token to git.gtahub.st.
7. Show pictures before changing how the launcher looks (`scripts/larp/mockup/shots.cjs`). Say plainly what was not tested: nothing here can run
   the game.

Commits: author `ZuanCrisp <165035502+ZuanCrisp@users.noreply.github.com>`, straight to `lmb`, no pull request unless asked. The maintainer reads
Indonesian.

## Where things are

| Path | What |
| --- | --- |
| `app/src-tauri/src/gui/amer.rs` | **The bridge.** A child module of LMB's `gui.rs`: turns its state into JSON and passes buttons on by number |
| `app/src-tauri/src/window.rs` | The Tauri window: one thread owns LMB's state, commands send it work, it sends the new state back |
| `app/src-tauri/src/amer/` | What LMB does not have: add-ons, saves (from Amer on VODKA), Clean install, Amer's settings |
| `app/ui/` | The pages. Plain HTML, CSS and JavaScript, no build step. `launcher.css` is Amer's old style, `larp.css` the rest |
| `scripts/larp/prepare.py` | Puts `app/` into LMB's source and changes the few names it must. **Everything Amer changes in LMB's code is here** |
| `scripts/larp/releases.py` | Which LMB releases to build; downloads and checks source, package and add-ons |
| `scripts/larp/package.py`, `setup.nsi` | The ZIP, the release notes and the installer |
| `scripts/larp/update-pins.sh` | Moves the add-ons to their newest release |
| `scripts/larp/verify-release.sh` | Checks a published release from the outside |
| `scripts/larp/tests/` | Tests of the pages and of the release choice |

## A new LMB release

Actions → **Amer LARP** → Run workflow, nothing to choose. It reads both of LMB's homes, GTAHub and GitHub, builds every stable LMB release from v0.9.0 on that is missing here, and a
hotfix newer than the newest stable one. A published release is never replaced, except with `rebuild`, which builds the newest stable one again. From another branch it is a trial and publishes nothing. Then:

```bash
bash scripts/larp/verify-release.sh v0.9.1
```

There is no patch to port. New **settings** show up by themselves: the pages are drawn from LMB's own list, and `GROUPS` in `app/ui/settings.js` only sorts the
ones it knows. A new **page or button** of LMB does not show up by itself: add its number to `IDS` in `gui/amer.rs` and a button to `app/ui/`.
`prepare.py` prints the buttons that Amer does not know yet, as a notice in the run.

## Build and test here

```bash
git clone --depth 1 --branch v0.9.1 https://git.gtahub.st/larp-more-better/larp-more-better.git /tmp/lmb
python3 scripts/larp/prepare.py --source /tmp/lmb --version v0.9.1
cd /tmp/lmb/launcher/apps/amer && cargo test amer_ && cargo build
```

- After a change in `app/`, run `git -C /tmp/lmb checkout launcher` and `prepare.py` again.
- Linux needs `libwebkit2gtk-4.1-dev`. Windows code can be checked on Linux with `cargo check --target x86_64-pc-windows-gnu` (needs `mingw-w64`).
- Update: `cd ../larp-launcher && AMER_ZIP=<Amer-LARP-win64.zip> cargo test --lib amer_`. The pages: `node --test scripts/larp/tests/*.test.mjs`.
- Pictures: `AMER_DUMP=/tmp/dump.json cargo test amer_dump`, then `node scripts/larp/mockup/shots.cjs /tmp/dump.json <out>`.
- To see it run, put the program as `Amer-LARP.exe` beside LMB's `bin` folder. On Linux everything works except starting the game, updates and downloads.
- Amer's tests have `amer_` in their name. LMB's own tests stay with LMB.

## When a run fails

The issue "Amer LARP workflow failed" has the first errors and the end of the log.

| Step | Usually |
| --- | --- |
| Newest releases, source and official package | A download or hash. Run it again. If LMB moved, change `LMB_HOST` in the workflow and `HOSTS` in `releases.py`. If its package has other names, `package_parts` |
| Put Amer's launcher into the source | "... not found": LMB renamed something a rule looks for. Find it in LMB's source and adjust that rule in `prepare.py`. Never drop a rule: they keep Update on our releases and Amer's programs from being taken for the game |
| Test the launcher, Build | LMB renamed or changed something that `gui/amer.rs` uses. The compiler names it. Look at the same place in LMB's `gui/paint.rs` for how it uses the new one |
| Package | LMB's package has another layout, or an add-on lacks a file |
| Start the packaged launcher | It does not see that the setup comes first, or closes by itself: its log is above the error |

An add-on whose new release does not fit keeps its old version, with a ⚠️ in the run's summary. To stay on a version, add `"hold": true` to its `pin.json`.

## One folder

Settings, saves, mods and logs are beside `Amer-LARP.exe` by LMB's own way. `prepare.py` (`folders`) brings the rest there: the shader cache's default folder, and what LMB's launcher
notes in `%LOCALAPPDATA%\LarpLauncher`, now `data/launcher`. WebView2's files are in `data/webview`. An old shader cache is offered to be moved with LMB's own button. The uninstaller lets
the launcher clean up (`--amer-uninstall`, `amer/home.rs` has the exit codes). What something new makes beside the launcher belongs in `FOLDERS` or `FILES` there: `test-setup.ps1`
installs, uses and uninstalls the finished Setup in every run and stops it when the launcher or its data stays; anything else that stays is a warning.

## Known facts that look like bugs

- `release-manifest.json` is LMB's with our own file list. Its launcher copies an installation by that list and Update compares with it, so it must be right.
- After an update from v0.8.1 the old game in `bin/` still starts until Native Setup is done. That is LMB's own way; `native.needed` in `gui/amer.rs` follows it.
- `app/` needs LMB v0.9.0 or newer (`FIRST` in `releases.py`). Amer LARP v0.8.1 cannot be built again from here.
- Not known yet: whether VISE, and with it VI Emotes, loads in the v0.9 game. `larp.exe` now stands beside the launcher and loads `mods/` itself, while LMB's
  launcher still installs VISE in `bin/`. Without VISE, Kerosene goes in `mods/`, which LMB's guide names. Ask a player for `logs/` before changing it.
- LMB asks for a second click before it deletes something. Our pages ask in a dialog instead and pass `sure` on.
- F9 and F10 in the game say LMB: that text is in `larp.exe` (rule 1).
- Controller buttons cannot be swapped: `larp.exe` has no such setting. Keyboard keys are `[controls.bindings]` in `lmb.toml`.
- Every `.exe` beside the launcher is taken for the game unless `is_runtime_exe` (in LMB's `discover.rs`, changed by `prepare.py`) knows it.
- **What upstream brings itself, Amer does not add.** `features.py` looks for that in each new release and puts a table in the run's summary. A ⚠️ there means
  that it has changed: take the add-on out of Amer (switch, bundle, pin and texts), or add the one that is gone, and correct `--mine` and `--theirs` in the workflow.
- `Amer-Vodka.yml` and `Amer-Tequila.yml` on this branch are only the buttons: each starts the real workflow of the same name on `vodka` or `tequila`
  (`workflow_call`), for as long as this is the default branch. The branch `main` has the front page and all three buttons, and takes over when the
  maintainer makes it the default. Do not merge the three: each edition keeps its own.
- Rich Presence stays at v1.1.1: v1.2.0 has no `gta6_rpc.exe`.
- `rpc/` stands beside the launcher, not in `addons/`, because the helper looks for `data` and `logs` one folder up.
- `recomplauncher.json` is left out of the package: RecompLauncher would put LMB's own launcher back.
- The files are not signed, so SmartScreen says "Unknown publisher".
