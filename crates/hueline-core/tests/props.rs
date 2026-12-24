//! Properties of the core on generated input: no panic in any mode, plain text passes through
//! escaped and unchanged otherwise, spans balance without cursor-up, conversions are pure.

use hueline_core::palette::SCHEMES;
use hueline_core::post::finish;
use hueline_core::sheet::SheetParams;
use hueline_core::{convert, InlineStyles, Options, Registry, Spans};
use proptest::prelude::*;

/// Fragments that exercise every recogniser: SGR (with extended colours, separators, huge
/// numbers and Unicode digits), cursor-up, other CSI finals, OSC links, VT100, raw text.
fn fragment(cursor_up: bool) -> impl Strategy<Value = String> {
    let param = prop_oneof![
        (0u32..110).prop_map(|n| n.to_string()),
        Just("38".to_string()),
        Just("48".to_string()),
        Just("5".to_string()),
        Just("2".to_string()),
        Just("99999999999999999999".to_string()),
        Just("３".to_string()),
    ];
    let sep = prop_oneof![6 => Just(";"), 2 => Just(":"), 1 => Just(";;"), 1 => Just(";:"), 1 => Just("")];
    let finals: &'static [&'static str] = if cursor_up {
        &["m", "M", "A", "K", "H", "a", "`"]
    } else {
        &["m", "M", "K", "H", "a", "`"]
    };
    let sgr = (
        proptest::collection::vec((param, sep), 0..8),
        any::<bool>(),
        proptest::sample::select(finals),
    );
    prop_oneof![
        3 => sgr.prop_map(|(ps, trailing, f)| {
            let mut body: String = ps.iter().map(|(p, s)| format!("{p}{s}")).collect();
            if !trailing {
                body.truncate(body.trim_end_matches([';', ':']).len());
            }
            format!("\x1b[{body}{f}")
        }),
        2 => "[a-z <>&\"'\n\r\t\u{7}é😀]{0,8}",
        1 => Just("\x1b]8;;http://x/?a=<1>\"\x07t<&>\x1b]8;;\x07".to_string()),
        1 => Just("\x1b(0qx".to_string()),
        1 => Just("\x1b(B".to_string()),
        1 => Just("see http://a.b/c?d=e&f ok".to_string()),
        1 => Just("\x1b".to_string()),
        1 => Just("\x1b[".to_string()),
    ]
}

fn input(cursor_up: bool) -> impl Strategy<Value = String> {
    proptest::collection::vec(fragment(cursor_up), 0..24).prop_map(|v| v.concat())
}

fn options() -> impl Strategy<Value = Options> {
    (
        any::<bool>(),
        any::<bool>(),
        any::<bool>(),
        prop_oneof![Just(0usize), Just(4300), Just(3)],
    )
        .prop_map(|(latex, escaped, linkify, limit)| Options {
            latex,
            escaped,
            linkify,
            int_max_str_digits: limit,
        })
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn run(
    text: &str,
    o: &Options,
    inline: Option<&mut InlineStyles>,
) -> Result<String, hueline_core::Error> {
    let spans = match inline {
        Some(t) => Spans::Inline(t),
        None => Spans::Classes,
    };
    let conv = convert(text.as_bytes(), o, spans, &mut Registry::new(Vec::new()))?;
    Ok(String::from_utf8(conv.body).expect("output is UTF-8"))
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 2048, ..ProptestConfig::default() })]

    #[test]
    fn never_panics_and_output_is_utf8(text in input(true), o in options(), scheme in 0usize..8, dark in any::<bool>(), inline in any::<bool>(), markup in any::<bool>()) {
        let p = SheetParams { dark_bg: dark, line_wrap: true, palette: SCHEMES[scheme].1 };
        let mut table = InlineStyles::new(&p);
        if let Ok(body) = run(&text, &o, inline.then_some(&mut table)) {
            let done = finish(body.into_bytes(), markup, true);
            prop_assert!(String::from_utf8(done).is_ok());
        } else {
            // Only inline LaTeX may fail (KeyError / IndexError semantics).
            prop_assert!(inline && o.latex);
        }
    }

    #[test]
    fn plain_text_passes_through(text in "[^\u{1b}]{0,200}", latex in any::<bool>(), escaped in any::<bool>()) {
        let o = Options { latex, escaped, linkify: false, int_max_str_digits: 4300 };
        let want = if escaped && !latex { escape(&text) } else { text.clone() };
        prop_assert_eq!(run(&text, &o, None).unwrap(), want);
    }

    #[test]
    fn spans_balance_without_cursor_up(text in input(false)) {
        let o = Options { latex: false, escaped: true, linkify: false, int_max_str_digits: 4300 };
        let body = run(&text, &o, None).unwrap();
        prop_assert_eq!(body.matches("<span ").count(), body.matches("</span>").count());
        let latex = run(&text, &Options { latex: true, ..o }, None).unwrap();
        let opens = latex.matches("\\textcolor{").count();
        let closes = latex.matches('}').count();
        prop_assert!(closes >= 2 * opens, "{} braces for {} groups", closes, opens);
    }

    #[test]
    fn conversions_carry_no_state(text in input(true), o in options()) {
        prop_assert_eq!(run(&text, &o, None).ok(), run(&text, &o, None).ok());
    }
}
