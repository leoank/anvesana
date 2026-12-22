---
id: EXP-20261209-s25qna
type: experiment
schema_version: 1
title: Does NVIDIA's VA-API decoder fail on curiosity during YouTube playback in Brave and Firefox?
project: PRJ-0001
status: concluded         # planned | active | paused | concluded | abandoned
outcome: negative         # null | positive | negative | inconclusive | infra
influenced_by: []
created: 2026-12-09
author: agent:claude
protocols: []
materials: []
tags: [video, nvidia, browser]
review: pending
asks: 'Is NVIDIA''s VA-API decoder what makes YouTube fail with "Something went wrong" in Brave and Firefox on curiosity?'
found: 'No: YouTube''s stream protection rejected a stale login session (ump.spsrejectfailure), cleared by logging in again; separately, nvidia-vaapi-driver corrupts VP9 inter frames'
---

## Question
YouTube stops with "Something went wrong" in both Brave and Firefox on curiosity
(2026-12-09, Ank). Both use NVIDIA's VA-API driver (nvidia-vaapi-driver, `LIBVA_DRIVER_NAME=
nvidia`, `NVD_BACKEND=direct` from `nix/n1x.nix`): Brave with `AcceleratedVideoDecodeLinuxGL`,
Firefox with `MOZ_DISABLE_RDD_SANDBOX=1`. `vainfo` lists VP9, AV1, H.264 and HEVC. No browser
crash dump, Xid or NVRM error in the logs. Is hardware decoding what fails?

## Hypothesis and predictions
- H1: NVIDIA's VA-API decoder fails on the codecs YouTube serves (VP9, AV1) on this GPU. If
  true, ffmpeg decoding VP9/AV1 test clips through VA-API errors out, stalls or corrupts
  (while H.264 and software decoding are clean), and YouTube plays with hardware decoding
  turned off in the browser. If false, ffmpeg decodes every clip cleanly, and the cause is
  elsewhere (audio output, the browsers' GPU process, network).

## Plan
1. [[RUN-20261209-s29cj7]]: ffmpeg decodes VP9, AV1 and H.264 clips (made by software encoders from a test
   pattern, 1080p and 4K, 60 s) through VA-API with the nvidia driver, against software
   decoding of the same clips; errors, frame counts, speed and the kernel log are the record.
2. In the browser, per H1's result: YouTube with hardware decoding off (Firefox
   `media.hardware-video-decoding.enabled=false`, Brave without the decode flag), and
   brave://media-internals / about:support at the failure.

Revised after Ank's browser check (2026-12-09): YouTube fails on `vp09` and `av01` streams,
sooner after a seek, and in Brave also with hardware decoding off. H1 does not explain the
YouTube failure ([[RUN-20261209-s29cj7]]'s VP9 corruption is real but a separate bug). Next:
the range fetches without a browser ([[RUN-20261209-sj8xjy]]), then in the browsers QUIC off
and ad blocking off, and the failing request in DevTools.

Revised (2026-12-10, Ank): on eduroam (neusis fd0dd32, branch neusis/curiosity-eduroam) YouTube
still failed in Brave, so the network is not the cause either. After Brave's "Reset settings"
(extensions off, cookies and site data cleared, site and Shields settings reset) the video
plays. The cause is in the Brave profile: an extension or YouTube's stored session state.
Open: whether Firefox plays now, and which of the two it was.

Revised (2026-12-10, 01:30): after Brave's flags reset the failure is back, with Brave
decoding in software (VpxVideoDecoder), so hardware decoding is not the cause. YouTube's
"Copy debug info" at the failure: `errorCode: ump.spsrejectfailure`
(`HTML5_SPS_UMP_STATUS_REJECTED`), on a SABR request that returned HTTP 200 (`req.sabr;
rc.200`), with ~60 s of audio and video buffered (`e.60001`, `e.63292`) and playback stopped
at 59.4 s. The video server's stream-protection status rejected the session: YouTube gives
~1 min without a valid proof-of-origin (BotGuard) token, and a seek leaves that minute
sooner. DNS is not blocking BotGuard (jnn-pa.googleapis.com resolves the same through
Tailscale as through 1.1.1.1; the tailnet sets no resolvers); clock synced (0.6 s).
So the session's attestation fails or is refused, in the browser or at YouTube.

## Success criteria
A named cause for the YouTube failure, shown by a run, and a setting that makes YouTube play
in both browsers.

## Runs
Listed from each run's `asks:` and `found:` (ADR-0056); metric runs also land in
results.tsv.

## Conclusion
Draft (agent, 2026-12-10), for review.

H1 is false for the YouTube failure. YouTube's player stopped with
`ump.spsrejectfailure` (`HTML5_SPS_UMP_STATUS_REJECTED`): its stream protection rejected
the logged-in session after the ~60 s it allows without a valid proof-of-origin token, and
a seek hit the rejection sooner. It failed the same way with Brave decoding in software
(VpxVideoDecoder), on the building's Vodafone Wi-Fi and on eduroam, with QUIC and Shields
off; DNS, clock and the TCP path to googlevideo were fine ([[RUN-20261209-sj8xjy]]). It
cleared in Brave once the session was replaced: after "Reset settings", and again after
logging out and back in (Ank, 2026-12-10). Firefox recovered on its own. The cause was
YouTube's state for that login session, not curiosity.

A separate, real bug came out of [[RUN-20261209-s29cj7]]: nvidia-vaapi-driver 0.0.17
(direct backend, driver 615.78.08) decodes VP9 wrong on every inter frame, silently, while
AV1 and H.264 are bit-exact. Browsers did not use it here (Brave decoded VP9 in software),
but anything that does (ffmpeg, mpv with VA-API) gets corrupt VP9. To report upstream.

For the project: if YouTube shows "Something went wrong" again, copy its debug info first;
`ump.spsrejectfailure` means log out and in (or clear youtube.com and google.com site data),
not a system problem.
