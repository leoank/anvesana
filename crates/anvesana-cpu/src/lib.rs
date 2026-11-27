//! CPU microarchitecture characterisation in the manner of Chips and Cheese
//! (chipsandcheese.com; their tools: github.com/clamchowder/Microbenchmarks, Apache-2.0) and
//! Henry Wong (blog.stuffedcow.net), reimplemented per ADR-0021.
//!
//! - [`clock`]: core clock from a chain of dependent adds, whole or in time slices, and the
//!   clock check every characterisation repeat runs under (ADR-0026).
//! - [`latency`]: memory latency by pointer chasing through a random cyclic permutation.
//! - [`bandwidth`]: read, write and copy bandwidth against size, 1 to N threads.
//! - [`branch`]: branch target buffer reach, with generated chains of taken branches.
//! - [`c2c`]: core-to-core latency by compare-and-swap ping-pong.
//! - [`irate`]: instruction latency and throughput.
//! - [`frontend`]: instruction bandwidth against code footprint.
//! - [`forwarding`]: store-to-load forwarding latency against store and load offsets.
//! - [`rob`]: the reorder-window test, with code generated at build time or at run time.
//! - [`characterise`]: the tests behind `anvesana characterise`, each returning an
//!   [`anvesana_core::Test`] for a record (ADR-0020).
//!
//! Every function measures on the calling thread; place it first with
//! [`anvesana_sys::placement`].

pub mod bandwidth;
pub mod branch;
pub mod c2c;
pub mod characterise;
pub mod clock;
pub mod forwarding;
pub mod frontend;
pub mod irate;
pub mod latency;
pub mod rob;

/// A small, fast, seedable generator (xorshift64*), so permutations are reproducible.
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.max(1))
    }
    pub fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    /// Uniform in `0..n` (n > 0), by multiply-shift.
    pub fn below(&mut self, n: usize) -> usize {
        ((self.next_u64() as u128 * n as u128) >> 64) as usize
    }
}

/// (max - min) / median of a non-empty slice: the repeat-to-repeat spread.
pub fn spread(v: &[f64]) -> f64 {
    let lo = v.iter().copied().fold(f64::MAX, f64::min);
    let hi = v.iter().copied().fold(f64::MIN, f64::max);
    let m = median(v);
    if m == 0.0 { 0.0 } else { (hi - lo) / m }
}

/// Median of a non-empty slice.
pub fn median(v: &[f64]) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    let n = s.len();
    if n % 2 == 1 { s[n / 2] } else { (s[n / 2 - 1] + s[n / 2]) / 2.0 }
}
