//! Telemetry sampling and the monitoring daemon (phase 9, ADR-0022). Samplers read what the
//! OS gives an unprivileged process (EXP-20261127-jtq8tp); [`prom`] renders a sample in the
//! Prometheus text format for `/metrics`, and [`csv`] writes the `telemetry.csv` columns of
//! `src/anvesana/hw/monitor.py` for benchmark runs.

pub mod csv;
pub mod daemon;
#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod ioreport;
#[cfg(target_os = "macos")]
pub mod macos;
pub mod nvml;
pub mod prom;

use std::time::Instant;

/// One value of a metric family: `name{labels} value`.
#[derive(Debug, Clone, PartialEq)]
pub struct Metric {
    pub name: &'static str,
    pub help: &'static str,
    pub labels: Vec<(&'static str, String)>,
    pub value: f64,
}

impl Metric {
    pub fn new(name: &'static str, help: &'static str, value: f64) -> Metric {
        Metric { name, help, labels: Vec::new(), value }
    }
    pub fn label(mut self, k: &'static str, v: impl Into<String>) -> Metric {
        self.labels.push((k, v.into()));
        self
    }
}

/// A source of metrics. `sample` appends what it could read; a source that fails leaves its
/// metrics out rather than reporting zeros.
pub trait Sampler: Send {
    fn name(&self) -> &'static str;
    fn sample(&mut self, out: &mut Vec<Metric>);
}

/// Every sampler this OS has. `ignore_zones` names Linux thermal zones (`thermal_zone1`) whose
/// readings are not temperatures; a range check cannot catch them all (curiosity's zone 2
/// drifts through 60-130 °C, EXP-20261202-rff1ca).
pub fn samplers(ignore_zones: &[String]) -> Vec<Box<dyn Sampler>> {
    let _ = ignore_zones;
    let mut v: Vec<Box<dyn Sampler>> = Vec::new();
    #[cfg(target_os = "linux")]
    {
        v.push(Box::new(linux::Cpu::default()));
        v.push(Box::new(linux::Memory));
        v.push(Box::new(linux::Thermal::detect(ignore_zones)));
        v.push(Box::new(linux::Hwmon::detect()));
        v.push(Box::new(linux::PowerSupply::detect()));
    }
    #[cfg(target_os = "macos")]
    {
        v.push(Box::new(macos::Cpu::default()));
        v.push(Box::new(macos::Memory));
        v.push(Box::new(macos::Power));
        v.push(Box::new(macos::Temps::new()));
        v.push(Box::new(macos::IoReport::new()));
    }
    v.push(Box::new(nvml::Nvml::default()));
    v
}

/// One pass over every sampler, with each sampler's own duration as a metric.
pub fn sample_all(samplers: &mut [Box<dyn Sampler>]) -> Vec<Metric> {
    let mut out = Vec::new();
    for s in samplers.iter_mut() {
        let t0 = Instant::now();
        s.sample(&mut out);
        out.push(
            Metric::new("anvesana_sampler_duration_seconds", "Time one sampler took for one sample", t0.elapsed().as_secs_f64())
                .label("sampler", s.name()),
        );
    }
    out
}
