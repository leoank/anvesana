#!/usr/bin/env bash
# EXP-20261228-pxnjhh: the same SSD below btrfs (cryptroot, decrypted) and below LUKS (the raw partition).
# As root, charger in, about 45 s; from the repo root:
#   sudo bash notes/runs/RUN-20261228-pxnk2m/run.sh $(nix build --inputs-from . nixpkgs#fio --no-link --print-out-paths | head -1)/bin/fio
# The devices are only read. The one write test fills a 128 MiB file in /boot (vfat, not encrypted), then removes it.
set -euo pipefail
fio=$1; here=$(cd "$(dirname "$0")" && pwd); out=$here/results.txt; tmp=/boot/fio.tmp
[ "$(stat -f -c %a /boot)" -gt $(( 300 * 1024 * 1024 / $(stat -f -c %S /boot) )) ] || { echo "/boot has too little space" >&2; exit 1; }
before=$(cat /sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference)
pref() { for f in /sys/devices/system/cpu/cpu*/cpufreq/energy_performance_preference; do echo "$1" > "$f"; done; }
trap 'rm -f "$tmp"; pref "$before"; chown --reference="$here" "$out"' EXIT
pref 0
t() { local l=$1; shift; printf '%-44s ' "$l"
  "$fio" --name=t --direct=1 --ioengine=libaio --group_reporting --time_based --runtime=4 --ramp_time=0.5 "$@" \
    | grep -E '^ +(read|write):' | sed 's/^ *//'; }
{
  for dev in /dev/mapper/cryptroot /dev/nvme0n1p7; do
    r="--readonly --filename=$dev --offset=100g --size=8g"
    t "$dev read 4M x1"  $r --rw=read --bs=4m
    t "$dev read 1M x32" $r --rw=read --bs=1m --iodepth=32
    t "$dev read 4K x1"  $r --rw=randread --bs=4k
  done
  t "/boot write 4K x1, O_SYNC" --filename=$tmp --size=128m --rw=randwrite --bs=4k --sync=sync
  t "/boot write 4K x1, no wait" --filename=$tmp --size=128m --rw=randwrite --bs=4k
  t "/boot write 1M x32, no wait" --filename=$tmp --size=128m --rw=write --bs=1m --iodepth=32
} | tee "$out"
