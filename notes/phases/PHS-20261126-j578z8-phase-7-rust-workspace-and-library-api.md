---
id: PHS-20261126-j578z8
type: phase
schema_version: 1
title: Phase 7 Rust workspace and library API
project: PRJ-0001
status: planned           # planned | active | done | abandoned
since: null               # the commit it started at: yajna phase start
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
- [ ] Decisions: Cargo workspace with an incremental port (ADR-0019), characterisation records (ADR-0020), methods reimplemented from published descriptions (ADR-0021)
- [ ] Cargo workspace with the six crates
- [ ] Flake: packages (CLI, Python library), overlay, dev shells for Linux and macOS
- [ ] Python package built by maturin, importing `anvesana._native`; `bench` unchanged
- [ ] uv lock covers macOS arm64 (rogue)
- [ ] Library API documented (docs/library.md) with an example consumer flake

## Notes
Started by [[AGS-20261126-hz9x7z]].
