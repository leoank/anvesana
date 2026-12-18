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
asks: Do our out-of-order structure tests reproduce Chips and Cheese's published Cortex-X925 and A725 sizes on curiosity? Yes for the A725's ROB, both cores' FP schedulers, L1 and L2 TLBs, store forwarding and BTB levels
found: 'open: the X925''s NOP count (954) and integer schedulers (+14 %), and the return stack, which the test cannot see on these cores (draft)'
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
Listed from each run's `asks:` and `found:` (ADR-0056); metric runs also land in
results.tsv.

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
