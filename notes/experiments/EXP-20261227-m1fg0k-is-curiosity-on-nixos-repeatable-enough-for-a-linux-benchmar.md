---
id: EXP-20261227-m1fg0k
type: experiment
schema_version: 1
title: Is curiosity on NixOS repeatable enough for a Linux benchmark baseline, and where does it stand against Windows?
asks: Is curiosity on NixOS repeatable enough for a Linux benchmark baseline, and where does it stand against Windows?                # what it asks; with found:, its line in lists
found: null               # what came of it, written when it is concluded
project: PRJ-0001
status: planned           # planned | active | paused | concluded | abandoned
outcome: null             # null | positive | negative | inconclusive | infra
influenced_by: [EXP-20261118-ejmvrd]
created: 2026-12-27
author: agent:claude
protocols: []
materials: []
tags: [phase-5, benchmarks, linux, gpu, cpu]
review: pending
---

## Question

[[PHS-20261118-eazdzb]] ends with a promoted Linux baseline. The Linux runs so far
([[EXP-20261118-ejmvrd]]) were on the live system, without disk or LLM, before the power fixes and the
installed system. Do two runs on the installed curiosity agree well enough for one to be the reference
for later checks (driver 620 first), and where does it stand against Windows?

## Hypothesis and predictions
- H1, repeatable: the two performance runs differ by less than each metric's health tolerance (tensor 5 %,
  gpu and cuBLASLt 8 %, others 10 %, disk 30 %, latencies 40 %). In November two runs differed by at most
  5.8 %. If false, that metric cannot tell a regression from noise, and its test or tolerance comes first.
- H2, unchanged since November: with the same driver (615.78.08), GPU and tensor metrics are within 3 % of
  [[RUN-20261118-g2tm8p]]. If false, the installed system, its kernel settings or the newer BIOS did it.
- H3, against Windows: cuBLASLt 6-13 % lower and TensorRT for RTX 14-27 % higher on `performance`, as in
  November. On `balanced`, where n1x-gpu-boost gives the GPU more of the shared power, cuBLASLt is 3-5 %
  above `performance` ([[RUN-20261121-e9w72k]]).
- H4, disk: on `performance`, single 4K reads as on Windows, and about half its rate in sequence and at eight
  at a time ([[RUN-20261227-m3mdym]]); writes far slower, because every write here waits until it is
  safely on the SSD (the smoke test: 85 a second at 4K, 275 MB/s in sequence).

## Plan
1. [[EXP-20261227-m3mc8h]] first (done: the sleep fix does not change the baseline).
2. `prepare.sh` once: packages, llama.cpp, the two GPT-OSS models (70 GiB), CUTLASS.
3. [[RUN-20261227-m1fhdd]]: the whole suite on `performance`, the CPU, cuBLASLt, TensorRT for RTX and LLM on
   `balanced`, the whole suite on `performance` again. About 1.5 hours, charger in, nothing else running.
4. Compare: the two performance runs with each other, then with Windows, November and `balanced`.
5. Propose one performance run as `baselines/bbaum-pc-7/linux.json`. Promoting it is Ank's call.
   `performance`, because the Windows baseline is Best performance.

The disk test runs in a directory without copy-on-write. It repeats one 4 KiB block, and the home file
system compresses that to nothing: in a normal directory its 2 GiB read took about 170 MB from the SSD.

Known limits: a CPU metric on all 20 cores follows the slower core type ([[RUN-20261118-g2z7h4]]); a
better test would change the method and need a new baseline. The Windows baseline has no LLM numbers;
those are in `data/curated_runs/`. Disk is not like for like: LUKS and btrfs here.

## Success criteria
Two complete performance runs with every benchmark `ok`, each metric within its tolerance of the other or
named as too noisy, and a table against Windows with the power and clocks behind each difference.

## Runs
Listed from each run's `asks:` and `found:`; metric runs also land in
results.tsv. Notes on the runs as a whole go here.

## Conclusion
Written when status becomes `concluded`; an agent's draft waits for a human to approve it.
