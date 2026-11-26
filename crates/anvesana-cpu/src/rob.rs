//! Henry Wong's reorder-window test (blog.stuffedcow.net/2013/05/measuring-rob-capacity/):
//! two independent pointer chases that miss to DRAM, each load followed by N filler
//! instructions. While a load and the next one fit in the window together, their misses
//! overlap and an iteration costs one miss; once N passes the window, it costs two.
//!
//! Each N needs its own code. [`Static`] has three N built into the binary with
//! `.rept`; [`jit`] emits the same loop for any N at run time. EXP-20261126-j57a97 compares
//! them. aarch64 only for now.

use std::time::{Duration, Instant};

/// `fn(a, b, iterations)`: chases `a` and `b` for `iterations` loop trips.
pub type RobFn = unsafe extern "C" fn(*const usize, *const usize, u64);

#[cfg(target_arch = "aarch64")]
macro_rules! rob_static {
    ($name:ident, $n:literal) => {
        #[unsafe(naked)]
        pub unsafe extern "C" fn $name(_a: *const usize, _b: *const usize, _iters: u64) {
            core::arch::naked_asm!(
                "2:",
                "ldr x0, [x0]",
                concat!(".rept ", stringify!($n)),
                "nop",
                ".endr",
                "ldr x1, [x1]",
                concat!(".rept ", stringify!($n)),
                "nop",
                ".endr",
                "subs x2, x2, #1",
                "b.ne 2b",
                "ret",
            )
        }
    };
}

/// The test built into the binary for a few N.
#[cfg(target_arch = "aarch64")]
pub mod statik {
    rob_static!(rob_32, 32);
    rob_static!(rob_256, 256);
    rob_static!(rob_512, 512);

    pub fn get(n: usize) -> Option<super::RobFn> {
        Some(match n {
            32 => rob_32,
            256 => rob_256,
            512 => rob_512,
            _ => return None,
        })
    }
}

/// aarch64 instruction encodings used by the generator.
#[cfg(target_arch = "aarch64")]
pub mod a64 {
    pub const NOP: u32 = 0xd503_201f;
    pub const RET: u32 = 0xd65f_03c0;
    /// `ldr xT, [xN]` (64-bit, unsigned offset 0).
    pub const fn ldr(t: u32, n: u32) -> u32 {
        0xf940_0000 | (n << 5) | t
    }
    /// `subs xD, xN, #imm`.
    pub const fn subs_imm(d: u32, n: u32, imm: u32) -> u32 {
        0xf100_0000 | (imm << 10) | (n << 5) | d
    }
    /// `b.ne` to `delta` instructions from this one.
    pub const fn b_ne(delta: i32) -> u32 {
        0x5400_0001 | (((delta as u32) & 0x7ffff) << 5)
    }
}

/// Generates the test for `n` fillers as aarch64 machine code.
#[cfg(target_arch = "aarch64")]
pub fn generate(n: usize) -> Vec<u8> {
    use a64::*;
    let mut code: Vec<u32> = Vec::with_capacity(2 * n + 6);
    code.push(ldr(0, 0));
    code.extend(std::iter::repeat_n(NOP, n));
    code.push(ldr(1, 1));
    code.extend(std::iter::repeat_n(NOP, n));
    code.push(subs_imm(2, 2, 1));
    let here = code.len() as i32;
    code.push(b_ne(-here));
    code.push(RET);
    code.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// Nanoseconds per loop trip: trips double until one call takes `min_time`, then the median
/// of `repeats` calls. `a` and `b` must be two points of chains that miss in every cache.
pub fn ns_per_iteration(f: RobFn, a: *const usize, b: *const usize, min_time: Duration, repeats: usize) -> f64 {
    let mut iters: u64 = 256;
    loop {
        let t0 = Instant::now();
        unsafe { f(a, b, iters) };
        if t0.elapsed() >= min_time {
            break;
        }
        iters *= 2;
    }
    let mut v = Vec::new();
    for _ in 0..repeats.max(1) {
        let t0 = Instant::now();
        unsafe { f(a, b, iters) };
        v.push(t0.elapsed().as_nanos() as f64 / iters as f64);
    }
    crate::median(&v)
}

#[cfg(all(test, target_arch = "aarch64"))]
mod tests {
    use super::*;

    #[test]
    fn encodings_match_the_assembler() {
        // Words from `llvm-mc -triple=aarch64 -show-encoding`.
        assert_eq!(a64::ldr(0, 0), 0xf940_0000);
        assert_eq!(a64::ldr(1, 1), 0xf940_0021);
        assert_eq!(a64::subs_imm(2, 2, 1), 0xf100_0442);
        assert_eq!(a64::b_ne(-3), 0x54ff_ffa1);
    }

    #[test]
    fn generated_code_runs() {
        let code = generate(8);
        let buf = anvesana_sys::exec::ExecBuffer::new(&code).unwrap();
        let f: RobFn = unsafe { std::mem::transmute(buf.entry()) };
        let mut cells = [0usize; 2];
        cells[0] = &cells[0] as *const usize as usize; // each chain points to itself
        cells[1] = &cells[1] as *const usize as usize;
        unsafe { f(&cells[0], &cells[1], 1000) };
    }
}
