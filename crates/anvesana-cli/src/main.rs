//! `anvesana`: the command-line side of the Rust workspace. `topology` describes the CPU;
//! `probe …` runs the measurements the phase 8 design experiments rest on, printing JSON.

use anvesana_cpu::{clock, latency, rob};
use anvesana_sys::mem::Pages;
use anvesana_sys::placement::{self, Qos};
use anvesana_sys::topology::Topology;
use clap::{Args, Parser, Subcommand};
use serde_json::json;
use std::time::Duration;

#[derive(Parser)]
#[command(name = "anvesana", version, about = "Node benchmarks and CPU microarchitecture characterisation")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// This machine's CPUs, core types, clusters and caches, as JSON.
    Topology,
    /// Measurements behind the phase 8 design experiments.
    #[command(subcommand)]
    Probe(Probe),
}

/// Where the measuring thread runs: a logical CPU (Linux) or a QoS class (macOS).
#[derive(Args, Clone)]
struct Place {
    #[arg(long)]
    cpu: Option<usize>,
    #[arg(long)]
    qos: Option<Qos>,
}

impl Place {
    fn apply(&self) -> serde_json::Value {
        if let Some(c) = self.cpu {
            placement::pin_to_cpu(c).unwrap_or_else(|e| die(&e.to_string()));
            json!({"cpu": c})
        } else if let Some(q) = self.qos {
            placement::set_qos(q).unwrap_or_else(|e| die(&e.to_string()));
            json!({"qos": q})
        } else {
            json!("any")
        }
    }
}

#[derive(Subcommand)]
enum Probe {
    /// Cost and granularity of the time sources, and the counter's rate.
    Timers {
        #[arg(long, default_value_t = 1_000_000)]
        reads: usize,
    },
    /// Core clock from dependent adds after a warm-up: one result per repeat.
    Clock {
        #[command(flatten)]
        place: Place,
        /// Every logical CPU in turn (Linux).
        #[arg(long)]
        all_cpus: bool,
        #[arg(long, default_value_t = 20)]
        repeats: usize,
        #[arg(long, default_value_t = 100_000_000)]
        adds: u64,
        #[arg(long, default_value_t = 200)]
        warmup_ms: u64,
    },
    /// Adds per counted cycle and the clock from the PMU (Linux; root or perf_event_paranoid <= 2).
    PmuClock {
        #[arg(long)]
        cpu: usize,
        #[arg(long, default_value_t = 20)]
        repeats: usize,
        #[arg(long, default_value_t = 100_000_000)]
        adds: u64,
    },
    /// The clock in short slices, starting from idle: how fast it ramps.
    Ramp {
        #[command(flatten)]
        place: Place,
        #[arg(long, default_value_t = 1000)]
        idle_ms: u64,
        #[arg(long, default_value_t = 1000)]
        slice_us: u64,
        #[arg(long, default_value_t = 300)]
        total_ms: u64,
    },
    /// Clock slices from several threads in one QoS class: where macOS puts them.
    Qos {
        #[arg(long)]
        qos: Qos,
        #[arg(long, default_value_t = 1)]
        threads: usize,
        #[arg(long, default_value_t = 30)]
        seconds: u64,
        #[arg(long, default_value_t = 10)]
        slice_ms: u64,
    },
    /// Memory latency against test size by pointer chasing.
    Latency {
        #[command(flatten)]
        place: Place,
        #[arg(long, default_value = "asm")]
        kernel: latency::Kernel,
        /// simple (one cycle over lines) or long (every slot, defeats correlation prefetchers)
        #[arg(long, default_value = "simple")]
        pattern: latency::Pattern,
        /// base or huge
        #[arg(long, default_value = "base")]
        pages: String,
        /// Bytes between chained pointers (default: the topology's line size).
        #[arg(long)]
        stride: Option<usize>,
        #[arg(long, default_value_t = 4096)]
        min: usize,
        #[arg(long, default_value_t = 1 << 30)]
        max: usize,
        #[arg(long, default_value_t = 4)]
        per_octave: usize,
        #[arg(long, default_value_t = 5)]
        repeats: usize,
        #[arg(long, default_value_t = 20)]
        min_ms: u64,
    },
    /// Reorder-window test, built-in or generated at run time.
    Rob {
        #[command(flatten)]
        place: Place,
        /// static or jit
        #[arg(long, default_value = "jit")]
        mode: String,
        /// Filler counts, comma-separated; or a range start:end:step.
        #[arg(long, default_value = "32,256,512")]
        n: String,
        #[arg(long, default_value_t = 256 << 20)]
        region: usize,
        #[arg(long, default_value_t = 5)]
        repeats: usize,
    },
}

fn die(msg: &str) -> ! {
    eprintln!("anvesana: {msg}");
    std::process::exit(2)
}

fn emit(v: serde_json::Value) {
    println!("{v}");
}

fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Topology => {
            let t = Topology::detect().unwrap_or_else(|e| die(&e.to_string()));
            println!("{}", serde_json::to_string_pretty(&t).unwrap());
        }
        Cmd::Probe(p) => probe(p),
    }
}

fn probe(p: Probe) {
    match p {
        Probe::Timers { reads } => emit(json!({
            "probe": "timers",
            "counter_hz": anvesana_sys::timer::counter_hz(),
            "timers": anvesana_sys::timer::timer_costs(reads),
        })),
        Probe::Clock { place, all_cpus, repeats, adds, warmup_ms } => {
            let targets: Vec<Option<usize>> = if all_cpus {
                let t = Topology::detect().unwrap_or_else(|e| die(&e.to_string()));
                t.cpus.iter().map(|c| Some(c.id)).collect()
            } else {
                vec![place.cpu]
            };
            for cpu in targets {
                let where_ = Place { cpu, qos: place.qos }.apply();
                clock::warm_up(Duration::from_millis(warmup_ms));
                let ghz: Vec<f64> = (0..repeats).map(|_| clock::measure_ghz(adds)).collect();
                emit(json!({"probe": "clock", "placement": where_, "adds": adds, "ghz": ghz,
                            "on_cpu": placement::current_cpu()}));
            }
        }
        Probe::PmuClock { cpu, repeats, adds } => {
            placement::pin_to_cpu(cpu).unwrap_or_else(|e| die(&e.to_string()));
            clock::warm_up(Duration::from_millis(200));
            let mut rows = Vec::new();
            for _ in 0..repeats {
                let blocks = adds / clock::BLOCK;
                let c = anvesana_sys::pmu::Cycles::start(cpu).unwrap_or_else(|e| die(&e.to_string()));
                let t0 = std::time::Instant::now();
                std::hint::black_box(clock::add_blocks(blocks));
                let ns = t0.elapsed().as_nanos() as f64;
                let cycles = c.stop() as f64;
                let n = (blocks * clock::BLOCK) as f64;
                rows.push(json!({"adds_per_cycle": n / cycles, "pmu_ghz": cycles / ns, "chain_ghz": n / ns}));
            }
            emit(json!({"probe": "pmu-clock", "cpu": cpu, "adds": adds, "repeats": rows}));
        }
        Probe::Ramp { place, idle_ms, slice_us, total_ms } => {
            let where_ = place.apply();
            std::thread::sleep(Duration::from_millis(idle_ms));
            let s = clock::slices(Duration::from_micros(slice_us), Duration::from_millis(total_ms));
            emit(json!({"probe": "ramp", "placement": where_, "idle_ms": idle_ms, "slices": s}));
        }
        Probe::Qos { qos, threads, seconds, slice_ms } => {
            let handles: Vec<_> = (0..threads)
                .map(|_| {
                    std::thread::spawn(move || {
                        placement::set_qos(qos).unwrap_or_else(|e| die(&e.to_string()));
                        clock::slices(Duration::from_millis(slice_ms), Duration::from_secs(seconds))
                    })
                })
                .collect();
            let per_thread: Vec<Vec<(f64, f64)>> = handles.into_iter().map(|h| h.join().unwrap()).collect();
            emit(json!({"probe": "qos", "qos": qos, "threads": threads, "slice_ms": slice_ms,
                        "slices": per_thread}));
        }
        Probe::Latency { place, kernel, pattern, pages, stride, min, max, per_octave, repeats, min_ms } => {
            let where_ = place.apply();
            let topo = Topology::detect().unwrap_or_else(|e| die(&e.to_string()));
            let stride = stride.unwrap_or(topo.line_bytes as usize);
            let pages = match pages.as_str() {
                "base" => Pages::Base,
                "huge" => Pages::Huge,
                _ => die("--pages is base or huge"),
            };
            let mut chase = latency::Chase::new(max, stride, pages).unwrap_or_else(|e| die(&e.to_string()));
            let huge = chase.buffer().huge_bytes();
            let mut points = Vec::new();
            for size in latency::sizes(min, max, per_octave, stride) {
                let start = chase.link_pattern(size, 0x5eed ^ size as u64, pattern);
                let ns = latency::ns_per_load(start, kernel, Duration::from_millis(min_ms), repeats);
                points.push(json!([size, ns]));
            }
            emit(json!({"probe": "latency", "placement": where_, "kernel": kernel, "pattern": pattern, "pages": pages,
                        "huge_bytes": huge, "stride": stride, "page_bytes": topo.page_bytes,
                        "on_cpu": placement::current_cpu(), "points": points}));
        }
        Probe::Rob { place, mode, n, region, repeats } => rob_probe(place, &mode, &n, region, repeats),
    }
}

#[cfg(target_arch = "aarch64")]
fn rob_probe(place: Place, mode: &str, n: &str, region: usize, repeats: usize) {
    let where_ = place.apply();
    let ns: Vec<usize> = if let Some((a, rest)) = n.split_once(':') {
        let (b, step) = rest.split_once(':').unwrap_or((rest, "1"));
        let p = |s: &str| s.parse::<usize>().unwrap_or_else(|_| die("bad --n"));
        (p(a)..=p(b)).step_by(p(step)).collect()
    } else {
        n.split(',').map(|s| s.parse().unwrap_or_else(|_| die("bad --n"))).collect()
    };
    let topo = Topology::detect().unwrap_or_else(|e| die(&e.to_string()));
    let mut chase = latency::Chase::new(region, topo.line_bytes as usize, Pages::Base)
        .unwrap_or_else(|e| die(&e.to_string()));
    let a = chase.link(region, 1);
    // The second chain starts half a lap ahead on the same cycle: the two never meet.
    let lap = region / topo.line_bytes as usize;
    let b = latency::chase(a, (lap / 2 / 16 * 16) as u64, latency::Kernel::Asm);
    let mut points = Vec::new();
    let mut keep = Vec::new();
    for n in ns {
        let mut emit_us = 0.0;
        let f: rob::RobFn = match mode {
            "static" => rob::statik::get(n).unwrap_or_else(|| die("static has only 32, 256, 512")),
            "jit" => {
                let t0 = std::time::Instant::now();
                let buf = anvesana_sys::exec::ExecBuffer::new(&rob::generate(n)).unwrap_or_else(|e| die(&e.to_string()));
                emit_us = t0.elapsed().as_nanos() as f64 / 1e3;
                let f = unsafe { std::mem::transmute::<*const u8, rob::RobFn>(buf.entry()) };
                keep.push(buf);
                f
            }
            _ => die("--mode is static or jit"),
        };
        let t = rob::ns_per_iteration(f, a, b, Duration::from_millis(50), repeats);
        points.push(json!([n, t, emit_us]));
    }
    emit(json!({"probe": "rob", "placement": where_, "mode": mode, "region": region, "points": points}));
}

#[cfg(not(target_arch = "aarch64"))]
fn rob_probe(_: Place, _: &str, _: &str, _: usize, _: usize) {
    die("the reorder-window probe is aarch64-only so far")
}
