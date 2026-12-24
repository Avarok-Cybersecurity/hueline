//! `linkify`: ansi2html's `url_matcher` (spec 01, 04b §2). A match is a scheme followed by one
//! or more URL characters or `%XX` escapes, taken greedily; the pattern's optional trailing
//! punctuation group can never match after that greedy run, so it is omitted.

const SCHEMES: [&[u8]; 9] = [
    b"https://",
    b"http://",
    b"ftps://",
    b"ftp://",
    b"gopher://",
    b"telnet://",
    b"nntp://",
    b"mailto:",
    b"news:",
];

fn is_url_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"-()_.!~*';/?#:@&=+$,".contains(&b)
}

/// The end of a URL match starting at `s[i]`, if one starts there.
pub fn match_at(s: &[u8], i: usize) -> Option<usize> {
    let rest = &s[i..];
    let scheme = SCHEMES.iter().find(|p| rest.starts_with(p))?;
    let start = i + scheme.len();
    let mut j = start;
    while j < s.len() {
        if s[j] == b'%'
            && j + 2 < s.len()
            && s[j + 1].is_ascii_hexdigit()
            && s[j + 2].is_ascii_hexdigit()
        {
            j += 3;
        } else if is_url_byte(s[j]) {
            j += 1;
        } else {
            break;
        }
    }
    (j > start).then_some(j)
}

/// Appends `src` with every URL replaced by `<a href="M">M</a>` (or `\url{M}` in LaTeX).
pub fn linkify_into(out: &mut Vec<u8>, src: &[u8], latex: bool) {
    let mut last = 0;
    let mut i = 0;
    while i < src.len() {
        let b = src[i];
        let candidate = matches!(b, b'h' | b'f' | b'g' | b't' | b'n' | b'm');
        match candidate.then(|| match_at(src, i)).flatten() {
            Some(end) => {
                out.extend_from_slice(&src[last..i]);
                let url = &src[i..end];
                if latex {
                    out.extend_from_slice(b"\\url{");
                    out.extend_from_slice(url);
                    out.push(b'}');
                } else {
                    out.extend_from_slice(b"<a href=\"");
                    out.extend_from_slice(url);
                    out.extend_from_slice(b"\">");
                    out.extend_from_slice(url);
                    out.extend_from_slice(b"</a>");
                }
                i = end;
                last = end;
            }
            None => i += 1,
        }
    }
    out.extend_from_slice(&src[last..]);
}

#[cfg(test)]
mod tests {
    fn link(s: &str) -> String {
        let mut out = Vec::new();
        super::linkify_into(&mut out, s.as_bytes(), false);
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn matches_like_the_documented_probes() {
        assert_eq!(
            link("see http://a.b/c x"),
            "see <a href=\"http://a.b/c\">http://a.b/c</a> x"
        );
        assert_eq!(
            link("http://a.b/%zz"),
            "<a href=\"http://a.b/\">http://a.b/</a>%zz"
        );
        assert_eq!(
            link("http://a.b/%41x"),
            "<a href=\"http://a.b/%41x\">http://a.b/%41x</a>"
        );
        assert_eq!(
            link("http://a.b/c, next"),
            "<a href=\"http://a.b/c,\">http://a.b/c,</a> next"
        );
        assert_eq!(
            link("www.example.com HTTP://A.B http://"),
            "www.example.com HTTP://A.B http://"
        );
        assert_eq!(link("news:x"), "<a href=\"news:x\">news:x</a>");
    }
}
