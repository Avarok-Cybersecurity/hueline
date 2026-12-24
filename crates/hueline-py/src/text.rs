//! Python `str` ↔ UTF-8 bytes. A `str` holding lone surrogates (valid in Python, not in UTF-8)
//! travels surrogate-escaped (`surrogatepass`); the core treats those bytes as plain text.

use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyString};

/// The UTF-8 (or surrogate-escaped) bytes of a `str`.
pub fn encode<'py>(s: &Bound<'py, PyString>) -> PyResult<Bound<'py, PyBytes>> {
    match s.encode_utf8() {
        Ok(b) => Ok(b),
        Err(_) => Ok(s
            .call_method1("encode", ("utf-8", "surrogatepass"))?
            .cast_into::<PyBytes>()?),
    }
}

/// A `str` from bytes produced by the core.
pub fn decode<'py>(py: Python<'py>, bytes: &[u8]) -> PyResult<Bound<'py, PyString>> {
    match std::str::from_utf8(bytes) {
        Ok(s) => Ok(PyString::new(py, s)),
        Err(_) => {
            let b = PyBytes::new(py, bytes);
            PyString::from_encoded_object(b.as_any(), Some(c"utf-8"), Some(c"surrogatepass"))
        }
    }
}
