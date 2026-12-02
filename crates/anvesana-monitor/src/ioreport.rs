//! IOReport, the private macOS library behind `powermetrics`' energy and residency figures,
//! loaded with `dlopen` (it lives in the dyld shared cache, and the SDK has no stub for it).
//! A subscription to some channel groups is sampled twice; the delta's channels carry energy
//! counters (simple integers with a unit) or state residencies (a time per performance state).
//! `pmgr` in the IO registry holds the frequency of each performance state.
//! EXP-20261127-jtq8tp.

use std::ffi::{CStr, c_char, c_void};

type Ref = *const c_void;

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(cf: Ref);
    fn CFStringCreateWithCString(alloc: Ref, s: *const c_char, encoding: u32) -> Ref;
    fn CFStringGetCString(s: Ref, buf: *mut c_char, size: isize, encoding: u32) -> u8;
    fn CFDictionaryGetValue(d: Ref, key: Ref) -> Ref;
    fn CFDictionaryCreateMutableCopy(alloc: Ref, cap: isize, d: Ref) -> Ref;
    fn CFArrayGetCount(a: Ref) -> isize;
    fn CFArrayGetValueAtIndex(a: Ref, i: isize) -> Ref;
    fn CFDataGetLength(d: Ref) -> isize;
    fn CFDataGetBytePtr(d: Ref) -> *const u8;
    fn CFGetTypeID(cf: Ref) -> usize;
    fn CFDataGetTypeID() -> usize;
}

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOServiceMatching(name: *const c_char) -> Ref;
    fn IOServiceGetMatchingServices(port: u32, matching: Ref, it: *mut u32) -> i32;
    fn IOIteratorNext(it: u32) -> u32;
    fn IORegistryEntryGetName(entry: u32, name: *mut c_char) -> i32;
    fn IORegistryEntryCreateCFProperty(entry: u32, key: Ref, alloc: Ref, opts: u32) -> Ref;
    fn IOObjectRelease(o: u32) -> i32;
}

const UTF8: u32 = 0x0800_0100;

pub fn cfstr(s: &str) -> Ref {
    let c = std::ffi::CString::new(s).unwrap();
    unsafe { CFStringCreateWithCString(std::ptr::null(), c.as_ptr(), UTF8) }
}

pub fn string(s: Ref) -> String {
    if s.is_null() {
        return String::new();
    }
    let mut buf = [0 as c_char; 256];
    unsafe {
        if CFStringGetCString(s, buf.as_mut_ptr(), buf.len() as isize, UTF8) == 0 {
            return String::new();
        }
        CStr::from_ptr(buf.as_ptr()).to_string_lossy().into_owned()
    }
}

/// IOReport's functions, resolved at run time.
struct Lib {
    copy_channels_in_group: unsafe extern "C" fn(Ref, Ref, u64, u64, u64) -> Ref,
    merge_channels: unsafe extern "C" fn(Ref, Ref, Ref),
    create_subscription: unsafe extern "C" fn(Ref, Ref, *mut Ref, u64, Ref) -> Ref,
    create_samples: unsafe extern "C" fn(Ref, Ref, Ref) -> Ref,
    create_samples_delta: unsafe extern "C" fn(Ref, Ref, Ref) -> Ref,
    group: unsafe extern "C" fn(Ref) -> Ref,
    subgroup: unsafe extern "C" fn(Ref) -> Ref,
    name: unsafe extern "C" fn(Ref) -> Ref,
    unit: unsafe extern "C" fn(Ref) -> Ref,
    format: unsafe extern "C" fn(Ref) -> i32,
    integer: unsafe extern "C" fn(Ref, i32) -> i64,
    state_count: unsafe extern "C" fn(Ref) -> i32,
    state_name: unsafe extern "C" fn(Ref, i32) -> Ref,
    residency: unsafe extern "C" fn(Ref, i32) -> i64,
}

impl Lib {
    fn load() -> Result<Lib, String> {
        unsafe {
            let h = libc::dlopen(c"/usr/lib/libIOReport.dylib".as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL);
            if h.is_null() {
                return Err("libIOReport not found".into());
            }
            let sym = |n: &CStr| -> Result<*mut c_void, String> {
                let p = libc::dlsym(h, n.as_ptr());
                if p.is_null() { Err(format!("{} missing", n.to_string_lossy())) } else { Ok(p) }
            };
            Ok(Lib {
                copy_channels_in_group: std::mem::transmute(sym(c"IOReportCopyChannelsInGroup")?),
                merge_channels: std::mem::transmute(sym(c"IOReportMergeChannels")?),
                create_subscription: std::mem::transmute(sym(c"IOReportCreateSubscription")?),
                create_samples: std::mem::transmute(sym(c"IOReportCreateSamples")?),
                create_samples_delta: std::mem::transmute(sym(c"IOReportCreateSamplesDelta")?),
                group: std::mem::transmute(sym(c"IOReportChannelGetGroup")?),
                subgroup: std::mem::transmute(sym(c"IOReportChannelGetSubGroup")?),
                name: std::mem::transmute(sym(c"IOReportChannelGetChannelName")?),
                unit: std::mem::transmute(sym(c"IOReportChannelGetUnitLabel")?),
                format: std::mem::transmute(sym(c"IOReportChannelGetFormat")?),
                integer: std::mem::transmute(sym(c"IOReportSimpleGetIntegerValue")?),
                state_count: std::mem::transmute(sym(c"IOReportStateGetCount")?),
                state_name: std::mem::transmute(sym(c"IOReportStateGetNameForIndex")?),
                residency: std::mem::transmute(sym(c"IOReportStateGetResidency")?),
            })
        }
    }
}

/// One channel of a delta.
#[derive(Debug, Clone)]
pub struct Channel {
    pub group: String,
    pub subgroup: String,
    pub name: String,
    pub unit: String,
    /// IOReport's format: 1 simple (an integer), 2 state (residencies).
    pub format: i32,
    pub value: i64,
    /// (state name, residency in IOReport ticks) for state channels.
    pub states: Vec<(String, i64)>,
}

/// A subscription to some channel groups. Not thread-safe; owned by the sampling thread.
pub struct Subscription {
    lib: Lib,
    sub: Ref,
    channels: Ref,
    last: Option<(Ref, std::time::Instant)>,
}

unsafe impl Send for Subscription {}

impl Subscription {
    /// Subscribe to these (group, optional subgroup) pairs.
    pub fn new(groups: &[(&str, Option<&str>)]) -> Result<Subscription, String> {
        let lib = Lib::load()?;
        unsafe {
            let mut merged: Ref = std::ptr::null();
            for (g, sg) in groups {
                let gs = cfstr(g);
                let sgs = sg.map(cfstr).unwrap_or(std::ptr::null());
                let ch = (lib.copy_channels_in_group)(gs, sgs, 0, 0, 0);
                CFRelease(gs);
                if !sgs.is_null() {
                    CFRelease(sgs);
                }
                if ch.is_null() {
                    continue;
                }
                if merged.is_null() {
                    merged = ch;
                } else {
                    (lib.merge_channels)(merged, ch, std::ptr::null());
                    CFRelease(ch);
                }
            }
            if merged.is_null() {
                return Err("no IOReport channels in these groups".into());
            }
            let channels = CFDictionaryCreateMutableCopy(std::ptr::null(), 0, merged);
            CFRelease(merged);
            let mut subbed: Ref = std::ptr::null();
            let sub = (lib.create_subscription)(std::ptr::null(), channels, &mut subbed, 0, std::ptr::null());
            if sub.is_null() {
                CFRelease(channels);
                return Err("IOReportCreateSubscription failed".into());
            }
            if !subbed.is_null() {
                CFRelease(subbed);
            }
            Ok(Subscription { lib, sub, channels, last: None })
        }
    }

    /// Take a sample; return the channels changed since the previous one and the seconds
    /// between them (None on the first call).
    pub fn delta(&mut self) -> Option<(Vec<Channel>, f64)> {
        let l = &self.lib;
        unsafe {
            let now = (l.create_samples)(self.sub, self.channels, std::ptr::null());
            if now.is_null() {
                return None;
            }
            let t = std::time::Instant::now();
            let Some((prev, t0)) = self.last.replace((now, t)) else { return None };
            let d = (l.create_samples_delta)(prev, now, std::ptr::null());
            CFRelease(prev);
            if d.is_null() {
                return None;
            }
            let key = cfstr("IOReportChannels");
            let arr = CFDictionaryGetValue(d, key);
            CFRelease(key);
            let mut out = Vec::new();
            if !arr.is_null() {
                for i in 0..CFArrayGetCount(arr) {
                    let c = CFArrayGetValueAtIndex(arr, i);
                    let format = (l.format)(c);
                    let mut ch = Channel {
                        group: string((l.group)(c)),
                        subgroup: string((l.subgroup)(c)),
                        name: string((l.name)(c)),
                        unit: string((l.unit)(c)).trim().to_string(),
                        format,
                        value: 0,
                        states: Vec::new(),
                    };
                    if format == 1 {
                        ch.value = (l.integer)(c, 0);
                    } else if format == 2 {
                        for s in 0..(l.state_count)(c) {
                            ch.states.push((string((l.state_name)(c, s)), (l.residency)(c, s)));
                        }
                    }
                    out.push(ch);
                }
            }
            CFRelease(d);
            Some((out, (t - t0).as_secs_f64()))
        }
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        unsafe {
            if let Some((s, _)) = self.last.take() {
                CFRelease(s);
            }
            CFRelease(self.channels);
            CFRelease(self.sub);
        }
    }
}

/// The `voltage-states*` tables of the `pmgr` device: property name -> (frequency, voltage)
/// pairs as stored (the frequency unit differs between chip generations).
pub fn pmgr_voltage_states() -> Vec<(String, Vec<(u32, u32)>)> {
    let mut out = Vec::new();
    unsafe {
        let mut it = 0u32;
        if IOServiceGetMatchingServices(0, IOServiceMatching(c"AppleARMIODevice".as_ptr()), &mut it) != 0 {
            return out;
        }
        loop {
            let e = IOIteratorNext(it);
            if e == 0 {
                break;
            }
            let mut name = [0 as c_char; 128];
            IORegistryEntryGetName(e, name.as_mut_ptr());
            if CStr::from_ptr(name.as_ptr()).to_bytes() == b"pmgr" {
                for k in 0..64 {
                    for suffix in ["", "-sram"] {
                        let key_s = format!("voltage-states{k}{suffix}");
                        let key = cfstr(&key_s);
                        let v = IORegistryEntryCreateCFProperty(e, key, std::ptr::null(), 0);
                        CFRelease(key);
                        if v.is_null() {
                            continue;
                        }
                        if CFGetTypeID(v) == CFDataGetTypeID() {
                            let n = CFDataGetLength(v) as usize;
                            let b = std::slice::from_raw_parts(CFDataGetBytePtr(v), n);
                            let pairs = b
                                .chunks_exact(8)
                                .map(|c| (u32::from_le_bytes(c[0..4].try_into().unwrap()), u32::from_le_bytes(c[4..8].try_into().unwrap())))
                                .collect();
                            out.push((key_s, pairs));
                        }
                        CFRelease(v);
                    }
                }
            }
            IOObjectRelease(e);
        }
        IOObjectRelease(it);
    }
    out
}
