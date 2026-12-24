//! The output buffer as a token list (spec 03 §2): text runs, span markup and links, so that a
//! cursor-up can delete trailing tokens. Tokens are byte offsets into one buffer.

use crate::escape::escape_into;
use crate::linkify::linkify_into;
use crate::osc;

#[derive(Clone, Copy, Debug)]
struct Tok {
    start: usize,
    newline: bool,
    link: bool,
}

/// How text runs are written.
#[derive(Clone, Copy, Debug)]
pub struct TextMode {
    pub escape: bool,
    pub linkify: bool,
    pub latex: bool,
}

#[derive(Debug)]
pub struct Out {
    pub buf: Vec<u8>,
    toks: Vec<Tok>,
    links: usize,
    scratch: Vec<u8>,
}

impl Out {
    pub fn with_capacity(n: usize) -> Self {
        Out {
            buf: Vec::with_capacity(n),
            toks: Vec::new(),
            links: 0,
            scratch: Vec::new(),
        }
    }

    fn push(&mut self, start: usize, newline: bool, link: bool) {
        self.toks.push(Tok {
            start,
            newline,
            link,
        });
        self.links += usize::from(link);
    }

    /// A plain-text run; empty runs make no token.
    pub fn text(&mut self, raw: &[u8], mode: TextMode) {
        if raw.is_empty() {
            return;
        }
        let start = self.buf.len();
        let newline = memchr::memchr(b'\n', raw).is_some();
        match (mode.escape, mode.linkify) {
            (false, false) => self.buf.extend_from_slice(raw),
            (true, false) => escape_into(&mut self.buf, raw),
            (false, true) => linkify_into(&mut self.buf, raw, mode.latex),
            (true, true) => {
                self.scratch.clear();
                escape_into(&mut self.scratch, raw);
                linkify_into(&mut self.buf, &self.scratch, mode.latex);
            }
        }
        self.push(start, newline, false);
    }

    /// An OSC 8 link (never contains a newline).
    pub fn link(&mut self, url: &[u8], text: &[u8], mode: TextMode) {
        let start = self.buf.len();
        osc::render(&mut self.buf, url, text, mode.escape, mode.latex);
        self.push(start, false, true);
    }

    /// Span markup written by `write` (never contains a newline).
    pub fn markup(&mut self, write: impl FnOnce(&mut Vec<u8>)) {
        let start = self.buf.len();
        write(&mut self.buf);
        self.push(start, false, false);
    }

    /// Cursor up: drop the last token, then every last token without a newline.
    pub fn cursor_up(&mut self) {
        let mut first = true;
        while let Some(&tok) = self.toks.last() {
            if !first && tok.newline {
                break;
            }
            first = false;
            self.toks.pop();
            self.links -= usize::from(tok.link);
            self.buf.truncate(tok.start);
        }
    }

    /// Whether any link token survives.
    pub fn has_links(&self) -> bool {
        self.links > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: TextMode = TextMode {
        escape: false,
        linkify: false,
        latex: false,
    };

    #[test]
    fn cursor_up_stops_at_a_token_holding_a_newline() {
        let mut out = Out::with_capacity(0);
        out.text(b"a\nb", PLAIN);
        out.markup(|b| b.extend_from_slice(b"<span class=\"ansi31\">"));
        out.text(b"c", PLAIN);
        out.cursor_up();
        assert_eq!(out.buf, b"a\nb");
        out.cursor_up();
        assert_eq!(out.buf, b"");
        out.cursor_up();
        assert_eq!(out.buf, b"");
    }
}
