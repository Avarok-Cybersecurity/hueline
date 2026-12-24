//! Conversion failures. Each mirrors an exception ansi2html raises; the Python layer maps them.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// Inline styling of a converter built without a style table: `AttributeError` (`styles`).
    StylesUnavailable,
    /// Inline LaTeX: a class with no rule. `KeyError` with the class name.
    NoRule(String),
    /// Inline LaTeX: a class list with no `color` declaration. `IndexError`.
    NoColor,
    /// Output that is not UTF-8 (only from surrogate-escaped input given to `convert_str`).
    InvalidUtf8,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::StylesUnavailable => f.write_str("the converter has no inline style table"),
            Error::NoRule(name) => write!(f, "{name:?}"),
            Error::NoColor => f.write_str("list index out of range"),
            Error::InvalidUtf8 => f.write_str("output is not valid UTF-8"),
        }
    }
}

impl std::error::Error for Error {}
