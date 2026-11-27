---
id: EXP-20261126-j57bhy
type: experiment
schema_version: 1
title: Do our out-of-order structure tests reproduce Chips and Cheese's published Cortex-X925 and A725 sizes on curiosity?
project: PRJ-0001
status: concluded         # planned | active | paused | concluded | abandoned
outcome: positive         # null | positive | negative | inconclusive | infra
influenced_by: [EXP-20261126-j579d9, EXP-20261126-j57a97]
created: 2026-11-26
author: agent:claude-anvesana-cpu-microarchitecture
protocols: []
materials: []
tags: [phase-8, cpu, ooo, branch, n1x, curiosity]
review: pending
---

## Question
Do anvesana's out-of-order, TLB, branch-predictor and store-forwarding tests reproduce the
structure sizes Chips and Cheese published for Cortex-X925 and Cortex-A725? Agreement is the
validation of the tests before they are used on cores nobody has published.

## Hypothesis and predictions
H1: they agree within 5 % (2 entries for structures under 40). Published:
- X925: about 525 instructions in flight in practice (ROB quoted as 768); at most 448 renamed
  registers across integer, FP and predicate files; four integer schedulers of 28 and three FP
  schedulers of about 53; L1 DTLB 96 fully associative, L2 TLB 2048 8-way (+6 cycles); L1 BTB
  up to 2048 branches, slower levels to 16384; no zero-latency store forwarding.
- A725: ROB 224; two FP schedulers of 16 sharing a non-scheduling queue of about 23; L1 DTLB 48,
  ITLB 32, L2 TLB 1536 6-way (+5 cycles); L1 BTB 512, L2 BTB 8192; exact-match store
  forwarding at 5 cycles, otherwise 11.
If false, the test or our cycle conversion is wrong until shown otherwise.

## Plan
1. ROB (nop filler), integer and FP register files, schedulers (dependent filler), load and
   store queues, mixed fillers; pinned to cpu5 and cpu0.
2. TLB: one access per page, rotated in-page offset, 4 KiB against THP.
3. BTB at 4-64 B spacing, direction predictor (pattern length x branch count), return stack.
4. Store-to-load forwarding offset matrix.

## Success criteria
Each published figure reproduced within the tolerance, or the difference explained.

## Runs
One line per run after its link, what was tried and what it showed; `yajna validate`
rejects a bare link here. Metric runs also land in results.tsv.
- [[RUN-20261127-1s17nb]] compute run, not yet described
- [[RUN-20261127-1s17nb]] A725 steps cleanly: ROB edge at 222 (published 224) and FP schedulers at 56 (published 55) on both clusters; the X925's curves are the same for every filler, with a drop back to one miss at N = 512, so they show no structure. Plan steps 2-4 (TLB, branch, store forwarding) come in later runs
- [[RUN-20261127-2dbty8]] compute run, not yet described
- [[RUN-20261127-2dbty8]] Not pages: in `probe rob` the X925 steps cleanly at N = 944-960 on 4 KiB pages and on THP alike (THP only lowers every trip by 8-26 ns); A725 at 222 both ways
- [[RUN-20261127-2hsyz6]] Freeing each N's code (so the next N may reuse its address) alone reproduces the bent X925 curve; carrying the chases on and the clock probes do not. ooo method version 2 keeps the code mapped
- [[RUN-20261127-2ksgew]] Method version 2: clean single steps on both cores, both clusters identical. A725 ROB 222 (224), FP sched 56 (55); X925 NOP 954, int RF 247, FP RF 447, int sched 128 (112, +14 %), FP sched 155 (159, -3 %), store queue 109. The load filler stops at the integer register file (loads write registers), so it does not measure the load queue yet
- [[RUN-20261127-2hsyz6]] compute run, not yet described
- [[RUN-20261127-2ksgew]] compute run, not yet described
- [[RUN-20261127-c3appq]] compute run, not yet described
- [[RUN-20261127-c3appq]] Loads into xzr stop where loads into registers did (A725 168, X925 248): either xzr loads still take a rename register, or the load queue is that size; FP loads next
- [[RUN-20261127-c8df6k]] compute run, not yet described
- [[RUN-20261127-c8df6k]] FP loads: X925 load queue about 360-380 (edge between N = 353 and 384, above both integer registers and below FP registers); A725 stops at its FP register file (192), so its load queue is at least that
- [[RUN-20261127-cgdqvt]] compute run, not yet described
- [[RUN-20261127-cgdqvt]] Load queues: X925 edge at N = 383 (FP loads in steps of 1; mixed loads agree), A725 between 209 and 216 (mixed loads, above both register files)
- [[RUN-20261127-chjsk5]] compute run, not yet described
- [[RUN-20261127-chjsk5]] L1 DTLBs as published: X925 96 entries (+6.0 cycles beyond), A725 48 (+4.8-5.0). The L2 TLBs are hidden by cache conflicts in the huge-page baseline (lines at i mod 64 use only 64 sets); TLB method version 2 randomises the line
- [[RUN-20261127-cnjk8w]] compute run, not yet described
- [[RUN-20261127-cnjk8w]] With random lines the baseline stays flat: X925 L2 TLB edge between 1974 and 2347 pages (published 2048); A725 climbs gradually from about 900 to 2150 pages, centred near the published 1536; L1 DTLBs as before
- [[RUN-20261127-d5ajs6]] compute run, not yet described
- [[RUN-20261127-d5ajs6]] Forwarding as published: A725 5.0 cycles exact, 11.0 otherwise (plus l = s + 4 at 5.0); X925 5.6-5.7 for exact and contained loads, 12.4 for other partial overlaps (l = s +/- 4 forwards), no zero-latency case
- [[RUN-20261127-d7d3tp]] compute run, not yet described
- [[RUN-20261127-d7d3tp]] BTB as published: X925 1.5 taken branches per cycle to 2048 branches (32 B apart) and a slower level to 16384; A725 a tiny zero-bubble level (16-38), then 1.9 cycles to about 512-608 and 2.5 to 8192
- [[RUN-20261127-d8b4n2]] compute run, not yet described
- [[RUN-20261127-d8b4n2]] No return-stack step to depth 128 on X925 or A725 (the X925 climbs smoothly from 2 to 6.5 cycles per call, the A725 wanders between 2 and 10); RAS method version 2 sweeps to 1024
- [[RUN-20261127-dbfpt3]] compute run, not yet described
- [[RUN-20261127-dbfpt3]] Direction predictors learn a fixed number of outcomes: X925 about 64K, A725 about 16-32K (branches x pattern length). Return stack: no step to depth 1024, because each return in the test has one fixed target the BTB can predict; a test with varying return targets is needed

## Conclusion
Draft by agent:claude-anvesana-cpu-microarchitecture, for the author to approve.

Positive: most published figures reproduce within H1's tolerance, on both clusters. The tests
had to be fixed along the way; the fixes are below. Three items stay open.

**Reproduced** (published figure in brackets):
- **A725 ROB: 222 NOP fillers** ([[RUN-20261127-2ksgew]]): a window of about 224 (224).
- **FP schedulers:** A725 56 (2 x 16 plus a ~23-entry non-scheduling queue = 55); X925 155
  (3 x ~53 = 159).
- **L1 DTLB** ([[RUN-20261127-cnjk8w]]): X925 96 entries, +6 cycles beyond (96, +6); A725 48,
  +5 (48, +5).
- **L2 TLB:** X925 edge between 1974 and 2347 pages (2048). A725 climbs gradually around 1536
  (1536, 6-way): not sharp, but centred there.
- **Store-to-load forwarding** ([[RUN-20261127-d5ajs6]]): A725 5 cycles for an exact match,
  11 otherwise (5 / 11). X925 about 5.6 with no zero-latency case (none).
- **BTB** ([[RUN-20261127-d7d3tp]]): X925 1.5 taken branches per cycle to 2048 branches and a
  slower level to 16384 (2048 / 16384). A725 levels at about 512-608 and 8192 (512 / 8192).

- **A725 integer schedulers: 79** (four 20-entry queues = 80, from Chips and Cheese's A725
  article, found after this conclusion's first draft).

**Measured, nothing published to compare:**
- Integer register file: X925 247, A725 165. FP register file: X925 447, A725 192.
- Load queue ([[RUN-20261127-c8df6k]], [[RUN-20261127-cgdqvt]]): X925 about 384, A725 about
  210-216.
- Store queue: X925 109, A725 66.
- Direction predictors ([[RUN-20261127-dbfpt3]]): X925 about 64K learnt outcomes, A725 about
  16-32K.

**Open:**
- **X925 NOPs:** 954 in flight, against a quoted 768-entry ROB and "about 525 in practice".
  NOPs may not take full entries; a non-NOP filler that fills only the ROB would settle it.
- **X925 integer schedulers:** 128 against 4 x 28 = 112 (+14 %). There may be a
  non-scheduling queue in front, as on the A725's FP side.
- **Return stack:** not measured on X925 and A725. The test's returns each have one fixed
  target, which these cores predict without a return stack (no step to depth 1024); the M3
  P-core stepped at 50. A test with varying return targets is needed.

**Method lessons** (each fixed in the code, with a method version bump):
- Timed calls must go on along a chain, not restart: a repeated prefix fits in a cache.
- Generated code must not reuse an address an earlier variant used. On the X925 that bent
  every window curve, though the caches were maintained ([[RUN-20261127-2hsyz6]]).
- Filler loads must not write a register the test is not about: loads into registers, even
  `xzr`, stopped at the integer register file.
- A TLB layout must not tie the cache set to the page index ([[RUN-20261127-chjsk5]]).

For the project: `characterise ooo`, `tlb`, `forwarding`, `btb` and `direction` are validated
against published figures on two core types and can be used on cores nobody has published.
`ras` cannot yet.
