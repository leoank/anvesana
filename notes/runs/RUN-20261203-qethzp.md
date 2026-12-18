---
id: RUN-20261203-qethzp
type: run
schema_version: 1
kind: compute               # bench | compute | assembly | calibration
project: PRJ-0001
experiment: EXP-20261203-qedsce
protocols: []
status: done              # planned | in_progress | done | aborted
created: 2026-12-03
author: agent:claude
script: notes/runs/RUN-20261203-qethzp/run.sh           # executable that re-creates this run, relative to the repo root
commit: 931e7445d414887a63a00bcbc5b0919f205d82f9
host: curiosity
outputs:
  - path: notes/runs/RUN-20261203-qethzp/out/result.txt
    sha256: 9eceded970d352c683d8e55495e6dbd05ae281a869e06d31d168722a83f4beb7
  - path: notes/runs/RUN-20261203-qethzp/out/before.json
    sha256: 4ee7da5a7c12ff392bc7eafc6f987c47e0c20820169291d31eb506de63d2476a
  - path: notes/runs/RUN-20261203-qethzp/out/after.json
    sha256: eae29010894836a273d0fcf4ec7c5bf38f9f2badc40d9e32480488c49a70c4ac
  - path: notes/runs/RUN-20261203-qethzp/out/awake.jsonl
    sha256: 717fcbcf537955be33bb58bb78efdf6b2f3e99edb39ba1874b240534aa419c29
  - path: notes/runs/RUN-20261203-qethzp/out/settle.jsonl
    sha256: 71d2e8b3a33739d895e840a6dc0cc9078613cb973cecffd4b741ef6099482dca
  - path: notes/runs/RUN-20261203-qethzp/out/env.txt
    sha256: f3724527481c7a066d404cc85ed86b56224161a924fd8d15e99c6126fcef753f
  - path: notes/runs/RUN-20261203-qethzp/out/journal.txt
    sha256: 77413c47a825a2bb7bbfeb1e165724ab80c06d35a99a8f85c42883dcb9c26587
  - path: notes/runs/RUN-20261203-qethzp/out/tad-after.txt
    sha256: 45f368a13f88d50c7aaa4db3d2a7dcaa7b9b8279014bd1f1a47526dc7deb1553
asks: 'baseline, 615.78.08 with S0ix off: 15.8 W in a 17.5-min s2idle against 12.2 W awake'
found: H1 holds; the DC timer woke it 149 s late (or something else did)
---

## Notes

Baseline arm of [[EXP-20261203-qedsce]]: today's boot (s2idle, 615.78.08,
`EnableS0ixPowerManagement: 0`), one suspend of `SECS` (900) seconds on battery, woken by
the ACPI time-and-alarm device's DC timer. Run by Ank in the GNOME session, charger
unplugged, lid open, on a desk. The script records the boot it ran under in `out/env.txt`.

Not controlled: battery level and temperature, what GNOME and the network did around the
suspend, the EC's update rate of the charge counter (read for two minutes after the resume
for that reason).

### Result (2026-12-03, 21:38-21:56 UTC)

`===RESULT===`: asleep 1050 s, **sleep 15.8 W** (awake idle with the screen on: 12.2 W),
337 mAh used (304 mAh at the resume, the counter fresh: the settle readings fall steadily at
the awake rate), hottest zone 65.4 C before and 64.8 C after, fan reading the same level
(`fan1_input` 2) before and after, GPU in D0 and runtime-active before the suspend, wakeup IRQ
70 (`ACPI:Event`), cpu0 entered `LPI-1` (core off) 3 times in s2idle.

So suspend draws more than awake idle; H1 holds by a wide margin. The machine stayed as warm
asleep as awake.

Differences from the plan:
- The DC timer was set for 900 s (due 21:53:38); the machine woke at 21:56:07, by itself per
  Ank, on IRQ 70, 149 s late. `dc_status` read 0x00 afterwards. Whether the timer or
  something else woke it is not settled; the next run will tell if the lateness repeats.
- The script printed `===RESULT===` only to Ank's terminal; `out/result.txt` is the same
  summary recomputed from the saved outputs with the arm time from the journal (sudo at
  21:38:37), not the script's own print.
- The `before` snapshot was taken before the sudo password prompt, 33 s before the alarm was
  armed; the summary subtracts only the awake time after the resume, so the sleep power is
  overstated by about 33 s x 12 W = 0.11 Wh, ~0.4 W. 15.4-15.8 W.
- Ank pressed the power button by accident at 21:56:24 (reaching for the fingerprint
  reader): a second suspend of 2 s during the settle readings, negligible.

## Reproduce
Run `script` from the repo root in the project's dev shell at `commit`; it must produce the
same outputs. Note here what it cannot control.

## Checklist
- [ ] Run on battery, lid open, 15 min
- [ ] Record with `yajna run record --outputs`
