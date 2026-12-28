---
id: EXP-20261228-pxnjhh
type: experiment
schema_version: 1
title: "Why is curiosity's SSD far below its published speed in the disk test: the SSD, the software on top, or the test?"
asks: "Why is curiosity's SSD far below its published speed in the disk test: the SSD, the software on top, or the test?"                # what it asks; with found:, its line in lists
found: null               # what came of it, written when it is concluded
project: PRJ-0001
status: active            # planned | active | paused | concluded | abandoned
outcome: null             # null | positive | negative | inconclusive | infra
influenced_by: [EXP-20261227-m1fg0k, EXP-20261227-m3mc8h]
created: 2026-12-28
author: agent:claude
protocols: []
materials: []
tags: [phase-10, linux, disk]
---

## Question

The Linux baseline ([[EXP-20261227-m1fg0k]]) reads 2,155 MB/s in sequence and writes 284 MB/s and 85 4K blocks a
second. The SSD is a Samsung PM9A1a 2 TB (MZVL22T0HDLB) on PCIe 4.0 x4, link at full speed, rated for up to
7,000 MB/s read, 5,100 MB/s written and 1,000K random IOPS; Windows measured 4,058, 2,777 and 35,947. Is the SSD
slow, the software on top of it (btrfs on LUKS), or does the test ask for something the rating does not?

## Hypothesis and predictions
- H1, the test: published figures keep many requests in flight; the disk test sends one at a time. If true, 32
  requests at a time read at least twice as fast through the same btrfs and LUKS.
- H2, waiting: the disk test's writes use O_SYNC, and btrfs then commits its log for each. If true, the same
  writes without O_SYNC are at least 5 times faster in sequence and 50 times at 4K.
- H3, encryption: LUKS costs part of the rest. If true, the raw partition reads faster than `cryptroot`.
- H4, hardware: if the raw partition with 32 requests stays under 5,000 MB/s, the SSD or its link is at fault.

## Plan
1. [[RUN-20261228-pxnjny]]: fio on files, one and many at a time, with and without the wait, on both profiles.
2. [[RUN-20261228-pxnk2m]]: fio on `cryptroot` and the raw partition (reads only), and writes in `/boot`, as root.
3. [[RUN-20261228-pz7h4m]], added after the first run: ordinary directories took 514 MB/s against 4,994; why?

## Success criteria
Each of the four has a clear yes or no, and the slow writes and reads each have a named cause.

## Runs
Listed from each run's `asks:` and `found:`; metric runs also land in
results.tsv. Notes on the runs as a whole go here.

## Conclusion
Written when status becomes `concluded`; an agent's draft waits for a human to approve it.
