---
id: RUN-20261230-rfxfst
type: run
schema_version: 1
kind: compute               # bench | compute | assembly | calibration
project: PRJ-0001
experiment: EXP-20261230-rfxeyn
asks: "what does n1x-sleep-log record for good and bad sleeps in daily use?"                # what was tried; with found:, its line in lists
found: "a bad sleep on the first try, 849 entries in 434 s at 14.6 W; its PCI states are those of a good sleep; all four bad sleeps had the Logitech receiver in"               # what it showed
protocols: []
status: done           # planned | in_progress | done | aborted
created: 2026-12-30
author: agent:claude
script: notes/runs/RUN-20261230-rfxfst/run.sh           # executable that re-creates this run, relative to the repo root
commit: 506bb0dbbe7fa2603ce71bc7061700c28ce51fe4
host: curiosity
outputs:
  - path: notes/runs/RUN-20261230-rfxfst/sleeps.txt
    sha256: eb54058e43aae6322996cde58853e16e5675d42e28266d02fcdb452c5d74c25d
  - path: notes/runs/RUN-20261230-rfxfst/kernel.txt
    sha256: 4bd0e0881b989484b93ff16ccd81b807b97f88e6d57b7642b8b8099418e1d8fb
---

## Notes

2027-01-01 21:15, 434 s: 849 entries into the deepest state, one every 0.51 s, 14.55 W. Each PCI device was put in the same
state as in the good sleep of 27 December ([[RUN-20261227-1rn4sh]]): the SSD and its port D3hot, the card reader D3hot, the
other ports D3cold. No interrupt stands out. So H1 and H2 find no support.

Every sleep by the lid or the menu of 10 minutes and more since the fix, and this one; battery in per cent from UPower, receiver from the kernel log:

| Sleep began | Length | Battery | Power | Logitech receiver (046d:c548) |
|---|---|---|---|---|
| 27 Dec 17:01 | 52 min | 95 to 94 | 1.2 W or less | out |
| 27 Dec 19:49 | 52 min | 90 to 89 | 1.2 W or less | out |
| 28 Dec 04:36 | 12 min | 71 to 70 | too short to say | out |
| 30 Dec 07:50 | 3.7 h | 80 to 9 | **19 W** | in |
| 30 Dec 11:30 | 6 h | 9 to 7 | 0.3 W | in, asleep again 9 s after waking |
| 31 Dec 00:48 | 39 min | 75 to 74 | 1.5 W or less | out |
| 31 Dec 02:16 | 4 h | 61 to 60 | 0.2 W | out |
| 31 Dec 08:09 | 67 min | 29 to 9 | **18 W** | in |
| 1 Jan 12:22 | 66 min | 30 to 9 | **19 W** | in |
| 1 Jan 13:28 | 7.4 h | 9 to 6 | 0.4 W | in, asleep again 6 s after waking |
| 1 Jan 21:15 | 7 min | 40 to 38 | **14.6 W** | in |

The sleep of 29 December 19:48 is left out, as it was charged at some point; those that never woke are on
[[EXP-20261228-shz468]]. At 9 % the machine wakes by itself and is put back to sleep.

The service runs on every sleep once it is deployed; the script collects what it wrote.

## Reproduce
Run `script` from the repo root in the project's dev shell at `commit`; it must produce the
same outputs. Note here what it cannot control.

## Checklist
- [ ] 
