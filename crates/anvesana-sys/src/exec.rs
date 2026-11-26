//! Memory holding machine code generated at run time, for tests that need a different code
//! body for every data point (reorder window, branch predictor). Linux maps it writable, copies
//! the code, makes it executable and cleans the caches to the point of unification; macOS
//! maps it with `MAP_JIT` and toggles write protection per thread (W^X), then invalidates the
//! instruction cache with `sys_icache_invalidate`. EXP-20261126-j57a97 checks that both work.

use crate::Unsupported;

pub struct ExecBuffer {
    ptr: *mut u8,
    len: usize,
}

unsafe impl Send for ExecBuffer {}
unsafe impl Sync for ExecBuffer {}

#[cfg(target_os = "macos")]
unsafe extern "C" {
    fn sys_icache_invalidate(start: *mut libc::c_void, len: libc::size_t);
}

impl ExecBuffer {
    /// Maps `code` as executable memory.
    pub fn new(code: &[u8]) -> Result<ExecBuffer, Unsupported> {
        let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as usize;
        let len = code.len().div_ceil(page).max(1) * page;
        let err = |what: &str| Unsupported(format!("{what}: {}", std::io::Error::last_os_error()));
        unsafe {
            #[cfg(target_os = "macos")]
            {
                let p = libc::mmap(
                    std::ptr::null_mut(),
                    len,
                    libc::PROT_READ | libc::PROT_WRITE | libc::PROT_EXEC,
                    libc::MAP_PRIVATE | libc::MAP_ANON | libc::MAP_JIT,
                    -1,
                    0,
                );
                if p == libc::MAP_FAILED {
                    return Err(err("mmap(MAP_JIT)"));
                }
                libc::pthread_jit_write_protect_np(0);
                std::ptr::copy_nonoverlapping(code.as_ptr(), p as *mut u8, code.len());
                libc::pthread_jit_write_protect_np(1);
                sys_icache_invalidate(p, code.len());
                Ok(ExecBuffer { ptr: p as *mut u8, len })
            }
            #[cfg(not(target_os = "macos"))]
            {
                let p = libc::mmap(
                    std::ptr::null_mut(),
                    len,
                    libc::PROT_READ | libc::PROT_WRITE,
                    libc::MAP_PRIVATE | libc::MAP_ANON,
                    -1,
                    0,
                );
                if p == libc::MAP_FAILED {
                    return Err(err("mmap"));
                }
                std::ptr::copy_nonoverlapping(code.as_ptr(), p as *mut u8, code.len());
                if libc::mprotect(p, len, libc::PROT_READ | libc::PROT_EXEC) != 0 {
                    libc::munmap(p, len);
                    return Err(err("mprotect"));
                }
                sync_icache(p as *const u8, code.len());
                Ok(ExecBuffer { ptr: p as *mut u8, len })
            }
        }
    }

    /// The start of the code, to be cast to the function type it was generated as.
    pub fn entry(&self) -> *const u8 {
        self.ptr
    }
}

impl Drop for ExecBuffer {
    fn drop(&mut self) {
        unsafe { libc::munmap(self.ptr as *mut _, self.len) };
    }
}

/// aarch64 Linux: clean the data cache and invalidate the instruction cache over the range,
/// line by line at the smallest line sizes `CTR_EL0` reports.
#[cfg(all(target_arch = "aarch64", not(target_os = "macos")))]
unsafe fn sync_icache(start: *const u8, len: usize) {
    unsafe {
        let ctr: u64;
        core::arch::asm!("mrs {}, ctr_el0", out(reg) ctr);
        let dline = 4usize << ((ctr >> 16) & 0xf);
        let iline = 4usize << (ctr & 0xf);
        let (s, e) = (start as usize, start as usize + len);
        let mut a = s & !(dline - 1);
        while a < e {
            core::arch::asm!("dc cvau, {}", in(reg) a);
            a += dline;
        }
        core::arch::asm!("dsb ish");
        let mut a = s & !(iline - 1);
        while a < e {
            core::arch::asm!("ic ivau, {}", in(reg) a);
            a += iline;
        }
        core::arch::asm!("dsb ish", "isb");
    }
}

/// x86_64 keeps instruction fetch coherent with stores.
#[cfg(target_arch = "x86_64")]
unsafe fn sync_icache(_start: *const u8, _len: usize) {}
