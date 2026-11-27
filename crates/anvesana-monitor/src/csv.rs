//! `telemetry.csv` rows with the columns of `src/anvesana/hw/monitor.py`, so a run's CSV reads
//! the same whichever monitor wrote it. Values come from one sample's metrics; a column the
//! node cannot fill stays empty.

use crate::Metric;

pub const COLUMNS: [&str; 22] = [
    "timestamp_iso", "elapsed_sec", "cpu_util_pct", "soc_temp_c", "ram_used_gb", "ram_total_gb", "ram_pct",
    "gpu_util_pct", "gpu_mem_used_mb", "gpu_mem_total_mb", "gpu_temp_c", "gpu_power_w", "gpu_clock_mhz",
    "npu_temp_c", "npu_power_w",
    "cpu_freq_mhz", "thermal_max_c", "gpu_sm_clock_mhz", "gpu_mem_clock_mhz", "gpu_throttle_reasons", "phase", "on_ac",
];

fn find(ms: &[Metric], name: &str, labels: &[(&str, &str)]) -> Option<f64> {
    ms.iter()
        .find(|m| m.name == name && labels.iter().all(|(k, v)| m.labels.iter().any(|(mk, mv)| mk == k && mv == v)))
        .map(|m| m.value)
}

fn f(v: Option<f64>, digits: usize) -> String {
    v.map(|x| format!("{x:.digits$}")).unwrap_or_default()
}

/// One row for a sample taken `elapsed` seconds into the run, at local time `iso`.
pub fn row(ms: &[Metric], iso: &str, elapsed: f64, phase: &str) -> Vec<String> {
    let total = find(ms, "anvesana_memory_bytes", &[("kind", "total")]);
    let avail = find(ms, "anvesana_memory_bytes", &[("kind", "available")]);
    let used = total.zip(avail).map(|(t, a)| t - a);
    let freqs: Vec<f64> = ms.iter().filter(|m| m.name == "anvesana_cpu_frequency_hertz").map(|m| m.value).collect();
    let temps = ms.iter().filter(|m| m.name == "anvesana_temperature_celsius");
    let soc = temps
        .clone()
        .find(|m| m.labels.iter().any(|(k, v)| *k == "sensor" && v.to_lowercase().contains("soc")))
        .map(|m| m.value)
        .or_else(|| find(ms, "anvesana_temperature_max_celsius", &[]));
    let g = |name: &str, extra: &[(&str, &str)]| {
        let mut l = vec![("gpu", "0")];
        l.extend_from_slice(extra);
        find(ms, name, &l)
    };
    vec![
        iso.to_string(),
        format!("{elapsed:.2}"),
        f(find(ms, "anvesana_cpu_utilization_ratio", &[("cpu", "all")]).map(|v| v * 100.0), 1),
        f(soc, 1),
        f(used.map(|b| b / (1u64 << 30) as f64), 2),
        f(total.map(|b| b / (1u64 << 30) as f64), 2),
        f(used.zip(total).map(|(u, t)| u / t * 100.0), 1),
        f(g("anvesana_gpu_utilization_ratio", &[]).map(|v| v * 100.0), 0),
        f(g("anvesana_gpu_memory_bytes", &[("kind", "used")]).map(|b| b / (1u64 << 20) as f64), 0),
        f(g("anvesana_gpu_memory_bytes", &[("kind", "total")]).map(|b| b / (1u64 << 20) as f64), 0),
        f(g("anvesana_gpu_temperature_celsius", &[]), 0),
        f(g("anvesana_gpu_power_watts", &[]), 2),
        f(g("anvesana_gpu_clock_hertz", &[("clock", "graphics")]).map(|h| h / 1e6), 0),
        // The NPU columns come from Windows, where it enumerates as NVML device 1.
        String::new(),
        String::new(),
        f((!freqs.is_empty()).then(|| freqs.iter().sum::<f64>() / freqs.len() as f64 / 1e6), 0),
        f(find(ms, "anvesana_temperature_max_celsius", &[]), 1),
        f(g("anvesana_gpu_clock_hertz", &[("clock", "sm")]).map(|h| h / 1e6), 0),
        f(g("anvesana_gpu_clock_hertz", &[("clock", "memory")]).map(|h| h / 1e6), 0),
        f(g("anvesana_gpu_clock_event_reasons", &[]), 0),
        phase.to_string(),
        f(find(ms, "anvesana_ac_online", &[]), 0),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_fills_known_columns_and_leaves_the_rest_empty() {
        let ms = vec![
            Metric::new("anvesana_cpu_utilization_ratio", "", 0.25).label("cpu", "all"),
            Metric::new("anvesana_memory_bytes", "", 16.0 * (1u64 << 30) as f64).label("kind", "total"),
            Metric::new("anvesana_memory_bytes", "", 12.0 * (1u64 << 30) as f64).label("kind", "available"),
            Metric::new("anvesana_temperature_max_celsius", "", 45.25),
            Metric::new("anvesana_ac_online", "", 1.0),
        ];
        let r = row(&ms, "t", 1.5, "warmup");
        assert_eq!(r.len(), COLUMNS.len());
        assert_eq!(r[2], "25.0");
        assert_eq!((r[4].as_str(), r[5].as_str(), r[6].as_str()), ("4.00", "16.00", "25.0"));
        assert_eq!(r[3], "45.2"); // no SoC zone: the hottest zone, as hw/telemetry.py does
        assert_eq!(r[7], "");
        assert_eq!((r[20].as_str(), r[21].as_str()), ("warmup", "1"));
    }
}
