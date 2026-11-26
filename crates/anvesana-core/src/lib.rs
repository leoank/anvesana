//! Records shared by every anvesana tool. A characterisation record (ADR-0020) holds one
//! entry per test: its method version, where it ran, and its data as series of points.

use serde::{Deserialize, Serialize};

/// One measured point of a sweep, `x` in the series' `x_unit` and `y` in its `y_unit`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// A curve: latency against test size, bandwidth against size, time against filler count.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Series {
    pub name: String,
    pub x_unit: String,
    pub y_unit: String,
    pub points: Vec<Point>,
}
