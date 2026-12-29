#!/usr/bin/env bash
# Move the pinned add-ons (*/pin.json) to their newest official release.
#
#   update-pins.sh                 check all of them
#   update-pins.sh <name>...       only these: rpc kerosene truekeys vise emotes
#
# Needs: gh (GH_TOKEN), curl, jq, unzip, sha256sum. Run it from the repository root.
# A pin changes only when the new release has the files the launcher needs and, where the project
# publishes hashes, matches them. Otherwise the old version stays and the reason is printed, so a
# problem with one add-on never stops a build. To stay on a version by hand, for example because the newest
# one has a bug, add "hold": true to its pin.json; take it out again to follow the newest.
# Changes are listed in $PINS_REPORT when set.
set -eu
tmp="${RUNNER_TEMP:-$(mktemp -d)}"

keep() { echo "$1: $2; keeping $pinned"; [ -z "${PINS_REPORT:-}" ] || echo "| $1 | $pinned | ⚠️ $2 |" >> "$PINS_REPORT"; exit 0; }
same() { echo "$1: $pinned is the newest"; [ -z "${PINS_REPORT:-}" ] || echo "| $1 | $pinned | terbaru |" >> "$PINS_REPORT"; exit 0; }
get() { curl -fsSL --retry 3 -o "$2" "https://github.com/$repo/releases/download/$latest/$1"; }
hash() { sha256sum "$1" | cut -d' ' -f1; }
# fits <name> <zip>: whether package.py takes it. "why" says why not.
fits() { why=$(python3 -I "$(dirname "$0")/package.py" --check "$1" "$2" 2>&1 >/dev/null | tail -1 | cut -c1-200) && [ -z "$why" ]; }
has() { unzip -Z1 "$1" | grep -x "$2" > /dev/null; }
# save <name> <pin.json> <jq arguments...>
save() {
  local name="$1" pin="$2"; shift 2
  jq "$@" "$pin" > "$tmp/pin.new"; mv "$tmp/pin.new" "$pin"
  echo "$name: $pinned -> $latest"
  [ -z "${PINS_REPORT:-}" ] || echo "| $name | $latest | 🆕 tadinya $pinned |" >> "$PINS_REPORT"
  [ -z "${PINS_CHANGED:-}" ] || echo "$name $latest" >> "$PINS_CHANGED"
}
# read_pin <pin.json>: sets repo and pinned
read_pin() {
  repo=$(jq -r .repo "$1"); pinned=$(jq -r .version "$1")
  [ "$(jq -r .hold "$1")" != true ] || keep "$repo" "\"hold\" is set in $1"
}

rpc() { # GTA VI Discord Rich Presence (michaelpopi1), Windows zip and Linux tar
  read_pin rpc/pin.json
  latest=$(gh api "repos/$repo/releases/latest" --jq .tag_name)
  [ "$latest" != "$pinned" ] || same "Rich Presence"
  local win lin; win=$(jq -r .windows.asset rpc/pin.json); lin=$(jq -r .linux.asset rpc/pin.json)
  get "$win" "$tmp/rpc.zip" && get "$lin" "$tmp/rpc.tar" || keep "Rich Presence" "$latest has no $win / $lin yet"
  # The launcher starts gta6_rpc.exe, and the updater of every installed Amer accepts only it and _internal/.
  # v1.2.0 ships its own Python (python/, gta6_rpc.py) instead.
  has "$tmp/rpc.zip" "gta6_rpc.exe" || keep "Rich Presence" "$latest has no gta6_rpc.exe, which the launcher starts"
  fits rpc "$tmp/rpc.zip" || keep "Rich Presence" "$latest: $why"
  save "Rich Presence" rpc/pin.json --arg v "$latest" --arg w "$(hash "$tmp/rpc.zip")" --arg l "$(hash "$tmp/rpc.tar")" \
    '.version=$v | .windows.sha256=$w | .linux.sha256=$l'
}

kerosene() { # Kerosene trainer (ACDevkit). It tags its releases as alphas: newest one with a larp zip.
  read_pin trainer/pin.json
  gh api "repos/$repo/releases?per_page=20" --jq '[.[] | select(.draft | not)
    | select(any(.assets[]; .name | test("^Kerosene-.+-larp\\.zip$")))][0]
    | {tag: .tag_name, zip: ([.assets[].name | select(test("^Kerosene-.+-larp\\.zip$"))][0]),
       sums: ([.assets[].name | select(test("SHA256SUMS\\.txt$"))][0] // "")}' > "$tmp/kerosene.json"
  latest=$(jq -r '.tag // empty' "$tmp/kerosene.json")
  [ -n "$latest" ] || keep Kerosene "no release with a larp zip found"
  [ "$latest" != "$pinned" ] || same Kerosene
  local zip sums sha listed need; zip=$(jq -r .zip "$tmp/kerosene.json"); sums=$(jq -r .sums "$tmp/kerosene.json")
  [ -n "$sums" ] && get "$zip" "$tmp/k.zip" && get "$sums" "$tmp/k.sums" || keep Kerosene "$latest has no $zip or SHA-256 list yet"
  sha=$(hash "$tmp/k.zip")
  listed=$(awk -v n="$zip" '{ sub(/\r$/, ""); f=$2; sub(/^\*/, "", f) } f == n { print tolower($1) }' "$tmp/k.sums")
  [ "$listed" = "$sha" ] || keep Kerosene "$latest does not match its own SHA-256 list"
  for need in bin/xinput1_4.dll mods/ViceHook.dll mods/Kerosene.asi licenses/Kerosene-LICENSE.txt; do
    has "$tmp/k.zip" "$need" || keep Kerosene "$latest has no $need"
  done
  fits kerosene "$tmp/k.zip" || keep Kerosene "$latest: $why"
  save Kerosene trainer/pin.json --arg v "$latest" --arg a "$zip" --arg s "$sums" --arg h "$sha" \
    '.version=$v | .asset=$a | .sums=$s | .sha256=$h'
}

truekeys() { # TrueKeys (FiveNine). It lists every file's SHA-256 in its release notes.
  read_pin truekeys/pin.json
  gh api "repos/$repo/releases/latest" > "$tmp/tk.json"
  latest=$(jq -r .tag_name "$tmp/tk.json")
  [ "$latest" != "$pinned" ] || same TrueKeys
  local zip sha need; zip=$(jq -r '[.assets[].name | select(test("^truekeys-.+-windows\\.zip$"))][0] // empty' "$tmp/tk.json")
  [ -n "$zip" ] && get "$zip" "$tmp/tk.zip" || keep TrueKeys "$latest has no Windows zip yet"
  sha=$(hash "$tmp/tk.zip")
  jq -r '.body // ""' "$tmp/tk.json" | tr 'A-F' 'a-f' | grep "$sha" > /dev/null || keep TrueKeys "$latest does not match the SHA-256 in its release notes"
  for need in truekeys.exe truekeys.dll LICENSE.txt THIRD-PARTY.txt; do
    has "$tmp/tk.zip" "[^/]*/$need" || keep TrueKeys "$latest has no $need"
  done
  fits truekeys "$tmp/tk.zip" || keep TrueKeys "$latest: $why"
  save TrueKeys truekeys/pin.json --arg v "$latest" --arg a "$zip" --arg h "$sha" '.version=$v | .asset=$a | .sha256=$h'
}

vise() { # VISE runner bundle (letilav0), shipped under trainer/vise/
  read_pin vise/pin.json
  gh api "repos/$repo/releases/latest" > "$tmp/vise.json"
  latest=$(jq -r .tag_name "$tmp/vise.json")
  [ "$latest" != "$pinned" ] || same VISE
  local zip need; zip=$(jq -r '[.assets[].name | select(test("^VISE-Runner-Bundle-[0-9.]+-windows-x64\\.zip$"))][0] // empty' "$tmp/vise.json")
  [ -n "$zip" ] && get "$zip" "$tmp/vise.zip" || keep VISE "$latest has no runner bundle yet"
  for need in Install-VISE.cmd xinput1_4.dll vise_core.dll vise-bundle.json SHA256SUMS.txt; do
    has "$tmp/vise.zip" "[^/]*/$need" || keep VISE "$latest has no $need"
  done
  fits vise "$tmp/vise.zip" || keep VISE "$latest: $why"
  save VISE vise/pin.json --arg v "$latest" --arg a "$zip" --arg h "$(hash "$tmp/vise.zip")" '.version=$v | .asset=$a | .sha256=$h'
}

emotes() { # VI Emotes (skicarver522). Only the pin ships; the launcher downloads the package (600 MB).
  read_pin vi-emotes/pin.json
  gh api "repos/$repo/releases/latest" > "$tmp/em.json"
  latest=$(jq -r .tag_name "$tmp/em.json")
  [ "$latest" != "$pinned" ] || same "VI Emotes"
  local zip size; zip=$(jq -r '[.assets[].name | select(test("^VI-Emotes-v[0-9.]+\\.zip$"))][0] // empty' "$tmp/em.json")
  [ -n "$zip" ] && get "$zip" "$tmp/em.zip" || keep "VI Emotes" "$latest has no package yet"
  has "$tmp/em.zip" "plugins/vi-emotes-pose.asi" || keep "VI Emotes" "$latest has no plugins/vi-emotes-pose.asi"
  size=$(stat -c %s "$tmp/em.zip")
  save "VI Emotes" vi-emotes/pin.json --arg v "$latest" --arg a "$zip" --arg h "$(hash "$tmp/em.zip")" --argjson s "$size" \
    '.version=$v | .asset=$a | .sha256=$h | .size=$s'
  rm -f "$tmp/em.zip"
}

if [ "${1:-}" = --one ]; then "$2"; exit; fi
[ $# -gt 0 ] || set -- rpc kerosene truekeys vise emotes
for name in "$@"; do
  case "$name" in rpc|kerosene|truekeys|vise|emotes) ;; *) echo "unknown add-on $name" >&2; exit 1 ;; esac
  # A separate process each, so a network error in one keeps its pin and the rest go on.
  if ! bash "$0" --one "$name"; then
    echo "::warning::$name could not be checked; its pinned version stays."
    [ -z "${PINS_REPORT:-}" ] || echo "| $name | unchanged | ⚠️ could not be checked |" >> "$PINS_REPORT"
  fi
done
