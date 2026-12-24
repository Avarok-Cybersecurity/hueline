//! After the body is built: `markup_lines` (spec 04b §3) and `ensure_trailing_newline` (§4).

use crate::bignum::write_u64;

/// Wraps every `\n`-separated line (a final empty one included) in `<span id="line-N">`.
pub fn markup_lines(body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(body.len() + body.len() / 8 + 32);
    for (n, line) in body.split(|&b| b == b'\n').enumerate() {
        if n > 0 {
            out.push(b'\n');
        }
        out.extend_from_slice(b"<span id=\"line-");
        write_u64(&mut out, n as u64);
        out.extend_from_slice(b"\">");
        out.extend_from_slice(line);
        out.extend_from_slice(b"</span>");
    }
    out
}

/// Appends `\n` to a non-empty body that does not end with one.
pub fn ensure_trailing_newline(body: &mut Vec<u8>) {
    if body.last().is_some_and(|&b| b != b'\n') {
        body.push(b'\n');
    }
}

/// Both steps, as `prepare()`/`convert()` apply them: line markup only in HTML mode.
pub fn finish(mut body: Vec<u8>, markup: bool, trailing_newline: bool) -> Vec<u8> {
    if markup {
        body = markup_lines(&body);
    }
    if trailing_newline {
        ensure_trailing_newline(&mut body);
    }
    body
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_markup() {
        assert_eq!(markup_lines(b""), b"<span id=\"line-0\"></span>");
        assert_eq!(
            markup_lines(b"a\n"),
            b"<span id=\"line-0\">a</span>\n<span id=\"line-1\"></span>".to_vec()
        );
    }

    #[test]
    fn trailing_newline() {
        let mut b = b"a\r".to_vec();
        ensure_trailing_newline(&mut b);
        assert_eq!(b, b"a\r\n");
        let mut e = Vec::new();
        ensure_trailing_newline(&mut e);
        assert!(e.is_empty());
    }
}
