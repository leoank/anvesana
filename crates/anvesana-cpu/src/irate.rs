//! Instruction latency and throughput (Chips and Cheese's instruction rate tests): a generated
//! loop of one instruction, either as one dependent chain (each instance reads the previous
//! one's result: cycles per instruction is the latency) or rotated over many registers (no
//! instance waits on a recent one: instructions per cycle is the throughput). aarch64 only.

use std::time::{Duration, Instant};

/// An instruction under test, written `op Rd, Rd, ...` so its destination is also a source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Insn {
    /// `add xD, xD, #1`
    Add,
    /// `mul xD, xD, x3` (x3 = 1)
    Mul,
    /// `fadd dD, dD, d30` (d30 = 1.0)
    Fadd,
    /// `fmul dD, dD, d31` (d31 = 1.0)
    Fmul,
    /// `fmadd dD, d30, d31, dD`
    Fmadd,
    /// `add vD.4s, vD.4s, v30.4s`
    VecAdd,
    /// `fadd vD.4s, vD.4s, v30.4s`
    VecFadd,
    /// `fmla vD.4s, v30.4s, v31.4s`
    VecFmla,
}

impl Insn {
    pub const ALL: [Insn; 8] = [Insn::Add, Insn::Mul, Insn::Fadd, Insn::Fmul, Insn::Fmadd, Insn::VecAdd, Insn::VecFadd, Insn::VecFmla];

    pub fn name(self) -> &'static str {
        match self {
            Insn::Add => "add",
            Insn::Mul => "mul",
            Insn::Fadd => "fadd",
            Insn::Fmul => "fmul",
            Insn::Fmadd => "fmadd",
            Insn::VecAdd => "add .4s",
            Insn::VecFadd => "fadd .4s",
            Insn::VecFmla => "fmla .4s",
        }
    }

    fn int(self) -> bool {
        matches!(self, Insn::Add | Insn::Mul)
    }

    /// The encoding with destination (and same-register source) `d`.
    #[cfg(target_arch = "aarch64")]
    pub fn encode(self, d: u32) -> u32 {
        match self {
            Insn::Add => 0x9100_0400 | (d << 5) | d,
            Insn::Mul => 0x9b03_7c00 | (d << 5) | d,
            Insn::Fadd => 0x1e60_2800 | (30 << 16) | (d << 5) | d,
            Insn::Fmul => 0x1e60_0800 | (31 << 16) | (d << 5) | d,
            Insn::Fmadd => 0x1f40_0000 | (31 << 16) | (d << 10) | (30 << 5) | d,
            Insn::VecAdd => 0x4ea0_8400 | (30 << 16) | (d << 5) | d,
            Insn::VecFadd => 0x4e20_d400 | (30 << 16) | (d << 5) | d,
            Insn::VecFmla => 0x4e20_cc00 | (31 << 16) | (30 << 5) | d,
        }
    }

    /// Registers to rotate over for throughput: x4-x15, or v0-v7 and v16-v29 (v8-v15 are
    /// callee-saved; v30 and v31 hold the sources). Throughput can show at most
    /// `regs().len() / latency` per cycle: 12 integer chains, 22 vector chains.
    pub fn regs(self) -> Vec<u32> {
        if self.int() { (4..16).collect() } else { (0..8).chain(16..30).collect() }
    }
}

/// Instructions per loop trip.
pub const BODY: usize = 96;

/// `fn(trips)`.
pub type RateFn = unsafe extern "C" fn(u64);

/// The loop for `insn`, as one chain (`chains` = 1) or rotated over `chains` registers.
#[cfg(target_arch = "aarch64")]
pub fn code(insn: Insn, chains: u32) -> Vec<u8> {
    use crate::branch::{b, b_eq};
    use crate::rob::a64::{RET, subs_imm};
    let regs = insn.regs();
    assert!(chains >= 1 && chains as usize <= regs.len());
    // x3 = 1; v30 = v31 = 1.0 in every lane (and d30, d31).
    let mut code: Vec<u32> = vec![0xd280_0023, 0x4f03_f61e, 0x4f03_f61f];
    let top = code.len() as i32;
    for i in 0..BODY {
        code.push(insn.encode(regs[i % chains as usize]));
    }
    code.push(subs_imm(0, 0, 1));
    code.push(b_eq(2));
    let here = code.len() as i32;
    code.push(b(top - here));
    code.push(RET);
    code.iter().flat_map(|w| w.to_le_bytes()).collect()
}

#[cfg(target_arch = "aarch64")]
pub fn emit(insn: Insn, chains: u32) -> Result<(anvesana_sys::exec::ExecBuffer, RateFn), anvesana_sys::Unsupported> {
    let buf = anvesana_sys::exec::ExecBuffer::new(&code(insn, chains))?;
    let f = unsafe { std::mem::transmute::<*const u8, RateFn>(buf.entry()) };
    Ok((buf, f))
}

pub fn trips_for(f: RateFn, min_time: Duration) -> u64 {
    let mut trips = 64;
    loop {
        let t0 = Instant::now();
        unsafe { f(trips) };
        if t0.elapsed() >= min_time {
            return trips;
        }
        trips *= 2;
    }
}

/// Nanoseconds per instruction over one call.
pub fn time_insn(f: RateFn, trips: u64) -> f64 {
    let t0 = Instant::now();
    unsafe { f(trips) };
    t0.elapsed().as_nanos() as f64 / (trips * BODY as u64) as f64
}

#[cfg(all(test, target_arch = "aarch64"))]
mod tests {
    use super::*;

    #[unsafe(naked)]
    unsafe extern "C" fn reference() {
        core::arch::naked_asm!(
            "add x5, x5, #1",
            "mul x6, x6, x3",
            "fadd d17, d17, d30",
            "fmul d18, d18, d31",
            "fmadd d19, d30, d31, d19",
            "add v20.4s, v20.4s, v30.4s",
            "fadd v21.4s, v21.4s, v30.4s",
            "fmla v22.4s, v30.4s, v31.4s",
            "mov x3, #1",
            "fmov v30.4s, #1.0",
            "fmov v31.4s, #1.0",
            "ret",
        )
    }

    #[test]
    fn encodings_match_the_assembler() {
        let want: &[u32] = unsafe { std::slice::from_raw_parts(reference as *const u32, 11) };
        let regs = [5, 6, 17, 18, 19, 20, 21, 22];
        for (i, (insn, d)) in Insn::ALL.iter().zip(regs).enumerate() {
            assert_eq!(want[i], insn.encode(d), "{}", insn.name());
        }
        assert_eq!(&want[8..11], &[0xd280_0023, 0x4f03_f61e, 0x4f03_f61f]);
    }

    #[test]
    fn loops_run() {
        for insn in Insn::ALL {
            for chains in [1, insn.regs().len() as u32] {
                let (_buf, f) = emit(insn, chains).unwrap();
                unsafe { f(10) };
            }
        }
    }
}
