//! macOS samplers readable without root (RUN-20261127-jtz9z0): CPU utilisation from Mach's
//! per-CPU load counters, memory from `host_statistics64`, and the AC state from IOKit's power
//! sources. Temperatures and power (SMC, IOReport) are not here yet.

use crate::{Metric, Sampler};
use std::ffi::{c_char, c_int, c_uint, c_void};

#[allow(non_camel_case_types)]
type mach_port_t = c_uint;

unsafe extern "C" {
    fn mach_host_self() -> mach_port_t;
    fn host_processor_info(host: mach_port_t, flavor: c_int, count: *mut c_uint, info: *mut *mut c_int, info_count: *mut c_uint) -> c_int;
    fn vm_deallocate(task: mach_port_t, addr: usize, size: usize) -> c_int;
    static mach_task_self_: mach_port_t;
}

const PROCESSOR_CPU_LOAD_INFO: c_int = 2;
/// user, system, idle, nice ticks per CPU.
const CPU_STATES: usize = 4;

/// Utilisation per CPU and in total, from tick deltas.
#[derive(Default)]
pub struct Cpu {
    last: Vec<[u64; CPU_STATES]>,
}

impl Sampler for Cpu {
    fn name(&self) -> &'static str {
        "cpu"
    }
    fn sample(&mut self, out: &mut Vec<Metric>) {
        let mut ncpu: c_uint = 0;
        let mut info: *mut c_int = std::ptr::null_mut();
        let mut count: c_uint = 0;
        let now: Vec<[u64; CPU_STATES]> = unsafe {
            if host_processor_info(mach_host_self(), PROCESSOR_CPU_LOAD_INFO, &mut ncpu, &mut info, &mut count) != 0 {
                return;
            }
            let ticks = std::slice::from_raw_parts(info as *const c_uint, count as usize);
            let v = ticks.chunks(CPU_STATES).map(|c| [c[0] as u64, c[1] as u64, c[2] as u64, c[3] as u64]).collect();
            vm_deallocate(mach_task_self_, info as usize, count as usize * std::mem::size_of::<c_int>());
            v
        };
        if self.last.len() == now.len() {
            let (mut busy_all, mut total_all) = (0u64, 0u64);
            for (i, (a, b)) in self.last.iter().zip(&now).enumerate() {
                let d: Vec<u64> = (0..CPU_STATES).map(|k| b[k].wrapping_sub(a[k])).collect();
                let total: u64 = d.iter().sum();
                let busy = total - d[2];
                busy_all += busy;
                total_all += total;
                if total > 0 {
                    out.push(Metric::new("anvesana_cpu_utilization_ratio", "Fraction of time busy since the last sample", busy as f64 / total as f64).label("cpu", i.to_string()));
                }
            }
            if total_all > 0 {
                out.push(Metric::new("anvesana_cpu_utilization_ratio", "Fraction of time busy since the last sample", busy_all as f64 / total_all as f64).label("cpu", "all"));
            }
        }
        self.last = now;
    }
}

/// Memory: total (`hw.memsize`) and available (free, inactive, speculative and purgeable pages,
/// roughly what Activity Monitor leaves out of "used").
pub struct Memory;

impl Sampler for Memory {
    fn name(&self) -> &'static str {
        "memory"
    }
    fn sample(&mut self, out: &mut Vec<Metric>) {
        unsafe {
            let mut total: u64 = 0;
            let mut len = std::mem::size_of::<u64>();
            let name = c"hw.memsize";
            if libc::sysctlbyname(name.as_ptr(), &mut total as *mut u64 as *mut c_void, &mut len, std::ptr::null_mut(), 0) == 0 {
                out.push(Metric::new("anvesana_memory_bytes", "Memory, total and available", total as f64).label("kind", "total"));
            }
            #[allow(deprecated)]
            let host = libc::mach_host_self();
            let mut vm: libc::vm_statistics64 = std::mem::zeroed();
            let mut count = libc::HOST_VM_INFO64_COUNT;
            if libc::host_statistics64(host, libc::HOST_VM_INFO64, &mut vm as *mut _ as *mut c_int, &mut count) == 0 {
                let page = libc::sysconf(libc::_SC_PAGESIZE) as f64;
                let avail = (vm.free_count as u64 + vm.inactive_count as u64 + vm.speculative_count as u64 + vm.purgeable_count as u64) as f64 * page;
                out.push(Metric::new("anvesana_memory_bytes", "Memory, total and available", avail).label("kind", "available"));
            }
        }
    }
}

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOPSCopyPowerSourcesInfo() -> *const c_void;
    fn IOPSGetProvidingPowerSourceType(snapshot: *const c_void) -> *const c_void;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(cf: *const c_void);
    fn CFStringGetCString(s: *const c_void, buf: *mut c_char, size: isize, encoding: u32) -> u8;
}

const CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;

/// AC state: the providing power source is "AC Power".
pub struct Power;

impl Sampler for Power {
    fn name(&self) -> &'static str {
        "power_supply"
    }
    fn sample(&mut self, out: &mut Vec<Metric>) {
        unsafe {
            let snap = IOPSCopyPowerSourcesInfo();
            if snap.is_null() {
                return;
            }
            let ty = IOPSGetProvidingPowerSourceType(snap);
            let mut buf = [0 as c_char; 64];
            if !ty.is_null() && CFStringGetCString(ty, buf.as_mut_ptr(), buf.len() as isize, CF_STRING_ENCODING_UTF8) != 0 {
                let s = std::ffi::CStr::from_ptr(buf.as_ptr()).to_string_lossy();
                out.push(Metric::new("anvesana_ac_online", "1 on mains power, 0 on battery", (s == "AC Power") as u8 as f64));
            }
            CFRelease(snap);
        }
    }
}
