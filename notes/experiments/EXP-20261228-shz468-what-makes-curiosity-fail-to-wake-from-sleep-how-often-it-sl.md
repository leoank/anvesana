---
id: EXP-20261228-shz468
type: experiment
schema_version: 1
title: "What makes curiosity fail to wake from sleep: how often it sleeps, how long, or the lid?"
asks: "What makes curiosity fail to wake from sleep: how often it sleeps, how long, or the lid?"                # what it asks; with found:, its line in lists
found: null               # what came of it, written when it is concluded
project: PRJ-0001
status: active           # planned | active | paused | concluded | abandoned
outcome: null             # null | positive | negative | inconclusive | infra
review: pending
influenced_by: [EXP-20261226-sm9r30]
created: 2026-12-28
author: agent:claude
protocols: []
materials: []
tags: [phase-10, suspend]
---

## Question

Since the SSD's link may go to L1.2 ([[EXP-20261226-sm9r30]]) curiosity reaches its deepest state when asleep. One such sleep,
by the lid at 06:02 on 2026-12-28, never ended: a black screen when the lid was opened about 11 h later, the laptop cool,
3 % of the battery used. Nothing reached the disk after the sleep began, so the log does not say why. What the sleeps
on that fix had in common, and not:

| Sleep | Length | Began, ended by | In its boot | Woke |
|---|---|---|---|---|
| 2026-12-27 01:39, trial system | 9 min | script, timer | 3rd | yes |
| 2026-12-27 01:54, trial system | 7.2 h | script, Enter | 4th | yes |
| 2026-12-27 17:01 | 52 min | lid, lid | 1st | yes |
| 2026-12-27 19:49 | 52 min | lid, lid | 1st | yes |
| 2026-12-28 04:36 | 12 min | not looked up, power key | 2nd | yes |
| 2026-12-28 06:02 | about 11 h | lid, lid | 3rd | **no** |
| 2026-12-29 07:01 | 47 s | not known, power key | 1st | yes |
| 2026-12-29 07:16 | about 12 h | power key, not known | 2nd | **no** |
| 2026-12-29 19:48 | 12 min | not known, not known | 1st | yes |
| 2026-12-30 07:50 | 3.7 h, at about 20 W | lid, not known (battery at 9 %) | 2nd | yes |
| 2026-12-30 11:30 | 6 h, at about 0.3 W | logind with the lid shut, lid | 3rd | yes |

The journal of the failed one stops at 06:02:10, at "user.slice: Unit now frozen", before the kernel's "PM: suspend entry",
which every other sleep has. That may only be what had reached the disk; the battery says it did reach low power. The sleep
of 2026-12-26 18:46 also has no end in the journal, but that was the forced power-off of the update test
([[RUN-20261226-mnpkbb]]).

## Hypothesis and predictions
- H1, chance on each sleep: any sleep can fail, whatever its length. If true, some of 40 short sleeps hang. If none
  does, the chance per short sleep is most likely under 7 % (95 % confidence).
- H2, length: something runs out or drifts over many hours. If true, short sleeps all wake and a night by the lid
  hangs, though perhaps not the first night.
- H3, the lid: opening it is what hangs. If true, the lid's short sleeps hang and the timer's do not.

- H4 (added 2026-12-30, from Ank): pressing the power button while it is waking from an opened lid is what hangs it.
  GNOME's action for that button is "suspend", so the press may send it back to sleep while the GPU and the rest are
  still starting. A press that is itself what wakes it is fine (2026-12-28 04:49, 2026-12-29 07:02). If true, it
  wakes every time once GNOME's action is "nothing", with the same presses; if it still hangs, the press does its
  harm below GNOME. The journal of a failed wake cannot show the press.

  2027-01-01: a third failed wake, the sleep of 2026-12-31 09:16, with the action already "nothing" for a day. It began
  10 s after the machine had woken itself at 9 % of battery, and never ended; the next start, 18:49, had the same firmware
  error record (BERT, same bytes) and dead GPU as after the first. Ank thinks the button was
  pressed then and nothing happened, which does not say whether it was hung already. So the setting is not enough, or not the cause. The receiver of [[EXP-20261230-rfxeyn]] was out for the first two
  and in for the third.

  The lengths, raised by Ank on 2027-01-01: the three that hung were opened after about 11, 12 and 9.5 h; every sleep up to
  7.4 h woke, among them four of 4 h and more. That fits H2, length. Linux asks the firmware for one state and sees one
  entry, so it cannot say whether the firmware goes deeper by itself later on; the battery used in the hung sleeps (about
  0.3 to 0.5 W) shows no second, lower level. When in the sleep it hangs is not known.
  A way to test it and to get round it: wake by the timer for some seconds every few hours through a night.

## Plan
On battery, as when it failed, each step written to disk before the next.
1. [[RUN-20261228-shz5mb]]: 10 short sleeps by the lid, about 10 minutes.
2. [[RUN-20261228-shz5ww]]: a night by the lid in the same boot, 8 h or more; repeated on other nights if it wakes.
3. [[RUN-20261228-shz64x]]: 30 sleeps of 60 s woken by a timer, about 45 minutes.
4. [[RUN-20261230-rfxfdx]], first now: 5 short sleeps by the lid, the power button pressed while it wakes, with GNOME's
   action for the button set to "nothing". Answers H4.
5. [[RUN-20270102-0tw2bx]], first now (2027-01-02): a night by the lid, 10 h or more, woken by a timer for some seconds
   every 3 h. Answers H2, and is a way round the hang if H2 holds. The plain night of step 2 waits: three of three stays
   over 9 h have hung already.

After a hang: wait 30 s with the lid open; press the power button briefly; if nothing, hold it until the laptop is off,
wait 30 s, start. Then read the last line of `results.jsonl`, the journal of the new boot (the firmware's error record)
and the battery's history. A timer that fires late, or a key that wakes it, means the wake signal was missed rather than Linux
hanging.

## Success criteria
A hang that can be brought about on purpose, by count, length or lid, so that a fix can be tested. If nothing hangs in
40 short sleeps and three nights, the failure is rare; the item stays open and every later sleep is watched in the journal.

## Runs
Listed from each run's `asks:` and `found:`; metric runs also land in
results.tsv. Notes on the runs as a whole go here.

## Conclusion
Written when status becomes `concluded`; an agent's draft waits for a human to approve it.
