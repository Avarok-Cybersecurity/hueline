//! The span state machine (spec 04 §3, 06 §1-2): on every SGR sequence close an open span,
//! update the attribute state, and open a span when the class list is not empty.

use crate::bignum::{write_u64, Num};
use crate::classes::write_class;
use crate::emit::Out;
use crate::params::{parse, reset_point, Parsed};
use crate::registry::Registry;
use crate::state::{Class, State, TrueColor};
use crate::used::Used;
use crate::{Error, Spans};

pub struct SpanWriter<'a> {
    latex: bool,
    limit: usize,
    spans: Spans<'a>,
    registry: &'a mut Registry,
    state: State,
    open: bool,
    fields: Vec<Num>,
    scratch: Vec<u8>,
    style: Vec<u8>,
    pub used: Used,
}

fn register(registry: &mut Registry, key: &mut Vec<u8>, (fg, base, r, g, b): TrueColor<'_>) {
    key.clear();
    key.extend_from_slice(b"ansi");
    write_u64(key, u64::from(base));
    key.push(b'-');
    r.write_dec3(key);
    g.write_dec3(key);
    b.write_dec3(key);
    let key = String::from_utf8_lossy(key);
    // Most truecolour sequences repeat a colour already registered: nothing to build then.
    if !registry.contains(&key) {
        registry.register(&key, fg, format!("#{}{}{}", r.hex2(), g.hex2(), b.hex2()));
    }
}

impl<'a> SpanWriter<'a> {
    pub fn new(latex: bool, limit: usize, spans: Spans<'a>, registry: &'a mut Registry) -> Self {
        SpanWriter {
            latex,
            limit,
            spans,
            registry,
            state: State::default(),
            open: false,
            fields: Vec::new(),
            scratch: Vec::new(),
            style: Vec::new(),
            used: Used::default(),
        }
    }

    fn close(&mut self, out: &mut Out) {
        if self.open {
            let latex = self.latex;
            out.markup(|b| b.extend_from_slice(if latex { b"}" } else { b"</span>" }));
            self.open = false;
        }
    }

    /// One SGR sequence with parameter characters `params`.
    pub fn sgr(&mut self, params: &[u8], out: &mut Out) -> Result<(), Error> {
        self.close(out);
        match parse(params, self.limit, &mut self.fields) {
            Parsed::Reset => self.state = State::default(),
            Parsed::List => {
                let start = match reset_point(&self.fields) {
                    Some(k) => {
                        self.state = State::default();
                        k + 1
                    }
                    None => 0,
                };
                let (registry, scratch) = (&mut *self.registry, &mut self.scratch);
                self.state.apply(&self.fields, start, &mut |tc| {
                    register(registry, scratch, tc)
                });
            }
        }
        let mut list = [Class::Attr(0); 8];
        let n = self.state.classes(&mut list);
        if n == 0 {
            return Ok(());
        }
        let list = &list[..n];
        for class in list {
            self.used.add(class, &mut self.scratch);
        }
        let latex = self.latex;
        match &mut self.spans {
            Spans::Classes => out.markup(|b| {
                b.extend_from_slice(if latex {
                    b"\\textcolor{"
                } else {
                    b"<span class=\""
                });
                for (i, class) in list.iter().enumerate() {
                    if i > 0 {
                        b.push(b' ');
                    }
                    write_class(b, class);
                }
                b.extend_from_slice(if latex { b"}{" } else { b"\">" });
            }),
            Spans::InlineUnavailable => return Err(Error::StylesUnavailable),
            Spans::Inline(styles) => {
                self.registry.drain(&mut |entry| styles.absorb(entry));
                let styles = &**styles;
                let scratch = &mut self.scratch;
                if latex {
                    let mut hex: Option<&str> = None;
                    for class in list {
                        let Some((_, color)) = styles.lookup(class, scratch) else {
                            scratch.clear();
                            write_class(scratch, class);
                            return Err(Error::NoRule(String::from_utf8_lossy(scratch).into()));
                        };
                        hex = hex.or(color);
                    }
                    let hex = hex.ok_or(Error::NoColor)?;
                    out.markup(|b| {
                        b.extend_from_slice(b"\\textcolor[HTML]{");
                        b.extend_from_slice(hex.as_bytes());
                        b.extend_from_slice(b"}{");
                    });
                } else {
                    let style = &mut self.style;
                    style.clear();
                    let mut first = true;
                    for class in list {
                        if let Some((kw, _)) = styles.lookup(class, scratch) {
                            if !first {
                                style.extend_from_slice(b"; ");
                            }
                            first = false;
                            style.extend_from_slice(kw.as_bytes());
                        }
                    }
                    out.markup(|b| {
                        b.extend_from_slice(b"<span style=\"");
                        b.extend_from_slice(style);
                        b.extend_from_slice(b"\">");
                    });
                }
            }
        }
        self.open = true;
        Ok(())
    }

    /// At the end of the input: close a span still open.
    pub fn finish(&mut self, out: &mut Out) {
        self.close(out);
    }
}
