# The front page of Amer

Guide for any AI agent (or person) working on this branch. `CLAUDE.md` points here.

`main` holds only what visitors see first and the three **Run workflow** buttons. No launcher is built from its files.

| Edition | Branch, with its own guide | Tags | Button |
| --- | --- | --- | --- |
| 🔴 Amer [Vodka] | `vodka` | `v1.1.3` | `Amer-Vodka.yml` |
| 🟣 Amer [Larp] | `lmb` | `larp-v0.9.1` | `Amer-LARP.yml` |
| 🔵 Amer [Tequila] | `tequila` | `tequila-v0.8.1` | `Amer-Tequila.yml` |

- Each button starts the workflow of the same name on its edition's branch (`workflow_call`). GitHub shows a button only for a file on the default
  branch. The maintainer presses it with nothing chosen; it finds the newest versions by itself. To change how an edition is built, go to its branch.
- `dev` is for trials. A run there builds and tests, and publishes nothing. Make no other branches for trials.
- Do not merge these branches into each other.
- Do not rename the repository, the tags or the release files: installed launchers look for them. Release titles are `Amer [Vodka] v1.1.3`,
  `Amer [Larp] v0.9.1`, `Amer [Tequila] v0.8.1`.
- Pictures: `docs/vodka.webp`, `larp.webp` and `tequila.webp` come from each edition's `mockup/shots.cjs` at scale 2, `docs/banner.webp` from
  `docs/brand/make-banner.cjs`. Few and sharp, as the maintainer asked.
- Public text is kind to the runners and the add-ons, and credits them. Nothing about a player's PC goes in.

Commits: author `ZuanCrisp <165035502+ZuanCrisp@users.noreply.github.com>`, no pull request unless asked. The maintainer reads Indonesian.
