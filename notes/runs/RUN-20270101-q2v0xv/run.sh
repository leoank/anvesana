#!/usr/bin/env bash
# EXP-20261230-s6j9t6: does the login screen start in the mode stored in /etc/xdg/monitors.xml?
# On curiosity, as the desktop user, after a restart and a login on battery, from the repo root:
#   notes/runs/RUN-20270101-q2v0xv/run.sh
# Every line with "->" is a change of mode by n1x-display-power since the boot; none is wanted.
set -euo pipefail
[ -e /etc/xdg/monitors.xml ] || { echo "/etc/xdg/monitors.xml is not there: not deployed yet" >&2; exit 1; }
out=${YAJNA_RUN_DIR:-$(cd "$(dirname "$0")" && pwd)}/journal.txt
journalctl -b --no-pager -o short-iso | grep -E 'n1x-display-power\[|Started Refresh rate' | cut -c1-200 | tee "$out"
