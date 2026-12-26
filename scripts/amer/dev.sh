#!/usr/bin/env bash
# Work on Amer's launcher changes for one VODKA release. Builds only use patches/<tag>.patch,
# never the launcher/ folder in this repository.
#
#   dev.sh open <tag> <dir>   VODKA's source at <tag> in <dir>, with patches/<tag>.patch applied
#   dev.sh port <tag> <dir>   the same for a new release, with the newest older patch; conflicts are left to fix
#   dev.sh test <dir>         TypeScript, UI tests and Rust tests, in <dir>-branded
#   dev.sh save <tag> <dir>   write patches/<tag>.patch from <dir> and check it on a clean <tag>
#
# <dir> still says VODKA in many places: names, colours, logo and texts are brand.py's, at build time. See the
# result in <dir>-branded, a copy that "test" makes and brands. Edit only <dir>.
#
# Needs: git, node 22, pnpm 10, and Rust for the Rust tests (Linux: the Tauri packages listed in
# .github/workflows/Amer-Vodka.yml, job "linux").
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
url="${VODKA_HOST:-https://git.gtahub.st}/${VODKA_REPO:-github/git.vodka.build--skuza--vodka}.git"
conf="launcher/src-tauri/tauri.conf.json" # brand.py's, never part of a patch

usage() { sed -n '2,15p' "$0" | sed 's/^# \{0,1\}//'; exit 1; }
order() { tr -- '-' '~' | sort -uV | tr '~' '-'; } # v0.9.0-rc.4 before v0.9.0
clone() {
  [ ! -e "$2" ] || { echo "$2 already exists" >&2; exit 1; }
  git -c advice.detachedHead=false clone -q --depth 1 --branch "$1" "$url" "$2"
}

case "${1:-}" in
  open)
    [ $# -eq 3 ] || usage
    [ -f "$root/patches/$2.patch" ] || { echo "no patches/$2.patch; use: dev.sh port $2 $3" >&2; exit 1; }
    clone "$2" "$3"
    git -C "$3" apply --index --whitespace=nowarn "$root/patches/$2.patch"
    echo "Ready: edit $3/launcher, then dev.sh test $3 and dev.sh save $2 $3" ;;
  port)
    [ $# -eq 3 ] || usage
    base=$({ ls "$root/patches" | sed -n 's/\.patch$//p'; echo "$2"; } | order | grep -B1 -x -F -- "$2" | head -1)
    [ "$base" != "$2" ] || { echo "no older patch to start from" >&2; exit 1; }
    clone "$2" "$3"
    git -C "$3" fetch -q --depth 1 origin tag "$base" # its files, for the three-way merge
    echo "Starting from patches/$base.patch."
    python3 -I "$root/scripts/amer/merge.py" "$3" "$base" "$root/patches/$base.patch" ||
      { [ $? -eq 2 ] || exit 1; echo "Fix what is between <<<<<<< and >>>>>>>, then dev.sh test $3"; } ;;
  test)
    [ $# -eq 2 ] || usage
    if grep -rnE '^(<<<<<<<|>>>>>>>) ' "$2/launcher/src" "$2/launcher/src-tauri/src" "$2/launcher/tests" "$2/launcher/index.html"; then
      echo "conflicts are left" >&2; exit 1
    fi
    dir="$(cd "$2" && pwd)"; copy="$dir-branded"
    git -C "$dir" add -A launcher
    [ -e "$copy" ] || git -C "$dir" worktree add -q --detach "$copy"
    git -C "$copy" read-tree --reset -u "$(git -C "$dir" write-tree)" # keeps node_modules and target
    python3 -I "$root/scripts/amer/brand.py" "$copy"
    cd "$copy/launcher"
    pnpm install --frozen-lockfile
    pnpm exec tsc --noEmit
    bash "$root/scripts/amer/test-ui.sh" .
    pnpm run build # Tauri embeds dist/
    cd src-tauri && cargo test --locked ;;
  save)
    [ $# -eq 3 ] || usage
    git -C "$3" add -A launcher
    git -C "$3" diff --cached --binary "$2" -- launcher ":!$conf" > "$root/patches/$2.patch"
    index="$(mktemp -u)"
    GIT_INDEX_FILE="$index" git -C "$3" read-tree "$2"
    GIT_INDEX_FILE="$index" git -C "$3" apply --cached --check "$root/patches/$2.patch"
    rm -f "$index"
    echo "patches/$2.patch: $(git -C "$3" diff --cached --shortstat "$2" -- launcher ":!$conf")" ;;
  *) usage ;;
esac
