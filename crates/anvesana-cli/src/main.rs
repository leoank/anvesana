//! `anvesana`: the command-line side of the Rust workspace. `topology` describes the CPU;
//! `characterise` measures it and writes a characterisation record with its HTML report
//! (ADR-0020); `probe …` runs the measurements the phase 8 design experiments rest on,
//! printing JSON.

use anvesana_cpu::{clock, latency, rob};
use anvesana_sys::mem::Pages;
use anvesana_sys::placement::{self, Qos};
use anvesana_sys::topology::Topology;
use clap::{Args, Parser, Subcommand};
use serde_json::json;
use std::path::PathBuf;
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
    /// Characterise the CPU: write a record and its report to the results store (ADR-0020).
    Characterise(Characterise),
    /// Sample this node's sensors: serve them on /metrics, write telemetry.csv, or print once
    /// (ADR-0022).
    Monitor(MonitorArgs),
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
    /// Core-to-core latency between pairs of CPUs (Linux), one-way ns per pair.
    C2c {
        /// Pairs as a:b, comma-separated.
        #[arg(long)]
        pairs: String,
        /// Waiting threads retry at once instead of pausing (Chips and Cheese's form).
        #[arg(long)]
        no_pause: bool,
        #[arg(long, default_value_t = 200_000)]
        round_trips: u64,
        #[arg(long, default_value_t = 5)]
        repeats: usize,
        #[arg(long, default_value_t = 50)]
        warm_up_ms: u64,
    },
    /// Bandwidth of one thread over one size, clock-checked (ADR-0026).
    Bandwidth {
        #[command(flatten)]
        place: Place,
        /// read, read-single (ldr q instead of ldp q), write or copy
        #[arg(long, default_value = "read")]
        op: anvesana_cpu::bandwidth::Op,
        /// Footprint in bytes; comma-separated for several.
        #[arg(long, default_value = "32768")]
        size: String,
        #[arg(long, default_value_t = 9)]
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
        /// Pages of the chased region: base or huge (THP on Linux).
        #[arg(long, default_value = "base")]
        pages: String,
        /// Filler kind for jit mode: nop, int-add, fp-add, int-dep, fp-dep, load, store.
        #[arg(long, default_value = "nop")]
        filler: rob::Filler,
        /// As `characterise ooo` does: free each N's code before the next (its address may
        /// be reused), carry the chases on across N, and probe the clock around each repeat.
        #[arg(long)]
        drop_code: bool,
        #[arg(long)]
        carry: bool,
        #[arg(long)]
        clock_check: bool,
        #[arg(long, default_value_t = 50)]
        min_ms: u64,
    },
}

#[derive(Args)]
struct MonitorArgs {
    /// Serve /metrics on this address (host:port).
    #[arg(long)]
    listen: Option<String>,
    /// Seconds between samples.
    #[arg(long, default_value_t = 5.0)]
    interval: f64,
    /// Write telemetry.csv rows (the columns of hw/monitor.py) to this file.
    #[arg(long)]
    csv: Option<PathBuf>,
    /// Stop after this many seconds.
    #[arg(long)]
    duration: Option<f64>,
    /// A file whose contents label each CSV row's phase.
    #[arg(long)]
    phase_file: Option<PathBuf>,
    /// Stop when this file appears.
    #[arg(long)]
    stop_file: Option<PathBuf>,
    /// A benchmark run's id: `/metrics` then serves only `anvesana_bench_phase{run, phase}`
    /// (the phase from --phase-file), for the run-overlay dashboard.
    #[arg(long)]
    run_id: Option<String>,
    /// A Linux thermal zone whose reading is not a temperature (`thermal_zone1`); repeatable.
    #[arg(long = "ignore-zone")]
    ignore_zones: Vec<String>,
    /// Take two samples a second apart, print the second in the Prometheus format and exit.
    #[arg(long)]
    once: bool,
}

fn monitor(a: MonitorArgs) {
    use anvesana_monitor as mon;
    let host = anvesana_sys::host::hostname();
    let info = vec![
        // `hostname`, not `machine`: the scraper adds `machine` to every series (ADR-0028), and
        // a clash would be renamed `exported_machine`.
        ("hostname", host.split('.').next().unwrap_or(&host).to_string()),
        ("version", env!("CARGO_PKG_VERSION").to_string()),
        ("kernel", anvesana_sys::host::kernel().unwrap_or_default()),
    ];
    if a.once {
        let mut ss = mon::samplers(&a.ignore_zones);
        mon::sample_all(&mut ss);
        std::thread::sleep(Duration::from_secs(1));
        print!("{}", mon::prom::render(&mon::sample_all(&mut ss)));
        return;
    }
    if a.listen.is_none() && a.csv.is_none() {
        die("give --listen, --csv or --once");
    }
    let cfg = mon::daemon::Config {
        listen: a.listen,
        interval: Duration::from_secs_f64(a.interval),
        csv: a.csv,
        duration: a.duration.map(Duration::from_secs_f64),
        phase_file: a.phase_file,
        stop_file: a.stop_file,
        ignore_zones: a.ignore_zones,
        run_id: a.run_id,
        info,
    };
    mon::daemon::run(cfg).unwrap_or_else(|e| die(&e.to_string()));
}

/// Every test, in the order they run.
const TESTS: [&str; 15] = ["clock", "latency", "latency-base-pages", "bandwidth", "bandwidth-mt", "c2c", "ooo", "tlb", "forwarding", "btb", "ras", "direction", "loaded-latency", "fetch", "instructions"];

#[derive(Args)]
struct Characterise {
    /// Tests to run: clock, latency, latency-base-pages, bandwidth, bandwidth-mt, c2c, ooo, tlb, forwarding, btb, ras, direction, loaded-latency, fetch, instructions (default: all).
    tests: Vec<String>,
    /// Machine id for the record (default: the host name).
    #[arg(long)]
    machine: Option<String>,
    /// Results store (default: $ANVESANA_RESULTS_DIR, else ~/anvesana-results).
    #[arg(long)]
    store: Option<PathBuf>,
    /// Write the record into this directory instead of the store.
    #[arg(long)]
    out: Option<PathBuf>,
    /// A smoke run: sizes to 64 MiB, one per doubling, 3 repeats.
    #[arg(long)]
    quick: bool,
    /// Largest test size in bytes.
    #[arg(long)]
    max: Option<usize>,
    #[arg(long)]
    repeats: Option<usize>,
    /// Keep only the targets whose label contains this text (`bandwidth-mt` uses its own thread
    /// groups regardless). On macOS, the E-core pass runs as `taskpolicy -c background anvesana
    /// characterise --target Efficiency <tests without bandwidth-mt>` (ADR-0027).
    #[arg(long)]
    target: Option<String>,
    /// Only render report.html again for an existing record (its directory or characterise.json).
    #[arg(long)]
    report: Option<PathBuf>,
}

fn characterise(c: Characterise) {
    use anvesana_cpu::characterise as ch;
    if let Some(path) = c.report {
        let r = anvesana_core::Record::load(&path).unwrap_or_else(|e| die(&e.to_string()));
        let dir = if path.is_dir() { path } else { path.parent().map(|p| p.to_path_buf()).unwrap_or_default() };
        std::fs::write(dir.join("report.html"), anvesana_core::report::html(&r)).unwrap_or_else(|e| die(&e.to_string()));
        eprintln!("{}", dir.join("report.html").display());
        return;
    }
    let tests: Vec<String> = if c.tests.is_empty() { TESTS.iter().map(|s| s.to_string()).collect() } else { c.tests };
    if let Some(bad) = tests.iter().find(|t| !TESTS.contains(&t.as_str())) {
        die(&format!("unknown test {bad:?} (one of {})", TESTS.join(", ")));
    }
    let mut opts = if c.quick { ch::Options::quick() } else { ch::Options::default() };
    if let Some(m) = c.max {
        opts.max_bytes = m;
    }
    if let Some(r) = c.repeats {
        opts.repeats = r;
    }
    let topo = Topology::detect().unwrap_or_else(|e| die(&e.to_string()));
    let host = anvesana_sys::host::hostname();
    let machine = c.machine.unwrap_or_else(|| host.split('.').next().unwrap_or(&host).to_string());
    let (stamp, iso) = anvesana_sys::host::local_now();
    let os = anvesana_sys::host::os_tag();
    let mut rec = anvesana_core::Record {
        schema: anvesana_core::SCHEMA,
        id: format!("{machine}_{stamp}_{os}"),
        machine,
        hostname: host,
        os: os.into(),
        kernel: anvesana_sys::host::kernel(),
        anvesana_version: env!("CARGO_PKG_VERSION").into(),
        started_at: iso,
        finished_at: None,
        command: std::env::args().collect(),
        topology: serde_json::to_value(&topo).unwrap(),
        tests: Vec::new(),
    };
    let dir = c.out.unwrap_or_else(|| rec.dir(&anvesana_core::store_root(c.store.as_deref())));
    let mut targets = ch::targets(&topo);
    if let Some(want) = &c.target {
        targets.retain(|t| t.label.contains(want.as_str()));
        if targets.is_empty() {
            die(&format!("no target's label contains {want:?}"));
        }
    }
    eprintln!("anvesana characterise -> {}", dir.display());
    eprintln!("targets: {}", targets.iter().map(|t| t.label.as_str()).collect::<Vec<_>>().join(", "));
    for name in TESTS.iter().filter(|t| tests.iter().any(|x| x == *t)) {
        eprintln!("{name} ...");
        let test = match *name {
            "clock" => ch::clocks(&topo, &targets, &opts),
            "latency" => ch::latency(&topo, &targets, Pages::Huge, &opts),
            "latency-base-pages" => ch::latency(&topo, &targets, Pages::Base, &opts),
            "bandwidth" => ch::bandwidth(&topo, &targets, &opts),
            "bandwidth-mt" => ch::bandwidth_mt(&topo, &opts),
            "c2c" => ch::core_to_core(&topo, &opts),
            "ooo" => ch::ooo(&topo, &targets, &opts),
            "tlb" => ch::tlb(&topo, &targets, &opts),
            "forwarding" => ch::forwarding(&targets, &opts),
            "btb" => ch::btb(&targets, &opts),
            "ras" => ch::ras(&targets, &opts),
            "direction" => ch::direction(&targets, &opts),
            "loaded-latency" => ch::loaded_latency(&topo, &opts),
            "fetch" => ch::fetch(&targets, &opts),
            "instructions" => ch::instructions(&targets, &opts),
            _ => unreachable!(),
        };
        eprintln!("{name}: {:.0} s{}", test.seconds, test.unsupported.as_ref().map(|u| format!(", not run: {u}")).unwrap_or_default());
        for n in &test.notes {
            eprintln!("  {n}");
        }
        rec.tests.push(test);
        // Written after every test, so an interrupted run keeps what it measured.
        rec.write(&dir).unwrap_or_else(|e| die(&e.to_string()));
    }
    rec.finished_at = Some(anvesana_sys::host::local_now().1);
    rec.write(&dir).unwrap_or_else(|e| die(&e.to_string()));
    println!("{}", dir.display());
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
        Cmd::Characterise(c) => characterise(c),
        Cmd::Monitor(m) => monitor(m),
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
        Probe::C2c { pairs, no_pause, round_trips, repeats, warm_up_ms } => {
            use anvesana_cpu::bandwidth::Placement as P;
            let mut out = Vec::new();
            for pair in pairs.split(',') {
                let (a, b) = pair.split_once(':').unwrap_or_else(|| die("--pairs is a:b,c:d"));
                let (a, b): (usize, usize) = (a.parse().unwrap_or_else(|_| die("bad cpu")), b.parse().unwrap_or_else(|_| die("bad cpu")));
                let (ns, spread) = anvesana_cpu::c2c::one_way_ns(P::Cpu(a), P::Cpu(b), round_trips, repeats, 0, Duration::from_millis(warm_up_ms), !no_pause)
                    .unwrap_or_else(|e| die(&e.to_string()));
                out.push(json!({"from": a, "to": b, "ns": ns, "spread": spread}));
            }
            emit(json!({"probe": "c2c", "pause": !no_pause, "round_trips": round_trips, "pairs": out}));
        }
        Probe::Bandwidth { place, op, size, repeats, min_ms } => {
            let pl = match (place.cpu, place.qos) {
                (Some(c), _) => anvesana_cpu::bandwidth::Placement::Cpu(c),
                (None, Some(q)) => anvesana_cpu::bandwidth::Placement::Qos(q),
                _ => anvesana_cpu::bandwidth::Placement::Any,
            };
            let pages = if cfg!(target_os = "linux") { Pages::Huge } else { Pages::Base };
            let tol = if cfg!(target_os = "linux") { 0.02 } else { 0.15 };
            let cfg = anvesana_cpu::bandwidth::Config { op, pages, shared: false, min_time: Duration::from_millis(min_ms), repeats, clock_tolerance: Some(tol) };
            let mut points = Vec::new();
            for s in size.split(',') {
                let bytes: usize = s.parse().unwrap_or_else(|_| die("bad --size"));
                let r = anvesana_cpu::bandwidth::measure(bytes, &[pl], cfg).unwrap_or_else(|e| die(&e.to_string()));
                let ghz = r.ghz.unwrap_or(f64::NAN);
                points.push(json!({"bytes": bytes, "gbps": r.value, "ghz": ghz, "bytes_per_cycle": r.value / ghz,
                                   "spread": r.spread, "kept": r.kept, "dropped": r.dropped}));
            }
            emit(json!({"probe": "bandwidth", "placement": {"cpu": place.cpu, "qos": place.qos}, "op": op, "points": points}));
        }
        Probe::Rob { place, mode, n, region, repeats, pages, filler, drop_code, carry, clock_check, min_ms } => {
            let pages = match pages.as_str() {
                "base" => Pages::Base,
                "huge" => Pages::Huge,
                _ => die("--pages is base or huge"),
            };
            let how = RobHow { drop_code, carry, clock_check, min_time: Duration::from_millis(min_ms) };
            rob_probe(place, &mode, &n, region, repeats, pages, filler, how)
        }
    }
}

/// How `probe rob` runs each N; the defaults are the probe's own way, the flags `characterise ooo`'s.
struct RobHow {
    drop_code: bool,
    carry: bool,
    clock_check: bool,
    min_time: Duration,
}

#[cfg(target_arch = "aarch64")]
#[allow(clippy::too_many_arguments)]
fn rob_probe(place: Place, mode: &str, n: &str, region: usize, repeats: usize, pages: Pages, filler: rob::Filler, how: RobHow) {
    let where_ = place.apply();
    let ns: Vec<usize> = if let Some((a, rest)) = n.split_once(':') {
        let (b, step) = rest.split_once(':').unwrap_or((rest, "1"));
        let p = |s: &str| s.parse::<usize>().unwrap_or_else(|_| die("bad --n"));
        (p(a)..=p(b)).step_by(p(step)).collect()
    } else {
        n.split(',').map(|s| s.parse().unwrap_or_else(|_| die("bad --n"))).collect()
    };
    let topo = Topology::detect().unwrap_or_else(|e| die(&e.to_string()));
    // Long pattern: the simple chain is learnt by a prefetcher on X925 and A725 (ADR-0023).
    let (chase, a, b) = rob::chains(region, topo.line_bytes as usize, pages).unwrap_or_else(|e| die(&e.to_string()));
    let huge = chase.buffer().huge_bytes();
    let mut points = Vec::new();
    let mut keep = Vec::new();
    let check = how.clock_check.then(|| anvesana_cpu::clock::Check::calibrate(Duration::from_millis(200), if cfg!(target_os = "linux") { 0.02 } else { 0.15 }));
    let mut st = rob::State::new(a, b);
    for n in ns {
        let mut emit_us = 0.0;
        let f: rob::RobFn = match mode {
            "static" => rob::statik::get(n).unwrap_or_else(|| die("static has only 32, 256, 512")),
            "jit" => {
                let t0 = std::time::Instant::now();
                let buf = anvesana_sys::exec::ExecBuffer::new(&rob::generate_with(filler, n)).unwrap_or_else(|e| die(&e.to_string()));
                emit_us = t0.elapsed().as_nanos() as f64 / 1e3;
                let f = unsafe { std::mem::transmute::<*const u8, rob::RobFn>(buf.entry()) };
                keep.push(buf);
                f
            }
            _ => die("--mode is static or jit"),
        };
        if !how.carry {
            st = rob::State::new(a, b);
        }
        let iters = rob::iterations_for(f, &mut st, how.min_time);
        let r = anvesana_cpu::clock::repeat(check.as_ref(), repeats, || rob::time_call(f, &mut st, iters));
        points.push(json!([n, r.value, emit_us]));
        if how.drop_code {
            keep.clear();
        }
    }
    emit(json!({"probe": "rob", "placement": where_, "mode": mode, "filler": filler, "pages": pages, "huge_bytes": huge,
                "drop_code": how.drop_code, "carry": how.carry, "clock_check": how.clock_check, "min_ms": how.min_time.as_millis() as u64,
                "region": region, "points": points}));
}

#[cfg(not(target_arch = "aarch64"))]
#[allow(clippy::too_many_arguments)]
fn rob_probe(_: Place, _: &str, _: &str, _: usize, _: usize, _: Pages, _: rob::Filler, _: RobHow) {
    die("the reorder-window probe is aarch64-only so far")
}
