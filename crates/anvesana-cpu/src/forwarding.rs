//! Store-to-load forwarding (Chips and Cheese's store forwarding matrix): a chain of a store at
//! byte offset `s` and a load from offset `l` of a 64-byte aligned line, where each store writes
//! the value the previous load returned. When the load reads what the store wrote, the chain
//! runs at the forwarding latency; when the load only partly overlaps the store and the core
//! cannot forward, it waits for the store to complete; when they do not overlap, the load
//! does not depend on the store and the chain runs at throughput.

use std::time::Instant;

/// Store and load widths.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Widths {
    /// 8-byte store, 8-byte load.
    Store8Load8,
    /// 8-byte store, 4-byte load: loads inside the store can forward a part of it.
    Store8Load4,
}

/// Store/load pairs per loop trip.
pub const UNROLL: u64 = 16;

/// Runs `trips` x [`UNROLL`] store/load pairs at offsets `s` and `l` of the line at `line`.
#[inline(never)]
pub fn run(w: Widths, line: *mut u8, s: usize, l: usize, trips: u64) {
    if trips == 0 {
        return;
    }
    let mut v: u64 = 1;
    #[cfg(target_arch = "aarch64")]
    unsafe {
        match w {
            Widths::Store8Load8 => core::arch::asm!(
                "2:",
                ".rept 16",
                "str {v}, [{b}, {s}]",
                "ldr {v}, [{b}, {l}]",
                ".endr",
                "subs {n}, {n}, #1",
                "b.ne 2b",
                v = inout(reg) v, b = in(reg) line, s = in(reg) s, l = in(reg) l,
                n = inout(reg) trips => _,
                options(nostack),
            ),
            Widths::Store8Load4 => core::arch::asm!(
                "2:",
                ".rept 16",
                "str {v}, [{b}, {s}]",
                "ldr {v:w}, [{b}, {l}]",
                ".endr",
                "subs {n}, {n}, #1",
                "b.ne 2b",
                v = inout(reg) v, b = in(reg) line, s = in(reg) s, l = in(reg) l,
                n = inout(reg) trips => _,
                options(nostack),
            ),
        }
    }
    #[cfg(target_arch = "x86_64")]
    unsafe {
        match w {
            Widths::Store8Load8 => core::arch::asm!(
                "2:",
                ".rept 16",
                "mov [{b} + {s}], {v}",
                "mov {v}, [{b} + {l}]",
                ".endr",
                "dec {n}",
                "jnz 2b",
                v = inout(reg) v, b = in(reg) line, s = in(reg) s, l = in(reg) l,
                n = inout(reg) trips => _,
                options(nostack),
            ),
            Widths::Store8Load4 => core::arch::asm!(
                "2:",
                ".rept 16",
                "mov [{b} + {s}], {v}",
                "mov {v:e}, [{b} + {l}]",
                ".endr",
                "dec {n}",
                "jnz 2b",
                v = inout(reg) v, b = in(reg) line, s = in(reg) s, l = in(reg) l,
                n = inout(reg) trips => _,
                options(nostack),
            ),
        }
    }
    std::hint::black_box(v);
}

/// Trips per timed call: doubled from 1024 until one call takes `min_time`.
pub fn trips_for(w: Widths, line: *mut u8, s: usize, l: usize, min_time: std::time::Duration) -> u64 {
    let mut trips = 1024;
    loop {
        let t0 = Instant::now();
        run(w, line, s, l, trips);
        if t0.elapsed() >= min_time {
            return trips;
        }
        trips *= 2;
    }
}

/// Nanoseconds per store/load pair over one call.
pub fn time_pair(w: Widths, line: *mut u8, s: usize, l: usize, trips: u64) -> f64 {
    let t0 = Instant::now();
    run(w, line, s, l, trips);
    t0.elapsed().as_nanos() as f64 / (trips * UNROLL) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[repr(align(64))]
    struct Line([u8; 128]);

    #[test]
    fn exact_match_carries_the_value() {
        let mut line = Line([0; 128]);
        run(Widths::Store8Load8, line.0.as_mut_ptr(), 8, 8, 4);
        assert_eq!(u64::from_le_bytes(line.0[8..16].try_into().unwrap()), 1);
        run(Widths::Store8Load4, line.0.as_mut_ptr(), 16, 16, 4);
        assert_eq!(u64::from_le_bytes(line.0[16..24].try_into().unwrap()), 1);
    }
}
