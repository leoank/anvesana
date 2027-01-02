---
id: REV-20261222-ffj3hg
type: review
schema_version: 1
title: PHS-20261222-ffbyee Phase 10 Daily-driver hardening on curiosity
project: PRJ-0001
target:
  kind: phase               # branch | range | page | run | experiment | phase
  ref: PHS-20261222-ffbyee
base: 43570e009eb72f7fe6311d4cbf11bbafc2843628
head: e0fd8d62c749b17446ddf1557e18de3372d65a5e
rounds: [43570e009eb72f7fe6311d4cbf11bbafc2843628, 433a267500df222a0d7e290eb99caa6d484ab90f, 66f75f3636ed72d41a3a60bd9c24c0067fe15ec4, a9d53845976a848363bfcb7a04d31b923206a232, 52d5167cbd3e41190e66c9926b38489f7789ac01, ed2bd8c9c5596db8c881b1b43f491a81aeab72c1, 1ceedcc4dcc3eb44964ae14696a52943d229f2d7, 43ab550298f6919c17648369407b604b678fe54e, 6c751e96ff19c6c4fa33ff807c432c58a3a44a16, a5a8760dfe937a747620b14fcd70f6f0aa11c40a, aa25fdeda27f7e3551ecbd637c144fb01bb57101, 5065bd5ec0114ebb1a87f3f4903180b6d7c79240, 9f961dfcc4b6448f15a98244571aa7c53a61e580, 320cdf018c6bd20740ccfb7f6b0879cf328abe37, 1b85cbc62473ea9a49a919dcbd391d99d31d443d, 2a06f0baacc2428a560e4aa1d2f3e75aab79ac6e, 220adefd6e7968bd82e7844c327f3c35fead4eb8, 126bdf3052fa56b1b49d51f364c8fa44ccf4b5ca, 8dbc8e65498c5f7f06841586805b5be68f664f84, 96236ff7eb974e7ad4ef5af9b229746fa3a44a44, ff657f012f7ee6af1eaf8956d43f6bae1c34af1d, 900b4164182c8364a6a862a98b55c7cbec5bca14, 519015c2cc2acccf9b845eee18da036657f2f270, 4432dfe3390d07a9634b337562f90d1636fd3bb5, 186aa047cfaad77744ee3fe8b916d66ddedc7bb1]
paths: []
about: [EXP-20261226-hrrvc1, RUN-20261226-mnpkbb, EXP-20261226-sm9r30, RUN-20261226-sma0sq, RUN-20261226-sma2zc, EXP-20261226-taxbtq, RUN-20261226-taxddh, RUN-20261227-1afv9t, RUN-20261227-1rn4sh]
status: open              # open | changes_requested | approved | merged | closed
created: 2026-12-22
author: agent:claude
---

## Summary
Phase 10 makes curiosity dependable as a daily driver. So far: backups to teraraid, restored on curiosity and on rogue, with an email alert when they go stale; and suspend measured over a night. Look first at the two draft conclusions, EXP-20261222-fj9379 (backups) and EXP-20261203-qedsce (suspend: 5.75 W, positive although its 2 W criterion is not met). Checked: identical files after the restore on curiosity, 10,353 files verified on rogue, the alert received, 7.1 h asleep without a wake. Left: a wake with the backup's network fix deployed (rebelfleet PR 6), what draws the remaining 6 W, safe kernel and driver updates, disk security, and the login-screen crashes.

## Threads
