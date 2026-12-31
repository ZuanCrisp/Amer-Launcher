# Working on Amer Tequila

Guide for any AI agent (or person) maintaining this branch. `CLAUDE.md` points here.

## What this is

[ZuanCrisp](https://github.com/ZuanCrisp)'s launcher for [Tequila](https://github.com/recompdev/tequila) (GPL-3.0-or-later): Tequila's own launcher with
Amer's name, a blue look and Amer's add-ons. The runner is shipped unchanged.
Branch `tequila`. The other editions are the branches `vodka` (red, "Amer") and `lmb` (violet, "Amer LARP", the default branch), each with its own
guide, workflow, tags and releases.

## Rules

1. **Never change what the runner does.** Every official file but `tequila-launcher.exe` goes into the package byte for byte; `package.py` checks it.
2. **Never disturb the other editions.** Our tags are `tequila-v0.8.1`. `v…` is red, `larp-v…` is violet. Our releases never become "Latest".
3. **Tequila's source is used, not copied.** It is cloned at each build. What Amer changes in it are the rules in `prepare.py`, nothing else.
4. **Add-ons are official and unmodified**, pinned by SHA-256 in `addons/*/pin.json`, and off by default. VI Emotes contains other people's music and
   animations: ship only its pin. Turning one off only stops it; what was downloaded stays (the maintainer's wish).
5. **Nothing is sent out.** No crash reports, no counting.
6. Do not rename the repository, `Amer-Tequila.exe`, `Amer-Tequila-win64.zip` or `SHA256SUMS.txt`: installed launchers look for them.
7. Be kind to Tequila and the add-ons in public text. Their credits and their support link stay under About. Never send a GitHub token to git.gtahub.st.
8. Trials go to the branch `dev`; do not make other branches. A run from `dev` builds and tests, and publishes nothing.
9. Say plainly what was not tested: nothing here can run the game.

Commits: author `ZuanCrisp <165035502+ZuanCrisp@users.noreply.github.com>`, no pull request unless asked. The maintainer reads Indonesian.

## Where things are

| Path | What |
| --- | --- |
| `scripts/tequila/prepare.py` | Puts `app/` into Tequila's source and changes what it must there. **Everything Amer changes in Tequila's code is here** |
| `app/src-tauri/src/amer/` | Add-ons, Clean install, save backup. `library.rs` puts Kerosene and VI Emotes into Tequila's Mod Manager, as a child of its `mods/library.rs`; `update.rs` is the update channel, a child of `updater.rs`; `old.rs` takes out what v0.8.1 installed |
| `app/ui/` | `amer.ts` (add-ons card, Clean install), `amer-name.ts` (which "Tequila" becomes "Amer Tequila"), `amer.css`, `splash.ts`, `texts.json` (translations), pictures |
| `scripts/tequila/brand/` | `icon.svg`, and `make-art.cjs`, which draws the pictures and the icon |
| `scripts/tequila/releases.py` | Which Tequila releases to build; downloads and checks source, package and add-ons |
| `scripts/tequila/package.py`, `setup.nsi` | The ZIP, the release notes and the installer |
| `scripts/tequila/update-pins.sh` | Moves the add-ons to their newest release |
| `scripts/tequila/verify-release.sh` | Checks a published release from the outside |
| `scripts/tequila/mockup/shots.cjs` | Opens every page without Windows, checks them and takes pictures |

## A new Tequila release

Actions → **Amer Tequila** → Run workflow, nothing to choose. It builds every stable Tequila release from v1.0.0 on that is missing here, and a
preview newer than the newest stable one (published as a pre-release, which the launcher offers only with **Pre-releases** ticked). A published release is never replaced, except with
`rebuild`, which builds the newest stable one again; launchers then see the newer build number and offer it. Then:

```bash
bash scripts/tequila/verify-release.sh v1.0.0
```

There is no patch to port. New settings and pages of Tequila show up by themselves.

## Build and test here

```bash
git clone --depth 1 --branch v1.0.0 https://github.com/recompdev/tequila.git /tmp/teq
python3 scripts/tequila/prepare.py --source /tmp/teq --version v1.0.0
cd /tmp/teq/launcher && pnpm install && pnpm build && cd src-tauri && AMER_DUMP=/tmp/boot.json cargo test amer_
node scripts/tequila/mockup/shots.cjs /tmp/teq/launcher/dist /tmp/boot.json /tmp/shots
```

- After a change, start from a clean source again: `git -C /tmp/teq checkout launcher && git -C /tmp/teq clean -fd launcher`.
- Linux needs `libwebkit2gtk-4.1-dev`. A few of Tequila's own tests only pass on Windows, where the workflow runs all of them.
- Amer's tests have `amer_` in their name.

## When a run fails

The issue "Amer Tequila workflow failed" has the first errors and the end of the log.

| Step | Usually |
| --- | --- |
| Newest releases, source and official package | A download or hash. Run it again. If Tequila moved, change `HOSTS` in `releases.py` |
| Put Amer's launcher into the source | "0 matches for …": Tequila changed a line that a rule looks for. Find the new one in its source and adjust that rule in `prepare.py`. Never drop one that is `needed` |
| Build the pages, Look at every page | Tequila renamed something that `app/ui/amer.ts` uses, or the header has no room for the name |
| Test the launcher, Build | The same in Rust. The compiler names it |
| Package | Tequila's package has another layout, or an add-on lacks a file |

An add-on whose new release does not fit keeps its old version, with a ⚠️ in the run's summary. To stay on a version, add `"hold": true` to its `pin.json`.

## One folder

Everything stands beside `Amer-Tequila.exe`, by Tequila's own portable mode; `app/src-tauri/src/amer/home.rs` decides it. A new installation writes `tequila-portable.txt`. One with data in
`%APPDATA%\app.tequila.launcher` is asked once, and moved with its saves copied and compared. The uninstaller lets the launcher clean up (`--amer-uninstall`, exit codes in `home.rs`). What
something new makes beside the launcher belongs in `FOLDERS` or `FILES` there: `test-setup.ps1` installs, uses and uninstalls the finished Setup in every run and stops it when the launcher or its data stays; anything else that stays is a warning.

That folder in `%APPDATA%` is Tequila's own too. When its launcher is installed (or, once Amer has its own folder, when somebody else uses that one), nothing is moved from there and
uninstalling leaves it alone.

**Extra content** (Ultimate Edition, Vice City Pack) stays off until the player says that they own it: it is sold separately. `offerOwned` in `app/ui/amer.ts` asks once at the start. Do not make it a default.

## Known facts that look like bugs

- The launcher and `tequila.exe` must name the same build (`TEQUILA_BUILD_ID`); the workflow takes it from the official `tequila.exe`.
- The identifier stays `app.tequila.launcher`: settings, saves and cache are shared with Tequila's own launcher. Amer's switches are in `amer.json` there,
  because Tequila's launcher drops what it does not know from its own file.
- The theme is still called `sunset` inside: `prepare.py` turns every pink and violet in the CSS blue. The panels in the game get the blue accent by
  `LARP_OVERLAY_THEME`; their name and logo are data in `tequila.exe` (rule 1).
- Kerosene's INSTALL.txt and VISE know Tequila, but their authors had not played with it when this was made (2026-12-28).
- The window shows no `data:` pictures (`img-src` in Tequila's `tauri.conf.json`), and Vite puts small ones into the code that way: import them with
  `?no-inline`. `shots.cjs` applies the same rule.
- **VISE is Tequila's own** since v0.8.2 (a switch under Mods → Installed). While it is on, Kerosene is its plugin, in `plugins/` and `native/plugins/`; otherwise it stands in
  `mods/` with its own `ViceHook.dll`. `library.rs` moves it, at the latest with the next Play.
- Tequila's "Allow dev updates" fetches test builds from another person's repository and is on by default. In Amer that switch is **Pre-releases**, off by default, and stands
  for Amer's own previews. No update may ever come from anywhere but this repository: `verify-release.sh` looks for the other address.
- **Switch Version** (Settings → Advanced, since v1.0.0) lists and installs only `tequila-v` releases of this repository: `list` and `chosen` in `update.rs`.
- `amer_real_add_ons_go_in` puts the real Kerosene and VISE into the manager on Windows in every run. With `AMER_EMOTES=<its ZIP>` it takes VI Emotes too (slow).
- **What upstream brings itself, Amer does not add.** `features.py` looks for that in each new release and puts a table in the run's summary. A ⚠️ there means
  that it has changed: take the add-on out of Amer (switch, bundle, pin and texts), or add the one that is gone, and correct `--mine` and `--theirs` in the workflow.
- `Amer-Tequila.yml` on the branch `lmb` is only the button: it starts the file of the same name here (`workflow_call`). To build one version, for example an older
  preview, dispatch this file on the branch `tequila` with `tag`.
- The files are not signed, so SmartScreen says "Unknown publisher".
