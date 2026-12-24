//! `convert`: one conversion, run without the GIL for large inputs, and its result object,
//! which finishes the body and renders the documents.

use crate::registry::Bridge;
use crate::sheet::{palette_of, InlineTable};
use crate::text::{decode, encode};
use hueline_core::document::{html, latex, HtmlDoc};
use hueline_core::post::finish;
use hueline_core::sheet::{used_block, SheetParams};
use hueline_core::{Error, Options, Spans, Used};
use pyo3::exceptions::{PyAttributeError, PyIndexError, PyKeyError, PyRuntimeError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyString};

/// Inputs at least this long are converted with the GIL released.
const DETACH_BYTES: usize = 8192;

fn to_py(e: Error, owner: &str) -> PyErr {
    match e {
        Error::StylesUnavailable => {
            PyAttributeError::new_err(format!("'{owner}' object has no attribute 'styles'"))
        }
        Error::NoRule(name) => PyKeyError::new_err(name),
        Error::NoColor => PyIndexError::new_err("list index out of range"),
        Error::InvalidUtf8 => PyRuntimeError::new_err(e.to_string()),
    }
}

#[pyclass(module = "hueline._hueline")]
pub struct Conversion {
    body: Option<Vec<u8>>,
    used: Used,
    #[pyo3(get)]
    links: bool,
}

/// Converts `text`. `table` is the converter's inline table (inline spans); `inline_missing`
/// names the converter's type when inline spans are asked of a converter without one. `registry` is `hueline.style.truecolor_rules`,
/// `factory(key, is_foreground, value)` builds its new rules, `styles` is the converter's
/// `styles` dict (inline converters).
#[pyfunction]
#[allow(clippy::too_many_arguments)]
#[pyo3(signature = (text, latex, escaped, linkify, int_limit, table, inline_missing, registry, factory, styles))]
pub fn convert<'py>(
    py: Python<'py>,
    text: &Bound<'py, PyString>,
    latex: bool,
    escaped: bool,
    linkify: bool,
    int_limit: usize,
    mut table: Option<PyRefMut<'py, InlineTable>>,
    inline_missing: Option<&str>,
    registry: &Bound<'py, PyDict>,
    factory: &Bound<'py, PyAny>,
    styles: Option<&Bound<'py, PyDict>>,
) -> PyResult<Conversion> {
    let bytes = encode(text)?;
    let input = bytes.as_bytes();
    let options = Options {
        latex,
        escaped,
        linkify,
        int_max_str_digits: int_limit,
    };
    let mut bridge = Bridge::load(registry, factory, table.is_some())?;
    let model = &mut bridge.model;
    let spans = match table.as_deref_mut() {
        Some(t) => Spans::Inline(&mut t.styles),
        None if inline_missing.is_some() => Spans::InlineUnavailable,
        None => Spans::Classes,
    };
    let result = if input.len() >= DETACH_BYTES {
        py.detach(|| hueline_core::convert(input, &options, spans, model))
    } else {
        hueline_core::convert(input, &options, spans, model)
    };
    bridge.store(styles)?;
    let conv = result.map_err(|e| to_py(e, inline_missing.unwrap_or("")))?;
    Ok(Conversion {
        body: Some(conv.body),
        used: conv.used,
        links: conv.links,
    })
}

impl Conversion {
    fn take(&mut self, markup: bool, trailing_newline: bool) -> PyResult<Vec<u8>> {
        let body = self
            .body
            .take()
            .ok_or_else(|| PyRuntimeError::new_err("the body was already taken"))?;
        Ok(finish(body, markup, trailing_newline))
    }
}

#[pymethods]
impl Conversion {
    /// The fragment: line markup (when `markup`) and the trailing-newline rule applied.
    fn body<'py>(
        &mut self,
        py: Python<'py>,
        markup: bool,
        trailing_newline: bool,
    ) -> PyResult<Bound<'py, PyString>> {
        let body = self.take(markup, trailing_newline)?;
        decode(py, &body)
    }

    /// Every class placed on an opened span.
    fn used_names(&self) -> Vec<String> {
        self.used.names()
    }

    /// The HTML document; `registry` supplies the used truecolour rules (as `str(rule)`).
    #[allow(clippy::too_many_arguments)]
    fn html<'py>(
        &mut self,
        py: Python<'py>,
        markup: bool,
        trailing_newline: bool,
        output_encoding: &str,
        title: &str,
        font_size: &str,
        dark_bg: bool,
        line_wrap: bool,
        palette: Vec<String>,
        registry: &Bound<'py, PyDict>,
    ) -> PyResult<Bound<'py, PyString>> {
        let body = self.take(markup, trailing_newline)?;
        let mut extra = Vec::new();
        for (key, rule) in registry.iter() {
            if key
                .extract::<String>()
                .is_ok_and(|k| self.used.contains(&k))
            {
                extra.push(rule.str()?.to_cow()?.into_owned());
            }
        }
        let extra: Vec<&str> = extra.iter().map(String::as_str).collect();
        let sheet = SheetParams {
            dark_bg,
            line_wrap,
            palette: palette_of(&palette)?,
        };
        let mut style = Vec::with_capacity(1024);
        used_block(&mut style, &sheet, &self.used, &extra);
        let doc = HtmlDoc {
            output_encoding,
            title,
            font_size,
        };
        let mut out = Vec::with_capacity(body.len() + style.len() + 512);
        html(&mut out, &doc, &style, &body);
        decode(py, &out)
    }

    /// The LaTeX document.
    fn latex<'py>(
        &mut self,
        py: Python<'py>,
        trailing_newline: bool,
        title: &str,
        hyperref: bool,
    ) -> PyResult<Bound<'py, PyString>> {
        let body = self.take(false, trailing_newline)?;
        let mut out = Vec::with_capacity(body.len() + 512);
        latex(&mut out, title, hyperref, &body);
        decode(py, &out)
    }
}
