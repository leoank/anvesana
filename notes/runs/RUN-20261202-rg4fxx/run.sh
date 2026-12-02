#!/usr/bin/env bash
# EXP-20261202-rff1ca: hw/monitor.py and `anvesana monitor --csv` side by side at 1 s on this
# host through idle 30 s, all-core CPU load 40 s, GPU compute 40 s (when nvidia-smi exists) and
# idle 30 s, then compare.py pairs their rows. Run from the repo root as an ordinary user:
#   nix develop -c notes/runs/RUN-20261202-rg4fxx/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
h=$(hostname -s | tr A-Z a-z)
extra=()
gpu=0
if command -v nvidia-smi >/dev/null; then extra=(--extra nvidia); gpu=1; fi
cargo build --release -q -p anvesana-cli
uv sync -q "${extra[@]}"

work=$(mktemp -d)
pf=$work/phase sf=$work/stop
echo idle > "$pf"
uv run --no-sync python -m anvesana monitor --output "$out/$h-python.csv" --interval 1 \
  --phase-file "$pf" --stop-file "$sf" --quiet > /dev/null &
py=$!
./target/release/anvesana monitor --csv "$out/$h-rust.csv" --interval 1 \
  --phase-file "$pf" --stop-file "$sf" &
rs=$!

sleep 30
echo cpu > "$pf"
n=$(getconf _NPROCESSORS_ONLN)
pids=()
for _ in $(seq "$n"); do yes > /dev/null & pids+=($!); done
sleep 40
kill "${pids[@]}"
if [ "$gpu" = 1 ]; then
  echo gpu > "$pf"
  uv run --no-sync python -m anvesana gpu --compute-only --duration 40 > "$out/$h-gpu-load.log" 2>&1 || true
fi
echo idle > "$pf"
sleep 30
touch "$sf"
wait "$py" "$rs"
rm -rf "$work"
python3 "$here/compare.py" "$out/$h-python.csv" "$out/$h-rust.csv" | tee "$out/$h-compare.txt"
