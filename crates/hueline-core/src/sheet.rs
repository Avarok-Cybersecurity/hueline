//! The static style sheet (spec 05 §2): 1,101 rules in a fixed order, the `<style>` block of
//! `produce_headers()` and the used-class block of a full document.

use crate::classes::{index_id, write_static_name, INV_BACKGROUND, INV_FOREGROUND, STATIC_CLASSES};
use crate::palette::{body_colors, cube_color};
use crate::used::Used;
use std::sync::OnceLock;

/// What the sheet depends on.
#[derive(Clone, Copy, Debug)]
pub struct SheetParams<'a> {
    pub dark_bg: bool,
    pub line_wrap: bool,
    pub palette: [&'a str; 16],
}

/// One rule of the sheet, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    Content,
    BodyForeground,
    BodyBackground,
    /// A class with a static id (`classes::STATIC_CLASSES`).
    Class(usize),
}

/// Number of rules in the static sheet.
pub const RULES: usize = STATIC_CLASSES + 3;

/// The sheet's rule order.
pub fn order() -> &'static [Entry] {
    static ORDER: OnceLock<Vec<Entry>> = OnceLock::new();
    ORDER.get_or_init(|| {
        let mut v = vec![
            Entry::Content,
            Entry::BodyForeground,
            Entry::BodyBackground,
            Entry::Class(INV_FOREGROUND),
            Entry::Class(INV_BACKGROUND),
        ];
        v.extend((0..8).map(Entry::Class));
        v.extend((10..74).map(Entry::Class));
        for base in [38u8, 48] {
            for k in 0..16u8 {
                v.push(Entry::Class(index_id(base, false, k)));
                v.push(Entry::Class(index_id(base, true, k)));
            }
        }
        let mut cube = Vec::with_capacity(240);
        for g in 0..6u8 {
            for r in 0..6u8 {
                for b in 0..6u8 {
                    cube.push(16 + 36 * r + 6 * g + b);
                }
            }
        }
        cube.extend(232..=255u8);
        for n in cube {
            v.push(Entry::Class(index_id(38, false, n)));
            v.push(Entry::Class(index_id(38, true, n)));
            v.push(Entry::Class(index_id(48, false, n)));
            v.push(Entry::Class(index_id(48, true, n)));
        }
        v
    })
}

fn cube(n: u8) -> &'static str {
    static CUBE: OnceLock<Vec<String>> = OnceLock::new();
    &CUBE.get_or_init(|| (16..=255u8).map(cube_color).collect())[usize::from(n - 16)]
}

/// A rule's declarations, in order (at most three).
#[derive(Clone, Copy, Debug)]
pub struct Decls<'a> {
    items: [(&'static str, &'a str); 3],
    len: usize,
}

impl<'a> Decls<'a> {
    fn one(prop: &'static str, value: &'a str) -> Self {
        Decls {
            items: [(prop, value), ("", ""), ("", "")],
            len: 1,
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &(&'static str, &'a str)> {
        self.items[..self.len].iter()
    }
}

const COLOR: &str = "color";
const BACKGROUND_COLOR: &str = "background-color";

/// The declarations of a sheet entry.
pub fn decls<'a>(p: &SheetParams<'a>, entry: Entry) -> Decls<'a> {
    let (fg, bg) = body_colors(p.dark_bg);
    match entry {
        Entry::Content => Decls {
            items: [
                ("display", "inline"),
                ("white-space", if p.line_wrap { "pre-wrap" } else { "pre" }),
                ("word-wrap", "break-word"),
            ],
            len: 3,
        },
        Entry::BodyForeground => Decls::one(COLOR, fg),
        Entry::BodyBackground => Decls::one(BACKGROUND_COLOR, bg),
        Entry::Class(id) => class_decls(p, id, fg, bg),
    }
}

fn class_decls<'a>(p: &SheetParams<'a>, id: usize, fg: &'a str, bg: &'a str) -> Decls<'a> {
    const ATTR: [(&str, &str); 8] = [
        ("font-weight", "bold"),
        ("font-weight", "lighter"),
        ("font-style", "italic"),
        ("text-decoration", "underline"),
        ("text-decoration", "blink"),
        ("text-decoration", "blink"),
        ("visibility", "hidden"),
        ("text-decoration", "line-through"),
    ];
    if id < 8 {
        return Decls::one(ATTR[id].0, ATTR[id].1);
    }
    if id == INV_FOREGROUND {
        return Decls::one(COLOR, bg);
    }
    if id == INV_BACKGROUND {
        return Decls::one(BACKGROUND_COLOR, fg);
    }
    // A "foreground-type" class sets `color` when not inverted, `background*` when inverted.
    let (fg_type, inv, value, wide);
    if id < 74 {
        let slot = (id - 10) / 2;
        inv = (id - 10) % 2 == 1;
        fg_type = matches!(slot / 8, 0 | 2);
        value = p.palette[(slot % 8) + if slot >= 16 { 8 } else { 0 }];
        wide = false;
    } else {
        let k = (id - 74) / 256;
        let n = ((id - 74) % 256) as u8;
        inv = k % 2 == 1;
        fg_type = k < 2;
        value = if n < 16 {
            p.palette[usize::from(n)]
        } else {
            cube(n)
        };
        wide = n >= 16;
    }
    let prop = if fg_type != inv {
        COLOR
    } else if wide {
        "background"
    } else {
        BACKGROUND_COLOR
    };
    Decls::one(prop, value)
}

/// Appends the class name of a sheet entry (no leading dot).
pub fn write_name(out: &mut Vec<u8>, entry: Entry) {
    match entry {
        Entry::Content => out.extend_from_slice(b"ansi2html-content"),
        Entry::BodyForeground => out.extend_from_slice(b"body_foreground"),
        Entry::BodyBackground => out.extend_from_slice(b"body_background"),
        Entry::Class(id) => write_static_name(out, id),
    }
}

/// Appends `.class { prop: value; ... }`.
pub fn write_rule(out: &mut Vec<u8>, p: &SheetParams<'_>, entry: Entry) {
    out.push(b'.');
    write_name(out, entry);
    out.extend_from_slice(b" { ");
    for (i, (prop, value)) in decls(p, entry).iter().enumerate() {
        if i > 0 {
            out.extend_from_slice(b"; ");
        }
        out.extend_from_slice(prop.as_bytes());
        out.extend_from_slice(b": ");
        out.extend_from_slice(value.as_bytes());
    }
    out.extend_from_slice(b"; }");
}

/// One line of a `<style>` block.
enum Line<'s> {
    Rule(Entry),
    Text(&'s str),
}

fn style_tag<'s>(out: &mut Vec<u8>, p: &SheetParams<'_>, lines: impl Iterator<Item = Line<'s>>) {
    out.extend_from_slice(b"<style type=\"text/css\">\n");
    for (i, line) in lines.enumerate() {
        if i > 0 {
            out.push(b'\n');
        }
        match line {
            Line::Rule(entry) => write_rule(out, p, entry),
            Line::Text(text) => out.extend_from_slice(text.as_bytes()),
        }
    }
    out.extend_from_slice(b"\n</style>\n");
}

/// `produce_headers()`: every static rule, then `extra` (the registry's rules, as text).
pub fn headers(out: &mut Vec<u8>, p: &SheetParams<'_>, extra: &[&str]) {
    let rules = order().iter().map(|&e| Line::Rule(e));
    style_tag(out, p, rules.chain(extra.iter().map(|t| Line::Text(t))));
}

/// The style block of a full document: the first five rules always, then every static rule
/// whose class was used (the first five again included), then `extra` (used registry rules).
pub fn used_block(out: &mut Vec<u8>, p: &SheetParams<'_>, used: &Used, extra: &[&str]) {
    let all = order();
    let picked = all
        .iter()
        .filter(|e| matches!(e, Entry::Class(id) if used.has_static(*id)));
    let rules = all[..5].iter().chain(picked).map(|&e| Line::Rule(e));
    style_tag(out, p, rules.chain(extra.iter().map(|t| Line::Text(t))));
}
