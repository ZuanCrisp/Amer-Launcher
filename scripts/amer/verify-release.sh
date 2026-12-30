#!/usr/bin/env bash
# Check published Amer releases from the outside, the way a player gets them.
#
#   verify-release.sh <tag>...
#
# Downloads each Windows ZIP (and Setup, Linux tar), checks SHA256SUMS.txt, and builds the expected vodka.exe
# from Vodka Continued's own release plus overlay_title.py: the packaged one must be identical byte for byte.
set -euo pipefail
repo="${AMER_REPO:-ZuanCrisp/Amer-Launcher}"
here="$(cd "$(dirname "$0")" && pwd)"
[ $# -gt 0 ] || { sed -n '2,8p' "$0" | sed 's/^# \{0,1\}//'; exit 1; }
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
bad=0
check() { if "${@:2}" > /dev/null 2>&1; then echo "  ok    $1"; else echo "  FAIL  $1"; bad=1; fi; }
same() { [ "$(sha256sum < "$1")" = "$(sha256sum < "$2")" ]; }
count() { [ "$(grep -aoF -- "$2" "$3" | wc -l)" "$1" "${4:-1}" ]; }

for tag in "$@"; do
  echo "$tag"
  d="$work/$tag"; mkdir -p "$d/official"; cd "$d"
  get() { curl -fsSL --retry 3 -o "$1" "https://github.com/$repo/releases/download/$tag/$1"; }
  get SHA256SUMS.txt || { echo "  FAIL  no such release"; bad=1; continue; }
  for f in $(awk '{ sub(/^\*/, "", $2); print $2 }' SHA256SUMS.txt); do get "$f"; done
  check "SHA256SUMS.txt matches: $(awk '{ printf "%s ", $2 }' SHA256SUMS.txt)" sha256sum -c SHA256SUMS.txt
  mkdir w; unzip -q amer-win64.zip -d w
  for f in Amer.exe vodka.exe README.md LICENSE rpc/gta6_rpc.exe trainer/kerosene trainer/truekeys/truekeys.exe trainer/vise/Install-VISE.cmd trainer/vi-emotes/pin.json shader-replace; do
    check "has $f" test -e "w/$f"
  done
  check "an installed launcher takes it as an update to $tag" grep -aqF "VODKA-CONTINUED-RELEASE:${tag#v};" w/Amer.exe
  check "VIronMan is not inside" bash -c '! find w -iname "VIronMan*" | grep -q .'
  check "Amer.exe updates from $repo" count -ge "$repo" w/Amer.exe
  check "vodka.exe says AMER in F9 and F10" count -eq "AMER   " w/vodka.exe
  check "Amer.exe cannot send crash reports" test "$(grep -aoF workers.dev w/Amer.exe | wc -l)" = 0
  curl -fsSL --retry 3 -o official/v.zip "${VODKA_HOST:-https://git.gtahub.st}/${VODKA_REPO:-ClemEsBot1/vodka-continued}/releases/download/vodka-continued-${tag#v}/vodka-continued-win64.zip"
  unzip -q -j official/v.zip vodka-continued.exe -d official; mv official/vodka-continued.exe official/vodka.exe
  python3 -I "$here/overlay_title.py" official/vodka.exe > /dev/null
  check "vodka.exe is Vodka Continued's own, except the F9 and F10 name and logo" same official/vodka.exe w/vodka.exe
  cd "$work"; rm -rf "$d"
done
[ $bad = 0 ] && echo "All good." || { echo "Something is wrong."; exit 1; }
