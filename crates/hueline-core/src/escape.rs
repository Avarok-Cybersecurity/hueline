//! HTML escaping of text: `&` → `&amp;`, `<` → `&lt;`, `>` → `&gt;` (spec 04 §4).

/// Appends `src` to `out`, escaped.
pub fn escape_into(out: &mut Vec<u8>, src: &[u8]) {
    let mut last = 0;
    for i in memchr::memchr3_iter(b'&', b'<', b'>', src) {
        out.extend_from_slice(&src[last..i]);
        out.extend_from_slice(match src[i] {
            b'&' => b"&amp;",
            b'<' => b"&lt;",
            _ => b"&gt;",
        });
        last = i + 1;
    }
    out.extend_from_slice(&src[last..]);
}

#[cfg(test)]
mod tests {
    #[test]
    fn escapes_three_characters_only() {
        let mut out = Vec::new();
        super::escape_into(&mut out, b"a<b>&\"'&amp;");
        assert_eq!(out, b"a&lt;b&gt;&amp;\"'&amp;amp;");
    }
}
