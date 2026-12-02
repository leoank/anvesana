# anvesana as a library

anvesana's Rust crates measure a CPU from any program (ADR-0019). This page shows how to
depend on them and what each crate gives.

## Depending on it

Rust, by git (the crates are not on crates.io):

```toml
[dependencies]
anvesana-cpu = { git = "https://github.com/leoank/anvesana", branch = "main" }
anvesana-sys = { git = "https://github.com/leoank/anvesana", branch = "main" }
anvesana-core = { git = "https://github.com/leoank/anvesana", branch = "main" }
```

Nix, for the `anvesana` command: add the flake as an input and use `overlays.default`
(`pkgs.anvesana`) or `packages.<system>.anvesana`.

## Crates

| Crate | What it gives |
|---|---|
| `anvesana-core` | `Record`, `Test`, `Series`, `Point`, `Matrix`: the characterisation record (ADR-0020); `report::html` renders one as a self-contained page; `store_root` finds the results store |
| `anvesana-sys` | `topology` (core types, clusters, caches from sysfs or sysctl), `placement` (pin to a CPU on Linux, QoS class on macOS), `timer`, `mem` (buffers on base or huge pages), `exec` (memory for generated code), `pmu` (cycle counter, root on Linux), `host` (name, kernel, local time) |
| `anvesana-cpu` | The measurements: `clock` (add-chain clock and the per-repeat clock check, ADR-0026), `latency` (pointer chase, ADR-0023), `bandwidth`, `c2c`, `rob`; `characterise` runs each as a test and returns an `anvesana_core::Test` |
| `anvesana-cli` | The `anvesana` command |
| `anvesana-py` | Python bindings (`anvesana._native`), in progress |
| `anvesana-monitor` | Continuous monitoring (phase 9), empty so far |

Every function in `anvesana-cpu` measures on the calling thread: place the thread first with
`anvesana_sys::placement`, or use `characterise`, which places its own threads.

Anything the OS cannot do comes back as `anvesana_sys::Unsupported` or as a test's
`unsupported` reason. Examples are pinning on macOS, huge pages on macOS, and the PMU without
root. It is never approximated.

## Examples

A whole test, as `anvesana characterise latency` runs it:

```rust
use anvesana_cpu::characterise::{self, Options};
use anvesana_sys::{mem::Pages, topology::Topology};

let topo = Topology::detect()?;
let targets = characterise::targets(&topo); // one CPU per (cluster, core type)
let test = characterise::latency(&topo, &targets, Pages::Huge, &Options::quick());
for s in &test.series {
    println!("{}: L1 {:.2} ns", s.name, s.points[0].y);
}
```

One measurement, under your own control:

```rust
use anvesana_cpu::{clock, latency};
use anvesana_sys::{mem::Pages, placement};
use std::time::Duration;

placement::pin_to_cpu(5)?;
let check = clock::Check::calibrate(Duration::from_millis(200), 0.02);
let mut chase = latency::Chase::new(64 << 20, 64, Pages::Huge)?;
let start = chase.link_long(8 << 20, 1);
let loads = latency::loads_for(start, latency::Kernel::Asm, Duration::from_millis(20));
let r = clock::repeat(Some(&check), 5, || latency::time_pass(start, loads, latency::Kernel::Asm));
println!("{:.2} ns = {:.1} cycles, {} repeats dropped", r.value, r.value * r.ghz.unwrap(), r.dropped);
```

## The command

```
anvesana characterise [clock latency latency-base-pages bandwidth bandwidth-mt c2c]
    [--machine <id>] [--store <dir> | --out <dir>] [--quick] [--max <bytes>] [--repeats <n>]
anvesana characterise --report <record>   # render report.html again
```

With no test named, every test runs. The record goes to
`<store>/<machine>/characterise/<machine>_<YYYY-MM-DD_HHMMSS>_<os>/`, as `characterise.json`
and `report.html`. Both files are written again after each test.
