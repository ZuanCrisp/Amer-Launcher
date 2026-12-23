#!/usr/bin/env bash
# Work on Amer's launcher changes for one VODKA release. Builds only use patches/<tag>.patch,
# never the launcher/ folder in this repository.
#
#   dev.sh open <tag> <dir>   VODKA's source at <tag> in <dir>, with patches/<tag>.patch applied
#   dev.sh port <tag> <dir>   the same for a new release, with the newest older patch; conflicts are left to fix
#   dev.sh test <dir>         TypeScript, UI tests and Rust tests
#   dev.sh save <tag> <dir>   write patches/<tag>.patch from <dir> and check it on a clean <tag>
#
# Needs: git, node 22, pnpm 10, and Rust for the Rust tests (Linux: the Tauri packages listed in
# .github/workflows/amer.yml, job "linux").
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
url="${VODKA_HOST:-https://git.vodka.build}/${VODKA_REPO:-skuza/vodka}.git"
conf="launcher/src-tauri/tauri.conf.json" # branded by brand.py, never part of a patch

usage() { sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'; exit 1; }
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
    python3 -I "$root/scripts/amer/brand.py" "$3"
    echo "Ready: edit $3/launcher, then dev.sh test $3 and dev.sh save $2 $3" ;;
  port)
    [ $# -eq 3 ] || usage
    base=$({ ls "$root/patches" | sed -n 's/\.patch$//p'; echo "$2"; } | order | grep -B1 -x -F -- "$2" | head -1)
    [ "$base" != "$2" ] || { echo "no older patch to start from" >&2; exit 1; }
    clone "$2" "$3"
    git -C "$3" fetch -q --depth 1 origin tag "$base" # its files, for the three-way merge
    git -C "$3" apply --3way --index --whitespace=nowarn "$root/patches/$base.patch" || true
    python3 -I "$root/scripts/amer/brand.py" "$3"
    left=$(git -C "$3" diff --name-only --diff-filter=U)
    echo "Started from patches/$base.patch."
    if [ -n "$left" ]; then echo "Fix the <<<<<<< conflicts in:"; echo "$left" | sed 's/^/  /'; else echo "No conflicts."; fi ;;
  test)
    [ $# -eq 2 ] || usage
    if grep -rnE '^(<<<<<<<|>>>>>>>) ' "$2/launcher/src" "$2/launcher/src-tauri/src" "$2/launcher/tests" "$2/launcher/index.html"; then
      echo "conflicts are left" >&2; exit 1
    fi
    cd "$2/launcher"
    pnpm install --frozen-lockfile
    pnpm exec tsc --noEmit
    node --test tests/*.test.mjs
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
