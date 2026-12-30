#!/usr/bin/env bash
# EXP-20261230-s6j9t6: which changes of mode make curiosity's panel go dark? You watch and answer.
# On curiosity, in the GNOME session, lid open, no external monitor, about 2 min, from the repo root:
#   notes/runs/RUN-20261230-s6jajb/run.sh          CHECK=1 only asks mutter whether it would accept each mode
# n1x-display-power is stopped meanwhile, so that it does not switch too, and started again at the end.
set -euo pipefail
out=${YAJNA_RUN_DIR:-$(cd "$(dirname "$0")" && pwd)}/answers.tsv
gdctl=$(systemctl --user show n1x-display-power -p Environment | grep -oE '/nix/store/[a-z0-9]+-mutter-[0-9.]+' | head -1)/bin/gdctl
[ "$("$gdctl" show | grep -c 'Monitor .* (')" = 1 ] || { echo "unplug the external monitor first" >&2; exit 1; }
"$gdctl" show | grep -q 'Monitor eDP-1' || { echo "the built-in panel is not on" >&2; exit 1; }
set_mode() { "$gdctl" set "${@:3}" --logical-monitor --primary --scale 2.0 --monitor eDP-1 --mode "3840x2400@$1" --color-mode "$2"; }
steps=(  # mode, colour mode
  "120.000+vrr bt2100" "60.000+vrr bt2100"     # the charger in, and out
  "120.000 bt2100"     "120.000+vrr bt2100"    # what GNOME starts in, then a login on the charger
  "120.000 bt2100"     "60.000+vrr bt2100"     # what GNOME starts in, then a wake on battery
  "60.000+vrr default" "60.000+vrr bt2100"     # HDR off, and on
)
if [ -n "${CHECK:-}" ]; then
  for s in "${steps[@]}"; do set_mode $s --verify && echo "accepted: $s"; done; exit
fi
systemctl --user stop n1x-display-power
trap 'systemctl --user start n1x-display-power; echo "n1x-display-power started again"' EXIT
from="60.000+vrr bt2100"; set_mode $from; sleep 3
printf 'from\tto\tdark\n' > "$out"
echo "Watch the screen. After each change, answer y if it went dark, even for a moment, or n if not."
n=0
for s in "${steps[@]}"; do
  n=$((n + 1)); read -rp "$n/${#steps[@]}: press Enter, then watch. " _
  sleep 1; set_mode $s; sleep 3
  a=; until [[ $a = [yn] ]]; do read -rp "   did it go dark? [y/n] " a; done
  printf '%s\t%s\t%s\n' "$from" "$s" "$a" >> "$out"; from=$s
done
echo; cat "$out"
