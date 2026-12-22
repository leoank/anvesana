#!/usr/bin/env bash
# RUN-20261209-s29cj7 for EXP-20261209-s25qna: does NVIDIA's VA-API driver (nvidia-vaapi-driver,
# the decoder Brave and Firefox use on curiosity) decode the codecs YouTube serves correctly?
#
# Makes test clips with software encoders (testsrc2 with noise, so the encoders have real work),
# then decodes each twice: in software, and through VA-API with the nvidia driver (frames kept
# on the GPU and downloaded, so a silent fallback to software would fail). Both decodes are
# hashed frame by frame as NV12: VP9, AV1 and H.264 decoding is bit-exact, so any differing
# frame is corruption. Errors, frame counts, times and the kernel log are kept.
#
# On curiosity, in the GNOME session, from the repo root (no sudo):
#   notes/runs/RUN-20261209-s29cj7/run.sh
# About 5 min; the machine may be used meanwhile, but leave video playback alone.
set -euo pipefail

out="${YAJNA_RUN_DIR:-$(dirname "$0")/out}"
mkdir -p "$out"
out=$(cd "$out" && pwd)
clips=$(mktemp -d)
trap 'rm -rf "$clips"' EXIT

pkgs='(builtins.getFlake (toString ./.)).inputs.nixpkgs.legacyPackages.aarch64-linux'
ffmpeg=$(nix build --no-link --print-out-paths --impure --expr "$pkgs.ffmpeg-full.bin")/bin/ffmpeg
vainfo=$(nix build --no-link --print-out-paths --impure --expr "$pkgs.libva-utils")/bin/vainfo
render=$(ls /dev/dri/renderD* | head -1)
export LIBVA_DRIVER_NAME=nvidia NVD_BACKEND=direct
since=$(date '+%Y-%m-%d %H:%M:%S')

{ uname -r; cat /proc/driver/nvidia/version 2>/dev/null || true; echo "render node $render"
  "$ffmpeg" -hide_banner -version | head -1; "$vainfo" 2>&1; } > "$out/env.txt"

# name  size  seconds  encoder args
cases=(
  "vp9-1080p   1920x1080 60 -c:v libvpx-vp9 -deadline realtime -cpu-used 8 -b:v 6M"
  "vp9-2160p   3840x2160 20 -c:v libvpx-vp9 -deadline realtime -cpu-used 8 -b:v 20M -row-mt 1 -tile-columns 2"
  "av1-1080p   1920x1080 60 -c:v libsvtav1 -preset 12 -b:v 4M"
  "av1-2160p   3840x2160 20 -c:v libsvtav1 -preset 12 -b:v 12M"
  "h264-1080p  1920x1080 60 -c:v libx264 -preset veryfast -b:v 8M"
)
ext() { case $1 in h264*) echo mp4 ;; *) echo webm ;; esac; }

: > "$out/results.jsonl"
for c in "${cases[@]}"; do
  read -r name size secs args <<<"$c"
  f="$clips/$name.$(ext "$name")"
  echo "== $name: encoding $size, $secs s"
  # shellcheck disable=SC2086
  "$ffmpeg" -hide_banner -loglevel error -f lavfi -i "testsrc2=size=$size:rate=30,noise=alls=12:allf=t" \
    -t "$secs" -pix_fmt yuv420p $args -an -y "$f"

  echo "   decoding in software"
  "$ffmpeg" -hide_banner -loglevel error -i "$f" -vf format=nv12 -f framemd5 "$out/$name.sw.md5"

  echo "   decoding through VA-API (nvidia)"
  t0=$(date +%s.%N); rc=0
  "$ffmpeg" -hide_banner -loglevel warning -hwaccel vaapi -hwaccel_device "$render" \
    -hwaccel_output_format vaapi -i "$f" -vf hwdownload,format=nv12 -f framemd5 "$out/$name.hw.md5" \
    2> "$out/$name.hw.log" || rc=$?
  t1=$(date +%s.%N)

  python3 -I - "$name" "$out/$name.sw.md5" "$out/$name.hw.md5" "$out/$name.hw.log" "$rc" "$t0" "$t1" \
    >> "$out/results.jsonl" <<'EOF'
import json, os, sys
name, sw, hw, log, rc, t0, t1 = sys.argv[1:8]
def hashes(p):
    if not os.path.exists(p):
        return []
    return [l.rsplit(",", 1)[1].strip() for l in open(p) if l.strip() and not l.startswith("#")]
a, b = hashes(sw), hashes(hw)
diff = sum(1 for x, y in zip(a, b) if x != y)
errs = [l.strip() for l in open(log) if l.strip()][:5]
print(json.dumps({"case": name, "hw_exit": int(rc), "frames_sw": len(a), "frames_hw": len(b),
                  "frames_differing": diff, "first_differing": next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), None),
                  "hw_secs": round(float(t1) - float(t0), 1), "hw_log": errs}))
EOF
  tail -1 "$out/results.jsonl"
done

journalctl -k --no-pager -o short-iso --since "$since" > "$out/kernel.txt" 2>&1 || true
python3 -I - "$out/results.jsonl" "$out/kernel.txt" <<'EOF'
import json, sys
r = [json.loads(l) for l in open(sys.argv[1])]
k = [l for l in open(sys.argv[2]) if any(w in l for w in ("NVRM", "Xid", "nvidia"))]
print("===RESULT=== " + json.dumps({"cases": {x["case"]: {kk: x[kk] for kk in ("hw_exit", "frames_sw", "frames_hw", "frames_differing", "hw_secs")} for x in r},
                                    "kernel_nvidia_lines": len(k)}))
EOF
