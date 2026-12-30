#!/usr/bin/env bash
# Port the newest Amer patch to a new upstream VODKA tag.
#
#   port-patch.sh <new-tag> <patches-dir> <work-dir>
#
# Exit 0: patches/<new-tag>.patch written (merge.py found a place for every change of the newest patch,
#         and the type checker and the launcher UI tests accept the result).
# Exit 2: it did not, or they do not; <work-dir>/report.md says why.
# <work-dir>/notes.txt lists the places merge.py had to join two changes, for a look afterwards.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
new="$1"; patches="$(cd "$2" && pwd)"; work="$3"
upstream_url="${VODKA_HOST:-https://git.gtahub.st}/${VODKA_REPO:-ClemEsBot1/vodka-continued}.git"
up() { case "$1" in v0.*) echo "$1" ;; *) echo "vodka-continued-${1#v}" ;; esac; } # as in dev.sh
[[ "$new" =~ ^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]] || { echo "bad tag $new" >&2; exit 1; }

# Newest existing patch older than the new tag.
# "~" sorts before the end of a tag, so v0.9.0-rc.4 comes before v0.9.0.
base=$( { ls "$patches" | sed -n 's/^\(v[0-9][0-9A-Za-z.-]*\)\.patch$/\1/p'; echo "$new"; } \
  | tr -- '-' '~' | sort -uV | tr '~' '-' | grep -B1 -x -F -- "$new" | head -1 )
[ "$base" = "$new" ] && base=""
[ -n "$base" ] || { echo "no older patch to port from" >&2; exit 1; }
echo "Porting patches/$base.patch to $new"

rm -rf "$work"; mkdir -p "$work"
report="$work/report.md"
src="$work/upstream"
git -c advice.detachedHead=false clone -q --depth 1 --branch "$(up "$new")" "$upstream_url" "$src"
# Its files are the common ground of VODKA's changes and Amer's.
git -C "$src" fetch -q --depth 1 origin tag "$(up "$base")"

fail() {
  { echo "## Automatic port of patches/$base.patch to VODKA $new failed"; echo; cat; } > "$report"
  cat "$report"
  exit 2
}

if ! python3 -I "$here/merge.py" "$src" "$(up "$base")" "$patches/$base.patch" > "$work/notes.txt" 2>&1; then
  { echo "The launcher changed in a way the patch cannot follow automatically."; echo; echo '```'; head -c 30000 "$work/notes.txt" | sed 's/```/` ` `/g'; echo '```'; } | fail
fi
cat "$work/notes.txt"

git -C "$src" diff --cached --binary > "$work/new.patch"
if ! out=$(python3 -I "$here/brand.py" "$src" 2>&1); then
  { echo "brand.py does not find what it has to replace:"; echo; echo '```'; echo "$out"; echo '```'; } | fail
fi
echo "$out"

# Same checks the release build runs first: catch a clean merge that broke the UI.
if ! test_out=$(cd "$src/launcher" && pnpm install --frozen-lockfile >/dev/null 2>&1 && pnpm exec tsc --noEmit 2>&1 && bash "$here/test-ui.sh" . 2>&1); then
  { echo "The patch applied, but the launcher UI checks failed:"; echo; echo '```'; echo "$test_out" | grep -E 'error|Error|^Failed:|^  ' | tail -40; echo '```'; } | fail
fi
echo "$test_out" | grep '^::warning::' | tee -a "$work/notes.txt" || true

cp "$work/new.patch" "$patches/$new.patch"
echo "Wrote patches/$new.patch ($(wc -c < "$patches/$new.patch") bytes)"
