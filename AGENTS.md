# Working on Amer

Guide for any AI agent (or person) maintaining this repository. `CLAUDE.md` points here. The upstream project's own
contributor guide is [AGENTS-VODKA.md](AGENTS-VODKA.md); its rules (PRs to skuza, disclosures, performance evidence)
do not apply here.

## What this is

Amer is [ZuanCrisp](https://github.com/ZuanCrisp)'s rebrand of [VODKA](https://git.vodka.build/skuza/vodka) by skuza
(GPL-3.0: a Windows D3D12 compatibility layer plus a Tauri launcher). It was called Arak Bali until 2026-12-22.
The game runs exactly as with VODKA. Amer rebuilds only the **launcher** and adds optional, official add-ons.

## Rules

1. **Never change what VODKA's runtime does.** `vodka.exe` and `shader-replace` are the official files. The only
   change allowed in `vodka.exe` is data: the F9 title (`VODKA` → `AMER `, five bytes) and the 18-edge logo table,
   by `scripts/amer/overlay_title.py`. If its checks stop, find out why. Never loosen them to get a build through.
   Never rename `vodka.exe`.
2. **Paths and identifiers stay VODKA's.** The Tauri identifier `app.skuza.vodka` names the data folder
   (`%APPDATA%\app.skuza.vodka`: settings, shader cache, saves). Changing it makes players lose their saves.
3. **Add-ons are official and unmodified**, pinned by version and SHA-256 in `*/pin.json`, and off by default.
   VI Emotes contains other people's music and animations: ship only its pin, never its files.
4. **One workflow**, `.github/workflows/amer.yml`, started by hand. Add no schedule and no second workflow.
5. **Do not rename the repository or the release files.** Installed launchers look for `ZuanCrisp/Amer-Launcher`,
   `amer-win64.zip` and `SHA256SUMS.txt`; anything else breaks their Update button.
6. Be kind to VODKA in public text: credit skuza, keep the support links in the README, never list what was removed.
7. Show a mockup before changing how the launcher looks (`scripts/amer/mockup/shots.cjs`). Say plainly what was not
   tested: nothing here can run the game.

Commits: author `ZuanCrisp <165035502+ZuanCrisp@users.noreply.github.com>`, straight to `main`, no pull request unless
asked. The maintainer reads Indonesian.

## Where things are

| Path | What |
| --- | --- |
| `patches/<tag>.patch` | **Amer's launcher changes, one patch per VODKA release. This is what builds use.** |
| `launcher/`, `crates/`, `apps/`, ... | VODKA v0.7.7's source from the first days of this repository. **Not used by builds; editing it changes nothing.** |
| `rpc/ trainer/ truekeys/ vise/ vi-emotes/` | the pinned add-ons: Rich Presence, Kerosene, TrueKeys, VISE, VI Emotes |
| `scripts/amer/dev.sh` | open, port, test and save a patch |
| `scripts/amer/update-pins.sh` | moves the add-ons to their newest release |
| `scripts/amer/port-patch.sh` | the automatic port in the workflow |
| `scripts/amer/prepare.py`, `brand.py`, `overlay_title.py`, `package.py`, `package_linux.py`, `amer-setup.nsi` | the build, in that order |
| `scripts/amer/notes.py`, `upstream_notes.py` | release text: VODKA's own, with the title saying Amer |
| `scripts/amer/verify-release.sh` | checks a published release from the outside |
| `scripts/amer/brand/` | sources of the icon and the one-colour logo |
| `scripts/amer/mockup/` | screenshots of the launcher UI without Windows |
| `scripts/amer/windows/` | clean-install scripts for players |

## What to do when...

### VODKA or an add-on has an update

Actions → **Amer** → Run workflow, fields left alone. It finds new VODKA releases (every stable one from v0.8.0, plus
the newest pre-release while it is ahead of the newest stable) and new add-on releases, commits patches and pins, and
builds the releases that are not published yet. **A published release is never replaced**: newer add-ons, patches and
packaging go into the next VODKA release. About 15 to 20 minutes. With nothing new it builds nothing. The run's summary lists what it found. Then:

```bash
bash scripts/amer/verify-release.sh v0.9.0
```

`tag` builds one release only (also an older pre-release). `rebuild` with `tag` replaces that published release; use it
only when the maintainer asks. Launchers offer a
rebuilt release of the version they have, by the build number in `Amer.exe` (`AMER_BUILD`) and in the release notes
(`<!-- amer-build: N -->`), so do not rebuild for nothing.

### Port to a new VODKA release by hand

For the issue "Auto update needs help: VODKA <tag>": the launcher changed where the patch does.

```bash
bash scripts/amer/dev.sh port <tag> /tmp/new     # fix the <<<<<<< conflicts it lists, in /tmp/new
bash scripts/amer/dev.sh test /tmp/new
bash scripts/amer/dev.sh save <tag> /tmp/new
```

Read VODKA's changelog and `git diff <old tag> <new tag> -- launcher` first. In a conflict keep VODKA's new behaviour
and put Amer's change on top. Look for new places that show VODKA's name or colours (the mockup script lists them), and
for new release files `package.py` must know. Commit the patch, run the workflow with that tag, verify.

### When a run fails

The issue "Amer workflow failed" has the failing step and the end of its log.

| Step | Usually |
| --- | --- |
| VODKA source and official package, add-ons | A download or hash. Run it again; if it stays, compare the pin with the add-on's release. |
| `overlay_title.py` in that step | VODKA's overlay code moved. Compare `crates/larp-overlay/src/widgets.rs` (`GLYPH`) and `perf/draw.rs` with the last working tag, then disassemble. |
| Test and build the launcher UI | A new VODKA test or text that the patch does not know. `dev.sh open` or `port`, fix, `save`. |
| Build "Amer.exe" | Rust compile error, or Windows-only code. Linux cannot compile that part, so read the log carefully. |
| Package amer-win64.zip | A new file in VODKA's or an add-on's package that is not on the allowed list. |
| Try VISE's installer | VISE changed its installer options. See `launcher/src-tauri/src/emotes.rs` in the patch. |

Releases that are already published are not touched by a failed run. Publishing waits until every build of the run is
green. The next run tries again by itself, and the issue closes when a run succeeds.

### Change the launcher

Make the change for the newest release first, then for every release the workflow builds (stable ones from v0.8.0):

```bash
bash scripts/amer/dev.sh open <tag> /tmp/<tag>   # edit /tmp/<tag>/launcher
bash scripts/amer/dev.sh test /tmp/<tag>
bash scripts/amer/dev.sh save <tag> /tmp/<tag>
```

- UI text goes through `t()` / `tx()`, with the English text as key, and into all 13 files in `src/locales/`. A test
  checks that. `rebrand()` in `src/i18n.ts` turns VODKA into Amer in translated text; text built by hand must use `BRAND`.
- **"VODKA core" stays VODKA** in every language: it is `vodka.exe`. So does the version under the F10 menu.
- `tauri.conf.json` is never in a patch: `brand.py` changes it at build time.
- New files in a release must also be allowed in the updater (`allowed_release_entry` in `src-tauri/src/updater.rs`), or
  Update refuses the package.

### Change the look

- Default theme (black and maroon, preset id `ember`): `src/palette.ts`, `src/theme.css`, `public/boot-splash.css`,
  `src/pages/benchmark/report.ts`, `src-tauri/src/window_state.rs` (title bar) and `AMER_THEME` in
  `src-tauri/src/process/environment.rs`, which sends the colours to F9 and F10. All must agree.
- Icon: `scripts/amer/brand/icon.svg`, then `make-icons.cjs`. One-colour logo: `wine_glyph.py`, which says where it is used.

## Known facts that look like bugs

- Rust tests on Linux: `profiles::` has 2 failures on v0.8.x and 1 on v0.9.0 and v0.9.1. VODKA's own source has the same ones.
- The folder `data\arak-bali\` and `mods\Kerosene\arak-bali-installed.json` keep the old name on purpose. They record
  which add-ons are installed; renaming them orphans those installs.
- `Amer.exe` has CompanyName "skuza": Tauri takes it from the identifier. The maintainer chose to leave it.
- Prepare Shaders fails with 0x887E0003: the Direct3D 12 Agility SDK beside `vodka.exe` is missing or old. It is not in
  the packages, as with VODKA; players install it in the launcher under System → Runtimes.
- "The launcher and VODKA core builds differ": the settings still point at an older `vodka.exe`. Players fix it in
  Settings → Launcher → Folders → VODKA core.
- `Amer.exe` is not signed, so SmartScreen says "Unknown publisher".
- The F9 overlay cannot show watts or temperatures: it would need new code in `vodka.exe` (rule 1).
- VODKA moved from GitHub to git.vodka.build (Forgejo) in December 2026; `VODKA_HOST` and `VODKA_REPO` in the workflow say
  where. Never send a GitHub token there. Amer's own updater still asks only `ZuanCrisp/Amer-Launcher` on GitHub: leave
  out VODKA's `Source::Vodka` and CDN code when porting `updater.rs` and `updater/history.rs`.
- Rich Presence stays at v1.1.1: v1.2.0 has no `gta6_rpc.exe`, and installed launchers would drop its new files on Update.
- TrueKeys and VI Emotes support one build of the game each. With another build they refuse and the game starts anyway.
- Save import needs `<any folder>\7952987A\saves\...`.
- The hidden `hello.asi` in Mods is VISE's sample for plugin authors. `vise-console.asi` is labelled Developer Console.
- In a sandbox, `gh` may reach only this repository. Use `git ls-remote` and `curl` on github.com for the others.
