//! Memory bandwidth against test size (Chips and Cheese's MemoryBandwidth method): unrolled
//! vector loads, stores or both over an array that fits wherever the size puts it, repeated
//! for long enough to time. Read counts bytes loaded, write bytes stored, copy both (half the
//! footprint is the source, half the destination).
//!
//! Multi-threaded runs place each thread with [`Placement`] and start them together. With
//! private arrays every thread sweeps its own array of the test size (the sum of private
//! caches shows); with a shared array all threads sweep one array, each from its own offset,
//! which is the better view of a shared cache but can merge requests for the same lines.

use crate::clock::{self, Repeats};
use anvesana_sys::mem::{Buffer, Pages};
use anvesana_sys::Unsupported;
use std::sync::{Arc, Barrier};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Op {
    Read,
    /// Read with single 128-bit loads (`ldr q`) instead of pairs (`ldp q`), on aarch64; the
    /// same as `Read` elsewhere. A core whose load paths each take one 128-bit load per cycle
    /// may sustain more of these than pairs (EXP-20261126-j57awm, A725).
    ReadSingle,
    Write,
    Copy,
}

impl std::str::FromStr for Op {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        match s {
            "read" => Ok(Op::Read),
            "read-single" => Ok(Op::ReadSingle),
            "write" => Ok(Op::Write),
            "copy" => Ok(Op::Copy),
            _ => Err(format!("unknown op {s:?} (read, read-single, write, copy)")),
        }
    }
}

/// Where each worker thread runs.
#[derive(Debug, Clone, Copy)]
pub enum Placement {
    Cpu(usize),
    Qos(anvesana_sys::placement::Qos),
    Any,
}

impl Placement {
    pub fn apply(self) -> Result<(), Unsupported> {
        match self {
            Placement::Cpu(c) => anvesana_sys::placement::pin_to_cpu(c),
            Placement::Qos(q) => anvesana_sys::placement::set_qos(q),
            Placement::Any => Ok(()),
        }
    }
}

/// Bytes per kernel iteration; sizes are rounded down to a multiple of it.
pub const CHUNK: usize = 128;

/// One pass of `op` over `len` bytes at `p` (and `len` bytes at `q` for copy's destination).
#[inline(never)]
pub unsafe fn pass(op: Op, p: *mut u8, q: *mut u8, len: usize) {
    let iters = len / CHUNK;
    if iters == 0 {
        return;
    }
    #[cfg(target_arch = "aarch64")]
    unsafe {
        match op {
            Op::Read => core::arch::asm!(
                "2:",
                "ldp q0, q1, [{p}]",
                "ldp q2, q3, [{p}, #32]",
                "ldp q4, q5, [{p}, #64]",
                "ldp q6, q7, [{p}, #96]",
                "add {p}, {p}, #128",
                "subs {n}, {n}, #1",
                "b.ne 2b",
                p = inout(reg) p => _, n = inout(reg) iters => _,
                out("v0") _, out("v1") _, out("v2") _, out("v3") _,
                out("v4") _, out("v5") _, out("v6") _, out("v7") _,
                options(nostack, readonly),
            ),
            Op::ReadSingle => core::arch::asm!(
                "2:",
                "ldr q0, [{p}]",
                "ldr q1, [{p}, #16]",
                "ldr q2, [{p}, #32]",
                "ldr q3, [{p}, #48]",
                "ldr q4, [{p}, #64]",
                "ldr q5, [{p}, #80]",
                "ldr q6, [{p}, #96]",
                "ldr q7, [{p}, #112]",
                "add {p}, {p}, #128",
                "subs {n}, {n}, #1",
                "b.ne 2b",
                p = inout(reg) p => _, n = inout(reg) iters => _,
                out("v0") _, out("v1") _, out("v2") _, out("v3") _,
                out("v4") _, out("v5") _, out("v6") _, out("v7") _,
                options(nostack, readonly),
            ),
            Op::Write => core::arch::asm!(
                "movi v0.16b, #1",
                "movi v1.16b, #2",
                "2:",
                "stp q0, q1, [{p}]",
                "stp q0, q1, [{p}, #32]",
                "stp q0, q1, [{p}, #64]",
                "stp q0, q1, [{p}, #96]",
                "add {p}, {p}, #128",
                "subs {n}, {n}, #1",
                "b.ne 2b",
                p = inout(reg) p => _, n = inout(reg) iters => _,
                out("v0") _, out("v1") _,
                options(nostack),
            ),
            Op::Copy => core::arch::asm!(
                "2:",
                "ldp q0, q1, [{p}]",
                "ldp q2, q3, [{p}, #32]",
                "ldp q4, q5, [{p}, #64]",
                "ldp q6, q7, [{p}, #96]",
                "stp q0, q1, [{q}]",
                "stp q2, q3, [{q}, #32]",
                "stp q4, q5, [{q}, #64]",
                "stp q6, q7, [{q}, #96]",
                "add {p}, {p}, #128",
                "add {q}, {q}, #128",
                "subs {n}, {n}, #1",
                "b.ne 2b",
                p = inout(reg) p => _, q = inout(reg) q => _, n = inout(reg) iters => _,
                out("v0") _, out("v1") _, out("v2") _, out("v3") _,
                out("v4") _, out("v5") _, out("v6") _, out("v7") _,
                options(nostack),
            ),
        }
    }
    #[cfg(target_arch = "x86_64")]
    unsafe {
        // SSE2, present on every x86_64; AVX kernels come with the first x86 machine to check them.
        match op {
            Op::Read | Op::ReadSingle => core::arch::asm!(
                "2:",
                "movaps xmm0, [{p}]", "movaps xmm1, [{p} + 16]", "movaps xmm2, [{p} + 32]", "movaps xmm3, [{p} + 48]",
                "movaps xmm4, [{p} + 64]", "movaps xmm5, [{p} + 80]", "movaps xmm6, [{p} + 96]", "movaps xmm7, [{p} + 112]",
                "add {p}, 128", "dec {n}", "jnz 2b",
                p = inout(reg) p => _, n = inout(reg) iters => _,
                out("xmm0") _, out("xmm1") _, out("xmm2") _, out("xmm3") _,
                out("xmm4") _, out("xmm5") _, out("xmm6") _, out("xmm7") _,
                options(nostack, readonly),
            ),
            Op::Write => core::arch::asm!(
                "xorps xmm0, xmm0",
                "2:",
                "movaps [{p}], xmm0", "movaps [{p} + 16], xmm0", "movaps [{p} + 32], xmm0", "movaps [{p} + 48], xmm0",
                "movaps [{p} + 64], xmm0", "movaps [{p} + 80], xmm0", "movaps [{p} + 96], xmm0", "movaps [{p} + 112], xmm0",
                "add {p}, 128", "dec {n}", "jnz 2b",
                p = inout(reg) p => _, n = inout(reg) iters => _, out("xmm0") _,
                options(nostack),
            ),
            Op::Copy => core::arch::asm!(
                "2:",
                "movaps xmm0, [{p}]", "movaps xmm1, [{p} + 16]", "movaps xmm2, [{p} + 32]", "movaps xmm3, [{p} + 48]",
                "movaps [{q}], xmm0", "movaps [{q} + 16], xmm1", "movaps [{q} + 32], xmm2", "movaps [{q} + 48], xmm3",
                "movaps xmm0, [{p} + 64]", "movaps xmm1, [{p} + 80]", "movaps xmm2, [{p} + 96]", "movaps xmm3, [{p} + 112]",
                "movaps [{q} + 64], xmm0", "movaps [{q} + 80], xmm1", "movaps [{q} + 96], xmm2", "movaps [{q} + 112], xmm3",
                "add {p}, 128", "add {q}, 128", "dec {n}", "jnz 2b",
                p = inout(reg) p => _, q = inout(reg) q => _, n = inout(reg) iters => _,
                out("xmm0") _, out("xmm1") _, out("xmm2") _, out("xmm3") _,
                options(nostack),
            ),
        }
    }
}

/// Bytes a pass of `op` over a footprint of `bytes` moves.
fn bytes_per_pass(op: Op, footprint: usize) -> usize {
    match op {
        Op::Read | Op::ReadSingle | Op::Write => footprint / CHUNK * CHUNK,
        Op::Copy => footprint / 2 / CHUNK * CHUNK * 2,
    }
}

/// Passes over `footprint` bytes that take about `target`, measured on this thread.
fn calibrate(op: Op, p: *mut u8, footprint: usize, target: Duration) -> u64 {
    let (src, dst, len) = split(op, p, footprint);
    let mut passes: u64 = 1;
    loop {
        let t0 = Instant::now();
        for _ in 0..passes {
            unsafe { pass(op, src, dst, len) };
        }
        let el = t0.elapsed();
        if el >= target / 4 {
            return ((passes as f64 * target.as_secs_f64() / el.as_secs_f64()).ceil() as u64).max(1);
        }
        passes *= 2;
    }
}

fn split(op: Op, p: *mut u8, footprint: usize) -> (*mut u8, *mut u8, usize) {
    match op {
        Op::Copy => {
            let half = footprint / 2 / CHUNK * CHUNK;
            (p, unsafe { p.add(half) }, half)
        }
        _ => (p, p, footprint / CHUNK * CHUNK),
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Config {
    pub op: Op,
    pub pages: Pages,
    /// One array shared by all threads instead of one each.
    pub shared: bool,
    /// Time per timed repeat.
    pub min_time: Duration,
    pub repeats: usize,
    /// Check every thread's clock around every repeat (ADR-0026): the allowed deviation from
    /// its reference, a fraction.
    pub clock_tolerance: Option<f64>,
}

/// GB/s for a footprint of `bytes` per thread (private) or in total (shared), with one worker
/// per entry of `placements`. Each repeat is the bytes all threads moved over the longest
/// thread's time; with a clock check, a repeat is dropped when any thread's probes were off,
/// and `ghz` is the mean over threads and kept repeats.
pub fn measure(bytes: usize, placements: &[Placement], cfg: Config) -> Result<Repeats, Unsupported> {
    let n = placements.len().max(1);
    let shared = if cfg.shared { Some(Arc::new(Buffer::new(bytes.max(CHUNK * n), cfg.pages)?)) } else { None };
    let barrier = Arc::new(Barrier::new(n));
    let mut handles = Vec::new();
    for (i, &pl) in placements.iter().enumerate() {
        let barrier = barrier.clone();
        let shared = shared.clone();
        handles.push(std::thread::spawn(move || -> Result<Vec<Sample>, Unsupported> {
            pl.apply()?;
            let own;
            let (base, footprint) = match &shared {
                Some(b) => (b.as_ptr(), b.len()),
                None => {
                    own = Buffer::new(bytes.max(2 * CHUNK), cfg.pages)?;
                    (own.as_ptr(), own.len())
                }
            };
            // Shared arrays: thread i starts i/n of the way in, so threads do not walk in lockstep.
            let start = if shared.is_some() { footprint / n * i / CHUNK * CHUNK } else { 0 };
            let (src, dst, len) = split(cfg.op, base, footprint);
            let check = cfg.clock_tolerance.map(|tol| clock::Check::calibrate(Duration::from_millis(100), tol));
            let passes = calibrate(cfg.op, base, footprint, cfg.min_time);
            let mut out = Vec::new();
            for _ in 0..cfg.repeats.max(1) {
                barrier.wait();
                let before = check.map(|_| clock::measure_ghz(clock::PROBE_ADDS));
                let t0 = Instant::now();
                for _ in 0..passes {
                    unsafe {
                        if start == 0 || cfg.op == Op::Copy {
                            pass(cfg.op, src, dst, len);
                        } else {
                            pass(cfg.op, src.add(start), dst, len - start);
                            pass(cfg.op, src, dst, start);
                        }
                    }
                }
                let secs = t0.elapsed().as_secs_f64();
                let after = check.map(|_| clock::measure_ghz(clock::PROBE_ADDS));
                let ok = match (check, before, after) {
                    (Some(c), Some(b), Some(a)) => {
                        (b / c.reference_ghz - 1.0).abs() <= c.tolerance && (a / c.reference_ghz - 1.0).abs() <= c.tolerance
                    }
                    _ => true,
                };
                let ghz = match (before, after) {
                    (Some(b), Some(a)) => Some((a + b) / 2.0),
                    _ => None,
                };
                out.push(Sample { bytes: passes * bytes_per_pass(cfg.op, footprint) as u64, secs, ok, ghz });
            }
            Ok(out)
        }));
    }
    let per_thread: Vec<Vec<Sample>> = handles
        .into_iter()
        .map(|h| h.join().map_err(|_| Unsupported("bandwidth worker panicked".into()))?)
        .collect::<Result<_, _>>()?;
    let reps = per_thread[0].len();
    let (mut all, mut kept, mut ghz, mut ghz_all) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for r in 0..reps {
        let total: u64 = per_thread.iter().map(|t| t[r].bytes).sum();
        let longest = per_thread.iter().map(|t| t[r].secs).fold(0.0, f64::max);
        let v = total as f64 / longest / 1e9;
        all.push(v);
        ghz_all.extend(per_thread.iter().filter_map(|t| t[r].ghz));
        if per_thread.iter().all(|t| t[r].ok) {
            kept.push(v);
            ghz.extend(per_thread.iter().filter_map(|t| t[r].ghz));
        }
    }
    let use_ = if kept.is_empty() { &all } else { &kept };
    Ok(Repeats {
        value: crate::median(use_),
        ghz: cfg.clock_tolerance.map(|_| clock::mean(if ghz.is_empty() { &ghz_all } else { &ghz })),
        spread: crate::spread(use_),
        kept: kept.len() as u32,
        dropped: (all.len() - kept.len()) as u32,
    })
}

struct Sample {
    bytes: u64,
    secs: f64,
    ok: bool,
    ghz: Option<f64>,
}
