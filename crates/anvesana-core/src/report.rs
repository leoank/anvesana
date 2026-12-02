//! A characterisation record as one self-contained HTML page: the machine, then per test its
//! curves (inline SVG, size on a log2 axis), its matrices as heatmaps, headline figures and a
//! table of every point. No scripts or styles are fetched; the page works offline.

use crate::{Matrix, Record, Series, Test};
use std::fmt::Write;

/// Categorical slots in fixed order (light, dark); see the dataviz reference palette.
const SLOTS: [(&str, &str); 8] = [
    ("#2a78d6", "#3987e5"),
    ("#eb6834", "#d95926"),
    ("#1baf7a", "#199e70"),
    ("#eda100", "#c98500"),
    ("#e87ba4", "#d55181"),
    ("#008300", "#0ca30c"),
    ("#6250d6", "#9085e9"),
    ("#e34948", "#e66767"),
];
/// Sequential blue, light to dark, for heatmaps.
const SEQ: [&str; 9] = ["#cde2fb", "#b7d3f6", "#9ec5f4", "#86b6ef", "#6da7ec", "#5598e7", "#3987e5", "#2a78d6", "#1c5cab"];

pub fn html(r: &Record) -> String {
    let mut o = String::new();
    let title = format!("{} CPU characterisation", r.machine);
    let _ = write!(
        o,
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{}</title><style>{}</style></head><body><main>",
        esc(&title),
        css()
    );
    let _ = write!(o, "<h1>{}</h1><p class=\"sub\">{}</p>", esc(&title), esc(&r.id));
    machine(&mut o, r);
    for t in &r.tests {
        test(&mut o, t);
    }
    let _ = write!(o, "<div id=\"tip\" role=\"status\"></div><script>{}</script></main></body></html>", JS);
    o
}

fn machine(o: &mut String, r: &Record) {
    let topo = &r.topology;
    let model = topo["model"].as_str().unwrap_or("?");
    let _ = write!(o, "<section><h2>Machine</h2><dl>");
    for (k, v) in [
        ("Machine", r.machine.clone()),
        ("CPU", model.to_string()),
        ("OS", format!("{} {}", r.os, r.kernel.clone().unwrap_or_default())),
        ("Page / line", format!("{} / {} B", topo["page_bytes"], topo["line_bytes"])),
        ("Started", r.started_at.clone()),
        ("anvesana", r.anvesana_version.clone()),
    ] {
        let _ = write!(o, "<dt>{}</dt><dd>{}</dd>", esc(k), esc(&v));
    }
    let _ = write!(o, "</dl>");
    // One row per (cluster, core type): CPUs and caches.
    let mut rows: Vec<(String, String, Vec<u64>, String)> = Vec::new();
    for c in topo["cpus"].as_array().into_iter().flatten() {
        let cl = c["cluster"].as_u64().map(|v| v.to_string()).unwrap_or("-".into());
        let ty = c["core_type"].as_str().unwrap_or("?").to_string();
        let caches = c["caches"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|k| format!("L{} {} {}", k["level"], k["kind"].as_str().unwrap_or("").chars().next().unwrap_or(' '), size(k["size_bytes"].as_f64().unwrap_or(0.0))))
            .collect::<Vec<_>>()
            .join(", ");
        let id = c["id"].as_u64().unwrap_or(0);
        match rows.iter_mut().find(|r| r.0 == cl && r.1 == ty) {
            Some(r) => r.2.push(id),
            None => rows.push((cl, ty, vec![id], caches)),
        }
    }
    let _ = write!(o, "<table><thead><tr><th>Cluster</th><th>Core type</th><th>CPUs</th><th>Caches</th></tr></thead><tbody>");
    for (cl, ty, ids, caches) in rows {
        let ids = ids.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(" ");
        let _ = write!(o, "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>", esc(&cl), esc(&ty), ids, esc(&caches));
    }
    let _ = write!(o, "</tbody></table></section>");
}

fn test(o: &mut String, t: &Test) {
    let _ = write!(o, "<section><h2>{}</h2><p class=\"sub\">{} · method v{} · {:.0} s</p>", esc(&t.title), esc(&t.name), t.method_version, t.seconds);
    if let Some(u) = &t.unsupported {
        let _ = write!(o, "<p class=\"note\">Not run: {}</p></section>", esc(u));
        return;
    }
    for n in &t.notes {
        let _ = write!(o, "<p class=\"note\">{}</p>", esc(n));
    }
    if !t.headline.is_empty() {
        let _ = write!(o, "<div class=\"tiles\">");
        for (k, v) in &t.headline {
            let _ = write!(o, "<div class=\"tile\"><div class=\"k\">{}</div><div class=\"v\">{}</div></div>", esc(k), num(*v));
        }
        let _ = write!(o, "</div>");
    }
    // One chart per (chart, x unit, y unit).
    let mut keys: Vec<(&str, &str, &str)> = Vec::new();
    for s in &t.series {
        let k = (s.chart.as_str(), s.x_unit.as_str(), s.y_unit.as_str());
        if !keys.contains(&k) {
            keys.push(k);
        }
    }
    for (ch, xu, yu) in keys {
        let group: Vec<&Series> = t.series.iter().filter(|s| s.chart == ch && s.x_unit == xu && s.y_unit == yu).collect();
        if !ch.is_empty() {
            let _ = write!(o, "<h3>{}</h3>", esc(ch));
        }
        chart(o, &group, xu, yu);
    }
    for m in &t.matrices {
        heatmap(o, m);
    }
    table(o, t);
    let _ = write!(o, "<details><summary>Parameters</summary><pre>{}</pre></details></section>", esc(&serde_json::to_string_pretty(&t.params).unwrap_or_default()));
}

const W: f64 = 760.0;
const H: f64 = 380.0;
const ML: f64 = 56.0;
const MR: f64 = 110.0;
const MT: f64 = 16.0;
const MB: f64 = 40.0;

fn chart(o: &mut String, series: &[&Series], xu: &str, yu: &str) {
    let pts = || series.iter().flat_map(|s| s.points.iter()).filter(|p| p.y.is_finite() && p.y > 0.0);
    if pts().next().is_none() {
        return;
    }
    // Sizes and page counts span decades: both go on a log2 axis.
    let bytes = xu == "B";
    let logx = bytes || matches!(xu, "pages" | "branches" | "pattern length");
    // Latency spans two decades (1 ns in L1 to over 100 ns in DRAM): a log y axis keeps every level readable.
    let logy = yu == "ns";
    let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for p in pts() {
        x0 = x0.min(p.x);
        x1 = x1.max(p.x);
        y0 = y0.min(p.y);
        y1 = y1.max(p.y);
    }
    let fx = |v: f64| if logx { v.log2() } else { v };
    let fy = |v: f64| if logy { v.log10() } else { v };
    let (ax0, ax1) = (fx(x0), fx(x1).max(fx(x0) + 1.0));
    let (ay0, ay1) = if logy { (y0.log10().floor(), y1.log10().ceil()) } else { (0.0, nice_max(y1)) };
    let px = |v: f64| ML + (fx(v) - ax0) / (ax1 - ax0) * (W - ML - MR);
    let py = |v: f64| H - MB - (fy(v) - ay0) / (ay1 - ay0) * (H - MT - MB);
    let _ = write!(o, "<figure><svg viewBox=\"0 0 {W} {H}\" role=\"img\" aria-label=\"{} against {}\">", esc(yu), esc(xu));
    // Grid and y ticks.
    let yticks: Vec<f64> = if logy {
        let mut v = Vec::new();
        let mut d = ay0 as i32;
        while d as f64 <= ay1 {
            for m in [1.0, 2.0, 5.0] {
                let t = m * 10f64.powi(d);
                if fy(t) <= ay1 + 1e-9 && fy(t) >= ay0 - 1e-9 {
                    v.push(t);
                }
            }
            d += 1;
        }
        v
    } else {
        (0..=5).map(|i| ay1 * i as f64 / 5.0).collect()
    };
    for t in yticks {
        let y = if logy { H - MB - (t.log10() - ay0) / (ay1 - ay0) * (H - MT - MB) } else { py(t.max(1e-12)) };
        let y = if !logy && t == 0.0 { H - MB } else { y };
        let _ = write!(o, "<line class=\"grid\" x1=\"{ML}\" x2=\"{}\" y1=\"{y:.1}\" y2=\"{y:.1}\"/><text class=\"tick\" x=\"{}\" y=\"{:.1}\" text-anchor=\"end\">{}</text>", W - MR, ML - 6.0, y + 4.0, num(t));
    }
    // X ticks: powers of 4 for sizes, else 6 even steps.
    let xticks: Vec<f64> = if logx {
        let mut v = Vec::new();
        let mut e = ax0.ceil() as i32;
        while e as f64 <= ax1 {
            if e % 2 == 0 {
                v.push(2f64.powi(e));
            }
            e += 1;
        }
        v
    } else {
        (0..=6).map(|i| x0 + (x1 - x0) * i as f64 / 6.0).collect()
    };
    for t in xticks {
        let x = px(t);
        let label = if bytes { size(t) } else { num(t) };
        let _ = write!(o, "<text class=\"tick\" x=\"{x:.1}\" y=\"{}\" text-anchor=\"middle\">{}</text>", H - MB + 16.0, esc(&label));
    }
    let _ = write!(
        o,
        "<line class=\"axis\" x1=\"{ML}\" x2=\"{}\" y1=\"{}\" y2=\"{}\"/><text class=\"unit\" x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text><text class=\"unit\" x=\"{ML}\" y=\"{}\" text-anchor=\"start\">{}</text>",
        W - MR,
        H - MB,
        H - MB,
        (ML + W - MR) / 2.0,
        H - 6.0,
        esc(if bytes { "test size" } else { xu }),
        MT - 4.0,
        esc(yu)
    );
    // Lines, then hover targets; direct label at each line's end when there are four or fewer.
    let mut ends: Vec<(f64, usize, String)> = Vec::new();
    for (i, s) in series.iter().enumerate() {
        let slot = i % SLOTS.len();
        let d: Vec<String> = s.points.iter().filter(|p| p.y.is_finite() && p.y > 0.0).map(|p| format!("{:.1},{:.1}", px(p.x), py(p.y))).collect();
        if d.is_empty() {
            continue;
        }
        let _ = write!(o, "<polyline class=\"line s{slot}\" points=\"{}\"/>", d.join(" "));
        for p in s.points.iter().filter(|p| p.y.is_finite() && p.y > 0.0) {
            let mut tip = format!("{} · {}: {} {}", s.name, if bytes { size(p.x) } else { num(p.x) }, num(p.y), yu);
            match (p.ghz.filter(|g| g.is_finite()), yu) {
                (Some(g), "ns") => {
                    let _ = write!(tip, " = {} cycles at {:.2} GHz", num(p.y * g), g);
                }
                (Some(g), "GB/s") => {
                    let _ = write!(tip, " = {} B/cycle at {:.2} GHz", num(p.y / g), g);
                }
                _ => {}
            }
            if let Some(sp) = p.spread {
                let _ = write!(tip, " · spread {:.1} %", sp * 100.0);
            }
            if let Some(dr) = p.dropped.filter(|d| *d > 0) {
                let _ = write!(tip, " · {dr} repeats off-clock dropped");
            }
            let _ = write!(o, "<circle class=\"hit s{slot}\" cx=\"{:.1}\" cy=\"{:.1}\" r=\"6\" data-tip=\"{}\"/>", px(p.x), py(p.y), esc(&tip));
        }
        if let Some(last) = s.points.iter().rev().find(|p| p.y.is_finite() && p.y > 0.0) {
            ends.push((py(last.y), slot, s.name.clone()));
        }
    }
    if series.len() <= 4 {
        // Spread the end labels so they do not overlap.
        ends.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut prev = f64::MIN;
        for (y, _slot, name) in &ends {
            let y = y.max(prev + 13.0);
            prev = y;
            // The right margin holds about 18 characters; the legend has the full name.
            let short: String = if name.chars().count() > 18 { name.chars().take(17).chain(['…']).collect() } else { name.clone() };
            let _ = write!(o, "<text class=\"dl\" x=\"{}\" y=\"{:.1}\">{}</text>", W - MR + 6.0, y + 4.0, esc(&short));
        }
    }
    let _ = write!(o, "</svg><figcaption class=\"legend\">");
    for (i, s) in series.iter().enumerate() {
        let _ = write!(o, "<span><i class=\"sw s{}\"></i>{}</span>", i % SLOTS.len(), esc(&s.name));
    }
    let _ = write!(o, "</figcaption></figure>");
}

fn heatmap(o: &mut String, m: &Matrix) {
    let n = m.cpus.len();
    if n == 0 {
        return;
    }
    let vals: Vec<f64> = m.values.iter().flatten().flatten().copied().filter(|v| v.is_finite()).collect();
    if vals.is_empty() {
        return;
    }
    let lo = vals.iter().copied().fold(f64::MAX, f64::min);
    let hi = vals.iter().copied().fold(f64::MIN, f64::max);
    let cell = (560.0 / n as f64).clamp(14.0, 40.0);
    let off = 44.0;
    let side = off + cell * n as f64;
    let axis = if m.axis.is_empty() { "from row to column" } else { m.axis.as_str() };
    let _ = write!(o, "<figure><figcaption class=\"cap\">{} ({}), {}</figcaption><svg viewBox=\"0 0 {:.0} {:.0}\" role=\"img\" aria-label=\"{}\" class=\"heat\">", esc(&m.name), esc(&m.unit), esc(axis), side + 8.0, side + 8.0, esc(&m.name));
    for (i, c) in m.cpus.iter().enumerate() {
        let p = off + cell * (i as f64 + 0.5);
        let _ = write!(o, "<text class=\"tick\" x=\"{p:.1}\" y=\"{:.1}\" text-anchor=\"middle\">{c}</text><text class=\"tick\" x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\">{c}</text>", off - 8.0, off - 6.0, p + 4.0);
    }
    for (i, row) in m.values.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            let (x, y) = (off + cell * j as f64, off + cell * i as f64);
            match v {
                Some(v) => {
                    let k = if hi > lo { ((v - lo) / (hi - lo) * (SEQ.len() - 1) as f64).round() as usize } else { 0 };
                    let sp = m.spread.get(i).and_then(|r| r.get(j)).copied().flatten();
                    let tip = format!(
                        "{} → {}: {} {}{}",
                        m.cpus[i],
                        m.cpus[j],
                        num(*v),
                        m.unit,
                        sp.map(|s| format!(" · spread {:.1} %", s * 100.0)).unwrap_or_default()
                    );
                    let _ = write!(o, "<rect class=\"cell\" x=\"{x:.1}\" y=\"{y:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{}\" data-tip=\"{}\"/>", cell - 1.0, cell - 1.0, SEQ[k], esc(&tip));
                }
                None => {
                    let _ = write!(o, "<rect class=\"empty\" x=\"{x:.1}\" y=\"{y:.1}\" width=\"{:.1}\" height=\"{:.1}\"/>", cell - 1.0, cell - 1.0);
                }
            }
        }
    }
    // Group boundaries (core type and cluster).
    for i in 1..n {
        if m.groups[i] != m.groups[i - 1] {
            let p = off + cell * i as f64 - 0.5;
            let _ = write!(o, "<line class=\"bound\" x1=\"{p:.1}\" x2=\"{p:.1}\" y1=\"{off}\" y2=\"{side:.1}\"/><line class=\"bound\" y1=\"{p:.1}\" y2=\"{p:.1}\" x1=\"{off}\" x2=\"{side:.1}\"/>");
        }
    }
    let _ = write!(o, "</svg><div class=\"scale\"><span>{}</span>", num(lo));
    for c in SEQ {
        let _ = write!(o, "<i style=\"background:{c}\"></i>");
    }
    let _ = write!(o, "<span>{} {}</span></div></figure>", num(hi), esc(&m.unit));
}

fn table(o: &mut String, t: &Test) {
    if t.series.is_empty() && t.matrices.is_empty() {
        return;
    }
    let _ = write!(o, "<details><summary>Data</summary>");
    for s in &t.series {
        let _ = write!(o, "<table class=\"data\"><caption>{}</caption><thead><tr><th>{}</th><th>{}</th><th>GHz</th><th>spread</th><th>kept/dropped</th></tr></thead><tbody>", esc(&s.name), esc(&s.x_unit), esc(&s.y_unit));
        for p in &s.points {
            let _ = write!(
                o,
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                if s.x_unit == "B" { size(p.x) } else { num(p.x) },
                num(p.y),
                p.ghz.map(|g| format!("{g:.3}")).unwrap_or_default(),
                p.spread.map(|s| format!("{:.1} %", s * 100.0)).unwrap_or_default(),
                match (p.kept, p.dropped) {
                    (Some(k), Some(d)) => format!("{k}/{d}"),
                    _ => String::new(),
                }
            );
        }
        let _ = write!(o, "</tbody></table>");
    }
    for m in &t.matrices {
        let _ = write!(o, "<table class=\"data\"><caption>{} ({})</caption><thead><tr><th></th>", esc(&m.name), esc(&m.unit));
        for c in &m.cpus {
            let _ = write!(o, "<th>{c}</th>");
        }
        let _ = write!(o, "</tr></thead><tbody>");
        for (i, row) in m.values.iter().enumerate() {
            let _ = write!(o, "<tr><th>{}</th>", m.cpus[i]);
            for v in row {
                let _ = write!(o, "<td>{}</td>", v.map(num).unwrap_or_default());
            }
            let _ = write!(o, "</tr>");
        }
        let _ = write!(o, "</tbody></table>");
    }
    let _ = write!(o, "</details>");
}

/// Bytes as 4K, 16M, 1G (binary prefixes).
fn size(b: f64) -> String {
    let units = [("G", 30), ("M", 20), ("K", 10)];
    for (u, e) in units {
        let d = 2f64.powi(e);
        if b >= d {
            let v = b / d;
            return if (v - v.round()).abs() < 0.05 { format!("{:.0}{u}", v) } else { format!("{:.1}{u}", v) };
        }
    }
    format!("{b:.0}")
}

/// Three significant figures.
fn num(v: f64) -> String {
    let a = v.abs();
    if a == 0.0 {
        "0".into()
    } else if a >= 100.0 {
        format!("{v:.0}")
    } else if a >= 10.0 {
        format!("{v:.1}")
    } else if a >= 1.0 {
        format!("{v:.2}")
    } else {
        format!("{v:.3}")
    }
}

fn nice_max(v: f64) -> f64 {
    let e = 10f64.powf(v.log10().floor());
    for m in [1.0, 2.0, 2.5, 5.0, 10.0] {
        if m * e >= v {
            return m * e;
        }
    }
    10.0 * e
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn css() -> String {
    let light: String = SLOTS.iter().enumerate().map(|(i, (l, _))| format!("--s{i}:{l};")).collect();
    let dark: String = SLOTS.iter().enumerate().map(|(i, (_, d))| format!("--s{i}:{d};")).collect();
    let dark_vars = format!("color-scheme:dark;--bg:#1a1a19;--ink:#f0efec;--ink2:#c3c2b7;--rule:#383835;{dark}");
    let slots: String = (0..SLOTS.len())
        .map(|i| format!(".line.s{i}{{stroke:var(--s{i})}}.hit.s{i}{{fill:var(--s{i})}}.sw.s{i}{{background:var(--s{i})}}"))
        .collect();
    format!(
        ":root{{color-scheme:light;--bg:#fcfcfb;--ink:#0b0b0b;--ink2:#52514e;--rule:#e4e3df;{light}}}\
@media (prefers-color-scheme:dark){{:root:not([data-theme=\"light\"]){{{dark_vars}}}}}\
:root[data-theme=\"dark\"]{{{dark_vars}}}\
body{{margin:0;background:var(--bg);color:var(--ink);font:15px/1.5 system-ui,sans-serif}}\
main{{max-width:900px;margin:0 auto;padding:24px 16px}}h1{{font-size:26px;margin:0}}h2{{font-size:19px;margin:32px 0 4px}}h3{{font-size:15px;margin:16px 0 0;color:var(--ink2);font-weight:600}}\
.sub{{color:var(--ink2);margin:0 0 12px}}.note{{color:var(--ink2);border-left:3px solid var(--rule);padding-left:10px}}\
dl{{display:grid;grid-template-columns:max-content 1fr;gap:2px 16px}}dt{{color:var(--ink2)}}dd{{margin:0}}\
table{{border-collapse:collapse;font-size:13px;margin:8px 0;display:block;overflow-x:auto}}th,td{{padding:3px 8px;border-bottom:1px solid var(--rule);text-align:left;font-variant-numeric:tabular-nums}}\
caption{{text-align:left;font-weight:600;padding:6px 0}}figure{{margin:12px 0}}svg{{width:100%;height:auto;display:block}}svg.heat{{max-width:620px}}\
.grid{{stroke:var(--rule);stroke-width:1}}.axis{{stroke:var(--ink2);stroke-width:1}}.tick,.unit,.dl{{fill:var(--ink2);font-size:11px}}.dl{{fill:var(--ink)}}\
.line{{fill:none;stroke-width:2;stroke-linejoin:round}}.hit{{fill-opacity:0;stroke:none;cursor:crosshair}}.hit:hover{{fill-opacity:1;stroke:var(--bg);stroke-width:2}}\
.cell:hover{{stroke:var(--ink);stroke-width:2}}.empty{{fill:var(--rule)}}.bound{{stroke:var(--ink);stroke-width:1.5}}\
.legend{{display:flex;flex-wrap:wrap;gap:4px 16px;font-size:13px;color:var(--ink2)}}.legend span{{display:inline-flex;align-items:center;gap:6px}}\
.sw{{display:inline-block;width:14px;height:3px;border-radius:2px}}.cap{{font-size:13px;color:var(--ink2)}}\
.scale{{display:flex;align-items:center;gap:2px;font-size:12px;color:var(--ink2)}}.scale i{{width:22px;height:10px;display:inline-block}}.scale span{{padding:0 6px}}\
.tiles{{display:flex;flex-wrap:wrap;gap:8px;margin:8px 0}}.tile{{border:1px solid var(--rule);border-radius:6px;padding:6px 10px}}.tile .k{{font-size:12px;color:var(--ink2)}}.tile .v{{font-size:18px;font-variant-numeric:tabular-nums}}\
details{{margin:6px 0}}summary{{cursor:pointer;color:var(--ink2)}}pre{{font-size:12px;overflow-x:auto}}\
#tip{{position:fixed;pointer-events:none;display:none;background:var(--bg);color:var(--ink);border:1px solid var(--rule);border-radius:6px;padding:4px 8px;font-size:12px;max-width:320px;box-shadow:0 2px 8px #0003}}{slots}"
    )
}

const JS: &str = "const t=document.getElementById('tip');document.addEventListener('mouseover',e=>{const d=e.target.dataset&&e.target.dataset.tip;if(d){t.textContent=d;t.style.display='block'}else t.style.display='none'});document.addEventListener('mousemove',e=>{t.style.left=Math.min(e.clientX+12,innerWidth-330)+'px';t.style.top=(e.clientY+12)+'px'});";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_read_as_binary_prefixes() {
        assert_eq!(size(4096.0), "4K");
        assert_eq!(size(1.5 * 1048576.0), "1.5M");
        assert_eq!(size(1073741824.0), "1G");
        assert_eq!(num(116.4), "116");
        assert_eq!(nice_max(87.0), 100.0);
    }
}
