//! The daemon: a sampling thread every `interval`, a `/metrics` HTTP endpoint serving the last
//! sample (ADR-0022), and optionally a `telemetry.csv` row per sample for benchmark runs.

use crate::{Metric, prom, sample_all, samplers};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub struct Config {
    /// `host:port` to serve `/metrics` on; none for CSV only.
    pub listen: Option<String>,
    pub interval: Duration,
    /// CSV output (the columns of `hw/monitor.py`).
    pub csv: Option<PathBuf>,
    /// Stop after this long (CSV runs); none to run until stopped.
    pub duration: Option<Duration>,
    /// A file whose contents label each CSV row's phase.
    pub phase_file: Option<PathBuf>,
    /// Stop when this file appears.
    pub stop_file: Option<PathBuf>,
    /// A benchmark run's id. With it, `/metrics` serves only the run's phase,
    /// `anvesana_bench_phase{run, phase} 1`, for the run-overlay dashboard: the node's own
    /// metrics come from the always-on daemon.
    pub run_id: Option<String>,
    /// Thermal zones to leave out (see [`crate::samplers`]).
    pub ignore_zones: Vec<String>,
    /// Labels for `anvesana_info`: machine, version, kernel.
    pub info: Vec<(&'static str, String)>,
}

/// Local time for CSV rows (`YYYY-MM-DDTHH:MM:SS.mmm`, as Python's isoformat).
fn local_iso_ms() -> String {
    let mut tv: libc::timeval = unsafe { std::mem::zeroed() };
    unsafe { libc::gettimeofday(&mut tv, std::ptr::null_mut()) };
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&tv.tv_sec, &mut tm) };
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec,
        tv.tv_usec / 1000
    )
}

/// Runs until the duration ends, the stop file appears, or (serving) forever.
pub fn run(cfg: Config) -> std::io::Result<()> {
    let page = Arc::new(Mutex::new(String::from("# no sample yet\n")));
    if let Some(addr) = &cfg.listen {
        match TcpListener::bind(addr) {
            Ok(listener) => {
                let page = page.clone();
                std::thread::spawn(move || serve(listener, page));
            }
            // A benchmark run keeps its CSV when the port is taken.
            Err(e) if cfg.csv.is_some() => eprintln!("anvesana monitor: not serving on {addr}: {e}"),
            Err(e) => return Err(e),
        }
    }
    let mut csv = match &cfg.csv {
        Some(p) => {
            let mut f = std::fs::File::create(p)?;
            writeln!(f, "{}", crate::csv::COLUMNS.join(","))?;
            Some(f)
        }
        None => None,
    };
    let mut ss = samplers(&cfg.ignore_zones);
    // Utilisation is a delta: prime it so the first served sample has it.
    sample_all(&mut ss);
    let t0 = Instant::now();
    let mut next = Instant::now();
    loop {
        next += cfg.interval;
        let now = Instant::now();
        if next > now {
            std::thread::sleep(next - now);
        }
        let elapsed = t0.elapsed();
        if cfg.duration.is_some_and(|d| elapsed >= d) || cfg.stop_file.as_ref().is_some_and(|p| p.exists()) {
            return Ok(());
        }
        let mut ms = sample_all(&mut ss);
        let mut info = Metric::new("anvesana_info", "The monitor's build and host", 1.0);
        for (k, v) in &cfg.info {
            info = info.label(k, v.clone());
        }
        ms.push(info);
        let phase = cfg.phase_file.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).map(|s| s.trim().to_string()).unwrap_or_default();
        *page.lock().unwrap() = match &cfg.run_id {
            Some(run) => prom::render(&[bench_phase(run, &phase)]),
            None => prom::render(&ms),
        };
        if let Some(f) = csv.as_mut() {
            let row = crate::csv::row(&ms, &local_iso_ms(), elapsed.as_secs_f64(), &phase);
            writeln!(f, "{}", row.join(","))?;
            f.flush()?;
        }
    }
}

/// The run's current phase as a metric: one series per (run, phase), present while it lasts.
pub fn bench_phase(run: &str, phase: &str) -> Metric {
    Metric::new("anvesana_bench_phase", "1 while a benchmark run is in this phase", 1.0).label("run", run).label("phase", phase)
}

/// A minimal HTTP/1.1 server: `GET /metrics` returns the last sample, anything else 404.
fn serve(listener: TcpListener, page: Arc<Mutex<String>>) {
    for stream in listener.incoming().flatten() {
        let page = page.clone();
        std::thread::spawn(move || {
            let mut stream = stream;
            let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
            let mut reader = BufReader::new(match stream.try_clone() {
                Ok(s) => s,
                Err(_) => return,
            });
            let mut request = String::new();
            if reader.read_line(&mut request).is_err() {
                return;
            }
            // Drain the headers.
            let mut line = String::new();
            while reader.read_line(&mut line).map(|n| n > 2).unwrap_or(false) {
                line.clear();
            }
            let path = request.split_whitespace().nth(1).unwrap_or("");
            let (status, ctype, body) = if request.starts_with("GET ") && (path == "/metrics" || path.starts_with("/metrics?")) {
                ("200 OK", "text/plain; version=0.0.4; charset=utf-8", page.lock().unwrap().clone())
            } else {
                ("404 Not Found", "text/plain", "anvesana monitor serves /metrics\n".to_string())
            };
            let _ = write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn bench_phase_renders_run_and_phase() {
        let page = crate::prom::render(&[super::bench_phase("rogue_2026-12-02_120000", "cpu")]);
        assert!(page.contains("anvesana_bench_phase{run=\"rogue_2026-12-02_120000\",phase=\"cpu\"} 1"), "{page}");
    }
}
