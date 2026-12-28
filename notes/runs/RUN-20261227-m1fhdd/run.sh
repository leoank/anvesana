#!/usr/bin/env bash
# The Linux baseline of curiosity (EXP-20261227-m1fg0k): the full suite twice on the performance
# profile, with the balanced one between them. From the repo root, as the desktop user, after
# prepare.sh. Charger plugged in, everything else closed; it keeps the laptop awake by itself.
#   SMOKE=1 bash .../run.sh    every step with 2-second tests, to check the script; numbers mean nothing
#   PART=llm bash .../run.sh   after a first run whose LLM test failed: a third full performance run, then LLM
#                              alone on balanced and on performance; about 45 minutes
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here}
if [ -z "${INHIBITED:-}" ]; then
  INHIBITED=1 exec systemd-inhibit --what=idle:sleep:handle-lid-switch --who=anvesana --why="benchmark baseline" "$0" "$@"
fi
full=() some=(--only cpu,cublaslt,tensorrt_rtx,llm) llm=(--only llm) kind=baseline pause=120 env=env.txt
[ "${PART:-}" != llm ] || env=env-llm.txt
if [ -n "${SMOKE:-}" ]; then
  export ANVESANA_RESULTS_DIR=${XDG_RUNTIME_DIR:-/tmp}/anvesana-smoke
  out=$ANVESANA_RESULTS_DIR kind=smoke pause=2
  full=(--duration 2 --cooldown 1 --only cpu,gpu,tensor,cublaslt,tensorrt_rtx,disk)
  some=(--duration 2 --cooldown 1 --only cublaslt)
  llm+=(--duration 2 --cooldown 1 --set llm.models=gpt-oss-20b --set llm.reps=1)
fi
export ANVESANA_RESULTS_DIR=${ANVESANA_RESULTS_DIR:-$HOME/anvesana-results}
mkdir -p "$out" "$ANVESANA_RESULTS_DIR"

[ "$(cat /sys/class/power_supply/PSR0/online)" = 1 ] || { echo "plug the charger in first" >&2; exit 1; }
systemctl is-active -q n1x-gpu-boost || { echo "n1x-gpu-boost is not running" >&2; exit 1; }
ANVESANA_MONITOR_BIN=$(nix build .#anvesana --no-link --print-out-paths)/bin/anvesana
export ANVESANA_MONITOR_BIN
# btrfs compresses the disk test's repeated block to nothing; in this directory it does not.
disk=$HOME/.cache/anvesana/disk-test
python3 "$here/nocow-dir.py" "$disk"

fhs() { nix develop -c anvesana-fhs -c "$1"; }
# bench check only looks for the file: on 2026-12-28 it could not load libssl and every LLM test failed.
fhs "\$(find ~/.cache/anvesana/llama.cpp -name llama-bench | head -1) --help" >/dev/null || { echo "llama-bench does not start" >&2; exit 1; }
pp() { gdbus call --system --dest org.freedesktop.UPower.PowerProfiles \
  --object-path /org/freedesktop/UPower/PowerProfiles --method "org.freedesktop.DBus.Properties.$1" \
  org.freedesktop.UPower.PowerProfiles ActiveProfile "${@:2}"; }
before=$(pp Get | grep -o "'[a-z-]*'" | tr -d "'")
trap 'pp Set "<\"$before\">" >/dev/null; echo "power profile put back: $before"' EXIT

suite() {   # name, profile, bench run arguments
  local name=$1 profile=$2; shift 2
  pp Set "<\"$profile\">" >/dev/null
  sleep "$pause"
  echo "== $name: $profile ($(cat /etc/tuned/active_profile))"
  local extra=(); [[ " $* " == *" --only "* && " $* " != *disk* ]] || extra=(--set "disk.path=$disk/bench.tmp")
  fhs "uv run --no-sync bench run --machine bbaum-pc-7 --tag $kind-$name ${extra[*]} $*" \
    || echo "bench run exited with $?; what it measured is kept"
}
{
  git rev-parse HEAD; uname -r; cat /sys/class/dmi/id/bios_version /proc/driver/nvidia/version
  readlink -f /run/current-system; free -g | sed -n 2p; cat /proc/loadavg
  grep -H . /sys/bus/pci/devices/0000:01:00.0/link/*
} > "$out/$env"

if [ "${PART:-}" = llm ]; then
  suite performance-3 performance "${full[@]}"
  suite balanced-llm balanced "${llm[@]}"
  suite performance-llm performance "${llm[@]}"
  exit
fi

suite performance-1 performance "${full[@]}"
suite balanced balanced "${some[@]}"
suite performance-2 performance "${full[@]}"

cmp() { fhs "uv run --no-sync bench compare $1 $2 --all-metrics --markdown $out/$3.md" >/dev/null && echo "wrote $out/$3.md"; }
m=bbaum-pc-7
cmp $m@-2 $m@latest repeat            # the two performance runs: is it repeatable?
cmp $m@-2 $m@-1 balanced              # what balanced and the GPU boost change
cmp $m@baseline:windows $m@latest windows
cmp "$PWD/data/curated_runs/$m/${m}_2026-11-18_143844_linux_nixos-curiosity-perf-ac/run.json" $m@latest november
fhs "uv run --no-sync bench runs $m" | tail -4
