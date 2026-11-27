//! Core-to-core latency (Chips and Cheese's CoherencyLatency method): two threads take turns
//! incrementing one shared value with compare-and-swap. Each turn moves the cache line from one
//! core to the other, so half the round trip is the one-way transfer time.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Barrier};
use std::time::Instant;

use crate::bandwidth::Placement;
use anvesana_sys::Unsupported;

/// The value on a line of its own, `offset` bytes into a 256-byte aligned block.
#[repr(C, align(256))]
struct Line([u8; 256]);

/// One-way nanoseconds between two placements: the median of `repeats` runs of
/// `round_trips`, and the spread across them. Both threads first run the add chain for
/// `warm_up`, so a pair of cores that were idle has its clocks up (they take 7-13 ms to ramp
/// on curiosity, RUN-20261126-jd1xjn) before the first timed run. With `pause`, a waiting
/// thread runs `std::hint::spin_loop` between failed attempts; without, it retries at once, as
/// Chips and Cheese's tool does, and every failed attempt also pulls the line to the waiter.
pub fn one_way_ns(a: Placement, b: Placement, round_trips: u64, repeats: usize, offset: usize, warm_up: std::time::Duration, pause: bool) -> Result<(f64, f64), Unsupported> {
    assert!(offset % 8 == 0 && offset < 256);
    let line = Arc::new(Line([0; 256]));
    let barrier = Arc::new(Barrier::new(2));
    let spawn = |pl: Placement, first: bool| {
        let line = line.clone();
        let barrier = barrier.clone();
        std::thread::spawn(move || -> Result<Vec<f64>, Unsupported> {
            pl.apply()?;
            crate::clock::warm_up(warm_up);
            let v = unsafe { &*(line.0.as_ptr().add(offset) as *const AtomicU64) };
            let mut times = Vec::new();
            for _ in 0..repeats.max(1) {
                barrier.wait();
                if first {
                    v.store(0, Ordering::SeqCst);
                }
                barrier.wait();
                let t0 = Instant::now();
                // Thread `first` moves even values to odd, the other odd to even.
                let mut want = if first { 0 } else { 1 };
                for _ in 0..round_trips {
                    while v
                        .compare_exchange(want, want + 1, Ordering::AcqRel, Ordering::Relaxed)
                        .is_err()
                    {
                        if pause {
                            std::hint::spin_loop();
                        }
                    }
                    want += 2;
                }
                times.push(t0.elapsed().as_nanos() as f64 / (2 * round_trips) as f64);
            }
            Ok(times)
        })
    };
    let ha = spawn(a, true);
    let hb = spawn(b, false);
    let ta = ha.join().map_err(|_| Unsupported("c2c thread panicked".into()))??;
    let _ = hb.join().map_err(|_| Unsupported("c2c thread panicked".into()))??;
    Ok((crate::median(&ta), crate::spread(&ta)))
}
