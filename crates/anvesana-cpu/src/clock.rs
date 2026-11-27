//! The core clock from a chain of dependent integer adds. Every core measured so far retires
//! one dependent add per cycle, so adds per second is the clock (Chips and Cheese's
//! CoreClockChecker method). EXP-20261126-j579d9 checks this against `cpuinfo_max_freq`.

use std::time::{Duration, Instant};

/// Dependent adds per block of [`add_blocks`].
pub const BLOCK: u64 = 1000;

/// Runs `blocks` x 1000 dependent adds; returns the final value so the work is kept.
#[inline(never)]
pub fn add_blocks(blocks: u64) -> u64 {
    let mut a: u64 = 0;
    if blocks == 0 {
        return a;
    }
    #[cfg(target_arch = "aarch64")]
    unsafe {
        core::arch::asm!(
            "2:",
            ".rept 1000",
            "add {a}, {a}, #1",
            ".endr",
            "subs {n}, {n}, #1",
            "b.ne 2b",
            a = inout(reg) a,
            n = inout(reg) blocks => _,
            options(nostack, nomem),
        );
    }
    #[cfg(target_arch = "x86_64")]
    unsafe {
        core::arch::asm!(
            "2:",
            ".rept 1000",
            "add {a}, 1",
            ".endr",
            "dec {n}",
            "jnz 2b",
            a = inout(reg) a,
            n = inout(reg) blocks => _,
            options(nostack, nomem),
        );
    }
    a
}

/// GHz over one run of `adds` dependent adds.
pub fn measure_ghz(adds: u64) -> f64 {
    let blocks = (adds / BLOCK).max(1);
    let t0 = Instant::now();
    std::hint::black_box(add_blocks(blocks));
    (blocks * BLOCK) as f64 / t0.elapsed().as_nanos() as f64
}

/// Keeps the core busy with adds for `d`, so the clock has ramped before a measurement.
pub fn warm_up(d: Duration) {
    let t0 = Instant::now();
    while t0.elapsed() < d {
        std::hint::black_box(add_blocks(1000));
    }
}

/// The clock in consecutive slices of about `slice`, for `total`: (start offset s, GHz).
/// Each slice runs whole chunks of 100 blocks (about 25 us at 4 GHz) until it is long enough.
pub fn slices(slice: Duration, total: Duration) -> Vec<(f64, f64)> {
    let start = Instant::now();
    let mut out = Vec::new();
    while start.elapsed() < total {
        let t0 = Instant::now();
        let mut blocks = 0u64;
        while t0.elapsed() < slice {
            std::hint::black_box(add_blocks(100));
            blocks += 100;
        }
        let ns = t0.elapsed().as_nanos() as f64;
        out.push(((t0 - start).as_secs_f64(), (blocks * BLOCK) as f64 / ns));
    }
    out
}

/// Adds in one clock probe: about 0.5 ms at 4 GHz, short next to a 20 ms timed repeat.
pub const PROBE_ADDS: u64 = 2_000_000;

/// The clock check of ADR-0026: a reference clock taken on this thread after a warm-up, and
/// a probe before and after every timed repeat. A repeat whose probes are off the reference by
/// more than `tolerance` (a fraction) ran at another clock, or on another core type, and is
/// dropped.
#[derive(Debug, Clone, Copy)]
pub struct Check {
    pub reference_ghz: f64,
    pub tolerance: f64,
}

impl Check {
    /// Warms up for `warm`, then takes the median of 7 probes as the reference.
    pub fn calibrate(warm: Duration, tolerance: f64) -> Check {
        warm_up(warm);
        let p: Vec<f64> = (0..7).map(|_| measure_ghz(PROBE_ADDS)).collect();
        Check { reference_ghz: crate::median(&p), tolerance }
    }

    fn holds(&self, ghz: f64) -> bool {
        (ghz / self.reference_ghz - 1.0).abs() <= self.tolerance
    }
}

/// What [`repeat`] kept of a measurement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Repeats {
    /// Median of the kept repeats; of all of them when none was kept.
    pub value: f64,
    /// Mean of the probes around the kept repeats, or around all of them when none was kept
    /// (`None` without a check).
    pub ghz: Option<f64>,
    /// (max - min) / median of the kept repeats.
    pub spread: f64,
    pub kept: u32,
    pub dropped: u32,
}

impl Repeats {
    /// More than half the repeats off-clock: the result does not describe the intended core
    /// at its clock (ADR-0025).
    pub fn degraded(&self) -> bool {
        self.dropped > self.kept
    }

    pub fn point(&self, x: f64) -> anvesana_core::Point {
        anvesana_core::Point {
            ghz: self.ghz,
            spread: Some(self.spread),
            kept: Some(self.kept),
            dropped: Some(self.dropped),
            ..anvesana_core::Point::new(x, self.value)
        }
    }
}

pub(crate) fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

/// Runs `f` `n` times, each between two clock probes when `check` is given, and keeps the
/// repeats whose probes both hold.
pub fn repeat(check: Option<&Check>, n: usize, mut f: impl FnMut() -> f64) -> Repeats {
    let mut kept = Vec::new();
    let mut all = Vec::new();
    let (mut ghz, mut ghz_all) = (Vec::new(), Vec::new());
    for _ in 0..n.max(1) {
        let before = check.map(|_| measure_ghz(PROBE_ADDS));
        let v = f();
        let after = check.map(|_| measure_ghz(PROBE_ADDS));
        all.push(v);
        match (check, before, after) {
            (Some(c), Some(b), Some(a)) => {
                ghz_all.push((a + b) / 2.0);
                if c.holds(b) && c.holds(a) {
                    kept.push(v);
                    ghz.push((a + b) / 2.0);
                }
            }
            _ => kept.push(v),
        }
    }
    let use_ = if kept.is_empty() { &all } else { &kept };
    Repeats {
        value: crate::median(use_),
        ghz: check.map(|_| mean(if ghz.is_empty() { &ghz_all } else { &ghz })),
        spread: crate::spread(use_),
        kept: kept.len() as u32,
        dropped: (all.len() - kept.len()) as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeat_drops_nothing_without_a_check() {
        let mut i = 0.0;
        let r = repeat(None, 3, || {
            i += 1.0;
            i
        });
        assert_eq!((r.value, r.kept, r.dropped, r.ghz), (2.0, 3, 0, None));
        assert!((r.spread - 1.0).abs() < 1e-12);
    }

    #[test]
    fn repeat_drops_off_clock_repeats() {
        // A reference far from any real clock: every repeat is dropped, the value still reported.
        let c = Check { reference_ghz: 1000.0, tolerance: 0.02 };
        let r = repeat(Some(&c), 2, || 1.0);
        assert_eq!((r.kept, r.dropped), (0, 2));
        assert!(r.degraded());
    }
}
