# Working on Amer

Guide for any AI agent (or person) maintaining this repository. `CLAUDE.md` points here. The upstream project's own
contributor guide is [AGENTS-VODKA.md](AGENTS-VODKA.md); its rules (PRs to skuza, disclosures, performance evidence)
do not apply here.

## What this is

Amer is [ZuanCrisp](https://github.com/ZuanCrisp)'s rebrand of VODKA by skuza (GPL-3.0: a Windows D3D12 compatibility layer
plus a Tauri launcher). skuza stopped at v0.9.2. From v1.1.2 on Amer follows
[Vodka Continued](https://git.gtahub.st/ClemEsBot1/vodka-continued) by ClemEsBot1, which goes on from that commit: its release
`vodka-continued-1.1.2` is Amer `v1.1.2`. "VODKA" below means that project, unless a version before 1 is named. It was called Arak Bali until 2026-12-22.
The game runs exactly as with VODKA. Amer rebuilds only the **launcher** and adds optional, official add-ons.

## Rules

1. **Never change what VODKA's runtime does.** `vodka.exe` and `shader-replace` are the official files. The only
   change allowed in `vodka.exe` is data: the name on F9 and F10 and the 18-edge logo table, by `scripts/amer/overlay_title.py`.
   Its own name there is `vodka-continued.exe`: `prepare.py` calls it `vodka.exe`, because Amer v0.9.2 takes no other
   game program from an update, and players' driver settings and firewall rules are for that name. If its checks stop, find out why. Never loosen them to get a build through.
   Never rename `vodka.exe`.
2. **Paths and identifiers stay VODKA's.** The Tauri identifier `app.skuza.vodka` names the data folder
   (`%APPDATA%\app.skuza.vodka`: settings, shader cache, saves). Changing it makes players lose their saves.
3. **Add-ons are official and unmodified**, pinned by version and SHA-256 in `*/pin.json`, and off by default.
   VI Emotes contains other people's music and animations: ship only its pin, never its files.
   **VIronMan (Iron Man) is closed source and may not be passed on or changed.** It never goes into a package, a release or this repository. The launcher
   fetches it from its author's page. Its pin is `amer/vironman.json` in the patch and moves only by hand: look at the new file first (no network library
   among its imports, no web address, no other program started) and check that its INI still has the two lines of `buttons` in `amer/emotes.rs`.
4. **One workflow**, `.github/workflows/Amer-Vodka.yml`, started by hand. Add no schedule and no second workflow. The file of the same name
   on the default branch, `lmb`, is only its button (`workflow_call`).
5. **Do not rename the repository or the release files.** Installed launchers look for `ZuanCrisp/Amer-Launcher`,
   `amer-win64.zip` and `SHA256SUMS.txt`; anything else breaks their Update button.
6. Be kind to VODKA in public text: credit skuza and ClemEsBot1, never list what was removed.
   **Amer sends nothing about the player.** Vodka Continued's own builds can send crash reports, through an address that only
   `VODKA_REPORT_URL` puts in at build time. Never set it; `package.py` refuses a launcher that has it. The game itself
   reaches only this PC (`crates/larp-hle/src/modules/net.rs`): look at that file's changes in each new release.
7. Show a mockup before changing how the launcher looks (`scripts/amer/mockup/shots.cjs`). Say plainly what was not
   tested: nothing here can run the game.

Commits: author `ZuanCrisp <165035502+ZuanCrisp@users.noreply.github.com>`, straight to `vodka` (called `main` until 2026-12-24), no pull request unless
asked. The maintainer reads Indonesian.

## Where things are

| Path | What |
| --- | --- |
| `patches/<tag>.patch` | **What Amer adds to the launcher, one patch per VODKA release. This is what builds use.** |
| `scripts/amer/brand.py`, `locales.json` | **Amer's names, links, logo, the badge VODKA beside the name, colours and texts, put in by rule after the patch** |
| `launcher/`, `crates/`, `apps/`, ... | VODKA v0.7.7's source from the first days of this repository. **Not used by builds; editing it changes nothing.** |
| `rpc/ trainer/ truekeys/ vise/ vi-emotes/` | the pinned add-ons: Rich Presence, Kerosene, TrueKeys, VISE, VI Emotes |
| `scripts/amer/dev.sh` | open, port, test and save a patch |
| `scripts/amer/update-pins.sh` | moves the add-ons to their newest release |
| `scripts/amer/port-patch.sh`, `merge.py` | the automatic port in the workflow; `merge.py` joins changes git gives up on |
| `scripts/amer/test-ui.sh` | the launcher's UI tests, VODKA's and Amer's |
| `scripts/amer/prepare.py`, `overlay_title.py`, `package.py`, `package_linux.py`, `amer-setup.nsi` | the build, in that order |
| `scripts/amer/notes.py`, `upstream_notes.py` | release text: VODKA's own, with the title saying Amer |
| `scripts/amer/verify-release.sh` | checks a published release from the outside |
| `scripts/amer/brand/` | sources of the icon and the one-colour logo |
| `scripts/amer/mockup/` | screenshots of the launcher UI without Windows |
| `scripts/amer/windows/` | clean-install scripts for players |

## What to do when...

### VODKA or an add-on has an update

Actions → **Amer Vodka** → Run workflow, nothing to choose. It finds new VODKA releases (every stable one from v1.1.2, plus
the newest pre-release while it is ahead of the newest stable) and new add-on releases, commits patches and pins, and
builds the releases that are not published yet. **A published release is never replaced**: newer add-ons, patches and
packaging go into the next VODKA release. About 15 to 20 minutes. With nothing new it builds nothing. The run's summary lists what it found. Then:

```bash
bash scripts/amer/verify-release.sh v1.1.2
```

`rebuild` replaces the newest stable release, or the one in `tag`. `tag` builds one release only (also an older
pre-release); that field is only there when the workflow is dispatched on the branch `vodka`. A run on another branch, such as
`dev`, is a trial and publishes nothing.

**What upstream brings itself, Amer does not add.** `scripts/amer/features.py` looks for that in each new release and puts a table in the run's summary. A ⚠️ there means
that it has changed: take the add-on out of Amer (switch, bundle, pin and texts), or add the one that is gone, and correct `--mine` and `--theirs` in the workflow.

Use `rebuild`
only when the maintainer asks. Launchers offer a
rebuilt release of the version they have, by the build number in `Amer.exe` (`AMER_BUILD`) and in the release notes
(`<!-- amer-build: N -->`), so do not rebuild for nothing.

### How the port stays automatic

VODKA releases often, and each release changes many launcher files. Amer follows by itself as long as it stays out of
the way, so keep these when you change the launcher:

- **The patch only adds.** Amer's code is in its own files: `src-tauri/src/amer/`, `src-tauri/src/updater/amer.rs`,
  `src/clean-install.ts`, `src/amer.css`, `tests/amer.test.mjs`. VODKA's files get a line that calls it.
- Add that line at the start of a list, struct or function, never at the end: the end is where VODKA adds its own.
- Do not delete or reword VODKA's lines. Hide with CSS, shadow a name (see `install_and_restart` in `updater.rs`), or
  add a rule to `brand.py`, which finds things by name and not by the lines around them.
- `brand.py` stops the build only where Update, a link or the logo would be wrong. For the rest it warns and VODKA's
  text or colour stays. Look at the warnings in the run's log after a port.
- Running `brand.py` twice must change nothing. It knows Vodka Continued only: v0.9.2 and older are not built any more.
- The run's summary lists the places where `merge.py` joined two changes ("merged word by word", "both added here").
  Read them once in the new patch: the tests can miss a wrong order.

### Port to a new VODKA release by hand

For the issue "Auto update needs help: VODKA <tag>": VODKA and Amer changed the same words. The issue shows them.

```bash
bash scripts/amer/dev.sh port <tag> /tmp/new     # fix the <<<<<<< conflicts it lists, in /tmp/new
bash scripts/amer/dev.sh test /tmp/new
bash scripts/amer/dev.sh save <tag> /tmp/new
```

Read VODKA's changelog and `git diff <old tag> <new tag> -- launcher` first. In a conflict keep VODKA's new behaviour
and put Amer's change on top. Look for new places that show VODKA's name or colours (the mockup script lists them), and
for new release files `package.py` must know. Commit the patch, run the workflow with that tag, verify.

### When a run fails

The issue "Amer Vodka workflow failed" has the failing step and the end of its log.

| Step | Usually |
| --- | --- |
| VODKA source and official package, add-ons | A download or hash. Run it again; if it stays, compare the pin with the add-on's release. |
| `overlay_title.py` in that step | VODKA's overlay code moved. Compare `crates/larp-overlay/src/widgets.rs` (`LETTER`), `perf/draw.rs` and `settings/draw.rs` (`footer`) with the last working tag, then disassemble. |
| Test the launcher UI | A new VODKA test or text that the patch does not know. `dev.sh open` or `port`, fix, `save`. A test that only misses VODKA's name is a warning, not a failure (`test-ui.sh`). |
| Build "Amer.exe" | Rust compile error, or Windows-only code. Linux cannot compile that part, so read the log carefully. |
| Package amer-win64.zip | A new file in VODKA's package that is not on the allowed list. An add-on's new release is checked before its pin moves, so it keeps its old version instead. |
| Try VISE's installer | A new VISE does not install the way the launcher runs it. To release now: put the last good `version`, `asset` and `sha256` (from the file's history) back in `vise/pin.json`, with `"hold": true`. VISE changed its installer options. See `launcher/src-tauri/src/amer/emotes.rs` in the patch. |

Releases that are already published are not touched by a failed run. Publishing waits until every build of the run is
green. The next run tries again by itself, and the issue closes when a run succeeds.

### Change the launcher

Make the change for the newest release. Later ones take it over by themselves; a release that is out is never replaced.
Patches up to v0.9.1 are in the older form, with names, colours and texts in them.

```bash
bash scripts/amer/dev.sh open <tag> /tmp/<tag>   # edit /tmp/<tag>/launcher
bash scripts/amer/dev.sh test /tmp/<tag>       # builds and tests a branded copy, /tmp/<tag>-branded
bash scripts/amer/dev.sh save <tag> /tmp/<tag>
```

- UI text goes through `t()` / `tx()`, with the English text as key, and into `scripts/amer/locales.json` with its
  14 languages. `brand.py` adds it to VODKA's files; a language that is missing there shows English. `rebrand()` in `src/i18n.ts` turns VODKA into Amer in translated text; text built by hand must use `BRAND`.
- **"VODKA core" stays VODKA** in every language: it is `vodka.exe`. So does the version under the F10 menu.
- `tauri.conf.json` and `src/locales/` are never in a patch: `brand.py` changes them at build time.
- New files in a release must also be allowed in the updater (`addon_entry` in `src-tauri/src/updater/amer.rs`), or
  Update refuses the package.

### Change the look

- Default theme (black and maroon, preset id `ember`): `THEME` in `brand.py`, which sets it in all of the launcher, and
  `EMBER` in the patch's `src-tauri/src/amer/mod.rs`, which sends it to F9 and F10. `brand.py` checks that they agree.
- Icon: `scripts/amer/brand/icon.svg`, then `make-icons.cjs`. One-colour logo: `wine_glyph.py`, then `GLASS` in `brand.py` and `overlay_title.py`.

### One folder

Everything stands beside `Amer.exe`: settings, saves (`data/`), shaders (`cache/`), logs, mods and WebView2's files. That is Vodka Continued's own portable mode; `amer/home.rs`
only decides it. A new installation writes `vodka-portable.txt` there. One with data in `%APPDATA%\app.skuza.vodka` is asked once (`src/home.ts`), and System keeps a button:
saves are copied and compared, the rest is renamed, an error puts everything back, and the old folder goes at the start after the restart. The folder names are Vodka's.
**The uninstaller lets the launcher do the work** (`Amer.exe --amer-uninstall saves|all|rest|rest-delete`; the exit codes are in `home.rs`). A new file or folder that something makes
beside the launcher belongs in `FOLDERS` or `FILES` there. `test-setup.ps1` installs, uses and uninstalls the finished Setup in every run, and stops it when the launcher, its data or the saves are not handled; anything else that stays is a warning.
Not removed: the game's folder, and driver caches that other games share.

That folder in `%APPDATA%` is Vodka Continued's own too. When its launcher is installed (or, once Amer has its own folder, when somebody else uses that one), nothing is moved from there and
uninstalling leaves it alone.

**Extra content** (Ultimate Edition, Vice City Pack) stays off until the player says that they own it: it is sold separately. `src/owned.ts` asks once at the start. Do not make it a default.

### The add-on switches

- Off stops an add-on, it does not delete it. **VI Emotes**: `park()` in `amer/emotes.rs` renames the three files that start VISE to
  `*.amer-off` and leaves everything else, so its 594 MB package is downloaded once. Missing VISE files bring VISE's installer back.
  Only **Clean install** deletes (`emotes::uninstall`).
- **Iron Man** shares VISE with it. While only one of them is on, what the other one starts with is in `plugins/.disabled` or `scripts/.disabled` (`switch_all`).
  Its buttons are `BUTTONS` in `amer/ironman.rs`; the page is `src/iron-man.ts`. They go into `VIronMan.ini` at Play and at Save, while that file is as Amer left it or the player saves.
  Without the arc reactor its suit button does nothing, which looks like a broken mod: the page tells it from `vise.log` (`last`).
- **Kerosene** and **TrueKeys** are in our package: off takes their loader out (TrueKeys must give the game its own DLL back) and keeps the settings.
- **Rich Presence** and TrueKeys' editor are programs: `amer/services.rs` ends what runs from their folder as soon as the switch is saved.
- Files change at Play, never while the game runs. Lines of `note()` that start with "VI Emotes" or "Iron Man" also show in the launcher (`src/amer-notes.ts`).

## Known facts that look like bugs

- `skuza/vodka` was gone on 2026-12-25. Builds use a copy on the same server (`VODKA_REPO` in the workflow and the scripts' defaults);
  `ORIGINAL` in `prepare.py` refuses a v0.9.2 that is not skuza's.
- `RELEASE_MARK` in `updater/amer.rs` has to stay in the finished `Amer.exe`: installed launchers refuse an update without it. v1.1.3, v1.1.4 Beta 1 to 3 and the
  first build of v1.1.4 lack it, so nobody could update to them from the launcher.
- Launchers up to v1.1.4 on Stable offer what GitHub calls "Latest" when that is a Vodka release, so an old one there hides a newer one. The workflow
  moves it along while it is on this edition, and never takes it from another one. Later launchers read the list of releases instead.
- **Stable** and **Beta** are Vodka Continued's own since 1.1.4; Amer's **Pre-releases** tick is gone. Who had it ticked starts on Beta (`offered_prereleases`). `updater/amer.rs`
  stands in for the parts of `updater/history.rs` that ask for releases, and offers no version before v1.1.2: the installer does not take those.
- Rust tests on Linux: `profiles::` has 2 failures on v0.8.x and 1 from v0.9.0 on. VODKA's own source has the same ones.
- The folder `data\arak-bali\` and `mods\Kerosene\arak-bali-installed.json` keep the old name on purpose. They record
  which add-ons are installed; renaming them orphans those installs.
- `Amer.exe` has CompanyName "skuza": Tauri takes it from the identifier. The maintainer chose to leave it.
- Prepare Shaders fails with 0x887E0003: the Direct3D 12 Agility SDK beside `vodka.exe` is missing or old. It is not in
  the packages, as with VODKA; players install it in the launcher under System → Runtimes.
- "The launcher and VODKA core builds differ": the settings still point at an older `vodka.exe`. Players fix it in
  Settings → Launcher → Folders → VODKA core.
- `Amer.exe` is not signed, so SmartScreen says "Unknown publisher".
- The F9 overlay cannot show watts or temperatures: it would need new code in `vodka.exe` (rule 1).
- VODKA moved from GitHub to git.gtahub.st (Forgejo) in December 2026; `VODKA_HOST` and `VODKA_REPO` in the workflow say
  where. Never send a GitHub token there. Amer's own updater (`updater/amer.rs`) asks only
  `ZuanCrisp/Amer-Launcher` on GitHub. VODKA's own one stays in the source, unused.
- Rich Presence stays at v1.1.1: v1.2.0 has no `gta6_rpc.exe`, and installed launchers would drop its new files on Update.
- TrueKeys and VI Emotes support one build of the game each. With another build they refuse and the game starts anyway.
- Save import needs `<any folder>\7952987A\saves\...`.
- The hidden `hello.asi` in Mods is VISE's sample for plugin authors. `vise-console.asi` is labelled Developer Console.
- In a sandbox, `gh` may reach only this repository. Use `git ls-remote` and `curl` on github.com for the others.
