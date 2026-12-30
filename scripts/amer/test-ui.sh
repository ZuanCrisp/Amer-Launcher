#!/usr/bin/env bash
# The launcher's UI tests, on a branded checkout: test-ui.sh <checkout>/launcher
#
# VODKA's own tests may expect a text with VODKA in it where Amer shows its own name, and VODKA adds tests in
# every release. So what fails is run once more with VODKA's name kept (VODKA_TEXT, see src/i18n.ts). What
# passes then is only that, and is listed as a warning; anything else is a real failure.
set -euo pipefail
cd "$1"
log="$(mktemp)"; trap 'rm -f "$log"' EXIT
failures() { grep -E '^(    )*not ok ' "$log" | sed -E 's/^ *not ok [0-9]+ - /  /' || true; }

if node --test --test-reporter=tap tests/*.test.mjs > "$log" 2>&1; then tail -8 "$log"; exit 0; fi
named="$(failures)"
if VODKA_TEXT=1 node --test --test-reporter=tap tests/*.test.mjs > "$log" 2>&1; then
  tail -8 "$log"
  while read -r name; do echo "::warning::This test of VODKA passes only with VODKA's name: $name"; done <<< "$named"
  exit 0
fi
cat "$log"
echo "Failed:"; failures
exit 1
