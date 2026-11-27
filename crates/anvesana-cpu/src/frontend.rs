//! Instruction bandwidth against code footprint (Chips and Cheese's instruction fetch test): a
//! generated block of `bytes` of straight-line instructions run in a loop. Bytes of
//! instructions per cycle against the footprint shows where fetch is fed from: the op cache,
//! L1i, L2, and beyond. Two fillers: NOPs, and independent integer adds (which a front end
//! cannot drop at decode). aarch64 only for now.

use std::time::{Duration, Instant};

/// The instruction repeated through the block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Fill {
    Nop,
    /// `add xD, x3, #1` with D rotating over x4-x15: independent, never waiting on each other.
    Add,
}

/// `fn(trips)`.
pub type BlockFn = unsafe extern "C" fn(u64);

/// A block of `bytes / 4` instructions, then the loop.
#[cfg(target_arch = "aarch64")]
pub fn block_code(fill: Fill, bytes: usize) -> Vec<u8> {
    use crate::branch::{b, b_eq};
    use crate::rob::a64::{NOP, RET, add_imm, subs_imm};
    let n = (bytes / 4).max(1);
    let mut code: Vec<u32> = Vec::with_capacity(n + 4);
    for i in 0..n {
        code.push(match fill {
            Fill::Nop => NOP,
            Fill::Add => add_imm(4 + (i % 12) as u32, 3, 1),
        });
    }
    code.push(subs_imm(0, 0, 1));
    code.push(b_eq(2));
    let here = code.len() as i32;
    code.push(b(-here));
    code.push(RET);
    code.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// The block, ready to call.
#[cfg(target_arch = "aarch64")]
pub fn emit(fill: Fill, bytes: usize) -> Result<(anvesana_sys::exec::ExecBuffer, BlockFn), anvesana_sys::Unsupported> {
    let buf = anvesana_sys::exec::ExecBuffer::new(&block_code(fill, bytes))?;
    let f = unsafe { std::mem::transmute::<*const u8, BlockFn>(buf.entry()) };
    Ok((buf, f))
}

/// Trips per timed call: doubled from 1 until one call takes `min_time`.
pub fn trips_for(f: BlockFn, min_time: Duration) -> u64 {
    let mut trips = 1;
    loop {
        let t0 = Instant::now();
        unsafe { f(trips) };
        if t0.elapsed() >= min_time {
            return trips;
        }
        trips *= 2;
    }
}

/// Nanoseconds per block byte over one call.
pub fn time_byte(f: BlockFn, bytes: usize, trips: u64) -> f64 {
    let t0 = Instant::now();
    unsafe { f(trips) };
    t0.elapsed().as_nanos() as f64 / (trips * (bytes / 4).max(1) as u64 * 4) as f64
}

#[cfg(all(test, target_arch = "aarch64"))]
mod tests {
    use super::*;

    #[test]
    fn blocks_run() {
        for fill in [Fill::Nop, Fill::Add] {
            for bytes in [4, 4096, 4 << 20] {
                let (_buf, f) = emit(fill, bytes).unwrap();
                unsafe { f(3) };
            }
        }
    }
}
