#!/usr/bin/env bash
# Both VM tests at once; the lines that say what held go to out/.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here}/out
mkdir -p "$out"
one() {
  rm -f "$out/$1.txt"
  if nix build --impure --no-link -L -f "$here/test.nix" "$1" >"$out/$1.log" 2>&1; then r=passed; else r=FAILED; fi
  { grep -oE 'CHECK ok: .*' "$out/$1.log"; echo "$1: $r"; } >"$out/$1.txt"
}
one fallback & one trial & wait
cat "$out"/fallback.txt "$out"/trial.txt
! grep -q FAILED "$out"/*.txt
