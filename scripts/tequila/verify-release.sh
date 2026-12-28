#!/usr/bin/env bash
# Checks published Amer Tequila releases from the outside, the way a player gets them.
#
#   verify-release.sh <Tequila tag>...      for example v0.8.1
#
# Downloads the files, checks SHA256SUMS.txt, and compares its files with Tequila's own package.
set -euo pipefail
repo="${AMER_REPO:-ZuanCrisp/Amer-Launcher}"
here="$(cd "$(dirname "$0")" && pwd)"
[ $# -gt 0 ] || { sed -n '2,6p' "$0" | sed 's/^# \{0,1\}//'; exit 1; }
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
bad=0
check() { if "${@:2}" > /dev/null 2>&1; then echo "  ok    $1"; else echo "  FAIL  $1"; bad=1; fi; }

for tag in "$@"; do
  echo "tequila-$tag"
  d="$work/$tag"; mkdir -p "$d/w"; cd "$d"
  get() { curl -fsSL --retry 3 -o "$1" "https://github.com/$repo/releases/download/tequila-$tag/$1"; }
  get SHA256SUMS.txt || { echo "  FAIL  no such release"; bad=1; continue; }
  get Amer-Tequila-win64.zip & get Amer-Tequila-Setup.exe & python3 -I "$here/releases.py" fetch --tag "$tag" --work "$d" > /dev/null 2>&1 & wait
  check "SHA256SUMS.txt matches" sha256sum -c SHA256SUMS.txt
  unzip -q Amer-Tequila-win64.zip -d w
  for f in Amer-Tequila.exe tequila.exe README.md LICENSE trainer/kerosene/mods/Kerosene.asi trainer/truekeys/truekeys.exe trainer/vise/Install-VISE.cmd trainer/vi-emotes/pin.json; do
    check "has $f" test -f "w/$f"
  done
  check "the rest is Tequila's own, byte for byte" python3 -I "$here/package.py" --compare official w
  check "launcher and tequila.exe have the same build ID" grep -aqF "$(jq -r .build_id dl/release.json)" w/Amer-Tequila.exe
  # (The address is put together while it runs; a test in update.rs holds it to this repository.)
  check "updates come from $repo, tequila-v" bash -c "grep -aqF '$repo' w/Amer-Tequila.exe && grep -aqF 'tequila-v' w/Amer-Tequila.exe && ! grep -aqF 'recompdev/tequila/releases' w/Amer-Tequila.exe"
  check "no other launcher inside" test ! -e w/tequila-launcher.exe
  cd "$work"; rm -rf "$d"
done
[ $bad = 0 ] && echo "All good." || { echo "Something is wrong."; exit 1; }
