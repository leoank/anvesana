#!/usr/bin/env bash
# EXP-20261127-jtq8tp plan step 2 on rogue, as an ordinary user: what macOS tools show without
# root (sysctl, pmset, ioreg power sources and SMC/IOReport presence).
#   notes/runs/<this run>/run.sh   (no dev shell needed)
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
{
echo "== id"; id
echo "== sysctl"; sysctl hw.memsize hw.perflevel0.logicalcpu hw.perflevel1.logicalcpu vm.loadavg machdep.cpu.brand_string 2>&1
echo "== pmset"; pmset -g batt 2>&1; pmset -g therm 2>&1
# Whole top-level keys only: the BatteryData line also holds the battery's serial (ADR-0004).
echo "== AppleSmartBattery (selected keys)"; ioreg -rn AppleSmartBattery 2>&1 | grep -E '^ *"(ExternalConnected|InstantAmperage|Voltage|Temperature|CurrentCapacity|IsCharging)" = ' | head
echo "== SMC and IOReport services"; ioreg -l -w0 2>&1 | grep -oE 'class (AppleSMC[A-Za-z]*|AppleARMPMU[A-Za-z]*)' | sort | uniq -c
echo "== IOReport framework"; ls /usr/lib/libIOReport.dylib 2>&1; ls /System/Library/PrivateFrameworks/IOReport.framework 2>&1 | head -2
echo "== powermetrics without root"; powermetrics -n 1 -i 100 --samplers cpu_power 2>&1 | head -3
echo "== vm_stat"; vm_stat 2>&1 | head -5
} > "$out/inventory.txt" 2>&1
cat "$out/inventory.txt"
