#!/usr/bin/env bash
# EXP-20261230-rfxeyn: what n1x-sleep-log and the kernel wrote about every sleep since it was deployed.
# On curiosity, as the desktop user: notes/runs/RUN-20261230-rfxfst/run.sh
set -euo pipefail
out=${YAJNA_RUN_DIR:-$(cd "$(dirname "$0")" && pwd)}
journalctl -t n1x-sleep-log --no-pager -o short-iso > "$out/sleeps.txt"
journalctl _TRANSPORT=kernel -g 'PCI PM: Suspend|PM: ' --since 2026-12-30 --no-pager -o short-iso > "$out/kernel.txt"
grep -c 'after:' "$out/sleeps.txt"
