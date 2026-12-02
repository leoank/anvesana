//! Hardware cycle counting through `perf_event_open` (Linux). On heterogeneous Arm parts each
//! core type has its own PMU (`armv8_pmuv3_0`, `_1`, …); the event is opened on the PMU whose
//! `cpus` include the CPU the thread is pinned to, as the raw `CPU_CYCLES` event (0x11).
//! Needs `perf_event_paranoid` ≤ 2, or root.

use crate::Unsupported;

/// A started cycle counter for the calling thread.
pub struct Cycles {
    #[cfg(target_os = "linux")]
    fd: i32,
}

#[cfg(target_os = "linux")]
mod linux {
    /// `struct perf_event_attr` up to `sample_max_stack` (PERF_ATTR_SIZE_VER5, 112 bytes).
    #[repr(C)]
    #[derive(Default)]
    pub struct Attr {
        pub type_: u32,
        pub size: u32,
        pub config: u64,
        pub sample_period: u64,
        pub sample_type: u64,
        pub read_format: u64,
        pub flags: u64,
        pub wakeup_events: u32,
        pub bp_type: u32,
        pub config1: u64,
        pub config2: u64,
        pub branch_sample_type: u64,
        pub sample_regs_user: u64,
        pub sample_stack_user: u32,
        pub clockid: i32,
        pub sample_regs_intr: u64,
        pub aux_watermark: u32,
        pub sample_max_stack: u16,
        pub reserved: u16,
    }
    pub const DISABLED: u64 = 1 << 0;
    pub const EXCLUDE_KERNEL: u64 = 1 << 5;
    pub const EXCLUDE_HV: u64 = 1 << 6;
    pub const IOC_ENABLE: u64 = 0x2400;
    pub const IOC_DISABLE: u64 = 0x2401;
    pub const IOC_RESET: u64 = 0x2403;
    /// Arm architectural event CPU_CYCLES.
    pub const ARM_CPU_CYCLES: u64 = 0x11;
}

impl Cycles {
    /// Opens and starts a user-space cycle counter on `cpu`'s PMU for the calling thread.
    pub fn start(cpu: usize) -> Result<Cycles, Unsupported> {
        #[cfg(target_os = "linux")]
        {
            use linux::*;
            let (type_, config) = pmu_for(cpu)?;
            let attr = Attr {
                type_,
                size: std::mem::size_of::<Attr>() as u32,
                config,
                flags: DISABLED | EXCLUDE_KERNEL | EXCLUDE_HV,
                ..Default::default()
            };
            let fd = unsafe { libc::syscall(libc::SYS_perf_event_open, &attr as *const Attr, 0, -1, -1, 0) } as i32;
            if fd < 0 {
                return Err(Unsupported(format!(
                    "perf_event_open: {} (perf_event_paranoid > 2 needs root)",
                    std::io::Error::last_os_error()
                )));
            }
            unsafe {
                libc::ioctl(fd, IOC_RESET as _, 0);
                libc::ioctl(fd, IOC_ENABLE as _, 0);
            }
            Ok(Cycles { fd })
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = cpu;
            Err(Unsupported("cycle counting is implemented for Linux only".into()))
        }
    }

    /// Stops the counter and returns the cycles counted.
    pub fn stop(self) -> u64 {
        #[cfg(target_os = "linux")]
        unsafe {
            libc::ioctl(self.fd, linux::IOC_DISABLE as _, 0);
            let mut v: u64 = 0;
            libc::read(self.fd, &mut v as *mut u64 as *mut _, 8);
            libc::close(self.fd);
            v
        }
        #[cfg(not(target_os = "linux"))]
        0
    }
}

/// (perf type, config) of the cycle event on the PMU that covers `cpu`.
#[cfg(target_os = "linux")]
fn pmu_for(cpu: usize) -> Result<(u32, u64), Unsupported> {
    let root = std::path::Path::new("/sys/bus/event_source/devices");
    let entries = std::fs::read_dir(root).map_err(|e| Unsupported(format!("{}: {e}", root.display())))?;
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if !name.starts_with("armv8_") && !name.starts_with("armv9_") {
            continue;
        }
        let cpus = std::fs::read_to_string(e.path().join("cpus")).unwrap_or_default();
        if crate::topology::parse_list(&cpus).contains(&cpu) {
            let t: u32 = std::fs::read_to_string(e.path().join("type"))
                .ok()
                .and_then(|s| s.trim().parse().ok())
                .ok_or_else(|| Unsupported(format!("{name}: no type")))?;
            return Ok((t, linux::ARM_CPU_CYCLES));
        }
    }
    // x86 and homogeneous parts: the generic hardware cycle event.
    Ok((0, 0)) // PERF_TYPE_HARDWARE, PERF_COUNT_HW_CPU_CYCLES
}
