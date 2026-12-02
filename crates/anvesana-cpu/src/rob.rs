//! Henry Wong's reorder-window test (blog.stuffedcow.net/2013/05/measuring-rob-capacity/),
//! with Chips and Cheese's filler families: two independent pointer chases that miss to DRAM,
//! each load followed by N filler instructions. While a load and the next one fit in the
//! window together, their misses overlap and an iteration costs one miss; once the fillers
//! fill some structure first, it costs two. The [`Filler`] picks the structure:
//!
//! - [`Filler::Nop`]: the reorder buffer (if NOPs take entries in it).
//! - [`Filler::IntAdd`], [`Filler::FpAdd`]: independent ops that write a register: the
//!   integer or FP register file (rename registers), or the reorder buffer if smaller.
//! - [`Filler::IntDep`], [`Filler::FpDep`]: ops that depend on the pending load and so
//!   cannot issue: the integer or FP schedulers (plus any non-scheduling queue).
//! - [`Filler::Load`], [`Filler::Store`]: L1-hit loads or stores: the load or store queue.
//!   The loads write `xzr`, so they take no rename register (loads into a register stopped at
//!   the integer register file, RUN-20261127-2ksgew).
//! - [`Filler::FpLoad`]: L1-hit loads into FP registers, which take FP rename registers: the
//!   load queue where it is smaller than the FP register file.
//! - [`Filler::MixedLoad`]: loads alternating integer and FP destinations, so both register
//!   files share the renaming (the A725's FP file stopped FP loads first, RUN-20261127-c8df6k).
//!
//! Each N needs its own code: [`generate`] emits it at run time (ADR-0024); [`statik`] has
//! three NOP variants built into the binary, kept for EXP-20261126-j57a97's comparison.
//! aarch64 only for now.

use std::time::{Duration, Instant};

/// `fn(a, b, iterations, scratch)`: chases `a` and `b` for `iterations` loop trips; load and
/// store fillers use the first 64 bytes at `scratch`, and the chases' end points are stored at
/// `scratch + 64` and `scratch + 72` so the next call goes on from there (see [`State`]).
pub type RobFn = unsafe extern "C" fn(*const usize, *const usize, u64, *mut u64);

/// The instruction that follows each load N times.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Filler {
    Nop,
    IntAdd,
    FpAdd,
    IntDep,
    FpDep,
    Load,
    FpLoad,
    MixedLoad,
    Store,
}

impl Filler {
    pub const ALL: [Filler; 9] = [
        Filler::Nop,
        Filler::IntAdd,
        Filler::FpAdd,
        Filler::IntDep,
        Filler::FpDep,
        Filler::Load,
        Filler::FpLoad,
        Filler::MixedLoad,
        Filler::Store,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Filler::Nop => "nop",
            Filler::IntAdd => "int-add",
            Filler::FpAdd => "fp-add",
            Filler::IntDep => "int-dep",
            Filler::FpDep => "fp-dep",
            Filler::Load => "load",
            Filler::FpLoad => "fp-load",
            Filler::MixedLoad => "mixed-load",
            Filler::Store => "store",
        }
    }

    /// The structure a window edge with this filler points at.
    pub fn structure(self) -> &'static str {
        match self {
            Filler::Nop => "reorder buffer",
            Filler::IntAdd => "integer register file",
            Filler::FpAdd => "FP register file",
            Filler::IntDep => "integer schedulers",
            Filler::FpDep => "FP schedulers",
            Filler::Load => "load queue",
            Filler::FpLoad => "load queue, FP destinations",
            Filler::MixedLoad => "load queue, mixed destinations",
            Filler::Store => "store queue",
        }
    }
}

impl std::str::FromStr for Filler {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        Filler::ALL.into_iter().find(|f| f.name() == s).ok_or_else(|| format!("unknown filler {s:?}"))
    }
}

#[cfg(target_arch = "aarch64")]
macro_rules! rob_static {
    ($name:ident, $n:literal) => {
        #[unsafe(naked)]
        pub unsafe extern "C" fn $name(_a: *const usize, _b: *const usize, _iters: u64, _scratch: *mut u64) {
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
                "str x0, [x3, #64]",
                "str x1, [x3, #72]",
                "ret",
            )
        }
    };
}

/// The NOP test built into the binary for a few N.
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

/// aarch64 instruction encodings used by the generator (64-bit forms).
#[cfg(target_arch = "aarch64")]
pub mod a64 {
    pub const NOP: u32 = 0xd503_201f;
    pub const RET: u32 = 0xd65f_03c0;
    /// `ldr xT, [xN, #off]` (`off` a multiple of 8 below 32768).
    pub const fn ldr_off(t: u32, n: u32, off: u32) -> u32 {
        0xf940_0000 | ((off / 8) << 10) | (n << 5) | t
    }
    /// `ldr xT, [xN]`.
    pub const fn ldr(t: u32, n: u32) -> u32 {
        ldr_off(t, n, 0)
    }
    /// `ldr dT, [xN, #off]`.
    pub const fn ldr_d_off(t: u32, n: u32, off: u32) -> u32 {
        0xfd40_0000 | ((off / 8) << 10) | (n << 5) | t
    }
    /// `str xT, [xN, #off]`.
    pub const fn str_off(t: u32, n: u32, off: u32) -> u32 {
        0xf900_0000 | ((off / 8) << 10) | (n << 5) | t
    }
    /// `add xD, xN, #imm`.
    pub const fn add_imm(d: u32, n: u32, imm: u32) -> u32 {
        0x9100_0000 | (imm << 10) | (n << 5) | d
    }
    /// `subs xD, xN, #imm`.
    pub const fn subs_imm(d: u32, n: u32, imm: u32) -> u32 {
        0xf100_0000 | (imm << 10) | (n << 5) | d
    }
    /// `fadd dD, dN, dM`.
    pub const fn fadd_d(d: u32, n: u32, m: u32) -> u32 {
        0x1e60_2800 | (m << 16) | (n << 5) | d
    }
    /// `fmov dD, #1.0`.
    pub const fn fmov_d_one(d: u32) -> u32 {
        0x1e6e_1000 | d
    }
    /// `fmov dD, xN`.
    pub const fn fmov_d_x(d: u32, n: u32) -> u32 {
        0x9e67_0000 | (n << 5) | d
    }
    /// `b.ne` to `delta` instructions from this one.
    pub const fn b_ne(delta: i32) -> u32 {
        0x5400_0001 | (((delta as u32) & 0x7ffff) << 5)
    }
}

/// Registers the fillers may write: caller-saved, never x0-x3 (arguments, still live) or x18
/// (the platform register on macOS); FP d16-d29 (d30 and d31 hold the FP sources).
#[cfg(target_arch = "aarch64")]
const INT_DEST: [u32; 12] = [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
#[cfg(target_arch = "aarch64")]
const FP_DEST: [u32; 14] = [16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29];

/// The N fillers after a load into `xL`.
#[cfg(target_arch = "aarch64")]
fn fillers(code: &mut Vec<u32>, filler: Filler, n: usize, l: u32) {
    use a64::*;
    for i in 0..n {
        let d = INT_DEST[i % INT_DEST.len()];
        let v = FP_DEST[i % FP_DEST.len()];
        code.push(match filler {
            Filler::Nop => NOP,
            Filler::IntAdd => add_imm(d, 3, 1),
            Filler::FpAdd => fadd_d(v, 30, 31),
            Filler::IntDep => add_imm(d, l, 1),
            // The first moves the loaded value into the FP side; the rest wait on it.
            Filler::FpDep if i == 0 => fmov_d_x(29, l),
            Filler::FpDep => fadd_d(FP_DEST[i % (FP_DEST.len() - 1)], 29, 29),
            Filler::Load => ldr_off(31, 3, 8 * (i as u32 % 8)),
            Filler::FpLoad => ldr_d_off(v, 3, 8 * (i as u32 % 8)),
            Filler::MixedLoad if i % 2 == 0 => ldr_off(d, 3, 8 * (i as u32 % 8)),
            Filler::MixedLoad => ldr_d_off(v, 3, 8 * (i as u32 % 8)),
            Filler::Store => str_off(2, 3, 8 * (i as u32 % 8)),
        });
    }
}

/// The test for `n` fillers of one kind, as aarch64 machine code.
#[cfg(target_arch = "aarch64")]
pub fn generate_with(filler: Filler, n: usize) -> Vec<u8> {
    use a64::*;
    let mut code: Vec<u32> = Vec::with_capacity(2 * n + 8);
    // FP sources of 1.0, so FP fillers never see NaNs or subnormals.
    code.push(fmov_d_one(30));
    code.push(fmov_d_one(31));
    let top = code.len() as i32;
    code.push(ldr(0, 0));
    fillers(&mut code, filler, n, 0);
    code.push(ldr(1, 1));
    fillers(&mut code, filler, n, 1);
    code.push(subs_imm(2, 2, 1));
    let here = code.len() as i32;
    code.push(b_ne(top - here));
    code.push(str_off(0, 3, 64));
    code.push(str_off(1, 3, 72));
    code.push(RET);
    code.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// The NOP test for `n` fillers.
#[cfg(target_arch = "aarch64")]
pub fn generate(n: usize) -> Vec<u8> {
    generate_with(Filler::Nop, n)
}

/// The test for `n` fillers, ready to call: the buffer holding it must outlive the calls.
#[cfg(target_arch = "aarch64")]
pub fn emit(filler: Filler, n: usize) -> Result<(anvesana_sys::exec::ExecBuffer, RobFn), anvesana_sys::Unsupported> {
    let buf = anvesana_sys::exec::ExecBuffer::new(&generate_with(filler, n))?;
    let f = unsafe { std::mem::transmute::<*const u8, RobFn>(buf.entry()) };
    Ok((buf, f))
}

/// Two starting points on one long-pattern cycle through `region` bytes that miss in every
/// cache, half a lap apart so the chases never meet; the chain lives in the returned `Chase`.
pub fn chains(region: usize, line: usize, pages: anvesana_sys::mem::Pages) -> Result<(crate::latency::Chase, *const usize, *const usize), anvesana_sys::Unsupported> {
    let mut chase = crate::latency::Chase::new(region, line, pages)?;
    let a = chase.link_long(region, 1);
    let words = region / std::mem::size_of::<usize>();
    let b = crate::latency::chase(a, (words / 2 / 16 * 16) as u64, crate::latency::Kernel::Asm);
    Ok((chase, a, b))
}

/// Where the two chases are and the fillers' scratch memory. Each call goes on from where the
/// last stopped, so timed calls walk new parts of the chains instead of repeating a prefix
/// that may fit in a cache.
pub struct State {
    words: [u64; 16],
}

impl State {
    pub fn new(a: *const usize, b: *const usize) -> State {
        let mut words = [0u64; 16];
        words[8] = a as u64;
        words[9] = b as u64;
        State { words }
    }

    fn call(&mut self, f: RobFn, iters: u64) {
        let (a, b) = (self.words[8] as *const usize, self.words[9] as *const usize);
        unsafe { f(a, b, iters, self.words.as_mut_ptr()) };
    }
}

/// Loop trips per timed call: doubled from 256 until one call takes `min_time`.
pub fn iterations_for(f: RobFn, st: &mut State, min_time: Duration) -> u64 {
    let mut iters: u64 = 256;
    loop {
        let t0 = Instant::now();
        st.call(f, iters);
        if t0.elapsed() >= min_time {
            return iters;
        }
        iters *= 2;
    }
}

/// Nanoseconds per loop trip over one call of `iters` trips.
pub fn time_call(f: RobFn, st: &mut State, iters: u64) -> f64 {
    let t0 = Instant::now();
    st.call(f, iters);
    t0.elapsed().as_nanos() as f64 / iters as f64
}

/// Nanoseconds per loop trip: [`iterations_for`] `min_time`, then the median of `repeats`
/// calls. `a` and `b` must be two points of chains that miss in every cache.
pub fn ns_per_iteration(f: RobFn, a: *const usize, b: *const usize, min_time: Duration, repeats: usize) -> f64 {
    let mut st = State::new(a, b);
    let iters = iterations_for(f, &mut st, min_time);
    let v: Vec<f64> = (0..repeats.max(1)).map(|_| time_call(f, &mut st, iters)).collect();
    crate::median(&v)
}

/// The filler count where the time per trip jumps: the point with the largest rise from the
/// median of the `k` points before it to the median of it and the `k - 1` after. Fillers cost
/// issue time too, so the curve also climbs slowly with N; a jump is the window filling. `None`
/// when the largest rise is under a quarter of the time before it (no edge in the sweep).
pub fn edge(points: &[(usize, f64)], k: usize) -> Option<usize> {
    let mut pts = points.to_vec();
    pts.sort_by_key(|p| p.0);
    if pts.len() < 2 * k {
        return None;
    }
    let med = |s: &[(usize, f64)]| crate::median(&s.iter().map(|p| p.1).collect::<Vec<_>>());
    let (mut best, mut at) = (f64::MIN, 0);
    for i in k..=pts.len() - k {
        let rise = med(&pts[i..i + k]) - med(&pts[i - k..i]);
        if rise > best {
            best = rise;
            at = i;
        }
    }
    let (before, after) = (med(&pts[at - k..at]), med(&pts[at..at + k]));
    if after - before <= 0.25 * before {
        return None;
    }
    // The medians blur the step by up to k points: the edge is the first point past halfway.
    let mid = (before + after) / 2.0;
    pts[at - k..at + k].iter().find(|p| p.1 > mid).map(|p| p.0)
}

#[cfg(all(test, target_arch = "aarch64"))]
mod tests {
    use super::*;

    /// The assembler's encodings, read back from a naked function's code.
    #[unsafe(naked)]
    unsafe extern "C" fn reference() {
        core::arch::naked_asm!(
            "ldr x0, [x0]",
            "ldr x1, [x1]",
            "ldr x7, [x3, #40]",
            "ldr xzr, [x3, #48]",
            "ldr d17, [x3, #24]",
            "str x2, [x3, #56]",
            "add x4, x3, #1",
            "add x15, x0, #1",
            "subs x2, x2, #1",
            "fadd d16, d30, d31",
            "fmov d29, x1",
            "fadd d28, d29, d29",
            "fmov d30, #1.0",
            "ret",
        )
    }

    #[test]
    fn encodings_match_the_assembler() {
        let want: &[u32] = unsafe { std::slice::from_raw_parts(reference as *const u32, 14) };
        let got = [
            a64::ldr(0, 0),
            a64::ldr(1, 1),
            a64::ldr_off(7, 3, 40),
            a64::ldr_off(31, 3, 48),
            a64::ldr_d_off(17, 3, 24),
            a64::str_off(2, 3, 56),
            a64::add_imm(4, 3, 1),
            a64::add_imm(15, 0, 1),
            a64::subs_imm(2, 2, 1),
            a64::fadd_d(16, 30, 31),
            a64::fmov_d_x(29, 1),
            a64::fadd_d(28, 29, 29),
            a64::fmov_d_one(30),
            a64::RET,
        ];
        for (i, (w, g)) in want.iter().zip(got).enumerate() {
            assert_eq!(*w, g, "instruction {i}: assembler {w:#010x}, generator {g:#010x}");
        }
        assert_eq!(a64::b_ne(-3), 0x54ff_ffa1);
    }

    #[test]
    fn generated_code_runs_for_every_filler() {
        let mut cells = [0usize; 2];
        cells[0] = &cells[0] as *const usize as usize; // each chain points to itself
        cells[1] = &cells[1] as *const usize as usize;
        for f in Filler::ALL {
            let mut st = State::new(&cells[0], &cells[1]);
            let (_buf, func) = emit(f, 40).unwrap();
            st.call(func, 1000);
            assert_eq!(st.words[8], cells[0] as u64, "{f:?}: end of chase a not stored");
            if f == Filler::Store {
                assert!(st.words[..8].iter().any(|v| *v != 0), "store fillers write the trip counter");
            }
        }
    }

    #[test]
    fn edge_finds_the_step() {
        let pts: Vec<(usize, f64)> = (0..20).map(|n| (n * 8, if n < 9 { 100.0 } else { 200.0 })).collect();
        assert_eq!(edge(&pts, 3), Some(72));
        // A slope from filler issue time does not move the edge.
        let sloped: Vec<(usize, f64)> = (0..40).map(|n| (n * 8, n as f64 * 3.0 + if n < 25 { 100.0 } else { 200.0 })).collect();
        assert_eq!(edge(&sloped, 3), Some(200));
        let flat: Vec<(usize, f64)> = (0..20).map(|n| (n, 100.0)).collect();
        assert_eq!(edge(&flat, 3), None);
    }
}
