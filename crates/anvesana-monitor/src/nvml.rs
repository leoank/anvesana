//! NVIDIA GPUs through NVML, loaded at run time with `dlopen` (the same library `pynvml` and
//! `nvidia-smi` use). A node without the driver, or with NVML failing to start (curiosity after
//! a driver switch until reboot: "Driver/library version mismatch", RUN-20261127-jtz7v9),
//! reports no GPU metrics and retries every [`RETRY`].

use crate::{Metric, Sampler};
use std::ffi::{CStr, c_char, c_int, c_uint, c_ulonglong, c_void};
use std::time::{Duration, Instant};

/// How long to wait before trying to start NVML again after a failure.
pub const RETRY: Duration = Duration::from_secs(60);

type Ret = c_int;
type Dev = *mut c_void;

/// NVML's structs, with fields this sampler does not read.
#[repr(C)]
#[derive(Default)]
#[allow(dead_code)]
struct Utilization {
    gpu: c_uint,
    memory: c_uint,
}

#[repr(C)]
#[derive(Default)]
#[allow(dead_code)]
struct Memory {
    total: c_ulonglong,
    free: c_ulonglong,
    used: c_ulonglong,
}

struct Api {
    _lib: *mut c_void,
    device_count: unsafe extern "C" fn(*mut c_uint) -> Ret,
    handle: unsafe extern "C" fn(c_uint, *mut Dev) -> Ret,
    name: unsafe extern "C" fn(Dev, *mut c_char, c_uint) -> Ret,
    utilization: unsafe extern "C" fn(Dev, *mut Utilization) -> Ret,
    memory: unsafe extern "C" fn(Dev, *mut Memory) -> Ret,
    temperature: unsafe extern "C" fn(Dev, c_int, *mut c_uint) -> Ret,
    power: unsafe extern "C" fn(Dev, *mut c_uint) -> Ret,
    clock: unsafe extern "C" fn(Dev, c_int, *mut c_uint) -> Ret,
    events: Option<unsafe extern "C" fn(Dev, *mut c_ulonglong) -> Ret>,
}

// The library handle and function pointers are used from the sampling thread only.
unsafe impl Send for Api {}

/// Where to look for the library: NixOS keeps the driver's libraries in /run/opengl-driver/lib,
/// which is not on the default search path.
const PATHS: [&str; 3] = ["/run/opengl-driver/lib/libnvidia-ml.so.1", "libnvidia-ml.so.1", "libnvidia-ml.so"];

impl Api {
    fn load() -> Result<Api, String> {
        unsafe {
            let lib = PATHS
                .iter()
                .map(|p| {
                    let c = std::ffi::CString::new(*p).unwrap();
                    libc::dlopen(c.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL)
                })
                .find(|h| !h.is_null())
                .ok_or_else(|| "libnvidia-ml not found".to_string())?;
            let sym = |n: &str| -> Result<*mut c_void, String> {
                let c = std::ffi::CString::new(n).unwrap();
                let p = libc::dlsym(lib, c.as_ptr());
                if p.is_null() { Err(format!("{n} missing")) } else { Ok(p) }
            };
            let init: unsafe extern "C" fn() -> Ret = std::mem::transmute(sym("nvmlInit_v2")?);
            let r = init();
            if r != 0 {
                let err: unsafe extern "C" fn(Ret) -> *const c_char = std::mem::transmute(sym("nvmlErrorString")?);
                let msg = CStr::from_ptr(err(r)).to_string_lossy().into_owned();
                libc::dlclose(lib);
                return Err(format!("nvmlInit: {msg}"));
            }
            Ok(Api {
                _lib: lib,
                device_count: std::mem::transmute(sym("nvmlDeviceGetCount_v2")?),
                handle: std::mem::transmute(sym("nvmlDeviceGetHandleByIndex_v2")?),
                name: std::mem::transmute(sym("nvmlDeviceGetName")?),
                utilization: std::mem::transmute(sym("nvmlDeviceGetUtilizationRates")?),
                memory: std::mem::transmute(sym("nvmlDeviceGetMemoryInfo")?),
                temperature: std::mem::transmute(sym("nvmlDeviceGetTemperature")?),
                power: std::mem::transmute(sym("nvmlDeviceGetPowerUsage")?),
                clock: std::mem::transmute(sym("nvmlDeviceGetClockInfo")?),
                events: sym("nvmlDeviceGetCurrentClocksEventReasons")
                    .or_else(|_| sym("nvmlDeviceGetCurrentClocksThrottleReasons"))
                    .ok()
                    .map(|p| std::mem::transmute(p)),
            })
        }
    }
}

/// NVML sampler: per GPU utilisation, memory, temperature, power, clocks and clock-event bits.
#[derive(Default)]
pub struct Nvml {
    api: Option<Api>,
    last_try: Option<Instant>,
    last_error: Option<String>,
}

impl Nvml {
    /// The error from the last failed start, if NVML is not running.
    pub fn error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }
}

impl Sampler for Nvml {
    fn name(&self) -> &'static str {
        "nvml"
    }
    fn sample(&mut self, out: &mut Vec<Metric>) {
        if cfg!(target_os = "macos") {
            return;
        }
        if self.api.is_none() && self.last_try.is_none_or(|t| t.elapsed() >= RETRY) {
            self.last_try = Some(Instant::now());
            match Api::load() {
                Ok(a) => {
                    self.api = Some(a);
                    self.last_error = None;
                }
                Err(e) => self.last_error = Some(e),
            }
        }
        out.push(Metric::new("anvesana_nvml_up", "1 when NVML is running; 0 when it failed to start (see the daemon's log)", self.api.is_some() as u8 as f64));
        let Some(a) = &self.api else { return };
        unsafe {
            let mut n: c_uint = 0;
            if (a.device_count)(&mut n) != 0 {
                return;
            }
            for i in 0..n {
                let mut d: Dev = std::ptr::null_mut();
                if (a.handle)(i, &mut d) != 0 {
                    continue;
                }
                let mut buf = [0 as c_char; 96];
                let name = if (a.name)(d, buf.as_mut_ptr(), buf.len() as c_uint) == 0 {
                    CStr::from_ptr(buf.as_ptr()).to_string_lossy().into_owned()
                } else {
                    String::new()
                };
                let gpu = i.to_string();
                let m = |n: &'static str, h: &'static str, v: f64| Metric::new(n, h, v).label("gpu", gpu.clone()).label("name", name.clone());
                let mut u = Utilization::default();
                if (a.utilization)(d, &mut u) == 0 {
                    out.push(m("anvesana_gpu_utilization_ratio", "GPU busy fraction (NVML)", u.gpu as f64 / 100.0));
                }
                let mut mem = Memory::default();
                if (a.memory)(d, &mut mem) == 0 {
                    out.push(m("anvesana_gpu_memory_bytes", "GPU memory, total and used", mem.total as f64).label("kind", "total"));
                    out.push(m("anvesana_gpu_memory_bytes", "GPU memory, total and used", mem.used as f64).label("kind", "used"));
                }
                let mut v: c_uint = 0;
                if (a.temperature)(d, 0, &mut v) == 0 {
                    out.push(m("anvesana_gpu_temperature_celsius", "GPU temperature", v as f64));
                }
                if (a.power)(d, &mut v) == 0 {
                    out.push(m("anvesana_gpu_power_watts", "GPU power draw", v as f64 / 1000.0));
                }
                for (ty, label) in [(0, "graphics"), (1, "sm"), (2, "memory")] {
                    if (a.clock)(d, ty, &mut v) == 0 {
                        out.push(m("anvesana_gpu_clock_hertz", "GPU clocks", v as f64 * 1e6).label("clock", label));
                    }
                }
                if let Some(ev) = a.events {
                    let mut bits: c_ulonglong = 0;
                    if ev(d, &mut bits) == 0 {
                        out.push(m("anvesana_gpu_clock_event_reasons", "NVML clock-event (throttle) reason bitmask", bits as f64));
                    }
                }
            }
        }
    }
}
