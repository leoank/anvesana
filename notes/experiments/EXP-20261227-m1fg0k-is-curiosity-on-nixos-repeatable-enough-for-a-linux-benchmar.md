---
id: EXP-20261227-m1fg0k
type: experiment
schema_version: 1
title: Is curiosity on NixOS repeatable enough for a Linux benchmark baseline, and where does it stand against Windows?
asks: Is curiosity on NixOS repeatable enough for a Linux benchmark baseline, and where does it stand against Windows?                # what it asks; with found:, its line in lists
found: "Repeatable: three performance runs agree within every tolerance. GPU and tensor equal Windows, cuBLASLt 3-8 % lower, TensorRT for RTX 16-31 % higher"               # what came of it, written when it is concluded
project: PRJ-0001
status: concluded           # planned | active | paused | concluded | abandoned
outcome: positive             # null | positive | negative | inconclusive | infra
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
Draft by agent:claude, from [[RUN-20261227-m1fhdd]]. The installed curiosity is repeatable enough for a baseline.

- **H1 holds.** No score fell outside its health tolerance between any two of the three performance runs. Tensor
  and gpu scores agree within 1.1 %, cuBLASLt within 4 %. The least steady are CUTLASS NVFP4 (114.8, 106.8 and
  104.1 TFLOPS, 9.3 % below the first against a tolerance of 10 %), full TensorRT (up to 8.1 %) and single 4K
  reads (24.6 % in latency against 40 %): a small change in those says nothing.
- **H2 holds.** GPU and tensor scores are within 2.1 % of November's.
- **H3 holds only in direction.** Against Windows, cuBLASLt is 3-8 % lower (6-13 % predicted) and TensorRT for RTX
  16-31 % higher (14-27 % predicted). On balanced cuBLASLt is 3-6 % above the first performance run (3-5 %).
  GPU and tensor scores equal Windows within 1.4 %; the CPU's math is 4-10 % lower.
- **H4 holds.** Single 4K reads are 6 % faster than on Windows, the other reads about half as fast, writes
  284 MB/s in sequence and 85 a second at 4K. The causes of the slow writes were not separated here.
- **LLM** (tok/s, pp512 / tg128): 20B 5,322 / 92.8, 120B 2,082 / 65.5, within 2.4 % of NixOS in November
  (`2026-11-07_024217`). Windows with the same GPU reservation had 5,345 / 84.3 and 2,112 / 58.5, so decode is
  10-12 % faster here. Balanced and performance differ by less than 3 %.

One performance run lacks nothing: `bbaum-pc-7_2026-12-28_200902_linux_baseline-performance-3`, promoted to
`baselines/bbaum-pc-7/linux.json` on 2026-12-28 at Ank's word. The success criteria asked for two complete runs; for LLM the second is the
separate `performance-llm`, within 1.6 % of it.
