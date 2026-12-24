//! Test harness: ansi2html's documented constructor defaults (docs/spec/01-api.md) and the
//! glue the Python layer provides (palette lookup, registry, templates), for replaying golden
//! cases against the core alone. Test fixture only; the shipped defaults live in Python.
#![allow(dead_code)]

use hueline_core::document::{html, latex, HtmlDoc};
use hueline_core::palette::scheme;
use hueline_core::post::finish;
use hueline_core::sheet::{headers, used_block, SheetParams};
use hueline_core::{convert, Error, InlineStyles, Options, Registry, Spans};
use serde_json::{Map, Value};

pub fn spec_lines(name: &str) -> Vec<Value> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/spec/");
    let text = std::fs::read_to_string(format!("{path}{name}")).expect("spec file");
    text.split('\n')
        .filter(|l| !l.is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

/// The converter options of a case, with ansi2html's documented defaults filled in.
pub struct Opts {
    pub latex: bool,
    pub inline: bool,
    pub dark_bg: bool,
    pub line_wrap: bool,
    pub font_size: String,
    pub linkify: bool,
    pub escaped: bool,
    pub markup_lines: bool,
    pub output_encoding: String,
    pub scheme: String,
    pub title: String,
}

impl Opts {
    pub fn from(o: &Map<String, Value>) -> Self {
        let b = |k: &str, d: bool| o.get(k).and_then(Value::as_bool).unwrap_or(d);
        let s = |k: &str, d: &str| o.get(k).and_then(Value::as_str).unwrap_or(d).to_string();
        Opts {
            latex: b("latex", false),
            inline: b("inline", false),
            dark_bg: b("dark_bg", true),
            line_wrap: b("line_wrap", true),
            font_size: s("font_size", "normal"),
            linkify: b("linkify", false),
            escaped: b("escaped", true),
            markup_lines: b("markup_lines", false),
            output_encoding: s("output_encoding", "utf-8"),
            scheme: s("scheme", "ansi2html"),
            title: s("title", ""),
        }
    }

    pub fn sheet(&self) -> Result<SheetParams<'static>, (String, String)> {
        let palette = scheme(&self.scheme).ok_or_else(|| {
            (
                "ValueError".to_string(),
                format!("Unsupported color scheme '{}'", self.scheme),
            )
        })?;
        Ok(SheetParams {
            dark_bg: self.dark_bg,
            line_wrap: self.line_wrap,
            palette: *palette,
        })
    }
}

pub type Outcome = Result<Value, (String, String)>;

fn py_error(e: Error) -> (String, String) {
    match e {
        Error::NoRule(name) => ("KeyError".into(), format!("'{name}'")),
        Error::NoColor => ("IndexError".into(), "list index out of range".into()),
        other => ("RuntimeError".into(), other.to_string()),
    }
}

fn text(v: Vec<u8>) -> String {
    String::from_utf8(v).expect("utf-8 output")
}

/// Replays one non-sequence case on a fresh converter and an empty registry.
pub fn run(case: &Value) -> Option<Outcome> {
    let opts = Opts::from(case["options"].as_object().unwrap());
    let args = case["args"].as_object().cloned().unwrap_or_default();
    let input = case["input"].as_str().unwrap_or("");
    let flag = |k: &str, d: bool| args.get(k).and_then(Value::as_bool).unwrap_or(d);
    let mut registry = Registry::new(Vec::new());
    let call = case["call"].as_str().unwrap();
    if call == "produce_headers" {
        let mut out = Vec::new();
        headers(&mut out, &opts.sheet().ok()?, &[]);
        return Some(Ok(Value::String(text(out))));
    }
    if !matches!(call, "convert" | "prepare" | "apply_regex") {
        return None;
    }
    let mut table = if opts.inline {
        match opts.sheet() {
            Ok(p) => Some(InlineStyles::new(&p)),
            Err(e) => return Some(Err(e)),
        }
    } else {
        None
    };
    let spans = match table.as_mut() {
        Some(t) => Spans::Inline(t),
        None => Spans::Classes,
    };
    let o = Options {
        latex: opts.latex,
        escaped: opts.escaped,
        linkify: opts.linkify,
        int_max_str_digits: 4300,
    };
    let conv = match convert(input.as_bytes(), &o, spans, &mut registry) {
        Ok(c) => c,
        Err(e) => return Some(Err(py_error(e))),
    };
    let markup = opts.markup_lines && !opts.latex;
    let mut names = conv.used.names();
    names.sort();
    let names = Value::from(names);
    // apply_regex applies line markup but not the trailing-newline rule (golden
    // apply-regex-markup-not-applied, despite its name).
    let etn = call != "apply_regex" && flag("ensure_trailing_newline", false);
    let body = finish(conv.body.clone(), markup, etn);
    if call == "apply_regex" {
        return Some(Ok(Value::from(vec![Value::String(text(body)), names])));
    }
    if call == "prepare" {
        let mut m = Map::new();
        m.insert("dark_bg".into(), opts.dark_bg.into());
        m.insert("line_wrap".into(), opts.line_wrap.into());
        m.insert("font_size".into(), opts.font_size.clone().into());
        m.insert("body".into(), text(body).into());
        m.insert("styles".into(), names);
        return Some(Ok(Value::Object(m)));
    }
    if !flag("full", true) {
        return Some(Ok(Value::String(text(body))));
    }
    let sheet = match opts.sheet() {
        Ok(p) => p,
        Err(e) => return Some(Err(e)),
    };
    let mut out = Vec::new();
    if opts.latex {
        latex(&mut out, &opts.title, conv.links, &body);
    } else {
        let extra: Vec<String> = registry
            .entries()
            .iter()
            .filter(|e| conv.used.contains(&e.key))
            .map(|e| format!(".{} {{ {}; }}", e.key, e.rule.kw))
            .collect();
        let extra: Vec<&str> = extra.iter().map(String::as_str).collect();
        let mut style = Vec::new();
        used_block(&mut style, &sheet, &conv.used, &extra);
        let doc = HtmlDoc {
            output_encoding: &opts.output_encoding,
            title: &opts.title,
            font_size: &opts.font_size,
        };
        html(&mut out, &doc, &style, &body);
    }
    Some(Ok(Value::String(text(out))))
}
