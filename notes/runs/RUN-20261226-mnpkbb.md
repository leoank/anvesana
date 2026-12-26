---
id: RUN-20261226-mnpkbb
type: run
schema_version: 1
kind: compute               # bench | compute | assembly | calibration
project: PRJ-0001
experiment: EXP-20261226-hrrvc1
asks: 'On curiosity itself: is a good boot marked good, and does a one-boot trial give way to the normal system after a forced power-off?'                # what was tried; with found:, its line in lists
found: 'Yes to both: good after 7 s, the trial ran once, and the normal system came back by itself'               # what it showed
protocols: []
status: done           # planned | in_progress | done | aborted
created: 2026-12-26
author: agent:claude
script: notes/runs/RUN-20261226-mnpkbb/check.sh           # executable that re-creates this run, relative to the repo root
commit: 83eb5953793cfe4ee9620c7db15e98bfe8d355d0
host: curiosity
outputs:
  - path: notes/runs/RUN-20261226-mnpkbb/out/boots.txt
    sha256: 29626d8004fcdb78ba25fdf8601a8d8c6ed35432e9d9eff83bb95f8a6863b451
---

## Notes
By hand, by Ank, on 2026-12-26, with rebelfleet 1a4649a deployed by comin. The trial is the same
system with the tag `trial`: same kernel, initrd and parameters.

1. First boot of the deployed system, 18:38: one of its two tries used, the login screen confirmed
   in 7 s, the entry marked good.
2. `sudo try-system <trial>`, `reboot`, nothing touched in the menu: the trial started at 18:43 and
   was marked good as well.
3. In it, the power button held until the laptop was off. The press first began a suspend, the last
   line in its journal; there is no shutdown in it.
4. Next start, 18:47: the normal system, menu untouched. No failed units.

- The login-screen check does not run in the last boot: an entry once marked good is no longer
  counted. So this protects against a new system, not against a good one that breaks later.
- Not tried here: a system that really fails to boot. Its two tries and the way back are shown only
  in virtual machines ([[RUN-20261226-hrrwzc]]).

## Reproduce
Run `script` from the repo root in the project's dev shell at `commit`; it must produce the
same outputs. Note here what it cannot control.

It reads the three boots from curiosity's journal, so it works only there and while the journal keeps
them. The trial system: `nixosConfigurations.curiosity.extendModules` at rebelfleet 1a4649a with
`system.nixos.tags = [ "trial" ]`; the steps are above.
