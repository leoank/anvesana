//! What the CPU is made of: logical CPUs grouped into core types and clusters, with their caches.
//! Linux reads sysfs (`/sys/devices/system/cpu`); macOS reads `sysctl hw.perflevel*`, which
//! describes core types but not which logical CPU is which, so its CPUs carry no `id` mapping
//! to anything the OS lets a thread choose.

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Cache {
    pub level: u32,
    /// "Data", "Instruction" or "Unified".
    pub kind: String,
    pub size_bytes: u64,
    pub line_bytes: Option<u64>,
    pub ways: Option<u32>,
    /// Logical CPUs sharing this cache (Linux); on macOS the number of CPUs sharing it.
    pub shared_with: Vec<usize>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Cpu {
    pub id: usize,
    /// "Cortex-X925", "Cortex-A725", "Performance", "Efficiency", or "unknown-<midr>".
    pub core_type: String,
    pub midr: Option<u64>,
    pub max_khz: Option<u64>,
    pub cluster: Option<u64>,
    pub caches: Vec<Cache>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Topology {
    pub os: &'static str,
    pub arch: &'static str,
    pub model: Option<String>,
    pub page_bytes: u64,
    /// The coherency line size the OS reports for the outermost cache (128 B on Apple).
    pub line_bytes: u64,
    pub cpus: Vec<Cpu>,
    /// Whether a thread can be pinned to one of `cpus` by its `id`.
    pub pinnable: bool,
}

impl Topology {
    /// Core types in the order first seen, with their logical CPUs.
    pub fn core_types(&self) -> Vec<(String, Vec<usize>)> {
        let mut out: Vec<(String, Vec<usize>)> = Vec::new();
        for c in &self.cpus {
            match out.iter_mut().find(|(t, _)| *t == c.core_type) {
                Some((_, ids)) => ids.push(c.id),
                None => out.push((c.core_type.clone(), vec![c.id])),
            }
        }
        out
    }

    pub fn detect() -> std::io::Result<Topology> {
        #[cfg(target_os = "linux")]
        return linux::detect();
        #[cfg(target_os = "macos")]
        return macos::detect();
        #[allow(unreachable_code)]
        Err(std::io::Error::other("topology: unsupported OS"))
    }
}

/// Arm Ltd. core names by MIDR part number (implementer 0x41).
#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
fn arm_core_name(midr: u64) -> String {
    let implementer = (midr >> 24) & 0xff;
    let part = (midr >> 4) & 0xfff;
    let name = match (implementer, part) {
        (0x41, 0xd05) => "Cortex-A55",
        (0x41, 0xd0b) => "Cortex-A76",
        (0x41, 0xd0c) => "Neoverse-N1",
        (0x41, 0xd40) => "Neoverse-V1",
        (0x41, 0xd41) => "Cortex-A78",
        (0x41, 0xd44) => "Cortex-X1",
        (0x41, 0xd46) => "Cortex-A510",
        (0x41, 0xd47) => "Cortex-A710",
        (0x41, 0xd48) => "Cortex-X2",
        (0x41, 0xd49) => "Neoverse-N2",
        (0x41, 0xd4d) => "Cortex-A715",
        (0x41, 0xd4e) => "Cortex-X3",
        (0x41, 0xd4f) => "Neoverse-V2",
        (0x41, 0xd80) => "Cortex-A520",
        (0x41, 0xd81) => "Cortex-A720",
        (0x41, 0xd82) => "Cortex-X4",
        (0x41, 0xd84) => "Neoverse-V3",
        (0x41, 0xd85) => "Cortex-X925",
        (0x41, 0xd87) => "Cortex-A725",
        (0x41, 0xd8e) => "Neoverse-N3",
        (0x51, 0x001) => "Oryon",
        _ => return format!("unknown-{midr:#x}"),
    };
    name.to_string()
}

/// "64K", "2048K", "16M" -> bytes.
#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
fn parse_size(s: &str) -> Option<u64> {
    let s = s.trim();
    let (num, mult) = match s.chars().last()? {
        'K' => (&s[..s.len() - 1], 1u64 << 10),
        'M' => (&s[..s.len() - 1], 1 << 20),
        'G' => (&s[..s.len() - 1], 1 << 30),
        _ => (s, 1),
    };
    num.parse::<u64>().ok().map(|n| n * mult)
}

/// "0-4,10" -> [0, 1, 2, 3, 4, 10].
#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
pub(crate) fn parse_list(s: &str) -> Vec<usize> {
    let mut out = Vec::new();
    for part in s.trim().split(',').filter(|p| !p.is_empty()) {
        match part.split_once('-') {
            Some((a, b)) => {
                if let (Ok(a), Ok(b)) = (a.parse::<usize>(), b.parse::<usize>()) {
                    out.extend(a..=b)
                }
            }
            None => out.extend(part.parse::<usize>().ok()),
        }
    }
    out
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use std::fs;
    use std::path::Path;

    fn read(p: impl AsRef<Path>) -> Option<String> {
        fs::read_to_string(p).ok().map(|s| s.trim().to_string())
    }

    pub fn detect() -> std::io::Result<Topology> {
        let root = Path::new("/sys/devices/system/cpu");
        let mut cpus = Vec::new();
        for id in parse_list(&read(root.join("online")).unwrap_or_default()) {
            let d = root.join(format!("cpu{id}"));
            let midr = read(d.join("regs/identification/midr_el1"))
                .and_then(|s| u64::from_str_radix(s.trim_start_matches("0x"), 16).ok());
            let core_type = match midr {
                Some(m) => arm_core_name(m),
                None => x86_core_type(id),
            };
            let mut caches = Vec::new();
            for k in 0.. {
                let c = d.join(format!("cache/index{k}"));
                if !c.exists() {
                    break;
                }
                caches.push(Cache {
                    level: read(c.join("level")).and_then(|s| s.parse().ok()).unwrap_or(0),
                    kind: read(c.join("type")).unwrap_or_default(),
                    size_bytes: read(c.join("size")).and_then(|s| parse_size(&s)).unwrap_or(0),
                    line_bytes: read(c.join("coherency_line_size")).and_then(|s| s.parse().ok()),
                    ways: read(c.join("ways_of_associativity")).and_then(|s| s.parse().ok()),
                    shared_with: parse_list(&read(c.join("shared_cpu_list")).unwrap_or_default()),
                });
            }
            cpus.push(Cpu {
                id,
                core_type,
                midr,
                max_khz: read(d.join("cpufreq/cpuinfo_max_freq")).and_then(|s| s.parse().ok()),
                cluster: read(d.join("topology/cluster_id")).and_then(|s| s.parse().ok()),
                caches,
            });
        }
        let line_bytes = cpus
            .first()
            .and_then(|c| c.caches.iter().filter_map(|k| k.line_bytes).max())
            .unwrap_or(64);
        Ok(Topology {
            os: "linux",
            arch: std::env::consts::ARCH,
            model: read("/sys/firmware/devicetree/base/model")
                .or_else(|| read("/sys/class/dmi/id/product_name")),
            page_bytes: unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as u64,
            line_bytes,
            cpus,
            pinnable: true,
        })
    }

    /// x86 hybrid parts: Intel's P- and E-cores differ in max frequency and L2; without a
    /// MIDR the core type is named after the max frequency until a CPUID leaf is read.
    fn x86_core_type(id: usize) -> String {
        let khz = read(format!("/sys/devices/system/cpu/cpu{id}/cpufreq/cpuinfo_max_freq"));
        format!("x86-{}", khz.unwrap_or_else(|| "unknown".into()))
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use super::*;
    use std::ffi::CString;

    fn sysctl_u64(name: &str) -> Option<u64> {
        let c = CString::new(name).ok()?;
        let mut v: u64 = 0;
        let mut len = std::mem::size_of::<u64>();
        let r = unsafe {
            libc::sysctlbyname(c.as_ptr(), &mut v as *mut u64 as *mut _, &mut len, std::ptr::null_mut(), 0)
        };
        // Some values are 32-bit; the little-endian low bytes are right either way.
        (r == 0).then_some(if len == 4 { v & 0xffff_ffff } else { v })
    }

    fn sysctl_str(name: &str) -> Option<String> {
        let c = CString::new(name).ok()?;
        let mut buf = [0u8; 256];
        let mut len = buf.len();
        let r = unsafe {
            libc::sysctlbyname(c.as_ptr(), buf.as_mut_ptr() as *mut _, &mut len, std::ptr::null_mut(), 0)
        };
        (r == 0).then(|| String::from_utf8_lossy(&buf[..len.saturating_sub(1)]).into_owned())
    }

    pub fn detect() -> std::io::Result<Topology> {
        let levels = sysctl_u64("hw.nperflevels").unwrap_or(1);
        let line = sysctl_u64("hw.cachelinesize").unwrap_or(128);
        let mut cpus = Vec::new();
        for l in 0..levels {
            let p = format!("hw.perflevel{l}");
            let name = sysctl_str(&format!("{p}.name")).unwrap_or_else(|| format!("perflevel{l}"));
            let n = sysctl_u64(&format!("{p}.logicalcpu")).unwrap_or(0);
            let per_l2 = sysctl_u64(&format!("{p}.cpusperl2")).unwrap_or(n);
            let mut caches = Vec::new();
            for (level, kind, key) in [(1, "Data", "l1dcachesize"), (1, "Instruction", "l1icachesize"), (2, "Unified", "l2cachesize")] {
                if let Some(size) = sysctl_u64(&format!("{p}.{key}")) {
                    caches.push(Cache {
                        level,
                        kind: kind.into(),
                        size_bytes: size,
                        line_bytes: Some(line),
                        ways: None,
                        shared_with: vec![if level == 2 { per_l2 as usize } else { 1 }],
                    });
                }
            }
            for _ in 0..n {
                cpus.push(Cpu {
                    id: cpus.len(),
                    core_type: name.clone(),
                    midr: None,
                    max_khz: None,
                    cluster: None,
                    caches: caches.clone(),
                });
            }
        }
        Ok(Topology {
            os: "macos",
            arch: std::env::consts::ARCH,
            model: sysctl_str("machdep.cpu.brand_string"),
            page_bytes: unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as u64,
            line_bytes: line,
            cpus,
            pinnable: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sizes_and_lists() {
        assert_eq!(parse_size("64K"), Some(65536));
        assert_eq!(parse_size("16384K"), Some(16 << 20));
        assert_eq!(parse_list("0-4,10,12-13"), vec![0, 1, 2, 3, 4, 10, 12, 13]);
    }

    #[test]
    fn names_n1x_cores() {
        assert_eq!(arm_core_name(0x410fd851), "Cortex-X925");
        assert_eq!(arm_core_name(0x410fd871), "Cortex-A725");
    }

    #[test]
    fn detects_this_machine() {
        let t = Topology::detect().unwrap();
        assert!(t.page_bytes >= 4096);
        // A Nix build sandbox can hide the CPU list in sysfs (ghost001's does): nothing to
        // list then, which is not a failure of detection.
        if cfg!(target_os = "linux") && !std::path::Path::new("/sys/devices/system/cpu/online").exists() {
            return;
        }
        assert!(!t.cpus.is_empty());
    }
}
