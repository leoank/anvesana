#!/usr/bin/env bash
# RUN-20261203-j6natm for EXP-20261203-hmds0e, H1: does curiosity's display engine scale a
# plane onto the panel (eDP-1) through nvidia-drm, with no driver change?
#
# Run it on curiosity from a text console, not from a terminal in GNOME: press Ctrl+Alt+F3,
# log in as yourself, cd to the repo root, then
#   notes/runs/RUN-20261203-j6natm/run.sh
# GNOME can stay logged in on its own console: switching away makes mutter give up the display,
# so modetest (run with sudo) can take it. Ctrl+Alt+F2 (or F1) goes back to GNOME afterwards.
# Each case draws libdrm's test pattern on the panel; look at it, press Enter to end the case,
# then answer the question.
set -euo pipefail

out="${YAJNA_RUN_DIR:-$(dirname "$0")/out}"
mkdir -p "$out"
t0=$(date +%s)

# modetest and drm_info from this flake's nixpkgs.
pkgs='(builtins.getFlake (toString ./.)).inputs.nixpkgs.legacyPackages.aarch64-linux'
modetest=$(nix build --no-link --print-out-paths --impure --expr "$pkgs.libdrm.bin")/bin/modetest
drm_info=$(nix build --no-link --print-out-paths --impure --expr "$pkgs.drm_info")/bin/drm_info

card=
for c in /sys/class/drm/card[0-9]; do
  [ "$(basename "$(readlink -f "$c/device/driver")")" = nvidia ] && card=/dev/dri/$(basename "$c") && break
done
[ -n "$card" ] || { echo "no nvidia-drm card" >&2; exit 1; }

sudo -v
sudo "$drm_info" -j "$card" > "$out/drm_info.json"
cat /proc/driver/nvidia/version > "$out/driver.txt" 2>/dev/null || true
uname -r >> "$out/driver.txt"

# The panel's connector (eDP, type 14), its CRTC, and that CRTC's primary and overlay planes.
read -r conn crtc primary overlay < <(python3 -I - "$out/drm_info.json" <<'EOF'
import json, sys
dev = list(json.load(open(sys.argv[1])).values())[0]
conn = next(c for c in dev["connectors"] if c["type"] == 14 and c["status"] == 1)
crtc_ids = [c["id"] for c in dev["crtcs"]]
cur = conn["properties"].get("CRTC_ID", {}).get("value") or 0
if cur not in crtc_ids:
    enc = next(e for e in dev["encoders"] if e["id"] == conn["encoders"][0])
    cur = next(cid for i, cid in enumerate(crtc_ids) if enc["possible_crtcs"] & (1 << i))
bit = 1 << crtc_ids.index(cur)
def plane(kind):
    return next(p["id"] for p in dev["planes"]
                if p["properties"]["type"]["value"] == kind and p["possible_crtcs"] & bit)
print(conn["id"], cur, plane(1), plane(0))
EOF
)
echo "eDP connector $conn, CRTC $crtc, primary plane $primary, overlay plane $overlay" | tee "$out/ids.txt"

answers=()
case_run() {   # name, question, modetest args...
  local name=$1 question=$2; shift 2
  printf '\n== %s\n   %s\n   Look at the panel, then press Enter to end the case.\n' "$name" "$question"
  local rc=0
  sudo "$modetest" -M nvidia-drm "$@" > "$out/$name.txt" 2>&1 || rc=$?
  read -r -p "   Answer (y/n, or a few words): " ans
  printf 'modetest %s\nexit %d\nanswer: %s\n' "$*" "$rc" "$ans" >> "$out/$name.txt"
  answers+=("$(python3 -I -c 'import json,sys; print(json.dumps({"case": sys.argv[1], "exit": int(sys.argv[2]), "answer": sys.argv[3]}))' "$name" "$rc" "$ans")")
}

mode="$conn@$crtc:3840x2400"
# modetest waits for Enter on its own after setting the mode, before it tears it down.
case_run native "Control: does the test pattern cover the whole panel?" \
  -s "$mode"
case_run overlay-centred "Control: is there a second, smaller pattern in the middle (a quarter of the panel)?" \
  -s "$mode" -P "$overlay@$crtc:1920x1200+960+600"
case_run overlay-scaled-2x "Does the second pattern cover the whole panel (scaled x2), not only the top-left quarter?" \
  -s "$mode" -P "$overlay@$crtc:1920x1200*2"
case_run overlay-scaled-3440 "Is the second pattern as wide as the panel, with a band above and below?" \
  -s "$mode" -P "$overlay@$crtc:3440x1440+0+396*1.116279"
case_run primary-atomic-scaled-2x "Atomic, main layer: does one pattern cover the whole panel (1920x1200 scaled x2)?" \
  -a -s "$mode" -P "$primary@$crtc:1920x1200*2"

journalctl -k --no-pager -o short-iso --since "@$t0" > "$out/kernel.txt" 2>&1 || true
printf '%s\n' "${answers[@]}" > "$out/answers.jsonl"
python3 -I - "$out/answers.jsonl" <<'EOF'
import json, sys
r = [json.loads(l) for l in open(sys.argv[1])]
print("===RESULT=== " + json.dumps({x["case"]: {"exit": x["exit"], "answer": x["answer"]} for x in r}))
EOF
echo "Done. Ctrl+Alt+F2 (or F1) goes back to GNOME."
