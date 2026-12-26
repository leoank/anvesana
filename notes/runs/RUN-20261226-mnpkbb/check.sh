#!/usr/bin/env bash
# Reads what the three boots of the trial left in curiosity's journal; the trial itself is by hand (see the page).
set -euo pipefail
out=${YAJNA_RUN_DIR:-$(dirname "$0")}/out; mkdir -p "$out"
j() { journalctl --no-pager -o short-iso -b "$@"; }
{
  for b in 26a84ec88c544cb685fd6cb5ba1783f4:deployed 54331405c85447eea9bff85144d33f45:trial 95ca3d28910f4f2084bc7fb3b8f758ca:after-power-off; do
    id=${b%%:*}
    echo "== ${b#*:} $id"
    j "$id" -k | grep -o 'init=/nix/store/[^ ]*' | head -n 1 || true
    j "$id" -u desktop-came-up -u systemd-bless-boot | sed -n '1,20p'
    echo "last line:"; j "$id" -n 1
  done
} | sed '/^== after/,$ { /^last line:/,$d }' | tee "$out/boots.txt"
