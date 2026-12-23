#!/usr/bin/env bash
# Port the newest Amer patch to a new upstream VODKA tag.
#
#   port-patch.sh <new-tag> <patches-dir> <work-dir>
#
# Exit 0: patches/<new-tag>.patch written (the newest patch applied cleanly,
#         three-way where needed, and the launcher UI tests pass).
# Exit 2: the patch does not apply or the tests fail; <work-dir>/report.md says why.
set -euo pipefail

new="$1"; patches="$(cd "$2" && pwd)"; work="$3"
upstream_url="${VODKA_HOST:-https://git.vodka.build}/${VODKA_REPO:-skuza/vodka}.git"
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
git -c advice.detachedHead=false clone -q --depth 1 --branch "$new" "$upstream_url" "$src"
# The base tag's blobs let git apply fall back to a three-way merge.
git -C "$src" fetch -q --depth 1 origin tag "$base"
git -C "$src" config user.name "Amer auto-update"
git -C "$src" config user.email "actions@users.noreply.github.com"

fail() {
  { echo "## Automatic port of patches/$base.patch to VODKA $new failed"; echo; cat; } > "$report"
  cat "$report"
  exit 2
}

if ! out=$(git -C "$src" apply --3way --index --whitespace=nowarn --exclude=launcher/src-tauri/tauri.conf.json "$patches/$base.patch" 2>&1); then
  conflicts=$(git -C "$src" diff --name-only --diff-filter=U || true)
  {
    echo "The launcher changed in a way the patch cannot follow automatically."
    echo
    [ -n "$conflicts" ] && { echo "Files with conflicts:"; echo; printf -- '- `%s`\n' $conflicts; echo; }
    echo '```'; echo "$out" | tail -40; echo '```'
  } | fail
fi

git -C "$src" diff --cached --binary > "$work/new.patch"
python3 -I "$(dirname "$0")/brand.py" "$src" >/dev/null

# Same checks the release build runs first: catch a clean merge that broke the UI.
if ! test_out=$(cd "$src/launcher" && pnpm install --frozen-lockfile >/dev/null 2>&1 && pnpm exec tsc --noEmit 2>&1 && node --test tests/*.test.mjs 2>&1); then
  { echo "The patch applied, but the launcher UI checks failed:"; echo; echo '```'; echo "$test_out" | grep -E '^not ok|error|Error' | head -40; echo '```'; } | fail
fi

cp "$work/new.patch" "$patches/$new.patch"
echo "Wrote patches/$new.patch ($(wc -c < "$patches/$new.patch") bytes)"
