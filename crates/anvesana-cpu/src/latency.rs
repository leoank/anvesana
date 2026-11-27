//! Memory latency by pointer chasing (Chips and Cheese's MemoryLatency method): the test region
//! holds one pointer per `stride` bytes, linked into a single random cycle by Sattolo's
//! algorithm so every element is visited once per lap and no stride prefetcher can follow it.
//! Each load depends on the previous one, so time per load is the latency of wherever the
//! region fits.
//!
//! A chain that repeats the same addresses every lap is learnt by the correlation prefetchers
//! of recent Arm cores: on curiosity (RUN-20261126-jd1z33) X925 and A725 both showed L2-like
//! latency out to 8-32 MiB. [`Pattern::Long`] defeats that the way Chips and Cheese's
//! `longpattern` test does, more thoroughly: every 8-byte slot of a line gets its own random
//! order, and the slots are joined into one cycle, so a line is visited `stride / 8` times per
//! cycle at a different address and in a different order each time.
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

/// How the chain visits the region.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Pattern {
    /// One random cycle over the lines, the same every lap.
    Simple,
    /// One cycle through every 8-byte slot of every line, a fresh random order per slot.
    Long,
}

impl std::str::FromStr for Pattern {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        match s {
            "simple" => Ok(Pattern::Simple),
            "long" => Ok(Pattern::Long),
            _ => Err(format!("unknown pattern {s:?} (simple, long)")),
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

    /// Links the first `bytes` of the buffer with `pattern`; returns the chain's start.
    pub fn link_pattern(&mut self, bytes: usize, seed: u64, pattern: Pattern) -> *const usize {
        match pattern {
            Pattern::Simple => self.link(bytes, seed),
            Pattern::Long => self.link_long(bytes, seed),
        }
    }

    /// [`Pattern::Long`]: slot k of every line, in its own random order, then slot k + 1.
    pub fn link_long(&mut self, bytes: usize, seed: u64) -> *const usize {
        let w = std::mem::size_of::<usize>();
        let n = (bytes / self.stride).max(2);
        let slots = self.stride / w;
        assert!(n * self.stride <= self.buf.len());
        let base = self.buf.as_ptr();
        let addr = |line: u32, slot: usize| unsafe { base.add(line as usize * self.stride + slot * w) };
        let mut rng = Rng::new(seed);
        let mut orders: Vec<Vec<u32>> = Vec::with_capacity(slots);
        for _ in 0..slots {
            let mut o: Vec<u32> = (0..n as u32).collect();
            for i in (1..n).rev() {
                let j = rng.below(i + 1); // Fisher-Yates: any order; the cycle is made by joining
                o.swap(i, j);
            }
            orders.push(o);
        }
        for k in 0..slots {
            let o = &orders[k];
            for i in 0..n {
                let (next_line, next_slot) = if i + 1 < n { (o[i + 1], k) } else { (orders[(k + 1) % slots][0], (k + 1) % slots) };
                unsafe { (addr(o[i], k) as *mut usize).write(addr(next_line, next_slot) as usize) };
            }
        }
        addr(orders[0][0], 0) as *const usize
    }

    /// The TLB pattern: one load in each of `n` pages of `page` bytes, the pages in one random
    /// cycle, each page at a random line of it. Random, not `i mod lines`: on huge pages that
    /// rule ties the set index to i mod lines, and every load falls into `lines` sets
    /// (RUN-20261127-chjsk5). Returns the chain's start.
    pub fn link_pages(&mut self, n: usize, page: usize, seed: u64) -> *const usize {
        let n = n.max(2);
        assert!(n * page <= self.buf.len() && page % self.stride == 0);
        let lines = page / self.stride;
        let mut rng = Rng::new(seed);
        let offset: Vec<usize> = (0..n).map(|_| rng.below(lines) * self.stride).collect();
        let base = self.buf.as_ptr();
        let addr = |i: u32| unsafe { base.add(i as usize * page + offset[i as usize]) };
        let mut order: Vec<u32> = (0..n as u32).collect();
        for i in (1..n).rev() {
            let j = rng.below(i); // Sattolo: one n-cycle
            order.swap(i, j);
        }
        for (i, &next) in order.iter().enumerate() {
            unsafe { (addr(i as u32) as *mut usize).write(addr(next) as usize) };
        }
        addr(0) as *const usize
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

/// Loads per timed pass: doubled from 4096 until one pass takes `min_time`. The chase goes on
/// from `p` and leaves it where it stopped.
pub fn loads_for(p: &mut *const usize, kernel: Kernel, min_time: Duration) -> u64 {
    let mut loads: u64 = 1 << 12;
    loop {
        let t0 = Instant::now();
        *p = chase(*p, loads, kernel);
        if t0.elapsed() >= min_time {
            return loads;
        }
        loads *= 2;
    }
}

/// Nanoseconds per load over one pass of `loads` loads, going on from `p` (and leaving it
/// where it stopped), so successive passes walk new parts of a chain larger than a pass.
pub fn time_pass(p: &mut *const usize, loads: u64, kernel: Kernel) -> f64 {
    let t0 = Instant::now();
    *p = chase(*p, loads, kernel);
    t0.elapsed().as_nanos() as f64 / (loads / 16 * 16) as f64
}

/// Nanoseconds per load: [`loads_for`] `min_time`, then the median of `repeats` passes.
pub fn ns_per_load(start: *const usize, kernel: Kernel, min_time: Duration, repeats: usize) -> f64 {
    let mut p = start;
    let loads = loads_for(&mut p, kernel, min_time);
    let samples: Vec<f64> = (0..repeats.max(1)).map(|_| time_pass(&mut p, loads, kernel)).collect();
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
    fn long_pattern_visits_every_slot_once() {
        let mut c = Chase::new(1 << 14, 64, Pages::Base).unwrap();
        let start = c.link_long(1 << 14, 9);
        let total = (1 << 14) / 8;
        let mut seen = std::collections::HashSet::new();
        let mut p = start;
        for _ in 0..total {
            assert!(seen.insert(p as usize), "slot visited twice");
            p = unsafe { *p } as *const usize;
        }
        assert_eq!(p, start);
    }

    #[test]
    fn page_pattern_visits_every_page_once() {
        let page = 4096;
        let mut c = Chase::new(64 * page, 64, Pages::Base).unwrap();
        let start = c.link_pages(64, page, 5);
        let base = c.buffer().as_ptr() as usize;
        let mut seen = std::collections::HashSet::new();
        let mut p = start;
        for _ in 0..64 {
            let off = p as usize - base;
            assert!(seen.insert(off / page), "page visited twice");
            assert_eq!(off % 64, 0, "not at a line start");
            p = unsafe { *p } as *const usize;
        }
        assert_eq!(p, start);
    }

    #[test]
    fn kernels_agree() {
        let mut c = Chase::new(1 << 14, 64, Pages::Base).unwrap();
        let s = c.link(1 << 14, 3);
        assert_eq!(chase(s, 4096, Kernel::Asm), chase(s, 4096, Kernel::Rust));
    }
}
