//! Memory latency by pointer chasing (Chips and Cheese's MemoryLatency method): the test region
//! holds one pointer per `stride` bytes, linked into a single random cycle by Sattolo's
//! algorithm so every element is visited once per lap and no stride prefetcher can follow it.
//! Each load depends on the previous one, so time per load is the latency of wherever the
//! region fits.
//!
//! Two kernels: hand-written assembly (one `ldr x, [x]` per load) and plain Rust over
//! `read_volatile`; EXP-20261126-j579v6 compares them.

use crate::Rng;
use anvesana_sys::mem::{Buffer, Pages};
use anvesana_sys::Unsupported;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kernel {
    Asm,
    Rust,
}

impl std::str::FromStr for Kernel {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        match s {
            "asm" => Ok(Kernel::Asm),
            "rust" => Ok(Kernel::Rust),
            _ => Err(format!("unknown kernel {s:?} (asm, rust)")),
        }
    }
}

/// A buffer large enough for the biggest test region; chains are rebuilt inside it per size.
pub struct Chase {
    buf: Buffer,
    stride: usize,
}

impl Chase {
    pub fn new(max_bytes: usize, stride: usize, pages: Pages) -> Result<Chase, Unsupported> {
        assert!(stride >= std::mem::size_of::<usize>() && stride.is_power_of_two());
        Ok(Chase { buf: Buffer::new(max_bytes, pages)?, stride })
    }

    pub fn buffer(&self) -> &Buffer {
        &self.buf
    }

    /// Links the first `bytes` of the buffer into one random cycle; returns its start.
    pub fn link(&mut self, bytes: usize, seed: u64) -> *const usize {
        let n = (bytes / self.stride).max(2);
        assert!(n * self.stride <= self.buf.len());
        // Sattolo: a uniformly random permutation that is a single n-cycle.
        let mut order: Vec<u32> = (0..n as u32).collect();
        let mut rng = Rng::new(seed);
        for i in (1..n).rev() {
            let j = rng.below(i);
            order.swap(i, j);
        }
        let base = self.buf.as_ptr();
        for (i, &next) in order.iter().enumerate() {
            unsafe {
                let slot = base.add(i * self.stride) as *mut usize;
                slot.write(base.add(next as usize * self.stride) as usize);
            }
        }
        base as *const usize
    }
}

/// Follows the chain for `loads` loads (a multiple of 16); returns where it stopped.
#[inline(never)]
pub fn chase(start: *const usize, loads: u64, kernel: Kernel) -> *const usize {
    let mut p = start;
    let blocks = (loads / 16).max(1);
    match kernel {
        Kernel::Asm => unsafe {
            #[cfg(target_arch = "aarch64")]
            core::arch::asm!(
                "2:",
                ".rept 16",
                "ldr {p}, [{p}]",
                ".endr",
                "subs {n}, {n}, #1",
                "b.ne 2b",
                p = inout(reg) p,
                n = inout(reg) blocks => _,
                options(nostack, readonly),
            );
            #[cfg(target_arch = "x86_64")]
            core::arch::asm!(
                "2:",
                ".rept 16",
                "mov {p}, [{p}]",
                ".endr",
                "dec {n}",
                "jnz 2b",
                p = inout(reg) p,
                n = inout(reg) blocks => _,
                options(nostack, readonly),
            );
        },
        Kernel::Rust => {
            for _ in 0..blocks {
                for _ in 0..16 {
                    p = unsafe { std::ptr::read_volatile(p) } as *const usize;
                }
            }
        }
    }
    p
}

/// Nanoseconds per load: the load count doubles until one pass takes `min_time`, then
/// `repeats` passes are timed and the median kept.
pub fn ns_per_load(start: *const usize, kernel: Kernel, min_time: Duration, repeats: usize) -> f64 {
    let mut loads: u64 = 1 << 12;
    let mut p = start;
    loop {
        let t0 = Instant::now();
        p = chase(p, loads, kernel);
        if t0.elapsed() >= min_time {
            break;
        }
        loads *= 2;
    }
    let mut samples = Vec::with_capacity(repeats);
    for _ in 0..repeats.max(1) {
        let t0 = Instant::now();
        p = chase(p, loads, kernel);
        samples.push(t0.elapsed().as_nanos() as f64 / (loads / 16 * 16) as f64);
    }
    std::hint::black_box(p);
    crate::median(&samples)
}

/// Test sizes from `min` to `max` bytes, `per_octave` per doubling, rounded to `align`.
pub fn sizes(min: usize, max: usize, per_octave: usize, align: usize) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    let mut k = 0usize;
    loop {
        let s = (min as f64 * 2f64.powf(k as f64 / per_octave as f64)) as usize;
        let s = s / align * align;
        if s > max {
            break;
        }
        if out.last() != Some(&s) {
            out.push(s);
        }
        k += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain_is_one_cycle() {
        let mut c = Chase::new(1 << 16, 64, Pages::Base).unwrap();
        let start = c.link(1 << 16, 7);
        let n = (1 << 16) / 64;
        let mut p = start;
        for i in 1..=n {
            p = unsafe { *p } as *const usize;
            if p == start {
                assert_eq!(i, n, "cycle shorter than the region");
                return;
            }
        }
        panic!("did not return to start");
    }

    #[test]
    fn kernels_agree() {
        let mut c = Chase::new(1 << 14, 64, Pages::Base).unwrap();
        let s = c.link(1 << 14, 3);
        assert_eq!(chase(s, 4096, Kernel::Asm), chase(s, 4096, Kernel::Rust));
    }
}
