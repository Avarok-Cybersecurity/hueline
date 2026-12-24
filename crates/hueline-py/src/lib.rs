//! The `hueline._hueline` extension module: the converter core, the style sheet and the
//! templates, called by the pure-Python package `hueline`.
#![forbid(unsafe_code)]

mod convert;
mod registry;
mod sheet;
mod text;

use pyo3::prelude::*;

#[pymodule]
fn _hueline(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let schemes: Vec<(&str, Vec<&str>)> = hueline_core::palette::SCHEMES
        .iter()
        .map(|(name, palette)| (*name, palette.to_vec()))
        .collect();
    m.add("SCHEMES", schemes)?;
    let boxes: Vec<(String, String)> = hueline_core::palette::VT100_BOX
        .iter()
        .map(|(b, c)| (char::from(*b).to_string(), c.to_string()))
        .collect();
    m.add("VT100_BOX", boxes)?;
    m.add_class::<convert::Conversion>()?;
    m.add_class::<sheet::InlineTable>()?;
    m.add_function(wrap_pyfunction!(convert::convert, m)?)?;
    m.add_function(wrap_pyfunction!(sheet::static_rules, m)?)?;
    m.add_function(wrap_pyfunction!(sheet::headers, m)?)?;
    m.add_function(wrap_pyfunction!(sheet::linkify, m)?)?;
    m.add_function(wrap_pyfunction!(sheet::osc_link, m)?)?;
    Ok(())
}
