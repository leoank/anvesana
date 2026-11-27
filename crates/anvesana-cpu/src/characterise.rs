//! The tests of `anvesana characterise`, each returning an [`anvesana_core::Test`] for a
//! characterisation record (ADR-0020). Library users call them directly:
//!
//! ```no_run
//! use anvesana_cpu::characterise::{self, Options};
//! let topo = anvesana_sys::topology::Topology::detect().unwrap();
//! let opts = Options::default();
//! let targets = characterise::targets(&topo);
//! let test = characterise::latency(&topo, &targets, anvesana_sys::mem::Pages::Huge, &opts);
//! println!("{}", serde_json::to_string(&test).unwrap());
//! ```
//!
//! Single-threaded tests run once per [`Target`]: on Linux the first CPU of every (cluster,
//! core type); on macOS a user-interactive thread for P-cores and a background thread for
//! E-cores (ADR-0025), with every repeat clock-checked (ADR-0026) so a repeat on the wrong
//! core type is dropped.

use crate::bandwidth::{self, Op, Placement};
use crate::clock::{self, Check};
use crate::{c2c, latency};
use anvesana_core::{Matrix, Point, Series, Test};
use anvesana_sys::mem::Pages;
use anvesana_sys::placement::Qos;
use anvesana_sys::topology::Topology;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

/// Method versions: bumped when a change moves results.
pub const LATENCY_VERSION: u32 = 1;
/// 2: reads with single 128-bit loads, which the A725 sustains at 48 B/cycle where load pairs
/// reach 32 (RUN-20261127-210epq).
pub const BANDWIDTH_VERSION: u32 = 2;
/// bandwidth-mt adds a copy pass (version 3 of the many-thread test only).
pub const BANDWIDTH_MT_VERSION: u32 = 3;
/// 2: a 50 ms warm-up per pair and 200 000 round trips per repeat (1: none and 20 000, with
/// up to 200 % spread between repeats, RUN-20261127-1ddv2v).
pub const C2C_VERSION: u32 = 2;
pub const CLOCK_VERSION: u32 = 1;

#[derive(Debug, Clone)]
pub struct Options {
    /// Largest test size in bytes (per thread for private multi-threaded bandwidth).
    pub max_bytes: usize,
    /// Latency sizes per doubling; bandwidth uses half as many.
    pub per_octave: usize,
    pub repeats: usize,
    /// Time per timed repeat.
    pub min_time: Duration,
    /// Allowed clock deviation from the reference, a fraction (ADR-0026). 2 % on Linux, where
    /// a pinned core's clock varies by at most 1.3 %. 15 % on macOS, where the check only has
    /// to tell core types apart (ADR-0025): the P-core clock wanders by 5 %, and the E-cores
    /// under `taskpolicy -c background` between 2.25 and 2.55 GHz (ADR-0027).
    pub clock_tolerance: f64,
    /// Round trips per core-to-core repeat.
    pub round_trips: u64,
    /// Add-chain warm-up of both threads before a pair's first repeat.
    pub c2c_warm_up: Duration,
    /// Byte offsets of the core-to-core value inside its 256-byte block: one matrix each.
    pub c2c_offsets: Vec<usize>,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            max_bytes: 1 << 30,
            per_octave: 4,
            repeats: 5,
            min_time: Duration::from_millis(20),
            clock_tolerance: if cfg!(target_os = "linux") { 0.02 } else { 0.15 },
            round_trips: 200_000,
            c2c_warm_up: Duration::from_millis(50),
            c2c_offsets: vec![0, 64],
        }
    }
}

impl Options {
    /// A minute-long smoke run: small sizes, few repeats.
    pub fn quick() -> Options {
        Options {
            max_bytes: 64 << 20,
            per_octave: 1,
            repeats: 3,
            min_time: Duration::from_millis(5),
            round_trips: 20_000,
            c2c_warm_up: Duration::from_millis(20),
            c2c_offsets: vec![0],
            ..Options::default()
        }
    }
}

/// Where a single-threaded test runs, with a label for series names.
#[derive(Debug, Clone)]
pub struct Target {
    pub label: String,
    pub placement: Placement,
    /// Recorded as the series' placement.
    pub info: Value,
}

/// The targets of single-threaded tests on this machine.
pub fn targets(topo: &Topology) -> Vec<Target> {
    if topo.pinnable {
        let mut seen: Vec<(Option<u64>, &str)> = Vec::new();
        let mut out = Vec::new();
        for c in &topo.cpus {
            let key = (c.cluster, c.core_type.as_str());
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            let cl = c.cluster.map(|v| format!(" c{v}")).unwrap_or_default();
            out.push(Target {
                label: format!("cpu{} {}{cl}", c.id, short_type(&c.core_type)),
                placement: Placement::Cpu(c.id),
                info: json!({"cpu": c.id, "core_type": c.core_type, "cluster": c.cluster}),
            });
        }
        out
    } else {
        // macOS: one target per core type in the order perflevels list them (P first).
        let qos = [Qos::UserInteractive, Qos::Background];
        topo.core_types()
            .into_iter()
            .zip(qos)
            .map(|((ty, _), q)| Target {
                label: format!("{} (QoS {})", ty, serde_json::to_value(q).unwrap().as_str().unwrap_or("")),
                placement: Placement::Qos(q),
                info: json!({"qos": q, "core_type": ty}),
            })
            .collect()
    }
}

/// `Cortex-X925` -> `X925`; other names as they are.
fn short_type(t: &str) -> &str {
    t.strip_prefix("Cortex-").unwrap_or(t)
}

/// Runs `f` on a new thread placed at `pl`, so the caller's thread stays where it was.
fn on<T: Send>(pl: Placement, f: impl FnOnce() -> T + Send) -> Result<T, String> {
    std::thread::scope(|s| {
        s.spawn(|| {
            pl.apply().map_err(|e| e.to_string())?;
            Ok(f())
        })
        .join()
        .map_err(|_| "measurement thread panicked".to_string())?
    })
}

fn finish(mut t: Test, t0: Instant) -> Test {
    t.seconds = t0.elapsed().as_secs_f64();
    t
}

/// The clock of every target (Linux: every CPU) after a 200 ms warm-up: the reference that
/// converts ns into cycles, and a check against `cpuinfo_max_freq`.
pub fn clocks(topo: &Topology, targets: &[Target], opts: &Options) -> Test {
    let t0 = Instant::now();
    let mut t = Test::new("clock", "Core clock", CLOCK_VERSION, json!({"adds": clock::PROBE_ADDS, "probes": 7, "warmup_ms": 200}));
    let places: Vec<(String, Placement, Option<u64>)> = if topo.pinnable {
        topo.cpus.iter().map(|c| (format!("cpu{} {}", c.id, short_type(&c.core_type)), Placement::Cpu(c.id), c.max_khz)).collect()
    } else {
        targets.iter().map(|g| (g.label.clone(), g.placement, None)).collect()
    };
    for (label, pl, max_khz) in places {
        match on(pl, || Check::calibrate(Duration::from_millis(200), opts.clock_tolerance)) {
            Ok(c) => {
                t.headline.insert(format!("{label} GHz"), c.reference_ghz);
                if let Some(k) = max_khz {
                    let rated = k as f64 / 1e6;
                    let off = c.reference_ghz / rated - 1.0;
                    if off.abs() > 0.02 {
                        t.notes.push(format!("{label}: {:.3} GHz is {:+.1} % from cpuinfo_max_freq {rated:.3}", c.reference_ghz, off * 100.0));
                    }
                }
            }
            Err(e) => t.notes.push(format!("{label}: {e}")),
        }
    }
    // macOS: a background thread that runs at the P-core clock is on a P-core (EXP-20261126-j5790q).
    if !topo.pinnable && targets.len() > 1 {
        let ghz: Vec<Option<f64>> = targets.iter().map(|g| t.headline.get(&format!("{} GHz", g.label)).copied()).collect();
        if let (Some(p), Some(e)) = (ghz[0], ghz[ghz.len() - 1]) {
            if (e / p - 1.0).abs() <= opts.clock_tolerance {
                t.notes.push(format!(
                    "{} ran at {e:.2} GHz, the P-core clock ({p:.2}): its series describe P-cores, not E-cores",
                    targets[targets.len() - 1].label
                ));
            }
        }
    }
    finish(t, t0)
}

/// Memory latency against test size: the long-pattern pointer chase in assembly (ADR-0023),
/// clock-checked per repeat, on `pages`.
pub fn latency(topo: &Topology, targets: &[Target], pages: Pages, opts: &Options) -> Test {
    let t0 = Instant::now();
    let stride = topo.line_bytes as usize;
    let (name, title) = match pages {
        Pages::Huge => ("latency", "Memory latency"),
        Pages::Base => ("latency-base-pages", "Memory latency, base pages"),
    };
    let params = json!({
        "pattern": latency::Pattern::Long, "kernel": latency::Kernel::Asm, "pages": pages, "stride": stride,
        "min": 4096, "max": opts.max_bytes, "per_octave": opts.per_octave, "repeats": opts.repeats,
        "min_ms": opts.min_time.as_millis() as u64, "clock_tolerance": opts.clock_tolerance,
    });
    let mut t = Test::new(name, title, LATENCY_VERSION, params);
    if pages == Pages::Huge && topo.os != "linux" {
        t.unsupported = Some(format!("{} offers no huge pages to programs; see latency-base-pages", topo.os));
        return finish(t, t0);
    }
    let sizes = latency::sizes(4096, opts.max_bytes, opts.per_octave, stride);
    for g in targets {
        let opts = opts.clone();
        let sizes = sizes.clone();
        let run = on(g.placement, move || -> Result<(Vec<Point>, Option<u64>, usize), String> {
            let check = Check::calibrate(Duration::from_millis(200), opts.clock_tolerance);
            let mut chase = latency::Chase::new(opts.max_bytes, stride, pages).map_err(|e| e.to_string())?;
            let huge = chase.buffer().huge_bytes();
            let mut pts = Vec::new();
            let mut degraded = 0;
            for &size in &sizes {
                let mut p = chase.link_long(size, 0x5eed ^ size as u64);
                let loads = latency::loads_for(&mut p, latency::Kernel::Asm, opts.min_time);
                let r = clock::repeat(Some(&check), opts.repeats, || latency::time_pass(&mut p, loads, latency::Kernel::Asm));
                degraded += r.degraded() as usize;
                pts.push(r.point(size as f64));
            }
            Ok((pts, huge, degraded))
        });
        match run.and_then(|r| r) {
            Ok((pts, huge, degraded)) => {
                if pages == Pages::Huge && huge.unwrap_or(0) < (opts.max_bytes as u64) / 2 {
                    t.notes.push(format!("{}: only {} MiB of the buffer on huge pages", g.label, huge.unwrap_or(0) >> 20));
                }
                if degraded > 0 {
                    t.notes.push(format!("{}: {degraded} sizes degraded (most repeats off-clock)", g.label));
                }
                if let (Some(first), Some(last)) = (pts.first(), pts.last()) {
                    t.headline.insert(format!("{} 4K ns", g.label), first.y);
                    t.headline.insert(format!("{} {}M ns", g.label, opts.max_bytes >> 20), last.y);
                }
                t.series.push(Series { name: g.label.clone(), chart: String::new(), x_unit: "B".into(), y_unit: "ns".into(), placement: g.info.clone(), points: pts });
            }
            Err(e) => t.notes.push(format!("{}: {e}", g.label)),
        }
    }
    finish(t, t0)
}

fn op_name(op: Op) -> &'static str {
    match op {
        Op::Read => "read",
        Op::ReadSingle => "read-single",
        Op::Write => "write",
        Op::Copy => "copy",
    }
}

/// Single-threaded read, write and copy bandwidth against size, one chart per operation.
pub fn bandwidth(topo: &Topology, targets: &[Target], opts: &Options) -> Test {
    let t0 = Instant::now();
    let pages = if topo.os == "linux" { Pages::Huge } else { Pages::Base };
    let per_octave = (opts.per_octave / 2).max(1);
    let params = json!({
        "ops": ["read-single", "write", "copy"], "pages": pages, "min": 16384, "max": opts.max_bytes,
        "per_octave": per_octave, "repeats": opts.repeats, "min_ms": opts.min_time.as_millis() as u64,
        "chunk": bandwidth::CHUNK, "clock_tolerance": opts.clock_tolerance,
    });
    let mut t = Test::new("bandwidth", "Memory bandwidth, one thread", BANDWIDTH_VERSION, params);
    let sizes = latency::sizes(16384, opts.max_bytes, per_octave, bandwidth::CHUNK * 2);
    for op in [Op::ReadSingle, Op::Write, Op::Copy] {
        let cfg = bandwidth::Config { op, pages, shared: false, min_time: opts.min_time, repeats: opts.repeats, clock_tolerance: Some(opts.clock_tolerance) };
        for g in targets {
            let mut pts = Vec::new();
            let mut err = None;
            for &size in &sizes {
                match bandwidth::measure(size, &[g.placement], cfg) {
                    Ok(r) => pts.push(r.point(size as f64)),
                    Err(e) => {
                        err = Some(e.to_string());
                        break;
                    }
                }
            }
            if let Some(e) = err {
                t.notes.push(format!("{} {}: {e}", g.label, op_name(op)));
                continue;
            }
            if op == Op::ReadSingle {
                if let Some(p) = pts.iter().max_by(|a, b| a.y.total_cmp(&b.y)) {
                    t.headline.insert(format!("{} peak read GB/s", g.label), p.y);
                }
                if let Some(p) = pts.last() {
                    t.headline.insert(format!("{} {}M read GB/s", g.label, opts.max_bytes >> 20), p.y);
                }
            }
            t.series.push(Series {
                name: g.label.clone(),
                chart: op_name(op).into(),
                x_unit: "B".into(),
                y_unit: "GB/s".into(),
                placement: g.info.clone(),
                points: pts,
            });
        }
    }
    finish(t, t0)
}

/// Thread groups for multi-threaded bandwidth: each cluster and the whole machine (Linux),
/// or all P-cores and all cores (macOS).
pub fn groups(topo: &Topology) -> Vec<(String, Vec<Placement>, Value)> {
    if topo.pinnable {
        let mut clusters: Vec<u64> = topo.cpus.iter().filter_map(|c| c.cluster).collect();
        clusters.sort();
        clusters.dedup();
        let mut out = Vec::new();
        if clusters.len() > 1 {
            for cl in clusters {
                let ids: Vec<usize> = topo.cpus.iter().filter(|c| c.cluster == Some(cl)).map(|c| c.id).collect();
                out.push((format!("cluster {cl} ({} cores)", ids.len()), ids.iter().map(|&i| Placement::Cpu(i)).collect(), json!({"cpus": ids})));
            }
        }
        let ids: Vec<usize> = topo.cpus.iter().map(|c| c.id).collect();
        out.push((format!("all {} cores", ids.len()), ids.iter().map(|&i| Placement::Cpu(i)).collect(), json!({"cpus": ids})));
        out
    } else {
        let types = topo.core_types();
        let mut out = Vec::new();
        if let Some((ty, ids)) = types.first() {
            out.push((format!("{} {ty} (QoS user-interactive)", ids.len()), vec![Placement::Qos(Qos::UserInteractive); ids.len()], json!({"qos": "user-interactive", "threads": ids.len()})));
        }
        let n = topo.cpus.len();
        out.push((format!("all {n} cores"), vec![Placement::Any; n], json!({"threads": n})));
        out
    }
}

/// Multi-threaded bandwidth per thread group: read with private arrays (x: per-thread size)
/// and with one shared array (x: total size), and copy (a 1:1 read/write mix) with private
/// arrays.
pub fn bandwidth_mt(topo: &Topology, opts: &Options) -> Test {
    let t0 = Instant::now();
    let pages = if topo.os == "linux" { Pages::Huge } else { Pages::Base };
    let per_octave = (opts.per_octave / 2).max(1);
    let groups = groups(topo);
    // Private arrays are capped at 8 GiB in total.
    let max_private = |n: usize| opts.max_bytes.min((8usize << 30) / n.max(1));
    let params = json!({
        "passes": ["read-single private", "read-single shared", "copy private"], "pages": pages, "min": 16384, "max_shared": opts.max_bytes, "max_private_total": 8usize << 30,
        "per_octave": per_octave, "repeats": opts.repeats, "min_ms": opts.min_time.as_millis() as u64,
        "clock_tolerance": topo.pinnable.then_some(opts.clock_tolerance),
    });
    let mut t = Test::new("bandwidth-mt", "Memory bandwidth, many threads", BANDWIDTH_MT_VERSION, params);
    // Unpinned threads move between core types, so a thread's reference clock says nothing
    // about its later repeats: the check runs only where threads are pinned.
    let tolerance = topo.pinnable.then_some(opts.clock_tolerance);
    if tolerance.is_none() {
        t.notes.push(format!("{} cannot pin threads: repeats are not clock-checked", topo.os));
    }
    for (op, shared) in [(Op::ReadSingle, false), (Op::ReadSingle, true), (Op::Copy, false)] {
        for (label, pls, info) in &groups {
            let n = pls.len();
            let max = if shared { opts.max_bytes } else { max_private(n) };
            let cfg = bandwidth::Config { op, pages, shared, min_time: opts.min_time, repeats: opts.repeats, clock_tolerance: tolerance };
            let mut pts = Vec::new();
            let mut err = None;
            for size in latency::sizes(16384, max, per_octave, bandwidth::CHUNK * 2 * n) {
                match bandwidth::measure(size, pls, cfg) {
                    Ok(r) => pts.push(r.point(size as f64)),
                    Err(e) => {
                        err = Some(e.to_string());
                        break;
                    }
                }
            }
            if let Some(e) = err {
                t.notes.push(format!("{label}: {e}"));
                continue;
            }
            if let (false, Some(p)) = (shared, pts.last()) {
                t.headline.insert(format!("{label} DRAM {} GB/s", op_name(op)), p.y);
            }
            t.series.push(Series {
                name: label.clone(),
                chart: match (op, shared) {
                    (Op::Copy, _) => "copy, private arrays, size per thread".into(),
                    (_, true) => "read, shared array, size in total".into(),
                    _ => "read, private arrays, size per thread".into(),
                },
                x_unit: "B".into(),
                y_unit: "GB/s".into(),
                placement: info.clone(),
                points: pts,
            });
        }
    }
    finish(t, t0)
}

/// Core-to-core latency: compare-and-swap ping-pong between every ordered pair of CPUs, one
/// matrix per line offset. Needs pinning (Linux).
pub fn core_to_core(topo: &Topology, opts: &Options) -> Test {
    let t0 = Instant::now();
    let params = json!({"round_trips": opts.round_trips, "repeats": opts.repeats, "offsets": opts.c2c_offsets, "warm_up_ms": opts.c2c_warm_up.as_millis() as u64});
    let mut t = Test::new("c2c", "Core-to-core latency", C2C_VERSION, params);
    if !topo.pinnable {
        t.unsupported = Some(format!("{} cannot pin threads to cores; a pair cannot be named (ADR-0025)", topo.os));
        return finish(t, t0);
    }
    let cpus: Vec<usize> = topo.cpus.iter().map(|c| c.id).collect();
    let groups: Vec<String> = topo.cpus.iter().map(|c| format!("{} c{}", short_type(&c.core_type), c.cluster.map(|v| v.to_string()).unwrap_or_default())).collect();
    for &off in &opts.c2c_offsets {
        let n = cpus.len();
        let mut values = vec![vec![None; n]; n];
        let mut spread = vec![vec![None; n]; n];
        for i in 0..n {
            for j in 0..n {
                if i == j {
                    continue;
                }
                match c2c::one_way_ns(Placement::Cpu(cpus[i]), Placement::Cpu(cpus[j]), opts.round_trips, opts.repeats, off, opts.c2c_warm_up, true) {
                    Ok((v, s)) => {
                        values[i][j] = Some(v);
                        spread[i][j] = Some(s);
                    }
                    Err(e) => {
                        t.notes.push(format!("{} -> {}: {e}", cpus[i], cpus[j]));
                    }
                }
            }
        }
        let all: Vec<f64> = values.iter().flatten().flatten().copied().collect();
        if !all.is_empty() {
            let min = all.iter().copied().fold(f64::MAX, f64::min);
            let max = all.iter().copied().fold(f64::MIN, f64::max);
            t.headline.insert(format!("offset {off}: min ns"), min);
            t.headline.insert(format!("offset {off}: median ns"), crate::median(&all));
            t.headline.insert(format!("offset {off}: max ns"), max);
            let worst = spread.iter().flatten().flatten().copied().fold(0.0, f64::max);
            if worst > 0.05 {
                let over = spread.iter().flatten().flatten().filter(|s| **s > 0.05).count();
                t.notes.push(format!("offset {off}: {over} of {} cells spread over 5 % (worst {:.0} %)", all.len(), worst * 100.0));
            }
        }
        t.matrices.push(Matrix { name: format!("one-way latency, value at byte {off}"), unit: "ns".into(), cpus: cpus.clone(), axis: String::new(), groups: groups.clone(), values, spread });
    }
    finish(t, t0)
}

/// 2: every N's code stays mapped until the target is done, so no N runs at an address an
/// earlier N's code used. Reused addresses bent the X925's curves for every filler (steps at
/// N = 32 and 96, a fall back to one miss at 512) though the caches were maintained
/// (RUN-20261127-2hsyz6); the A725 was unaffected.
/// 3: load fillers write `xzr`, so the load-queue test is not stopped by the integer register
/// file (RUN-20261127-2ksgew).
pub const OOO_VERSION: u32 = 3;

/// Sweep limits per filler: NOPs go further, as the M3 P-core's NOP edge is near 1400.
fn ooo_max(f: crate::rob::Filler) -> usize {
    if f == crate::rob::Filler::Nop { 1600 } else { 800 }
}

/// Out-of-order structure sizes (Henry Wong's method with Chips and Cheese's fillers): per
/// target and filler, the time per loop trip against filler count, swept in steps of 16 and
/// then in steps of 1 around the edge. Each point is clock-checked. aarch64 only.
pub fn ooo(topo: &Topology, targets: &[Target], opts: &Options) -> Test {
    use crate::rob::{self, Filler};
    let t0 = Instant::now();
    let region = 256usize << 20;
    let coarse = 16usize;
    let params = json!({
        "fillers": Filler::ALL.map(|f| f.name()), "region": region, "pattern": latency::Pattern::Long,
        "coarse_step": coarse, "fine_step": 1, "max": Filler::ALL.map(ooo_max), "repeats": opts.repeats,
        "min_ms": opts.min_time.as_millis() as u64, "clock_tolerance": opts.clock_tolerance,
    });
    let mut t = Test::new("ooo", "Out-of-order structures", OOO_VERSION, params);
    if !cfg!(target_arch = "aarch64") {
        t.unsupported = Some("the filler generator emits aarch64 only".into());
        return finish(t, t0);
    }
    let line = topo.line_bytes as usize;
    for g in targets {
        let opts = opts.clone();
        let run = on(g.placement, move || -> Result<Vec<(Filler, Vec<Point>, Option<usize>)>, String> {
            let check = Check::calibrate(Duration::from_millis(200), opts.clock_tolerance);
            let (_chase, a, b) = rob::chains(region, line, Pages::Base).map_err(|e| e.to_string())?;
            let mut st = rob::State::new(a, b);
            let mut out = Vec::new();
            // Held until this target is done: about 1000 functions of at most 13 KiB.
            let mut code = Vec::new();
            for f in Filler::ALL {
                let mut measure = |n: usize| -> Result<Point, String> {
                    let (buf, func) = rob::emit(f, n).map_err(|e| e.to_string())?;
                    code.push(buf);
                    let iters = rob::iterations_for(func, &mut st, opts.min_time);
                    Ok(clock::repeat(Some(&check), opts.repeats, || rob::time_call(func, &mut st, iters)).point(n as f64))
                };
                let mut pts = Vec::new();
                for n in (0..=ooo_max(f)).step_by(coarse) {
                    pts.push(measure(n)?);
                }
                let xy = |pts: &[Point]| pts.iter().map(|p| (p.x as usize, p.y)).collect::<Vec<_>>();
                let rough = rob::edge(&xy(&pts), 3);
                if let Some(e) = rough {
                    for n in e.saturating_sub(coarse) + 1..e {
                        pts.push(measure(n)?);
                    }
                    pts.sort_by(|p, q| p.x.total_cmp(&q.x));
                }
                let fine = rough.and_then(|_| rob::edge(&xy(&pts), 3));
                out.push((f, pts, fine));
            }
            Ok(out)
        });
        match run.and_then(|r| r) {
            Ok(rows) => {
                for (f, pts, e) in rows {
                    match e {
                        Some(n) => {
                            t.headline.insert(format!("{} {} edge", g.label, f.name()), n as f64);
                        }
                        None => t.notes.push(format!("{} {}: no edge up to {} fillers", g.label, f.name(), ooo_max(f))),
                    }
                    t.series.push(Series {
                        name: g.label.clone(),
                        chart: format!("{} ({})", f.name(), f.structure()),
                        x_unit: "fillers".into(),
                        y_unit: "ns/trip".into(),
                        placement: g.info.clone(),
                        points: pts,
                    });
                }
            }
            Err(e) => t.notes.push(format!("{}: {e}", g.label)),
        }
    }
    t.notes.push("An edge is the filler count where the time per trip crosses halfway from one DRAM miss to two; the structure holds about that many entries plus the load".into());
    finish(t, t0)
}

/// 2: each page's line is random (1: line i mod 64, which on huge pages used only 64 cache
/// sets, RUN-20261127-chjsk5).
pub const TLB_VERSION: u32 = 2;

/// TLB reach: a chase with one load per base page (each at a random line, so cache sets do
/// not collide), against the number of pages. Each step up marks a TLB level filling. On Linux
/// the same layout also runs on huge pages, where the TLBs cover everything: the data footprint
/// is the same, so the gap between the two curves is the TLB cost alone.
pub fn tlb(topo: &Topology, targets: &[Target], opts: &Options) -> Test {
    let t0 = Instant::now();
    let page = topo.page_bytes as usize;
    let line = topo.line_bytes as usize;
    let max_pages = 16384usize;
    // From 20: the chase is unrolled 16 times, so a cycle of 8 or 16 pages gives each load
    // instruction one fixed address, which the M3 predicts (0.2 ns per load on rogue).
    let min_pages = 20usize;
    let counts = latency::sizes(min_pages, max_pages, opts.per_octave * 2, 1);
    let kinds: Vec<Pages> = if topo.os == "linux" { vec![Pages::Base, Pages::Huge] } else { vec![Pages::Base] };
    let params = json!({
        "page_bytes": page, "line_bytes": line, "min_pages": min_pages, "max_pages": max_pages,
        "per_octave": opts.per_octave * 2, "pages": kinds, "repeats": opts.repeats,
        "min_ms": opts.min_time.as_millis() as u64, "clock_tolerance": opts.clock_tolerance,
    });
    let mut t = Test::new("tlb", "TLB reach", TLB_VERSION, params);
    for g in targets {
        for &kind in &kinds {
            let opts = opts.clone();
            let counts = counts.clone();
            let run = on(g.placement, move || -> Result<(Vec<Point>, Option<u64>), String> {
                let check = Check::calibrate(Duration::from_millis(200), opts.clock_tolerance);
                let mut chase = latency::Chase::new(max_pages * page, line, kind).map_err(|e| e.to_string())?;
                let huge = chase.buffer().huge_bytes();
                let mut pts = Vec::new();
                for &n in &counts {
                    let mut p = chase.link_pages(n, page, 0x71b ^ n as u64);
                    let loads = latency::loads_for(&mut p, latency::Kernel::Asm, opts.min_time);
                    let r = clock::repeat(Some(&check), opts.repeats, || latency::time_pass(&mut p, loads, latency::Kernel::Asm));
                    pts.push(r.point(n as f64));
                }
                Ok((pts, huge))
            });
            match run.and_then(|r| r) {
                Ok((pts, huge)) => {
                    if kind == Pages::Huge && huge.unwrap_or(0) < (max_pages * page) as u64 / 2 {
                        t.notes.push(format!("{}: only {} MiB on huge pages", g.label, huge.unwrap_or(0) >> 20));
                    }
                    let tag = if kind == Pages::Huge { "huge pages (data only)" } else { "base pages" };
                    t.series.push(Series {
                        name: format!("{} {tag}", g.label),
                        chart: g.label.clone(),
                        x_unit: "pages".into(),
                        y_unit: "ns".into(),
                        placement: g.info.clone(),
                        points: pts,
                    });
                }
                Err(e) => t.notes.push(format!("{}: {e}", g.label)),
            }
        }
    }
    finish(t, t0)
}

pub const FORWARDING_VERSION: u32 = 1;

/// Store-to-load forwarding: per target and width pair, a matrix of cycles per store/load pair
/// for store offsets (rows) and load offsets (columns) 0-15 within a 64-byte line.
pub fn forwarding(targets: &[Target], opts: &Options) -> Test {
    use crate::forwarding::{self as fw, Widths};
    let t0 = Instant::now();
    let offsets: Vec<usize> = (0..16).collect();
    let params = json!({
        "widths": [Widths::Store8Load8, Widths::Store8Load4], "offsets": offsets, "unroll": fw::UNROLL,
        "repeats": opts.repeats, "min_ms": opts.min_time.as_millis() as u64, "clock_tolerance": opts.clock_tolerance,
    });
    let mut t = Test::new("forwarding", "Store-to-load forwarding", FORWARDING_VERSION, params);
    #[repr(align(64))]
    struct Line([u8; 128]);
    for g in targets {
        for w in [Widths::Store8Load8, Widths::Store8Load4] {
            let opts = opts.clone();
            let offs = offsets.clone();
            let run = on(g.placement, move || {
                let check = Check::calibrate(Duration::from_millis(200), opts.clock_tolerance);
                let mut line = Box::new(Line([0; 128]));
                let p = line.0.as_mut_ptr();
                let n = offs.len();
                let (mut values, mut spread) = (vec![vec![None; n]; n], vec![vec![None; n]; n]);
                // Short timed calls: every cell is in L1, and 256 cells must stay quick.
                let min_time = opts.min_time / 4;
                for (i, &s) in offs.iter().enumerate() {
                    for (j, &l) in offs.iter().enumerate() {
                        let trips = fw::trips_for(w, p, s, l, min_time);
                        let r = clock::repeat(Some(&check), opts.repeats, || fw::time_pair(w, p, s, l, trips));
                        values[i][j] = r.ghz.map(|g| r.value * g);
                        spread[i][j] = Some(r.spread);
                    }
                }
                (values, spread)
            });
            match run {
                Ok((values, spread)) => {
                    let wname = match w {
                        Widths::Store8Load8 => "8-byte store, 8-byte load",
                        Widths::Store8Load4 => "8-byte store, 4-byte load",
                    };
                    if let Some(Some(v)) = values.first().and_then(|r| r.first()) {
                        t.headline.insert(format!("{} {wname}, exact match cycles", g.label), *v);
                    }
                    t.matrices.push(Matrix {
                        name: format!("{}: {wname}", g.label),
                        unit: "cycles".into(),
                        cpus: offsets.clone(),
                        axis: "store offset (rows) and load offset (columns), bytes into a 64-byte line".into(),
                        groups: vec![String::new(); offsets.len()],
                        values,
                        spread,
                    });
                }
                Err(e) => t.notes.push(format!("{}: {e}", g.label)),
            }
        }
    }
    finish(t, t0)
}

pub const BTB_VERSION: u32 = 1;

/// Branch target buffer reach: cycles per taken branch against the number of branches in a
/// chain, one series per spacing between branches. aarch64 only.
pub fn btb(targets: &[Target], opts: &Options) -> Test {
    let t0 = Instant::now();
    let spacings = [4usize, 8, 16, 32, 64];
    let max_n = 32768usize;
    let counts = latency::sizes(2, max_n, opts.per_octave, 1);
    let params = json!({
        "spacings": spacings, "min_branches": 2, "max_branches": max_n, "per_octave": opts.per_octave,
        "repeats": opts.repeats, "min_ms": opts.min_time.as_millis() as u64, "clock_tolerance": opts.clock_tolerance,
    });
    let mut t = Test::new("btb", "Branch target buffer", BTB_VERSION, params);
    if !cfg!(target_arch = "aarch64") {
        t.unsupported = Some("the branch-chain generator emits aarch64 only".into());
        return finish(t, t0);
    }
    #[cfg(target_arch = "aarch64")]
    for g in targets {
        let opts = opts.clone();
        let counts = counts.clone();
        let run = on(g.placement, move || -> Result<Vec<(usize, Vec<Point>)>, String> {
            let check = Check::calibrate(Duration::from_millis(200), opts.clock_tolerance);
            // Every chain stays mapped until the target is done (RUN-20261127-2hsyz6).
            let mut code = Vec::new();
            let mut out = Vec::new();
            for &sp in &spacings {
                let mut pts = Vec::new();
                for &n in &counts {
                    let (buf, f) = crate::branch::emit_btb(n, sp).map_err(|e| e.to_string())?;
                    code.push(buf);
                    let trips = crate::branch::trips_for(f, opts.min_time);
                    let r = clock::repeat(Some(&check), opts.repeats, || crate::branch::time_branch(f, n, trips));
                    let mut p = r.point(n as f64);
                    // Store cycles per branch: the clock is measured around each point.
                    if let Some(gz) = r.ghz {
                        p.y = r.value * gz;
                    }
                    pts.push(p);
                }
                out.push((sp, pts));
            }
            Ok(out)
        });
        match run.and_then(|r| r) {
            Ok(rows) => {
                for (sp, pts) in rows {
                    t.series.push(Series {
                        name: format!("{} B apart", sp),
                        chart: g.label.clone(),
                        x_unit: "branches".into(),
                        y_unit: "cycles/branch".into(),
                        placement: g.info.clone(),
                        points: pts,
                    });
                }
            }
            Err(e) => t.notes.push(format!("{}: {e}", g.label)),
        }
    }
    finish(t, t0)
}

/// 2: depths to 1024 (1: to 128, where X925 and A725 showed no step, RUN-20261127-d8b4n2).
pub const RAS_VERSION: u32 = 2;

/// Return stack depth: cycles per call and return against the depth of nested calls, 1 to
/// 64 in steps of 1, then to 1024 in steps of 8. aarch64 only.
pub fn ras(targets: &[Target], opts: &Options) -> Test {
    let t0 = Instant::now();
    let depths: Vec<usize> = (1..=64).chain((72..=1024).step_by(8)).collect();
    let params = json!({
        "min_depth": 1, "max_depth": 1024, "fine_to": 64, "coarse_step": 8, "repeats": opts.repeats,
        "min_ms": opts.min_time.as_millis() as u64, "clock_tolerance": opts.clock_tolerance,
    });
    let mut t = Test::new("ras", "Return stack", RAS_VERSION, params);
    if !cfg!(target_arch = "aarch64") {
        t.unsupported = Some("the nested-call generator emits aarch64 only".into());
        return finish(t, t0);
    }
    #[cfg(target_arch = "aarch64")]
    for g in targets {
        let opts = opts.clone();
        let depths = depths.clone();
        let run = on(g.placement, move || -> Result<Vec<Point>, String> {
            let check = Check::calibrate(Duration::from_millis(200), opts.clock_tolerance);
            let mut code = Vec::new();
            let mut pts = Vec::new();
            for &d in &depths {
                let (buf, f) = crate::branch::emit_ras(d).map_err(|e| e.to_string())?;
                code.push(buf);
                let trips = crate::branch::trips_for(f, opts.min_time);
                // time_branch divides by (n + 1); n = d - 1 gives time per call and return.
                let r = clock::repeat(Some(&check), opts.repeats, || crate::branch::time_branch(f, d - 1, trips));
                let mut p = r.point(d as f64);
                if let Some(gz) = r.ghz {
                    p.y = r.value * gz;
                }
                pts.push(p);
            }
            Ok(pts)
        });
        match run.and_then(|r| r) {
            Ok(pts) => t.series.push(Series {
                name: g.label.clone(),
                chart: String::new(),
                x_unit: "call depth".into(),
                y_unit: "cycles/call".into(),
                placement: g.info.clone(),
                points: pts,
            }),
            Err(e) => t.notes.push(format!("{}: {e}", g.label)),
        }
    }
    finish(t, t0)
}

pub const DIRECTION_VERSION: u32 = 1;

/// Direction prediction: cycles per conditional branch against the length of each branch's
/// random pattern, one series per number of branches. aarch64 only.
pub fn direction(targets: &[Target], opts: &Options) -> Test {
    let t0 = Instant::now();
    let counts = [1usize, 4, 16, 64, 256, 512];
    let lengths: Vec<usize> = (1..=12).map(|e| 1usize << e).collect();
    let params = json!({
        "branches": counts, "pattern_lengths": lengths, "repeats": opts.repeats,
        "min_ms": opts.min_time.as_millis() as u64, "clock_tolerance": opts.clock_tolerance,
    });
    let mut t = Test::new("direction", "Branch direction prediction", DIRECTION_VERSION, params);
    if !cfg!(target_arch = "aarch64") {
        t.unsupported = Some("the branch-pattern generator emits aarch64 only".into());
        return finish(t, t0);
    }
    #[cfg(target_arch = "aarch64")]
    for g in targets {
        let opts = opts.clone();
        let lengths = lengths.clone();
        let run = on(g.placement, move || -> Result<Vec<(usize, Vec<Point>)>, String> {
            let check = Check::calibrate(Duration::from_millis(200), opts.clock_tolerance);
            let mut code = Vec::new();
            let mut out = Vec::new();
            for &b in &counts {
                let (buf, f) = crate::branch::emit_pattern(b).map_err(|e| e.to_string())?;
                code.push(buf);
                let mut pts = Vec::new();
                for &l in &lengths {
                    let table = crate::branch::pattern_table(b, l, 0xb7a ^ (b * 8192 + l) as u64);
                    let trips = crate::branch::pattern_trips_for(f, &table, b, opts.min_time);
                    let r = clock::repeat(Some(&check), opts.repeats, || crate::branch::time_pattern(f, &table, b, trips));
                    let mut p = r.point(l as f64);
                    if let Some(gz) = r.ghz {
                        p.y = r.value * gz;
                    }
                    pts.push(p);
                }
                out.push((b, pts));
            }
            Ok(out)
        });
        match run.and_then(|r| r) {
            Ok(rows) => {
                for (b, pts) in rows {
                    t.series.push(Series {
                        name: format!("{b} branches"),
                        chart: g.label.clone(),
                        x_unit: "pattern length".into(),
                        y_unit: "cycles/branch".into(),
                        placement: g.info.clone(),
                        points: pts,
                    });
                }
            }
            Err(e) => t.notes.push(format!("{}: {e}", g.label)),
        }
    }
    finish(t, t0)
}

pub const LOADED_LATENCY_VERSION: u32 = 1;

/// Latency under load (Chips and Cheese's loaded-latency view): per cluster, one thread on the
/// cluster's first X925 (else its first CPU) chases a 256 MiB long-pattern chain on huge pages
/// while k other CPUs of the cluster stream reads from their own 256 MiB arrays, k from 0 to
/// all of them. Records latency against k, and the loaders' bandwidth at each k. Linux only.
pub fn loaded_latency(topo: &Topology, opts: &Options) -> Test {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    let t0 = Instant::now();
    let region = 256usize << 20;
    let params = json!({
        "region": region, "pattern": latency::Pattern::Long, "pages": Pages::Huge, "loader_op": "read-single",
        "loader_bytes": region, "settle_ms": 50, "repeats": opts.repeats, "min_ms": opts.min_time.as_millis() as u64,
    });
    let mut t = Test::new("loaded-latency", "Memory latency under load", LOADED_LATENCY_VERSION, params);
    if !topo.pinnable {
        t.unsupported = Some(format!("{} cannot pin threads: the loaders and the measuring core cannot be placed", topo.os));
        return finish(t, t0);
    }
    let mut clusters: Vec<u64> = topo.cpus.iter().filter_map(|c| c.cluster).collect();
    clusters.sort();
    clusters.dedup();
    if clusters.is_empty() {
        clusters.push(u64::MAX);
    }
    let line = topo.line_bytes as usize;
    for cl in clusters {
        let members: Vec<&anvesana_sys::topology::Cpu> = topo.cpus.iter().filter(|c| cl == u64::MAX || c.cluster == Some(cl)).collect();
        let measurer = members.iter().find(|c| c.core_type.contains("X925")).unwrap_or(&members[0]);
        let loaders: Vec<usize> = members.iter().map(|c| c.id).filter(|&i| i != measurer.id).collect();
        let label = format!("cpu{} {} c{}", measurer.id, short_type(&measurer.core_type), cl);
        let opts = opts.clone();
        let mid = measurer.id;
        let run = on(Placement::Cpu(mid), move || -> Result<(Vec<Point>, Vec<Point>), String> {
            let check = Check::calibrate(Duration::from_millis(200), opts.clock_tolerance);
            let mut chase = latency::Chase::new(region, line, Pages::Huge).map_err(|e| e.to_string())?;
            let mut p = chase.link_long(region, 0x10ad);
            let (mut lat, mut bw) = (Vec::new(), Vec::new());
            for k in 0..=loaders.len() {
                let stop = Arc::new(AtomicBool::new(false));
                let bytes = Arc::new(AtomicU64::new(0));
                let handles: Vec<_> = loaders[..k]
                    .iter()
                    .map(|&cpu| {
                        let (stop, bytes) = (stop.clone(), bytes.clone());
                        std::thread::spawn(move || -> Result<(), String> {
                            Placement::Cpu(cpu).apply().map_err(|e| e.to_string())?;
                            let buf = anvesana_sys::mem::Buffer::new(region, Pages::Huge).map_err(|e| e.to_string())?;
                            let len = region / bandwidth::CHUNK * bandwidth::CHUNK;
                            while !stop.load(Ordering::Relaxed) {
                                unsafe { bandwidth::pass(Op::ReadSingle, buf.as_ptr(), buf.as_ptr(), len) };
                                bytes.fetch_add(len as u64, Ordering::Relaxed);
                            }
                            Ok(())
                        })
                    })
                    .collect();
                // Let the loaders fault in their arrays and reach full speed.
                std::thread::sleep(Duration::from_millis(300));
                let (b0, w0) = (bytes.load(Ordering::Relaxed), Instant::now());
                let loads = latency::loads_for(&mut p, latency::Kernel::Asm, opts.min_time);
                let r = clock::repeat(Some(&check), opts.repeats, || latency::time_pass(&mut p, loads, latency::Kernel::Asm));
                let gbps = (bytes.load(Ordering::Relaxed) - b0) as f64 / w0.elapsed().as_secs_f64() / 1e9;
                stop.store(true, Ordering::Relaxed);
                for h in handles {
                    h.join().map_err(|_| "loader panicked".to_string())??;
                }
                lat.push(r.point(k as f64));
                bw.push(Point::new(k as f64, gbps));
            }
            Ok((lat, bw))
        });
        match run.and_then(|r| r) {
            Ok((lat, bw)) => {
                if let (Some(a), Some(b)) = (lat.first(), lat.last()) {
                    t.headline.insert(format!("{label} idle ns"), a.y);
                    t.headline.insert(format!("{label} all loaders ns"), b.y);
                }
                let info = json!({"cpu": mid, "cluster": cl});
                t.series.push(Series { name: label.clone(), chart: "latency at 256 MiB".into(), x_unit: "loading threads".into(), y_unit: "ns".into(), placement: info.clone(), points: lat });
                t.series.push(Series { name: label.clone(), chart: "loaders' read bandwidth".into(), x_unit: "loading threads".into(), y_unit: "GB/s".into(), placement: info, points: bw });
            }
            Err(e) => t.notes.push(format!("{label}: {e}")),
        }
    }
    finish(t, t0)
}

pub const FETCH_VERSION: u32 = 1;

/// Instruction bandwidth: bytes of instructions per cycle against the block's footprint, for
/// NOP and independent-add blocks. aarch64 only.
pub fn fetch(targets: &[Target], opts: &Options) -> Test {
    let t0 = Instant::now();
    let sizes = latency::sizes(1024, 16 << 20, opts.per_octave, 64);
    let params = json!({
        "fills": ["nop", "add"], "min": 1024, "max": 16 << 20, "per_octave": opts.per_octave,
        "repeats": opts.repeats, "min_ms": opts.min_time.as_millis() as u64, "clock_tolerance": opts.clock_tolerance,
    });
    let mut t = Test::new("fetch", "Instruction bandwidth", FETCH_VERSION, params);
    if !cfg!(target_arch = "aarch64") {
        t.unsupported = Some("the block generator emits aarch64 only".into());
        return finish(t, t0);
    }
    #[cfg(target_arch = "aarch64")]
    for g in targets {
        use crate::frontend::{self as fe, Fill};
        let opts = opts.clone();
        let sizes = sizes.clone();
        let run = on(g.placement, move || -> Result<Vec<(Fill, Vec<Point>)>, String> {
            let check = Check::calibrate(Duration::from_millis(200), opts.clock_tolerance);
            let mut code = Vec::new();
            let mut out = Vec::new();
            for fill in [Fill::Nop, Fill::Add] {
                let mut pts = Vec::new();
                for &bytes in &sizes {
                    let (buf, f) = fe::emit(fill, bytes).map_err(|e| e.to_string())?;
                    code.push(buf);
                    let trips = fe::trips_for(f, opts.min_time);
                    let r = clock::repeat(Some(&check), opts.repeats, || fe::time_byte(f, bytes, trips));
                    let mut p = r.point(bytes as f64);
                    // Store bytes per cycle: 1 / (ns per byte x GHz).
                    if let Some(gz) = r.ghz {
                        p.y = 1.0 / (r.value * gz);
                    }
                    pts.push(p);
                }
                // Every block stays mapped (about 64 MiB per fill): freed addresses would be
                // reused by later blocks (RUN-20261127-2hsyz6).
                out.push((fill, pts));
            }
            Ok(out)
        });
        match run.and_then(|r| r) {
            Ok(rows) => {
                for (fill, pts) in rows {
                    if let Some(p) = pts.iter().max_by(|a, b| a.y.total_cmp(&b.y)) {
                        t.headline.insert(format!("{} {} peak B/cycle", g.label, serde_json::to_value(fill).unwrap().as_str().unwrap_or("")), p.y);
                    }
                    t.series.push(Series {
                        name: format!("{}", serde_json::to_value(fill).unwrap().as_str().unwrap_or("")),
                        chart: g.label.clone(),
                        x_unit: "B".into(),
                        y_unit: "B/cycle".into(),
                        placement: g.info.clone(),
                        points: pts,
                    });
                }
            }
            Err(e) => t.notes.push(format!("{}: {e}", g.label)),
        }
    }
    finish(t, t0)
}

pub const INSTRUCTIONS_VERSION: u32 = 1;

/// Instruction latency (cycles, one dependent chain) and throughput (per cycle, rotated over
/// 12 integer or 22 vector registers, so at most 12 or 22 divided by the latency can show)
/// for a few integer, FP and vector instructions.
/// aarch64 only.
pub fn instructions(targets: &[Target], opts: &Options) -> Test {
    let t0 = Instant::now();
    let params = json!({
        "instructions": crate::irate::Insn::ALL.map(|i| i.name()), "body": crate::irate::BODY,
        "repeats": opts.repeats, "min_ms": opts.min_time.as_millis() as u64, "clock_tolerance": opts.clock_tolerance,
    });
    let mut t = Test::new("instructions", "Instruction latency and throughput", INSTRUCTIONS_VERSION, params);
    if !cfg!(target_arch = "aarch64") {
        t.unsupported = Some("the instruction-loop generator emits aarch64 only".into());
        return finish(t, t0);
    }
    #[cfg(target_arch = "aarch64")]
    for g in targets {
        use crate::irate::{self as ir, Insn};
        let opts = opts.clone();
        let run = on(g.placement, move || -> Result<Vec<(Insn, f64, f64)>, String> {
            let check = Check::calibrate(Duration::from_millis(200), opts.clock_tolerance);
            let mut code = Vec::new();
            let mut out = Vec::new();
            for insn in Insn::ALL {
                let mut cycles = [0.0; 2];
                for (k, chains) in [1, insn.regs().len() as u32].into_iter().enumerate() {
                    let (buf, f) = ir::emit(insn, chains).map_err(|e| e.to_string())?;
                    code.push(buf);
                    let trips = ir::trips_for(f, opts.min_time);
                    let r = clock::repeat(Some(&check), opts.repeats, || ir::time_insn(f, trips));
                    cycles[k] = r.value * r.ghz.unwrap_or(f64::NAN);
                }
                out.push((insn, cycles[0], 1.0 / cycles[1]));
            }
            Ok(out)
        });
        match run.and_then(|r| r) {
            Ok(rows) => {
                for (insn, lat, tput) in rows {
                    t.headline.insert(format!("{} {} latency cycles", g.label, insn.name()), lat);
                    t.headline.insert(format!("{} {} per cycle", g.label, insn.name()), tput);
                }
            }
            Err(e) => t.notes.push(format!("{}: {e}", g.label)),
        }
    }
    finish(t, t0)
}
