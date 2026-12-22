---
id: AGS-20261209-s25pw9
type: agent_session
schema_version: 1
title: "YouTube fails with 'Something went wrong' in Brave and Firefox on curiosity: find the cause"
model: claude-opus-5-5
harness: claude-code
session_id: 52c7d500-9084-4ea7-8194-408668ce534a
host: curiosity
started: 2026-12-09T22:49+00:00
finished: 2026-12-10T01:35+00:00
created_entities: [EXP-20261209-s25qna, RUN-20261209-s29cj7, RUN-20261209-sj8xjy]
edited_entities: [PRJ-0001]
outcome: done             # done | failed | aborted | pending
created: 2026-12-09
author: agent:claude
---

## Task

YouTube stops with "Something went wrong" in Brave and Firefox on curiosity (Ank, 2026-12-09).
Find the cause; the suspend and scaling work is parked.

## What happened

No browser crash, Xid or NVRM error in the logs; both browsers use nvidia-vaapi-driver
(`LIBVA_DRIVER_NAME=nvidia`). [[EXP-20261209-s25qna]] / [[RUN-20261209-s29cj7, RUN-20261209-sj8xjy]], which I
ran myself (no sudo, no display): VP9 through VA-API is wrong on every inter frame, AV1 and
H.264 are bit-exact.

eduroam set up in neusis on Ank's request (fd0dd32 on branch neusis/curiosity-eduroam,
secret rekeyed by Ank). YouTube still failed on eduroam; resetting Brave fixed it. So not
the decoder, not the network: the Brave profile. Firefox not yet rechecked.

YouTube's debug info gave `ump.spsrejectfailure`: its stream protection rejecting the
session. Logging out and back in fixed Brave (Ank). Conclusion drafted on
[[EXP-20261209-s25qna]] (negative for H1, cause named), the VP9 decoder bug left as a todo.
