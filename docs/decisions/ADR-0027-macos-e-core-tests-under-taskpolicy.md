# ADR-0027: On macOS, E-core tests run in a separate process under `taskpolicy -c background`

Status: accepted (pending review in REV-20261126-m9k4r8)
Date: 2026-11-27
Rests on: EXP-20261126-j57bak (RUN-20261127-hb7gaa); amends ADR-0025

## Context
ADR-0025 placed E-core tests in a QoS background thread and labelled each repeat by its
measured clock. On rogue those threads ran on P-cores nearly all the time
(EXP-20261126-j5790q), so the E-core series described P-cores.

Measured (RUN-20261127-hb7gaa), for a whole process under `taskpolicy`:
- **`-c background`, one thread:** every 10 ms slice on an E-core, steady at 2.41-2.49 GHz.
- **`-b`:** on E-cores, but throttled to about 1 GHz.
- **`-c background`, four threads:** starved, less than one core's time in all.

Alternatives considered:
- **Keep QoS threads.** The results would stay mislabelled.
- **`taskpolicy -b`.** Its clock wanders around 1 GHz, so cycle figures would be unreliable.

## Decision
- On macOS, the E-core pass of `anvesana characterise` is a separate process:
  `taskpolicy -c background anvesana characterise --target Efficiency`. It writes its own
  record.
- `--target <text>` keeps only the targets whose label contains the text.
- The E-core pass lists its tests and leaves out `bandwidth-mt`: four threads under the clamp
  starve. The P-core pass (`--target Performance`, no policy) runs `bandwidth-mt` as usual.
- Every repeat stays clock-checked (ADR-0026) against the reference taken in that process.
  The macOS tolerance becomes 15 %, because the clamped E-cores wander between 2.25 and
  2.55 GHz. That still tells them from P-cores at 3.5-4.1 GHz.

## Consequences
- macOS gets single-thread E-core results at the E-core clock under the clamp. That is about
  2.45 GHz; whether that is the cores' full clock is not known.
- A macOS characterisation is two records: P-cores and E-cores.
