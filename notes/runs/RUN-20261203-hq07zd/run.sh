#!/usr/bin/env bash
# Re-creates RUN-20261203-hq07zd for EXP-20261203-hq07fn. Run from the repo root on curiosity, in
# the GNOME session, with an external monitor attached and extended (not mirrored):
#   notes/runs/RUN-20261203-hq07zd/run.sh
# Needs the person at the machine: pass 1 shows the portal's picker (choose the built-in
# panel), pass 2 and 3 want a window dragged around the panel and a video playing on it.
set -euo pipefail

out="${YAJNA_RUN_DIR:-$(dirname "$0")/out}"
mkdir -p "$out"

# The viewer from nix/n1x-mirror.nix, built with this flake's nixpkgs.
pkg=$(nix build --no-link --print-out-paths --impure --expr \
  "let f = builtins.getFlake (toString ./.); in f.inputs.nixpkgs.legacyPackages.aarch64-linux.callPackage ./nix/n1x-mirror.nix {}")
bin="$pkg/bin/n1x-mirror"
echo "$pkg" > "$out/package.txt"
{ gdctl show 2>&1 || true; } > "$out/monitors.txt"

pass() {   # name, seconds, prompt, args...
  local name=$1 secs=$2 prompt=$3; shift 3
  printf '\n== %s: %s\n   press Enter to start' "$name" "$prompt" >&2; read -r _
  "$bin" --stats --duration "$secs" "$@" > "$out/$name.out" 2> "$out/$name.log" || true
  grep '^===RESULT===' "$out/$name.out" | sed 's/^===RESULT=== //' > "$out/$name.json" || true
  echo "   $(cat "$out/$name.json")" >&2
}
pass first 20 "the picker appears: choose the built-in panel, tick 'remember' if offered" --ask
pass restored 60 "no picker expected; drag a window around the panel and play a video on it"
pass convert 60 "same again, with videoconvert in the pipeline" --convert

python3 - "$out" <<'EOF'
import json, sys, os
d = sys.argv[1]
r = {n: json.load(open(os.path.join(d, n + ".json"))) for n in ("first", "restored", "convert")
     if os.path.getsize(os.path.join(d, n + ".json"))}
print("===RESULT=== " + json.dumps({
    "restored_start_s": r.get("restored", {}).get("start_response_s"),
    "restored_token_used": r.get("restored", {}).get("restore_token_used"),
    "fps_median": r.get("restored", {}).get("fps_median"),
    "fps_min": r.get("restored", {}).get("fps_min"),
    "cpu_pct_mean": r.get("restored", {}).get("cpu_pct_mean"),
    "dmabuf": r.get("restored", {}).get("dmabuf"),
    "convert_fps_median": r.get("convert", {}).get("fps_median"),
    "convert_cpu_pct_mean": r.get("convert", {}).get("cpu_pct_mean")}))
EOF
