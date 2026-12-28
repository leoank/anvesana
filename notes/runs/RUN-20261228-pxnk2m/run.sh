#!/usr/bin/env bash
# EXP-20261228-pxnjhh: the same SSD below btrfs (cryptroot, decrypted) and below LUKS (the raw partition).
# As root, charger in, about 45 s; from the repo root:
#   sudo bash notes/runs/RUN-20261228-pxnk2m/run.sh $(nix build --inputs-from . nixpkgs#fio --no-link --print-out-paths | head -1)/bin/fio
# The devices are only read. The one write test fills a 128 MiB file in /boot (vfat, not encrypted), then removes it.
set -euo pipefail
fio=$1; here=$(cd "$(dirname "$0")" && pwd); out=$here/results.txt; tmp=/boot/fio.tmp
[ "$(stat -f -c %a /boot)" -gt $(( 300 * 1024 * 1024 / $(stat -f -c %S /boot) )) ] || { echo "/boot has too little space" >&2; exit 1; }
pp() { gdbus call --system --dest org.freedesktop.UPower.PowerProfiles \
  --object-path /org/freedesktop/UPower/PowerProfiles --method "org.freedesktop.DBus.Properties.$1" \
  org.freedesktop.UPower.PowerProfiles ActiveProfile "${@:2}"; }
before=$(pp Get | grep -o "'[a-z-]*'" | tr -d "'")
trap 'rm -f "$tmp"; pp Set "<\"$before\">" >/dev/null; [ ! -e "$out" ] || chown --reference="$here" "$out"; echo "power profile put back: $before"' EXIT
raw=${RAW:-/dev/nvme0n1p7} crypt=${CRYPT:-/dev/mapper/cryptroot}

# Trimmed blocks read back as zeros without touching the flash, far too fast: take 8 GiB that holds data.
filled() { local i; for i in $(seq 0 31); do
  [ "$(dd if="$raw" bs=4k skip=$(( ($1 * 1024 + i * 256) * 256 )) count=1 iflag=direct status=none | tr -d '\0' | wc -c)" -gt 0 ] || return 1
done; }
at=; for g in ${OFFSETS:-$(seq 10 10 400)}; do if filled "$g"; then at=$g; break; fi; done
[ -n "$at" ] || { echo "no 8 GiB full of data found" >&2; exit 1; }
pp Set "<'performance'>" >/dev/null; sleep 3
t() { local l=$1; shift; printf '%-44s ' "$l"
  "$fio" --name=t --direct=1 --ioengine=libaio --group_reporting --time_based --runtime=4 --ramp_time=0.5 "$@" \
    | grep -E '^ +(read|write):' | sed 's/^ *//'; }
{
  echo "read at $at GiB"
  for dev in "$crypt" "$raw"; do
    r="--readonly --filename=$dev --offset=${at}g --size=8g"
    t "$dev read 4M x1"  $r --rw=read --bs=4m
    t "$dev read 1M x32" $r --rw=read --bs=1m --iodepth=32
    t "$dev read 4K x1"  $r --rw=randread --bs=4k
  done
  t "/boot write 4K x1, O_SYNC" --filename=$tmp --size=128m --rw=randwrite --bs=4k --sync=sync
  t "/boot write 4K x1, no wait" --filename=$tmp --size=128m --rw=randwrite --bs=4k
  t "/boot write 1M x32, no wait" --filename=$tmp --size=128m --rw=write --bs=1m --iodepth=32
} | tee "$out"
