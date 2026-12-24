//! The style sheet, the inline style table, and the two text helpers exposed as methods.

use crate::text::{decode, encode};
use hueline_core::sheet::{decls, headers as core_headers, order, write_name, SheetParams};
use hueline_core::InlineStyles;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyString;

/// A palette handed in from Python (`SCHEME[name]`): exactly sixteen strings.
pub fn palette_of(palette: &[String]) -> PyResult<[&str; 16]> {
    if palette.len() != 16 {
        return Err(PyValueError::new_err(format!(
            "a colour scheme has 16 colours, not {}",
            palette.len()
        )));
    }
    Ok(std::array::from_fn(|i| palette[i].as_str()))
}

/// A rule as `(class with leading dot, [(property, value), ...])`.
type RuleSpec = (String, Vec<(String, String)>);

/// The static rules, in sheet order.
#[pyfunction]
pub fn static_rules(
    dark_bg: bool,
    line_wrap: bool,
    palette: Vec<String>,
) -> PyResult<Vec<RuleSpec>> {
    let p = SheetParams {
        dark_bg,
        line_wrap,
        palette: palette_of(&palette)?,
    };
    let mut name = Vec::new();
    Ok(order()
        .iter()
        .map(|&entry| {
            name.clear();
            name.push(b'.');
            write_name(&mut name, entry);
            let class = String::from_utf8_lossy(&name).into_owned();
            let d = decls(&p, entry)
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();
            (class, d)
        })
        .collect())
}

/// `produce_headers()`: the static sheet and then `extra` (the registry's rules as text).
#[pyfunction]
pub fn headers<'py>(
    py: Python<'py>,
    dark_bg: bool,
    line_wrap: bool,
    palette: Vec<String>,
    extra: Vec<String>,
) -> PyResult<Bound<'py, PyString>> {
    let p = SheetParams {
        dark_bg,
        line_wrap,
        palette: palette_of(&palette)?,
    };
    let extra: Vec<&str> = extra.iter().map(String::as_str).collect();
    let mut out = Vec::with_capacity(40_000);
    core_headers(&mut out, &p, &extra);
    decode(py, &out)
}

/// `do_linkify(line)`.
#[pyfunction]
pub fn linkify<'py>(
    py: Python<'py>,
    line: &Bound<'py, PyString>,
    latex: bool,
) -> PyResult<Bound<'py, PyString>> {
    let bytes = encode(line)?;
    let mut out = Vec::new();
    hueline_core::linkify::linkify_into(&mut out, bytes.as_bytes(), latex);
    decode(py, &out)
}

/// `handle_osc_links(part)`: the link markup, text inserted as is.
#[pyfunction]
pub fn osc_link<'py>(
    py: Python<'py>,
    url: &Bound<'py, PyString>,
    text: &Bound<'py, PyString>,
    latex: bool,
) -> PyResult<Bound<'py, PyString>> {
    let (url, text) = (encode(url)?, encode(text)?);
    let mut out = Vec::new();
    hueline_core::osc::render(&mut out, url.as_bytes(), text.as_bytes(), false, latex);
    decode(py, &out)
}

/// An inline converter's frozen style table.
#[pyclass(module = "hueline._hueline")]
pub struct InlineTable {
    pub styles: InlineStyles,
}

#[pymethods]
impl InlineTable {
    #[new]
    fn new(dark_bg: bool, line_wrap: bool, palette: Vec<String>) -> PyResult<Self> {
        let p = SheetParams {
            dark_bg,
            line_wrap,
            palette: palette_of(&palette)?,
        };
        Ok(InlineTable {
            styles: InlineStyles::new(&p),
        })
    }

    /// A new table with the same static rules and nothing drained into it.
    fn fresh(&self) -> Self {
        InlineTable {
            styles: self.styles.fresh(),
        }
    }
}
