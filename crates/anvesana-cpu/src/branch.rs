//! Branch prediction tests, with code generated at run time (ADR-0024). aarch64 only for now.
//!
//! - Branch target buffer reach (Chips and Cheese's BTB test): a chain of N unconditional
//!   taken branches, each jumping to the next one `spacing` bytes on, run in a loop. While the
//!   targets fit in a BTB level, the core predicts each branch from there; past it, branches
//!   are found later (from a slower level or at decode), and the cycles per branch step up.
//! - Return stack depth: D nested calls, each function calling the next and returning. While D
//!   fits in the return-address stack every return is predicted; past it, returns mispredict.
//! - Direction prediction (Chips and Cheese's branch history test): B conditional branches per
//!   trip, each following its own random taken/not-taken pattern of length L, read from a
//!   table. While the predictor can learn all B x L outcomes, branches are cheap; past that,
//!   mispredictions push the cycles per branch up.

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

/// `fn(trips, row, end, start)` for the direction test: `row` walks the pattern table from
/// `start` to `end` (one row of `branches` bytes per trip) and wraps.
pub type PatternFn = unsafe extern "C" fn(u64, *const u8, *const u8, *const u8);

/// `ldrb wT, [xN, #off]`.
#[cfg(target_arch = "aarch64")]
pub const fn ldrb(t: u32, n: u32, off: u32) -> u32 {
    0x3940_0000 | (off << 10) | (n << 5) | t
}

/// `cbz wT` to `delta` instructions from this one.
#[cfg(target_arch = "aarch64")]
pub const fn cbz_w(t: u32, delta: i32) -> u32 {
    0x3400_0000 | (((delta as u32) & 0x7ffff) << 5) | t
}

/// `add xD, xN, #imm`, `cmp x1, x2` and `mov x1, x3`.
#[cfg(target_arch = "aarch64")]
pub const fn add_imm(d: u32, n: u32, imm: u32) -> u32 {
    0x9100_0000 | (imm << 10) | (n << 5) | d
}
#[cfg(target_arch = "aarch64")]
pub const CMP_X1_X2: u32 = 0xeb02_003f;
#[cfg(target_arch = "aarch64")]
pub const MOV_X1_X3: u32 = 0xaa03_03e1;

/// The direction test for `branches` branches (at most 4095): per branch `ldrb w9, [x1, #j];
/// cbz w9, +2; nop`, then the next row, wrapping at `end`, and the trip loop.
#[cfg(target_arch = "aarch64")]
pub fn pattern_code(branches: usize) -> Vec<u8> {
    use crate::rob::a64::{NOP, RET, subs_imm};
    assert!((1..4096).contains(&branches));
    let mut code: Vec<u32> = Vec::with_capacity(3 * branches + 9);
    for j in 0..branches {
        code.push(ldrb(9, 1, j as u32));
        code.push(cbz_w(9, 2));
        code.push(NOP);
    }
    code.push(add_imm(1, 1, branches as u32));
    code.push(CMP_X1_X2);
    code.push(crate::rob::a64::b_ne(2));
    code.push(MOV_X1_X3);
    code.push(subs_imm(0, 0, 1));
    code.push(b_eq(2));
    let here = code.len() as i32;
    code.push(b(-here));
    code.push(RET);
    code.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// The direction test, ready to call.
#[cfg(target_arch = "aarch64")]
pub fn emit_pattern(branches: usize) -> Result<(anvesana_sys::exec::ExecBuffer, PatternFn), anvesana_sys::Unsupported> {
    let buf = anvesana_sys::exec::ExecBuffer::new(&pattern_code(branches))?;
    let f = unsafe { std::mem::transmute::<*const u8, PatternFn>(buf.entry()) };
    Ok((buf, f))
}

/// A pattern table: `length` rows of `branches` bytes, each 0 or 1 at random.
pub fn pattern_table(branches: usize, length: usize, seed: u64) -> Vec<u8> {
    let mut rng = crate::Rng::new(seed);
    (0..branches * length).map(|_| (rng.next_u64() >> 63) as u8).collect()
}

/// Nanoseconds per conditional branch over one call of `trips` trips.
pub fn time_pattern(f: PatternFn, table: &[u8], branches: usize, trips: u64) -> f64 {
    let (start, end) = (table.as_ptr(), unsafe { table.as_ptr().add(table.len()) });
    let t0 = Instant::now();
    unsafe { f(trips, start, end, start) };
    t0.elapsed().as_nanos() as f64 / (trips * branches as u64) as f64
}

/// Trips per timed call of the direction test: doubled from 64 until one takes `min_time`.
pub fn pattern_trips_for(f: PatternFn, table: &[u8], branches: usize, min_time: Duration) -> u64 {
    let mut trips = 64;
    loop {
        let t0 = Instant::now();
        time_pattern(f, table, branches, trips);
        if t0.elapsed() >= min_time {
            return trips;
        }
        trips *= 2;
    }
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
            "bl 5f", "nop", "5:", "stp x29, x30, [sp, #-16]!", "ldp x29, x30, [sp], #16",
            "ldrb w9, [x1, #37]", "cbz w9, 6f", "nop", "6:", "add x1, x1, #300", "cmp x1, x2", "mov x1, x3", "ret"
        )
    }

    #[test]
    fn branch_encoding_matches_the_assembler() {
        let want: &[u32] = unsafe { std::slice::from_raw_parts(reference as *const u32, 19) };
        assert_eq!(want[0], b(4));
        assert_eq!(want[6], b(-2));
        assert_eq!(want[7], b_eq(2));
        assert_eq!(want[9], bl(2));
        assert_eq!(want[11], PUSH_FP_LR);
        assert_eq!(want[12], POP_FP_LR);
        assert_eq!(want[13], ldrb(9, 1, 37));
        assert_eq!(want[14], cbz_w(9, 2));
        assert_eq!(want[16], add_imm(1, 1, 300));
        assert_eq!(want[17], CMP_X1_X2);
        assert_eq!(want[18], MOV_X1_X3);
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
        for branches in [1, 7, 512] {
            let table = pattern_table(branches, 16, 3);
            let (_buf, f) = emit_pattern(branches).unwrap();
            time_pattern(f, &table, branches, 100);
        }
        // 2 MiB of code: past the reach of a conditional branch back to the start.
        let (_buf, f) = emit_btb(32768, 64).unwrap();
        unsafe { f(2) };
    }
}
