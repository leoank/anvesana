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
