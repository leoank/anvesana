---
id: PHS-20261126-j578z8
type: phase
schema_version: 1
title: Phase 7 Rust workspace and library API
project: PRJ-0001
status: active            # planned | active | done | abandoned
since: d81f2d484ac13ffb6de8b6577152e6546a86337d           # the commit it started at: yajna phase start
until: null               # the commit it finished at: yajna phase done
created: 2026-11-26
author: agent:claude-anvesana-cpu-microarchitecture
tags: [rust, library, refactor]
---

## Goal
anvesana becomes a Cargo workspace (ADR-0019) that other projects use as a library, in Rust
or Python: `anvesana-core` (records, units, profiles, store, environment), `anvesana-sys`
(topology, pinning, timers, huge pages, PMU), `anvesana-cpu`, `anvesana-monitor`,
`anvesana-cli` and `anvesana-py` (PyO3, imported as `anvesana._native`). The Python package
keeps working while modules move crate by crate, each port checked against the Python
numbers. Checked by `nix build` of the CLI and the Python package on aarch64-darwin and
aarch64-linux, `cargo test`, and `bench --help` unchanged.

## Progress
One item per piece of work, ticked when it lands; add items as the plan grows and keep the
done ones. The project page's *Progress* lists this phase on one line.
- [x] Decisions: Cargo workspace with an incremental port (ADR-0019), characterisation records (ADR-0020), methods reimplemented from published descriptions (ADR-0021)
- [x] Cargo workspace with the six crates (core, sys, cpu, monitor, cli, py; d81f2d4)
- [ ] Flake: packages (CLI, Python library), overlay, dev shells for Linux and macOS (done: CLI package, `overlays.default`, dev shells, monitor modules; open: the Python library as a package)
- [ ] Python package built by maturin, importing `anvesana._native`; `bench` unchanged (the `anvesana-py` crate exists, but pyproject still builds with `uv_build` and nothing in `src` imports `_native`)
- [ ] uv lock covers macOS arm64 (rogue) (`required-environments` lists Windows ARM64 and Linux only)
- [ ] Library API documented (docs/library.md) with an example consumer flake (docs/library.md written; no example consumer flake yet)

## Notes
Started by [[AGS-20261126-hz9x7z]].
