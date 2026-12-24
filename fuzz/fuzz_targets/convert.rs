//! Fuzzes the whole conversion: any input, every option combination and span style. The
//! first byte selects the options; the rest is the text (lossily made UTF-8). Nothing may
//! panic, and the output must be UTF-8.
#![no_main]

use hueline_core::palette::SCHEMES;
use hueline_core::post::finish;
use hueline_core::sheet::SheetParams;
use hueline_core::{convert, InlineStyles, Options, Registry, Spans};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((&flags, rest)) = data.split_first() else { return };
    let text = String::from_utf8_lossy(rest);
    let options = Options {
        latex: flags & 1 != 0,
        escaped: flags & 2 != 0,
        linkify: flags & 4 != 0,
        int_max_str_digits: if flags & 8 != 0 { 0 } else { 4300 },
    };
    let palette = SCHEMES[usize::from(flags >> 5)].1;
    let mut table = InlineStyles::new(&SheetParams { dark_bg: flags & 16 != 0, line_wrap: true, palette });
    let spans = if flags & 32 != 0 { Spans::Inline(&mut table) } else { Spans::Classes };
    let mut registry = Registry::new(Vec::new());
    if let Ok(conv) = convert(text.as_bytes(), &options, spans, &mut registry) {
        let body = finish(conv.body, flags & 64 != 0, flags & 128 != 0);
        assert!(std::str::from_utf8(&body).is_ok());
    }
});
