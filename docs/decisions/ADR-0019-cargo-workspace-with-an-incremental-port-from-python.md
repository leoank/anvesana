# ADR-0019: Make anvesana a Cargo workspace of small crates, with Python bindings, and port the Python modules to it one at a time

Status: accepted
Date: 2026-11-26

## Context
CPU microarchitecture characterisation (phase 8) needs nanosecond-scale kernels in
assembly, thread pinning and run-time code generation; Python cannot time them. The
continuous monitoring daemon (phase 9) has to run on every node for months with a small
footprint. Other projects should be able to use anvesana as a library. Everything today is
Python: runner, records, health, inventory, and the GPU suites built on cuda-python,
TensorRT and the CUTLASS profiler.

Alternatives considered (the author chose the incremental workspace):
- **C kernels loaded through ctypes.** The smallest change, but a C library is a poor
  home for the topology, records and daemon code that should be shared.
- **Build and wrap Chips and Cheese's Microbenchmarks.** Fast breadth, but their binaries
  print ad-hoc text, use millisecond timers, assume 4 KiB pages and 64 B lines, and do not
  build on macOS (ADR-0021).
- **Port everything to Rust on one branch.** One language sooner, but the GPU suites depend
  on vendor Python wheels (TensorRT, CUTLASS) and would stop working for weeks.
- **Rust only for new code, with no port planned.** This leaves two implementations of
  records and telemetry indefinitely.

## Decision
The repo root is a Cargo workspace with these crates:

| Crate | Holds |
|---|---|
| `anvesana-core` | records, units, machine profiles, the results store, environment capture |
| `anvesana-sys` | topology (core types, clusters, caches), pinning, timers, huge pages, PMU |
| `anvesana-cpu` | CPU characterisation: latency, bandwidth, core-to-core, out-of-order structures, frontend and branch, instruction rates |
| `anvesana-monitor` | telemetry sampling and the monitoring daemon |
| `anvesana-cli` | the `anvesana` binary |
| `anvesana-py` | PyO3 bindings, imported as `anvesana._native` |

The Python package in `src/anvesana/` is built by maturin with `anvesana-py` as its native
module. It keeps working unchanged and imports native code where it exists. A Python module
moves to Rust only when its numbers have been checked against the Python version on the
same machine. GPU suites stay Python until a Rust path to the same libraries is shown to give
the same numbers.

The library surface is the crates' public API, Rust-first; `anvesana-py` mirrors it. The
flake exports the CLI and the Python package for aarch64/x86_64 Linux and aarch64 macOS,
and an overlay, so other flakes depend on it.

## Consequences
- Two languages in one repo, and for a while two implementations of some records; the
  JSON schema is the contract between them.
- uv's build backend changes from `uv_build` to maturin, so `uv sync` compiles Rust and
  every dev shell needs a Rust toolchain.
- The uv lock gains macOS arm64 so rogue can run the Python side.
