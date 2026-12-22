#!/usr/bin/env bash
# RUN-20261222-fj95yj for EXP-20261222-fj9379: the real thing, once neusis with
# _curiosity/backup.nix is deployed. Starts the backup unit (the lab's network is needed),
# restores the latest snapshot from teraraid to a temporary directory, and compares every file
# by hash. Asks for sudo once. A few minutes at most on the first backup.
#   notes/runs/RUN-20261222-fj95yj/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
if [ "$(id -u)" != 0 ]; then exec sudo env PATH="$PATH" OWNER="$(id -u):$(id -g)" UHOME="$HOME" "$0"; fi
out="$here/out"; mkdir -p "$out"
t=$(mktemp -d); trap 'rm -rf "$t"; chown -R "$OWNER" "$out"' EXIT
start=$(date +%s)
SECONDS=0; systemctl start restic-backups-lab.service || true
echo "unit: $(systemctl show -p Result --value restic-backups-lab.service), ${SECONDS}s" | tee "$out/unit.txt"
journalctl -u restic-backups-lab --since "@$start" --no-pager -o cat > "$out/backup.txt"; tail -12 "$out/backup.txt"
[ "$(stat -c %Y /var/lib/neusis-backup/lab 2>/dev/null || echo 0)" -ge "$start" ] || { echo "no success stamp: the backup was skipped or failed" >&2; exit 1; }
restic-lab snapshots --compact | tee "$out/snapshots.txt"
restic-lab stats --mode raw-data latest | tee "$out/size.txt"
SECONDS=0; restic-lab restore latest --target "$t" -q; echo "restore ${SECONDS}s" | tee -a "$out/unit.txt"
python3 -I "$here/../RUN-20261222-fj94x6/compare.py" "$t" "$start" "$UHOME/workspace" "$UHOME/Projects" "$UHOME/.claude" | tee "$out/result.txt"
