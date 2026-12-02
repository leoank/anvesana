//! Anonymous memory for measurements, with the page size under control. Linux asks for
//! transparent huge pages with `madvise(MADV_HUGEPAGE)` on a 2 MiB-aligned region and
//! reports how much it actually got from `/proc/self/smaps`; macOS offers no huge pages to
//! user programs on arm64, so the request fails there.

use crate::Unsupported;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Pages {
    /// The OS base page (4 KiB on curiosity, 16 KiB on Apple silicon).
    Base,
    /// 2 MiB transparent huge pages (Linux).
    Huge,
}

const HUGE: usize = 2 << 20;

/// A zero-filled, page-aligned, already faulted-in buffer, unmapped on drop.
pub struct Buffer {
    base: *mut u8,
    map_len: usize,
    ptr: *mut u8,
    len: usize,
}

unsafe impl Send for Buffer {}
unsafe impl Sync for Buffer {}

impl Buffer {
    pub fn new(len: usize, pages: Pages) -> Result<Buffer, Unsupported> {
        #[cfg(not(target_os = "linux"))]
        if pages == Pages::Huge {
            return Err(Unsupported("huge pages are not available to programs on this OS".into()));
        }
        let align = if pages == Pages::Huge { HUGE } else { 1 };
        let map_len = len + align;
        let base = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                map_len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANON,
                -1,
                0,
            )
        };
        if base == libc::MAP_FAILED {
            return Err(Unsupported(format!("mmap {len} bytes: {}", std::io::Error::last_os_error())));
        }
        let base = base as *mut u8;
        let ptr = unsafe { base.add(base.align_offset(align)) };
        #[cfg(target_os = "linux")]
        if pages == Pages::Huge {
            let r = unsafe { libc::madvise(ptr as *mut _, len, libc::MADV_HUGEPAGE) };
            if r != 0 {
                unsafe { libc::munmap(base as *mut _, map_len) };
                return Err(Unsupported(format!("madvise(MADV_HUGEPAGE): {}", std::io::Error::last_os_error())));
            }
        }
        // Fault every page in now, so no measurement pays for it.
        let step = 4096;
        for off in (0..len).step_by(step) {
            unsafe { ptr.add(off).write_volatile(0) };
        }
        Ok(Buffer { base, map_len, ptr, len })
    }

    pub fn as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Bytes of this buffer backed by huge pages, as the kernel reports them; `None` where the
    /// OS does not say.
    pub fn huge_bytes(&self) -> Option<u64> {
        #[cfg(target_os = "linux")]
        {
            let smaps = std::fs::read_to_string("/proc/self/smaps").ok()?;
            let (lo, hi) = (self.ptr as u64, self.ptr as u64 + self.len as u64);
            let mut total = 0u64;
            let mut inside = false;
            for line in smaps.lines() {
                if let Some((range, _)) = line.split_once(' ') {
                    if let Some((a, b)) = range.split_once('-') {
                        if let (Ok(a), Ok(b)) = (u64::from_str_radix(a, 16), u64::from_str_radix(b, 16)) {
                            inside = a < hi && b > lo;
                            continue;
                        }
                    }
                }
                if inside {
                    if let Some(rest) = line.strip_prefix("AnonHugePages:") {
                        let kb: u64 = rest.trim().trim_end_matches("kB").trim().parse().unwrap_or(0);
                        total += kb * 1024;
                    }
                }
            }
            Some(total)
        }
        #[cfg(not(target_os = "linux"))]
        None
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        unsafe { libc::munmap(self.base as *mut _, self.map_len) };
    }
}
