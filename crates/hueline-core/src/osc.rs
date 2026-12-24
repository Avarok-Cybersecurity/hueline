//! OSC 8 hyperlinks `ESC ] 8 ; ; URL BEL TEXT ESC ] 8 ; ; BEL` (spec 03 §3, 04b §1).

use crate::escape::escape_into;

const OPEN: &[u8] = b"\x1b]8;;";
const CLOSE: &[u8] = b"\x1b]8;;\x07";

/// A link found in the input: byte ranges of its URL and text, and where it ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Found {
    pub url: (usize, usize),
    pub text: (usize, usize),
    pub end: usize,
}

/// Tries a link at `s[p]` (an ESC). On failure returns `Err(e)`: no link can start before
/// `e` either (the search for this one already reached the end of its line without success).
/// URL and text are the shortest runs without a newline, as the non-greedy pattern takes them.
pub fn find_at(s: &[u8], p: usize) -> Result<Found, usize> {
    if !s[p..].starts_with(OPEN) {
        return Err(p + 1);
    }
    let url_start = p + OPEN.len();
    let bel = match memchr::memchr2(b'\x07', b'\n', &s[url_start..]) {
        Some(i) if s[url_start + i] == b'\x07' => url_start + i,
        Some(i) => return Err(url_start + i),
        None => return Err(s.len()),
    };
    let text_start = bel + 1;
    let line_end = memchr::memchr(b'\n', &s[text_start..]).map_or(s.len(), |i| text_start + i);
    match memchr::memmem::find(&s[text_start..line_end], CLOSE) {
        Some(i) => Ok(Found {
            url: (url_start, bel),
            text: (text_start, text_start + i),
            end: text_start + i + CLOSE.len(),
        }),
        None => Err(line_end),
    }
}

const KEPT_SCHEMES: [&[u8]; 9] = [
    b"http://",
    b"https://",
    b"ftp://",
    b"ftps://",
    b"gopher://",
    b"telnet://",
    b"nntp://",
    b"mailto:",
    b"news:",
];

/// Appends a rendered link. `url` and `text` are raw input; `escape` says whether the input is
/// HTML-escaped first (it always was in ansi2html, before links were found).
pub fn render(out: &mut Vec<u8>, url: &[u8], text: &[u8], escape: bool, latex: bool) {
    if latex {
        out.extend_from_slice(b"\\href{");
        out.extend_from_slice(url);
        out.extend_from_slice(b"}{");
        out.extend_from_slice(text);
        out.push(b'}');
        return;
    }
    out.extend_from_slice(b"<a href=\"");
    if KEPT_SCHEMES.iter().any(|p| url.starts_with(p)) {
        let mut escaped = Vec::new();
        let url = if escape {
            escape_into(&mut escaped, url);
            &escaped[..]
        } else {
            url
        };
        let mut last = 0;
        for i in memchr::memchr_iter(b'"', url) {
            out.extend_from_slice(&url[last..i]);
            out.extend_from_slice(b"&quot;");
            last = i + 1;
        }
        out.extend_from_slice(&url[last..]);
    } else {
        out.push(b'#');
    }
    out.extend_from_slice(b"\">");
    if escape {
        escape_into(out, text);
    } else {
        out.extend_from_slice(text);
    }
    out.extend_from_slice(b"</a>");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_shortest_url_and_text() {
        let s = b"\x1b]8;;http://x\x07a\x07b\x1b]8;;\x07z";
        let f = find_at(s, 0).unwrap();
        assert_eq!(&s[f.url.0..f.url.1], b"http://x");
        assert_eq!(&s[f.text.0..f.text.1], b"a\x07b");
        assert_eq!(f.end, s.len() - 1);
        assert!(find_at(b"\x1b]8;;u\x07a\nb\x1b]8;;\x07", 0).is_err());
    }

    #[test]
    fn renders_scheme_check_and_quotes() {
        let mut out = Vec::new();
        render(&mut out, b"http://x/?a=1&b=<2>\"", b"t<&>", true, false);
        assert_eq!(
            out,
            b"<a href=\"http://x/?a=1&amp;b=&lt;2&gt;&quot;\">t&lt;&amp;&gt;</a>"
        );
        out.clear();
        render(&mut out, b"javascript:x", b"t", true, false);
        assert_eq!(out, b"<a href=\"#\">t</a>");
    }
}
