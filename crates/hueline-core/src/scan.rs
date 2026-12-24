//! The single pass over the input (spec 00 "pipeline", 03): HTML escaping and VT100 mapping,
//! then OSC 8 links and CSI sequences left to right, text runs between them.

use crate::digits::{decimal_value, decode};
use crate::emit::{Out, TextMode};
use crate::escape::escape_into;
use crate::registry::Registry;
use crate::spans::SpanWriter;
use crate::{osc, vt100, Conversion, Error, Options, Spans};

/// A CSI sequence at `s[p]` (an ESC): `ESC [`, Unicode decimal digits / `;` / `:` taken
/// greedily, then one final byte in `A`..=`z`. Returns `(end, final byte)`.
fn csi_at(s: &[u8], p: usize) -> Option<(usize, u8)> {
    if s.get(p + 1) != Some(&b'[') {
        return None;
    }
    let mut q = p + 2;
    while let Some(&b) = s.get(q) {
        if b.is_ascii_digit() || b == b';' || b == b':' {
            q += 1;
        } else if b >= 0x80 {
            let (cp, width) = decode(&s[q..]);
            if decimal_value(cp).is_none() {
                break;
            }
            q += width;
        } else {
            break;
        }
    }
    match s.get(q) {
        Some(&f) if (b'A'..=b'z').contains(&f) => Some((q + 1, f)),
        _ => None,
    }
}

/// Converts `input` (UTF-8, or surrogate-escaped UTF-8) to the body of ansi2html's
/// `apply_regex`: spans closed, before line markup and the trailing-newline rule.
/// `registry` receives truecolour rules (and, for inline spans, is drained).
pub fn convert(
    input: &[u8],
    options: &Options,
    spans: Spans<'_>,
    registry: &mut Registry,
) -> Result<Conversion, Error> {
    let escape = options.escaped && !options.latex;
    let prepared;
    let (text, escape_runs) = if vt100::has_designator(input) {
        let mut escaped = Vec::new();
        let source = if escape {
            escape_into(&mut escaped, input);
            &escaped[..]
        } else {
            input
        };
        prepared = vt100::apply(source);
        (&prepared[..], false)
    } else {
        (input, escape)
    };
    let mode = TextMode {
        escape: escape_runs,
        linkify: options.linkify,
        latex: options.latex,
    };
    let mut out = Out::with_capacity(text.len() + text.len() / 4 + 16);
    let mut writer = SpanWriter::new(options.latex, options.int_max_str_digits, spans, registry);
    let (mut pos, mut run_start, mut no_link_before) = (0, 0, 0);
    while let Some(offset) = memchr::memchr(0x1b, &text[pos..]) {
        let p = pos + offset;
        if p >= no_link_before {
            match osc::find_at(text, p) {
                Ok(link) => {
                    out.text(&text[run_start..p], mode);
                    out.link(
                        &text[link.url.0..link.url.1],
                        &text[link.text.0..link.text.1],
                        mode,
                    );
                    pos = link.end;
                    run_start = pos;
                    continue;
                }
                Err(until) => no_link_before = until,
            }
        }
        if let Some((end, fin)) = csi_at(text, p) {
            out.text(&text[run_start..p], mode);
            match fin {
                b'm' | b'M' => writer.sgr(&text[p + 2..end - 1], &mut out)?,
                b'A' => out.cursor_up(),
                _ => {}
            }
            pos = end;
            run_start = end;
            continue;
        }
        pos = p + 1;
    }
    out.text(&text[run_start..], mode);
    writer.finish(&mut out);
    let links = out.has_links();
    Ok(Conversion {
        body: out.buf,
        used: writer.used,
        links,
    })
}

#[cfg(test)]
mod tests {
    use super::csi_at;

    #[test]
    fn csi_recognition() {
        assert_eq!(csi_at(b"\x1b[31m", 0), Some((5, b'm')));
        assert_eq!(csi_at(b"\x1b[m", 0), Some((3, b'm')));
        assert_eq!(csi_at(b"\x1b[31`", 0), Some((5, b'`')));
        assert_eq!(csi_at(b"\x1b[31{", 0), None);
        assert_eq!(csi_at(b"\x1b[?25l", 0), None);
        assert_eq!(csi_at(b"\x1b[31", 0), None);
        assert_eq!(csi_at("\x1b[３１m".as_bytes(), 0), Some((9, b'm')));
        assert_eq!(csi_at("\x1b[¹m".as_bytes(), 0), None);
    }
}
