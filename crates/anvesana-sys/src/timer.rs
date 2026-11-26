//! Time sources. Measurements time with [`std::time::Instant`] (`clock_gettime(CLOCK_MONOTONIC)`
//! on Linux, `mach_absolute_time` on macOS) over regions long enough that its cost does not
//! matter; [`counter`] reads the architectural counter directly for short regions.

/// The architectural counter: `cntvct_el0` on aarch64 (after an `isb`, so earlier
/// instructions have completed), `rdtsc` on x86_64 (after `lfence`).
#[inline(always)]
pub fn counter() -> u64 {
    #[cfg(target_arch = "aarch64")]
    unsafe {
        let v: u64;
        core::arch::asm!("isb", "mrs {v}, cntvct_el0", v = out(reg) v, options(nostack, nomem));
        v
    }
    #[cfg(target_arch = "x86_64")]
    unsafe {
        core::arch::x86_64::_mm_lfence();
        core::arch::x86_64::_rdtsc()
    }
}

/// Ticks per second of [`counter`]: `cntfrq_el0` on aarch64. On x86_64 the TSC rate is
/// measured against [`std::time::Instant`] over 100 ms.
pub fn counter_hz() -> f64 {
    #[cfg(target_arch = "aarch64")]
    unsafe {
        let v: u64;
        core::arch::asm!("mrs {v}, cntfrq_el0", v = out(reg) v, options(nostack, nomem));
        v as f64
    }
    #[cfg(target_arch = "x86_64")]
    {
        let (t0, c0) = (std::time::Instant::now(), counter());
        std::thread::sleep(std::time::Duration::from_millis(100));
        (counter() - c0) as f64 / t0.elapsed().as_secs_f64()
    }
}

/// Cost and granularity of a time source, from back-to-back reads.
#[derive(Debug, Clone, serde::Serialize)]
pub struct TimerCost {
    pub name: &'static str,
    /// Mean time per read, ns.
    pub per_read_ns: f64,
    /// Smallest non-zero difference between consecutive reads, ns.
    pub granularity_ns: f64,
}

/// Reads each time source `reads` times back to back.
pub fn timer_costs(reads: usize) -> Vec<TimerCost> {
    let mut out = Vec::new();
    let t0 = std::time::Instant::now();
    let mut prev = std::time::Instant::now();
    let mut gran = f64::MAX;
    for _ in 0..reads {
        let now = std::time::Instant::now();
        let d = (now - prev).as_nanos() as f64;
        if d > 0.0 && d < gran {
            gran = d;
        }
        prev = now;
    }
    out.push(TimerCost {
        name: "Instant",
        per_read_ns: t0.elapsed().as_nanos() as f64 / reads as f64,
        granularity_ns: gran,
    });
    let hz = counter_hz();
    let t0 = std::time::Instant::now();
    let mut prev = counter();
    let mut gran = u64::MAX;
    for _ in 0..reads {
        let now = counter();
        let d = now - prev;
        if d > 0 && d < gran {
            gran = d;
        }
        prev = now;
    }
    out.push(TimerCost {
        name: "counter",
        per_read_ns: t0.elapsed().as_nanos() as f64 / reads as f64,
        granularity_ns: gran as f64 * 1e9 / hz,
    });
    out
}
