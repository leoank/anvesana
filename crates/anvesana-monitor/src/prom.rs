//! The Prometheus text exposition format (version 0.0.4): one `# HELP` and `# TYPE gauge` per
//! family, then its samples. Every anvesana metric is a gauge.

use crate::Metric;
use std::fmt::Write;

pub fn render(metrics: &[Metric]) -> String {
    let mut o = String::new();
    let mut seen: Vec<&str> = Vec::new();
    // Families in first-seen order; each family's samples together.
    for m in metrics {
        if seen.contains(&m.name) {
            continue;
        }
        seen.push(m.name);
        let _ = writeln!(o, "# HELP {} {}", m.name, m.help);
        let _ = writeln!(o, "# TYPE {} gauge", m.name);
        for s in metrics.iter().filter(|s| s.name == m.name) {
            o.push_str(s.name);
            if !s.labels.is_empty() {
                o.push('{');
                for (i, (k, v)) in s.labels.iter().enumerate() {
                    if i > 0 {
                        o.push(',');
                    }
                    let _ = write!(o, "{k}=\"{}\"", escape(v));
                }
                o.push('}');
            }
            let _ = writeln!(o, " {}", fmt_value(s.value));
        }
    }
    o
}

fn escape(v: &str) -> String {
    v.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

fn fmt_value(v: f64) -> String {
    if v.is_nan() {
        "NaN".into()
    } else if v.is_infinite() {
        if v > 0.0 { "+Inf".into() } else { "-Inf".into() }
    } else {
        format!("{v}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_families_once_with_labels() {
        let m = vec![
            Metric::new("a_celsius", "A temperature", 40.5).label("sensor", "soc"),
            Metric::new("b", "B", 1.0),
            Metric::new("a_celsius", "A temperature", 41.0).label("sensor", "x\"y"),
        ];
        let s = render(&m);
        assert_eq!(s.matches("# TYPE a_celsius gauge").count(), 1);
        assert!(s.contains("a_celsius{sensor=\"soc\"} 40.5\na_celsius{sensor=\"x\\\"y\"} 41\n"));
        assert!(s.contains("b 1\n"));
    }
}
