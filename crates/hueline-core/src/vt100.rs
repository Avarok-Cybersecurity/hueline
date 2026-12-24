//! VT100 line drawing (spec 03 §4): `ESC ( 0` / `ESC ( B` designators are removed, and every
//! segment after a `0` designator except the last is mapped through the box table.

use crate::palette::vt100_box;

/// Whether `s` holds a designator (so the pre-pass must run).
pub fn has_designator(s: &[u8]) -> bool {
    memchr::memmem::find_iter(s, b"\x1b(").any(|i| matches!(s.get(i + 2), Some(b'0' | b'B')))
}

/// The text with designators removed and the mapping applied.
pub fn apply(s: &[u8]) -> Vec<u8> {
    let mut cuts: Vec<(usize, u8)> = Vec::new();
    for i in memchr::memmem::find_iter(s, b"\x1b(") {
        if let Some(&d @ (b'0' | b'B')) = s.get(i + 2) {
            cuts.push((i, d));
        }
    }
    let mut out = Vec::with_capacity(s.len());
    let mut start = 0;
    let mut mapped = false;
    for (n, &(at, designator)) in cuts.iter().enumerate() {
        copy_segment(&mut out, &s[start..at], mapped);
        start = at + 3;
        // The last segment is never mapped.
        mapped = designator == b'0' && n + 1 < cuts.len();
    }
    copy_segment(&mut out, &s[start..], false);
    out
}

fn copy_segment(out: &mut Vec<u8>, seg: &[u8], mapped: bool) {
    if !mapped {
        out.extend_from_slice(seg);
        return;
    }
    let mut buf = [0u8; 4];
    for &b in seg {
        match vt100_box(b) {
            Some(c) => out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes()),
            None => out.push(b),
        }
    }
}

#[cfg(test)]
mod tests {
    fn run(s: &str) -> String {
        String::from_utf8(super::apply(s.as_bytes())).unwrap()
    }

    #[test]
    fn probes() {
        assert_eq!(run("\x1b(0qx\x1b(Bqx"), "─│qx");
        assert_eq!(run("\x1b(0q"), "q");
        assert_eq!(run("\x1b(0q\x1b(0q"), "─q");
        assert_eq!(run("\x1b(0q\x1b(0x\x1b(0j"), "─│j");
        assert_eq!(run("\x1b(A\x1b)0q"), "\x1b(A\x1b)0q");
    }
}
