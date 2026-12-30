#!/usr/bin/env bash
# Checks published Amer LARP releases from the outside, the way a player gets them.
#
#   verify-release.sh <larp-more-better tag>...      for example v0.9.1
#
# Downloads the files, checks SHA256SUMS.txt, and compares its files with larp-more-better's own package.
set -euo pipefail
repo="${AMER_REPO:-ZuanCrisp/Amer-Launcher}"
here="$(cd "$(dirname "$0")" && pwd)"
[ $# -gt 0 ] || { sed -n '2,6p' "$0" | sed 's/^# \{0,1\}//'; exit 1; }
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
bad=0
check() { if "${@:2}" > /dev/null 2>&1; then echo "  ok    $1"; else echo "  FAIL  $1"; bad=1; fi; }

for tag in "$@"; do
  echo "larp-$tag"
  d="$work/$tag"; mkdir -p "$d/w"; cd "$d"
  get() { curl -fsSL --retry 3 -o "$1" "https://github.com/$repo/releases/download/larp-$tag/$1"; }
  get SHA256SUMS.txt || { echo "  FAIL  no such release"; bad=1; continue; }
  get Amer-LARP-win64.zip & get Amer-LARP-Setup.exe & python3 -I "$here/releases.py" fetch --tag "$tag" --work "$d" > /dev/null 2>&1 & wait
  check "SHA256SUMS.txt matches" sha256sum -c SHA256SUMS.txt
  unzip -q Amer-LARP-win64.zip -d w
  for f in Amer-LARP.exe README.md LICENSE rpc/gta6_rpc.exe addons/kerosene/mods/Kerosene.asi addons/truekeys/truekeys.exe addons/vi-emotes/pin.json; do
    check "has $f" test -f "w/$f"
  done
  check "the rest is larp-more-better's own, byte for byte" python3 -I "$here/package.py" --compare official w
  check "updates come from $repo" grep -aqF "api.github.com/repos/$repo/releases" w/Amer-LARP.exe
  check "no other launcher inside" test ! -e w/larp-launcher.exe
  cd "$work"; rm -rf "$d"
done
[ $bad = 0 ] && echo "All good." || { echo "Something is wrong."; exit 1; }
