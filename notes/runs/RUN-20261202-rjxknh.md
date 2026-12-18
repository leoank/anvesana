---
id: RUN-20261202-rjxknh
type: run
schema_version: 1
kind: compute               # bench | compute | assembly | calibration
project: PRJ-0001
experiment: EXP-20261127-jtq8tp
protocols: []
status: planned           # planned | in_progress | done | aborted
created: 2026-12-02
author: agent:claude-anvesana-cpu-microarchitecture
script: notes/runs/RUN-20261202-rjxknh/run.sh         # executable that re-creates this run, relative to the repo root
commit: 6813e1dc2cea97e5dec0eff8af9027985780ce04
host: rogue
outputs:
  - path: notes/runs/RUN-20261202-rjxknh/out/ioreport-idle.txt
    sha256: 8a34f70cabbfa3f2beecd5580e97b6abe224315622d24fde1d23eca0e3411db2
  - path: notes/runs/RUN-20261202-rjxknh/out/ioreport-load.txt
    sha256: ad5db04cbb97ccf7498eb16c625bf5cf8ebee4abd9ff7e3399ab334528c381d9
  - path: notes/runs/RUN-20261202-rjxknh/out/hid-sensors-1.txt
    sha256: 27da04013758dcaff4410f5d22a54ef6d556e7b5cd58fec44f9e97e29ba9ddc7
  - path: notes/runs/RUN-20261202-rjxknh/out/hid-sensors-2.txt
    sha256: 27da04013758dcaff4410f5d22a54ef6d556e7b5cd58fec44f9e97e29ba9ddc7
  - path: notes/runs/RUN-20261202-rjxknh/out/hid-sensors-3.txt
    sha256: 27da04013758dcaff4410f5d22a54ef6d556e7b5cd58fec44f9e97e29ba9ddc7
asks: 'rogue: IOReport without root (612 channels, 5-10 ms): energy per rail in each channel''s own unit, cluster performance-state residency that maps one to one onto pmgr''s frequency tables'
found: GPU states do not match their table; HID sensor names stable in 3 processes
---

## Notes
rogue (M3 Max), an ordinary user; the IOReport probe at idle and with every CPU busy, then
the HID sensor names in three processes.
- **IOReport works without root**: 612 channels over 2 s, one sample plus delta in 5-10 ms.
  `/usr/lib/libIOReport.dylib` opens with `dlopen` from the shared cache.
- **Energy Model** (format 1, integers with a unit per channel): `CPU Energy` (mJ; 22 J over
  2 s busy, 27 J under all-core load), per-core and per-cluster rails (`EACC_CPU0`,
  `PACC0_CPU3`, ...), `GPU0` and `GPU CS0` (mJ), `GPU Energy` (nJ), `ANE0`, `DRAM0`, `DCS0`,
  `AMCC0`, display and PCIe (uJ). Units differ between channels, so each is converted by its
  own unit label.
- **CPU Complex Performance States**: `ECPU` has states `DOWN IDLE V0P5 .. V5P0` (6 active
  states), `PCPU` and `PCPU1` `DOWN IDLE V0P19 .. V19P0` (20). pmgr's `voltage-states1-sram`
  has 6 entries (1.020-2.568 GHz) and `voltage-states5-sram` 20 (1.092-4.056 GHz), stored in
  Hz: the k-th active state maps onto the k-th entry. Residency is in 24 MHz ticks (48.2 M
  over 2.008 s). Under all-core load all three clusters sat in their top state (2.568 and
  4.056 GHz).
- **CPU Core Performance States**: 14 channels for 16 cores, so per-core clocks are not
  complete; the sampler uses the cluster channels.
- **GPU Performance States** `GPUPH`: `OFF P1 .. P15`, 15 active states against 13 non-zero
  entries in `voltage-states9`; with no GPU load the mapping cannot be checked, so the GPU
  clock is left out. Active residency (1 - OFF) and `GPU Energy` are usable.
- **HID sensors**: 45 names, identical in three processes (the hand check from e3220cb, now
  recorded).

## Reproduce
Run `script` from the repo root in the project's dev shell at `commit`; it must produce the
same outputs. Note here what it cannot control.

## Checklist
- [ ] 
