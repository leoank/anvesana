---
id: EXP-20261228-pxnjhh
type: experiment
schema_version: 1
title: "Why is curiosity's SSD far below its published speed in the disk test: the SSD, the software on top, or the test?"
asks: "Why is curiosity's SSD far below its published speed in the disk test: the SSD, the software on top, or the test?"                # what it asks; with found:, its line in lists
found: "the test: it sends one request at a time and waits for each write; the SSD itself is healthy, 5.6-6.5 GB/s read and 5.0 GB/s written with 32"               # what came of it, written when it is concluded
project: PRJ-0001
status: concluded            # planned | active | paused | concluded | abandoned
outcome: positive             # null | positive | negative | inconclusive | infra
review: pending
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
4. [[RUN-20261228-rv6ajk]], added after the root run: do old blocks read slower than fresh ones?

## Success criteria
Each of the four has a clear yes or no, and the slow writes and reads each have a named cause.

## Runs
Listed from each run's `asks:` and `found:`; metric runs also land in
results.tsv. Notes on the runs as a whole go here.

## Conclusion
The SSD is healthy and its link is at full speed; the disk test asks for something the rating does not describe.
All figures are on the performance profile.

- H1, the test: yes. Through btrfs and LUKS, 32 requests at a time read 6,492 MB/s against 2,222 one at a time, and
  write 5,032 MB/s, against a rating of 7,000 and 5,100 ([[RUN-20261228-pxnjny]]).
- H2, waiting: yes at 4K, 168 writes a second against 12,305 without the wait (73 times). In sequence it is 550 against
  2,276 MB/s, 4 times, short of the 5 predicted. On `/boot`, without btrfs or LUKS, waiting still limits 4K writes to
  867 a second against 65,800 ([[RUN-20261228-pxnk2m]]), so waiting is slow on any filesystem here, and the encrypted
  btrfs is about 5 times slower again.
- H3, encryption: yes for one large read at a time, 3,516 MB/s raw against 2,198 through LUKS; none with 32 at a time,
  5,586 both ways. For 4K reads it is not settled: the pair measured there disagrees with the reads through files.
- H4, hardware: no. The raw partition reads 5,586 MB/s, above the 5,000 set as the limit.

So nothing needs repair. Programs that write normally, through the cache, get about 1,900 MB/s
([[RUN-20261228-pz7h4m]]). What can be improved is the balanced profile, where single large reads fall to 783 MB/s;
that is an item on [[PHS-20261222-ffbyee]]. The disk test stays as it is: it repeats well, but its numbers must not
be compared with the published ones.

Open: 4K reads of a day-old file get about a third of a fresh one's ([[RUN-20261228-rv6ajk]]); age and btrfs checksums
were not told apart.
