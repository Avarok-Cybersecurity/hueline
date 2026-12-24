//! hueline-core: the escape-sequence state machine and the HTML/LaTeX writer that reproduce the
//! output of ansi2html 1.9.5 byte for byte. Pure: no I/O, no global state, no implicit
//! defaults. Every option is an explicit field of [`Options`]; the Python layer supplies the
//! documented defaults.
#![forbid(unsafe_code)]

mod bignum;
mod classes;
mod digits;
pub mod document;
mod emit;
mod error;
mod escape;
pub mod inline;
pub mod linkify;
pub mod osc;
pub mod palette;
mod params;
pub mod post;
pub mod registry;
mod scan;
pub mod sheet;
mod spans;
mod state;
mod used;
mod vt100;

pub use error::Error;
pub use inline::InlineStyles;
pub use registry::{Registry, RuleData, Source};
pub use scan::convert;
pub use sheet::SheetParams;
pub use used::Used;

/// The per-call switches of a conversion (ansi2html's constructor options that shape the body).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    /// LaTeX markup instead of HTML; disables HTML escaping.
    pub latex: bool,
    /// HTML-escape `&`, `<`, `>` (ignored when `latex`).
    pub escaped: bool,
    /// Turn URLs in plain text into links.
    pub linkify: bool,
    /// The interpreter's `int()` digit limit (`sys.get_int_max_str_digits()`); 0 is no limit.
    pub int_max_str_digits: usize,
}

/// How opened spans are styled.
pub enum Spans<'a> {
    /// `class="..."` (HTML) or `\textcolor{classes}{` (LaTeX).
    Classes,
    /// `style="..."` (HTML) or `\textcolor[HTML]{hex}{` (LaTeX), from a converter's frozen table.
    Inline(&'a mut InlineStyles),
    /// Inline requested of a converter that never built a table: the first styled span fails.
    InlineUnavailable,
}

/// The result of one conversion, before line markup and the trailing-newline rule.
#[derive(Debug)]
pub struct Conversion {
    /// UTF-8 output (or surrogate-escaped UTF-8 when the input was).
    pub body: Vec<u8>,
    /// Every class placed on an opened span, including spans later removed by cursor-up.
    pub used: Used,
    /// Whether an OSC 8 link survived cursor-up (LaTeX documents then load `hyperref`).
    pub links: bool,
}

/// Convenience for Rust callers holding valid UTF-8: [`convert`] on a `&str`, output as `String`.
pub fn convert_str(
    input: &str,
    options: &Options,
    spans: Spans<'_>,
    registry: &mut Registry,
) -> Result<(String, Conversion), Error> {
    let conv = convert(input.as_bytes(), options, spans, registry)?;
    let text = String::from_utf8(conv.body.clone()).map_err(|_| Error::InvalidUtf8)?;
    Ok((text, conv))
}
