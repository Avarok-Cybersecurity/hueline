//! SGR parameter strings → integer lists (spec 03b §1) and the reset point (§2).

use crate::bignum::Num;
use crate::digits::{decimal_value, decode};

/// The outcome of reading a parameter string into `fields`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parsed {
    /// Empty, an empty field, or a field over the digit limit: reset, apply nothing.
    Reset,
    /// `fields` holds the values.
    List,
}

/// Reads `params` (Unicode decimal digits, `;` and `:`) into `fields`, reusing its storage.
/// `limit` is the interpreter's `int()` digit limit (0: none).
pub fn parse(params: &[u8], limit: usize, fields: &mut Vec<Num>) -> Parsed {
    fields.clear();
    if params.is_empty() {
        return Parsed::Reset;
    }
    let mut i = 0;
    loop {
        // One field: digits until a separator or the end.
        let mut value: u64 = 0;
        let mut count = 0usize;
        let mut significant = 0usize;
        let mut big: Option<Vec<u8>> = None;
        while i < params.len() && params[i] != b';' && params[i] != b':' {
            let (digit, width) = if params[i] < 0x80 {
                (params[i] - b'0', 1)
            } else {
                let (cp, w) = decode(&params[i..]);
                (decimal_value(cp).unwrap_or(0), w)
            };
            i += width;
            count += 1;
            if significant == 0 && digit == 0 {
                continue;
            }
            significant += 1;
            if let Some(digits) = big.as_mut() {
                digits.push(b'0' + digit);
            } else if significant > 19 {
                let mut digits = Vec::with_capacity(32);
                super::bignum::write_u64(&mut digits, value);
                digits.push(b'0' + digit);
                big = Some(digits);
            } else {
                value = value * 10 + u64::from(digit);
            }
        }
        if count == 0 || (limit > 0 && count > limit) {
            return Parsed::Reset;
        }
        fields.push(match big {
            Some(d) => Num::Big(String::from_utf8_lossy(&d).into()),
            None => Num::Small(value),
        });
        if i == params.len() {
            return Parsed::List;
        }
        // A run of one separator kind is one separator; a run mixing both holds an empty
        // field; a run at the end is a trailing empty field.
        let first = params[i];
        while i < params.len() && params[i] == first {
            i += 1;
        }
        if i == params.len() || params[i] == b';' || params[i] == b':' {
            return Parsed::Reset;
        }
    }
}

/// The small value of field `i`, if it exists and fits.
pub fn small_at(fields: &[Num], i: usize) -> Option<u64> {
    fields.get(i).and_then(Num::small)
}

/// The index of the last `0` outside extended-colour groups, if any (spec 03b §2).
pub fn reset_point(fields: &[Num]) -> Option<usize> {
    let mut i = 0;
    let mut found = None;
    while i < fields.len() {
        match small_at(fields, i) {
            Some(38) | Some(48) => {
                i += if small_at(fields, i + 1) == Some(5) {
                    3
                } else {
                    5
                }
            }
            Some(0) => {
                found = Some(i);
                i += 1;
            }
            _ => i += 1,
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(p: &str) -> Option<Vec<Num>> {
        let mut f = Vec::new();
        (parse(p.as_bytes(), 4300, &mut f) == Parsed::List).then_some(f)
    }

    fn smalls(p: &str) -> Vec<u64> {
        list(p)
            .unwrap()
            .iter()
            .map(|n| n.small().unwrap())
            .collect()
    }

    #[test]
    fn separators() {
        for reset in [
            "", ";", ";31", "31;", "::31", "31::", "4;;", "1;:31", "1:;31",
        ] {
            assert!(list(reset).is_none(), "{reset:?}");
        }
        assert_eq!(smalls("31;;1"), [31, 1]);
        assert_eq!(smalls("1::31"), [1, 31]);
        assert_eq!(smalls("38:5:196"), [38, 5, 196]);
    }

    #[test]
    fn digits_and_limits() {
        assert_eq!(smalls("00000000000000000031"), [31]);
        assert_eq!(smalls("３１"), [31]);
        let long = format!("{}31", "0".repeat(4298));
        assert_eq!(smalls(&long), [31]);
        assert!(list(&format!("0{long}")).is_none());
        let mut f = Vec::new();
        assert_eq!(
            parse(format!("0{long}").as_bytes(), 0, &mut f),
            Parsed::List
        );
        assert_eq!(
            list("99999999999999999999").unwrap(),
            [Num::Big("99999999999999999999".into())]
        );
    }

    #[test]
    fn reset_points() {
        let at = |p: &str| reset_point(&list(p).unwrap());
        assert_eq!(at("31;0"), Some(1));
        assert_eq!(at("38;0;1"), None);
        assert_eq!(at("38;9;1;1;0"), None);
        assert_eq!(at("38;9;1;1;1;0"), Some(5));
        assert_eq!(at("38;5;1;0"), Some(3));
        assert_eq!(at("38;5;0"), None);
        assert_eq!(at("38;5;38;0;3"), Some(3));
    }
}
