//! Linux samplers: `/proc/stat`, `/proc/meminfo`, cpufreq, thermal zones, hwmon and
//! power_supply in sysfs, all readable without root (RUN-20261127-jtz7v9).

use crate::{Metric, Sampler};
use std::fs;
use std::path::{Path, PathBuf};

fn read_trim(p: &Path) -> Option<String> {
    fs::read_to_string(p).ok().map(|s| s.trim().to_string())
}

fn read_num(p: &Path) -> Option<f64> {
    read_trim(p)?.parse().ok()
}

/// Temperatures outside this range are sensor errors: curiosity has zones reporting 603 and
/// 2192 °C (RUN-20261127-jtz7v9).
pub const PLAUSIBLE_C: std::ops::RangeInclusive<f64> = -40.0..=150.0;

/// CPU utilisation from `/proc/stat` deltas (total and per CPU) and each CPU's clock.
#[derive(Default)]
pub struct Cpu {
    last: Vec<(String, u64, u64)>,
}

impl Sampler for Cpu {
    fn name(&self) -> &'static str {
        "cpu"
    }
    fn sample(&mut self, out: &mut Vec<Metric>) {
        let Ok(stat) = fs::read_to_string("/proc/stat") else { return };
        let mut now = Vec::new();
        for line in stat.lines().filter(|l| l.starts_with("cpu")) {
            let mut it = line.split_whitespace();
            let name = it.next().unwrap_or("").to_string();
            let v: Vec<u64> = it.filter_map(|x| x.parse().ok()).collect();
            if v.len() < 5 {
                continue;
            }
            // idle + iowait are idle; everything else is busy.
            let idle = v[3] + v[4];
            let total: u64 = v.iter().take(8).sum();
            now.push((name, total, idle));
        }
        for (name, total, idle) in &now {
            if let Some((_, t0, i0)) = self.last.iter().find(|(n, _, _)| n == name) {
                let dt = total.saturating_sub(*t0) as f64;
                if dt > 0.0 {
                    let busy = 1.0 - idle.saturating_sub(*i0) as f64 / dt;
                    let m = Metric::new("anvesana_cpu_utilization_ratio", "Fraction of time busy since the last sample", busy);
                    out.push(match name.strip_prefix("cpu").filter(|s| !s.is_empty()) {
                        Some(id) => m.label("cpu", id),
                        None => m.label("cpu", "all"),
                    });
                }
            }
        }
        self.last = now;
        if let Ok(rd) = fs::read_dir("/sys/devices/system/cpu") {
            let mut cpus: Vec<(usize, PathBuf)> = rd
                .flatten()
                .filter_map(|e| {
                    let n = e.file_name().to_string_lossy().strip_prefix("cpu")?.parse().ok()?;
                    Some((n, e.path()))
                })
                .collect();
            cpus.sort();
            for (id, p) in cpus {
                if let Some(khz) = read_num(&p.join("cpufreq/scaling_cur_freq")) {
                    out.push(Metric::new("anvesana_cpu_frequency_hertz", "Nominal clock: performance-state frequency (Linux scaling_cur_freq; macOS IOReport residency x pmgr table, above the effective clock under a cap, RUN-20261202-rr3pxd)", khz * 1e3).label("cpu", id.to_string()));
                }
            }
        }
    }
}

/// `/proc/meminfo`: total and available.
pub struct Memory;

impl Sampler for Memory {
    fn name(&self) -> &'static str {
        "memory"
    }
    fn sample(&mut self, out: &mut Vec<Metric>) {
        let Ok(s) = fs::read_to_string("/proc/meminfo") else { return };
        for (key, kind) in [("MemTotal:", "total"), ("MemAvailable:", "available")] {
            if let Some(kb) = s.lines().find(|l| l.starts_with(key)).and_then(|l| l.split_whitespace().nth(1)).and_then(|v| v.parse::<f64>().ok()) {
                out.push(Metric::new("anvesana_memory_bytes", "Memory, total and available", kb * 1024.0).label("kind", kind));
            }
        }
    }
}

/// Thermal zones: `type` and `temp` (millidegrees), implausible values dropped.
pub struct Thermal {
    zones: Vec<(String, String, PathBuf)>,
}

impl Thermal {
    pub fn detect(ignore: &[String]) -> Thermal {
        let mut zones = Vec::new();
        if let Ok(rd) = fs::read_dir("/sys/class/thermal") {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if !name.starts_with("thermal_zone") || ignore.contains(&name) {
                    continue;
                }
                let kind = read_trim(&e.path().join("type")).unwrap_or_default();
                zones.push((name, kind, e.path().join("temp")));
            }
        }
        zones.sort();
        Thermal { zones }
    }
}

impl Sampler for Thermal {
    fn name(&self) -> &'static str {
        "thermal"
    }
    fn sample(&mut self, out: &mut Vec<Metric>) {
        let mut max: Option<f64> = None;
        for (zone, kind, path) in &self.zones {
            let Some(c) = read_num(path).map(|m| m / 1000.0) else { continue };
            if !PLAUSIBLE_C.contains(&c) {
                continue;
            }
            max = Some(max.map_or(c, |m| m.max(c)));
            out.push(Metric::new("anvesana_temperature_celsius", "A temperature sensor", c).label("source", "thermal").label("sensor", format!("{zone}:{kind}")));
        }
        if let Some(m) = max {
            out.push(Metric::new("anvesana_temperature_max_celsius", "The hottest plausible thermal zone", m));
        }
    }
}

/// hwmon temperatures that are not thermal-zone mirrors (`acpitz*`), and fans.
pub struct Hwmon {
    temps: Vec<(String, PathBuf)>,
    fans: Vec<(String, PathBuf)>,
}

impl Hwmon {
    pub fn detect() -> Hwmon {
        let (mut temps, mut fans) = (Vec::new(), Vec::new());
        if let Ok(rd) = fs::read_dir("/sys/class/hwmon") {
            for e in rd.flatten() {
                let dev = read_trim(&e.path().join("name")).unwrap_or_default();
                if dev.starts_with("acpitz") {
                    continue;
                }
                let Ok(files) = fs::read_dir(e.path()) else { continue };
                for f in files.flatten() {
                    let fname = f.file_name().to_string_lossy().to_string();
                    let Some(base) = fname.strip_suffix("_input") else { continue };
                    let label = read_trim(&e.path().join(format!("{base}_label"))).unwrap_or_else(|| base.to_string());
                    if base.starts_with("temp") {
                        temps.push((format!("{dev}:{label}"), f.path()));
                    } else if base.starts_with("fan") {
                        fans.push((format!("{dev}:{label}"), f.path()));
                    }
                }
            }
        }
        temps.sort();
        fans.sort();
        Hwmon { temps, fans }
    }
}

impl Sampler for Hwmon {
    fn name(&self) -> &'static str {
        "hwmon"
    }
    fn sample(&mut self, out: &mut Vec<Metric>) {
        for (name, p) in &self.temps {
            if let Some(c) = read_num(p).map(|m| m / 1000.0).filter(|c| PLAUSIBLE_C.contains(c)) {
                out.push(Metric::new("anvesana_temperature_celsius", "A temperature sensor", c).label("source", "hwmon").label("sensor", name.clone()));
            }
        }
        for (name, p) in &self.fans {
            if let Some(v) = read_num(p) {
                out.push(Metric::new("anvesana_fan_speed", "Fan speed as the driver reports it (rpm, or a level)", v).label("fan", name.clone()));
            }
        }
    }
}

/// AC state (any online `Mains` supply) and battery power (voltage x current, or power_now).
pub struct PowerSupply {
    mains: Vec<PathBuf>,
    batteries: Vec<(String, PathBuf)>,
}

impl PowerSupply {
    pub fn detect() -> PowerSupply {
        let (mut mains, mut batteries) = (Vec::new(), Vec::new());
        if let Ok(rd) = fs::read_dir("/sys/class/power_supply") {
            for e in rd.flatten() {
                let kind = read_trim(&e.path().join("type")).unwrap_or_default();
                let name = e.file_name().to_string_lossy().to_string();
                match kind.as_str() {
                    "Mains" => mains.push(e.path()),
                    // Skip device batteries (a pen's HID battery has no voltage).
                    "Battery" if e.path().join("voltage_now").exists() => batteries.push((name, e.path())),
                    _ => {}
                }
            }
        }
        PowerSupply { mains, batteries }
    }
}

impl Sampler for PowerSupply {
    fn name(&self) -> &'static str {
        "power_supply"
    }
    fn sample(&mut self, out: &mut Vec<Metric>) {
        if !self.mains.is_empty() {
            let on = self.mains.iter().any(|p| read_num(&p.join("online")) == Some(1.0));
            out.push(Metric::new("anvesana_ac_online", "1 on mains power, 0 on battery", on as u8 as f64));
        }
        for (name, p) in &self.batteries {
            let watts = read_num(&p.join("power_now")).map(|uw| uw / 1e6).or_else(|| {
                let v = read_num(&p.join("voltage_now"))?;
                let a = read_num(&p.join("current_now"))?;
                Some(v * a / 1e12)
            });
            if let Some(w) = watts {
                out.push(Metric::new("anvesana_battery_power_watts", "Battery charge or discharge power", w).label("battery", name.clone()));
            }
            if let Some(c) = read_num(&p.join("capacity")) {
                out.push(Metric::new("anvesana_battery_capacity_ratio", "Battery charge", c / 100.0).label("battery", name.clone()));
            }
        }
    }
}
