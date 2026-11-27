//! Records shared by every anvesana tool. A characterisation record (ADR-0020) holds one
//! entry per test: its method version, where it ran, and its data as series of points or
//! matrices. [`report`] renders a record as one self-contained HTML page.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub mod report;

/// The `schema` of characterisation records this crate writes.
pub const SCHEMA: u32 = 1;

/// One measured point of a sweep, `x` in the series' `x_unit` and `y` in its `y_unit`.
/// Clock-checked points (ADR-0026) also carry the clock measured around them and how many
/// repeats were kept and dropped.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    /// GHz measured with the add chain around the kept repeats.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ghz: Option<f64>,
    /// (max - min) / median of the kept repeats.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spread: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kept: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropped: Option<u32>,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Point {
        Point { x, y, ghz: None, spread: None, kept: None, dropped: None }
    }
}

/// A curve: latency against test size, bandwidth against size, time against filler count.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Series {
    pub name: String,
    /// Series with the same `chart` (and units) are drawn together; it titles the chart.
    #[serde(default)]
    pub chart: String,
    pub x_unit: String,
    pub y_unit: String,
    /// Where it ran: `{"cpu": 5, "core_type": "Cortex-X925", "cluster": 0}`, a QoS class,
    /// or a list of CPUs for multi-threaded tests.
    #[serde(default)]
    pub placement: Value,
    pub points: Vec<Point>,
}

/// A square matrix, `values[row][col]`: over logical CPUs (core-to-core latency, from row to
/// column) or over other indices that `axis` names (store and load byte offsets).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Matrix {
    pub name: String,
    pub unit: String,
    /// CPU id (or the index `axis` names) of each row and column.
    pub cpus: Vec<usize>,
    /// What rows and columns are when they are not CPUs, e.g. "store offset (rows), load offset
    /// (columns), bytes". Empty means CPUs, from row to column.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub axis: String,
    /// A group per CPU (core type and cluster), for drawing block boundaries.
    pub groups: Vec<String>,
    pub values: Vec<Vec<Option<f64>>>,
    /// (max - min) / median of each cell's repeats.
    #[serde(default)]
    pub spread: Vec<Vec<Option<f64>>>,
}

/// One test of a record. A test the OS cannot run names why in `unsupported` and has no data.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Test {
    pub name: String,
    pub title: String,
    /// Bumped when the method changes in a way that moves results.
    pub method_version: u32,
    pub params: Value,
    #[serde(default)]
    pub series: Vec<Series>,
    #[serde(default)]
    pub matrices: Vec<Matrix>,
    /// A few scalars a run may copy into `run.json` for health checks (ADR-0020).
    #[serde(default)]
    pub headline: BTreeMap<String, f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unsupported: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    pub seconds: f64,
}

impl Test {
    pub fn new(name: &str, title: &str, method_version: u32, params: Value) -> Test {
        Test {
            name: name.into(),
            title: title.into(),
            method_version,
            params,
            series: Vec::new(),
            matrices: Vec::new(),
            headline: BTreeMap::new(),
            unsupported: None,
            notes: Vec::new(),
            seconds: 0.0,
        }
    }
}

/// A characterisation record: `<store>/<machine>/characterise/<id>/characterise.json`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Record {
    pub schema: u32,
    /// `<machine>_<YYYY-MM-DD_HHMMSS>_<os>`, local time as in run and snapshot identities.
    pub id: String,
    pub machine: String,
    pub hostname: String,
    pub os: String,
    pub kernel: Option<String>,
    pub anvesana_version: String,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub command: Vec<String>,
    /// `anvesana topology` at the time of the record.
    pub topology: Value,
    pub tests: Vec<Test>,
}

impl Record {
    /// The record's directory in a results store.
    pub fn dir(&self, store: &Path) -> PathBuf {
        store.join(&self.machine).join("characterise").join(&self.id)
    }

    pub fn load(path: &Path) -> std::io::Result<Record> {
        let path = if path.is_dir() { path.join("characterise.json") } else { path.to_path_buf() };
        let r: Record = serde_json::from_slice(&std::fs::read(&path)?)?;
        if r.schema != SCHEMA {
            return Err(std::io::Error::other(format!("{}: schema {} (this tool reads {SCHEMA})", path.display(), r.schema)));
        }
        Ok(r)
    }

    /// Writes `characterise.json` and `report.html` into `dir`, creating it.
    pub fn write(&self, dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        std::fs::write(dir.join("characterise.json"), serde_json::to_vec_pretty(self)?)?;
        std::fs::write(dir.join("report.html"), report::html(self))
    }
}

/// The results store: `$ANVESANA_RESULTS_DIR`, else `~/anvesana-results`, as the Python suite.
pub fn store_root(over: Option<&Path>) -> PathBuf {
    if let Some(p) = over {
        return p.to_path_buf();
    }
    if let Some(p) = std::env::var_os("ANVESANA_RESULTS_DIR") {
        return PathBuf::from(p);
    }
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join("anvesana-results")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_round_trips() {
        let mut t = Test::new("latency", "Memory latency", 1, serde_json::json!({"pattern": "long"}));
        t.series.push(Series {
            name: "cpu5".into(),
            chart: String::new(),
            x_unit: "B".into(),
            y_unit: "ns".into(),
            placement: serde_json::json!({"cpu": 5}),
            points: vec![Point::new(4096.0, 1.0), Point { ghz: Some(4.0), kept: Some(5), dropped: Some(0), ..Point::new(8192.0, 1.1) }],
        });
        let r = Record {
            schema: SCHEMA,
            id: "m_2026-11-26_120000_linux".into(),
            machine: "m".into(),
            hostname: "m".into(),
            os: "linux".into(),
            kernel: None,
            anvesana_version: "0".into(),
            started_at: "2026-11-26T12:00:00+00:00".into(),
            finished_at: None,
            command: vec![],
            topology: Value::Null,
            tests: vec![t],
        };
        let dir = std::env::temp_dir().join(format!("anvesana-core-test-{}", std::process::id()));
        r.write(&dir).unwrap();
        assert_eq!(Record::load(&dir).unwrap(), r);
        assert!(std::fs::read_to_string(dir.join("report.html")).unwrap().contains("Memory latency"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
