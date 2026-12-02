//! EXP-20261127-jtq8tp: what IOReport and `pmgr` give an unprivileged process on this Mac.
//! Prints every channel of the energy, CPU, GPU and power-state groups over one interval
//! (format, unit, value or state residencies), the `pmgr` voltage-state tables, and the cost of
//! one sample.
//!   cargo run --release -p anvesana-monitor --example ioreport-probe -- [seconds]

#[cfg(target_os = "macos")]
fn main() {
    use anvesana_monitor::ioreport::{Subscription, pmgr_voltage_states};
    let secs: f64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(1.0);
    for (k, v) in pmgr_voltage_states() {
        println!("pmgr {k}: {v:?}");
    }
    let groups = [("Energy Model", None), ("CPU Stats", None), ("GPU Stats", None), ("PMP", None)];
    let mut s = Subscription::new(&groups).expect("subscribe");
    s.delta();
    std::thread::sleep(std::time::Duration::from_secs_f64(secs));
    let t = std::time::Instant::now();
    let (chs, dt) = s.delta().expect("sample");
    let cost = t.elapsed();
    println!("interval {dt:.3} s, {} channels, sample+delta {:.2} ms", chs.len(), cost.as_secs_f64() * 1e3);
    for c in chs {
        if c.format == 2 {
            let st: Vec<String> = c.states.iter().map(|(n, r)| format!("{n}={r}")).collect();
            println!("{} | {} | {} | state | {}", c.group, c.subgroup, c.name, st.join(" "));
        } else {
            println!("{} | {} | {} | f{} {} | {}", c.group, c.subgroup, c.name, c.format, c.unit, c.value);
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("macOS only");
}
