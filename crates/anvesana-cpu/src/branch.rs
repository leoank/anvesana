//! Branch prediction tests, with code generated at run time (ADR-0024). aarch64 only for now.
//!
//! - Branch target buffer reach (Chips and Cheese's BTB test): a chain of N unconditional
//!   taken branches, each jumping to the next one `spacing` bytes on, run in a loop. While the
//!   targets fit in a BTB level, the core predicts each branch from there; past it, branches
//!   are found later (from a slower level or at decode), and the cycles per branch step up.
//! - Return stack depth: D nested calls, each function calling the next and returning. While D
//!   fits in the return-address stack every return is predicted; past it, returns mispredict.

use std::time::{Duration, Instant};

/// `fn(trips)`: runs the chain `trips` times.
pub type BranchFn = unsafe extern "C" fn(u64);

/// The chain of `n` taken branches at `spacing` bytes (a multiple of 4), then the loop.
#[cfg(target_arch = "aarch64")]
pub fn btb_code(n: usize, spacing: usize) -> Vec<u8> {
    use crate::rob::a64::{NOP, RET, subs_imm};
    assert!(spacing >= 4 && spacing % 4 == 0 && n >= 1);
    let step = (spacing / 4) as i32;
    let mut code: Vec<u32> = Vec::with_capacity(n * spacing / 4 + 3);
    for _ in 0..n {
        code.push(b(step));
        code.extend(std::iter::repeat_n(NOP, step as usize - 1));
    }
    // `b.ne` reaches only 1 MiB and the largest chains are 2 MiB: leave with a short `b.eq`
    // over a plain `b` back (128 MiB).
    code.push(subs_imm(0, 0, 1));
    code.push(b_eq(2));
    let here = code.len() as i32;
    code.push(b(-here));
    code.push(RET);
    code.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// `bl` to `delta` instructions from this one.
#[cfg(target_arch = "aarch64")]
pub const fn bl(delta: i32) -> u32 {
    0x9400_0000 | ((delta as u32) & 0x3ff_ffff)
}

/// `stp x29, x30, [sp, #-16]!` and `ldp x29, x30, [sp], #16`.
#[cfg(target_arch = "aarch64")]
pub const PUSH_FP_LR: u32 = 0xa9bf_7bfd;
#[cfg(target_arch = "aarch64")]
pub const POP_FP_LR: u32 = 0xa8c1_7bfd;

/// `fn(trips)` for `depth` nested calls: the entry saves its link register, then each trip
/// calls f1, which calls f2, ... down to f_depth, which returns at once.
#[cfg(target_arch = "aarch64")]
pub fn ras_code(depth: usize) -> Vec<u8> {
    use crate::rob::a64::{RET, subs_imm};
    assert!(depth >= 1);
    // Entry: push; loop: bl f1; subs; b.eq out; b loop; out: pop; ret. Then f1..f_depth.
    let mut code: Vec<u32> = vec![PUSH_FP_LR];
    let top = code.len() as i32;
    let entry_len = 7;
    code.push(bl(entry_len - top)); // f1 starts right after the entry
    code.push(subs_imm(0, 0, 1));
    code.push(b_eq(2));
    let here = code.len() as i32;
    code.push(b(top - here));
    code.push(POP_FP_LR);
    code.push(RET);
    assert_eq!(code.len() as i32, entry_len);
    // f_i (i < depth): push; bl f_{i+1} (4 instructions on); pop; ret.
    for _ in 1..depth {
        code.push(PUSH_FP_LR);
        code.push(bl(3));
        code.push(POP_FP_LR);
        code.push(RET);
    }
    code.push(RET); // f_depth
    code.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// The nested-call test, ready to call.
#[cfg(target_arch = "aarch64")]
pub fn emit_ras(depth: usize) -> Result<(anvesana_sys::exec::ExecBuffer, BranchFn), anvesana_sys::Unsupported> {
    let buf = anvesana_sys::exec::ExecBuffer::new(&ras_code(depth))?;
    let f = unsafe { std::mem::transmute::<*const u8, BranchFn>(buf.entry()) };
    Ok((buf, f))
}

/// `b.eq` to `delta` instructions from this one.
#[cfg(target_arch = "aarch64")]
pub const fn b_eq(delta: i32) -> u32 {
    0x5400_0000 | (((delta as u32) & 0x7ffff) << 5)
}

/// `b` to `delta` instructions from this one.
#[cfg(target_arch = "aarch64")]
pub const fn b(delta: i32) -> u32 {
    0x1400_0000 | ((delta as u32) & 0x3ff_ffff)
}

/// The chain, ready to call; the buffer must outlive the calls and should not be freed while
/// other chains are measured (reused code addresses skew predictor state, RUN-20261127-2hsyz6).
#[cfg(target_arch = "aarch64")]
pub fn emit_btb(n: usize, spacing: usize) -> Result<(anvesana_sys::exec::ExecBuffer, BranchFn), anvesana_sys::Unsupported> {
    let buf = anvesana_sys::exec::ExecBuffer::new(&btb_code(n, spacing))?;
    let f = unsafe { std::mem::transmute::<*const u8, BranchFn>(buf.entry()) };
    Ok((buf, f))
}

/// Trips per timed call: doubled from 16 until one call takes `min_time`.
pub fn trips_for(f: BranchFn, min_time: Duration) -> u64 {
    let mut trips = 16;
    loop {
        let t0 = Instant::now();
        unsafe { f(trips) };
        if t0.elapsed() >= min_time {
            return trips;
        }
        trips *= 2;
    }
}

/// Nanoseconds per taken branch over one call (the loop's own branch counted as one more).
pub fn time_branch(f: BranchFn, n: usize, trips: u64) -> f64 {
    let t0 = Instant::now();
    unsafe { f(trips) };
    t0.elapsed().as_nanos() as f64 / (trips * (n as u64 + 1)) as f64
}

#[cfg(all(test, target_arch = "aarch64"))]
mod tests {
    use super::*;

    #[unsafe(naked)]
    unsafe extern "C" fn reference() {
        core::arch::naked_asm!(
            "b 3f", "nop", "nop", "nop", "3:", "nop", "nop", "b 3b", "b.eq 4f", "nop", "4:",
            "bl 5f", "nop", "5:", "stp x29, x30, [sp, #-16]!", "ldp x29, x30, [sp], #16", "ret"
        )
    }

    #[test]
    fn branch_encoding_matches_the_assembler() {
        let want: &[u32] = unsafe { std::slice::from_raw_parts(reference as *const u32, 13) };
        assert_eq!(want[0], b(4));
        assert_eq!(want[6], b(-2));
        assert_eq!(want[7], b_eq(2));
        assert_eq!(want[9], bl(2));
        assert_eq!(want[11], PUSH_FP_LR);
        assert_eq!(want[12], POP_FP_LR);
    }

    #[test]
    fn chain_runs() {
        for spacing in [4, 8, 64] {
            let (_buf, f) = emit_btb(100, spacing).unwrap();
            unsafe { f(10) };
        }
        for depth in [1, 2, 64, 300] {
            let (_buf, f) = emit_ras(depth).unwrap();
            unsafe { f(10) };
        }
        // 2 MiB of code: past the reach of a conditional branch back to the start.
        let (_buf, f) = emit_btb(32768, 64).unwrap();
        unsafe { f(2) };
    }
}
