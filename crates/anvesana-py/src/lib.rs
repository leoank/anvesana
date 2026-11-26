//! Python bindings, imported as `anvesana._native` (ADR-0019). They mirror the Rust crates'
//! public API; results cross the boundary as JSON-compatible dicts.

use pyo3::prelude::*;

/// This machine's CPU topology as a JSON string (`anvesana_sys::topology::Topology`).
#[pyfunction]
fn topology_json() -> PyResult<String> {
    let t = anvesana_sys::topology::Topology::detect()
        .map_err(|e| pyo3::exceptions::PyOSError::new_err(e.to_string()))?;
    serde_json::to_string(&t).map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
}

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add_function(wrap_pyfunction!(topology_json, m)?)?;
    Ok(())
}
