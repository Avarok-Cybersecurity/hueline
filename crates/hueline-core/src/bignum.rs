//! Non-negative integers of any size, as Python's `int()` reads SGR parameters: printed in
//! decimal (`str`, `%03d`) and upper-case hexadecimal (`%02X`).

use std::fmt::Write as _;

/// A parameter value: exact in a `u64` up to 19 significant digits, else its decimal digits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Num {
    Small(u64),
    /// ASCII digits without leading zeros, more than 19 of them.
    Big(Box<str>),
}

impl Num {
    /// The value when it fits a `u64` (callers compare it against small codes).
    pub fn small(&self) -> Option<u64> {
        match self {
            Num::Small(v) => Some(*v),
            Num::Big(_) => None,
        }
    }

    /// `str(n)`, appended to `out`.
    pub fn write_dec(&self, out: &mut Vec<u8>) {
        match self {
            Num::Small(v) => write_u64(out, *v),
            Num::Big(d) => out.extend_from_slice(d.as_bytes()),
        }
    }

    /// `'%03d' % n`, appended to `out`.
    pub fn write_dec3(&self, out: &mut Vec<u8>) {
        if let Num::Small(v) = self {
            if *v < 10 {
                out.extend_from_slice(b"00");
            } else if *v < 100 {
                out.push(b'0');
            }
        }
        self.write_dec(out);
    }

    /// `'%02X' % n`.
    pub fn hex2(&self) -> String {
        match self {
            Num::Small(v) => format!("{v:02X}"),
            Num::Big(d) => big_hex(d.as_bytes()),
        }
    }
}

/// Appends the decimal digits of `v`.
pub fn write_u64(out: &mut Vec<u8>, mut v: u64) {
    let mut buf = [0u8; 20];
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    out.extend_from_slice(&buf[i..]);
}

/// Upper-case hexadecimal of a decimal digit string: base 10^9 limbs, then repeated division
/// by 2^32 (linear in the limbs per output word).
fn big_hex(digits: &[u8]) -> String {
    const BASE: u64 = 1_000_000_000;
    let mut limbs: Vec<u64> = Vec::with_capacity(digits.len() / 9 + 1);
    let head = digits.len() % 9;
    let mut chunks: Vec<&[u8]> = Vec::new();
    if head > 0 {
        chunks.push(&digits[..head]);
    }
    chunks.extend(digits[head..].chunks(9));
    for chunk in chunks {
        let v = chunk
            .iter()
            .fold(0u64, |acc, &d| acc * 10 + u64::from(d - b'0'));
        limbs.push(v);
    }
    let mut words: Vec<u32> = Vec::new();
    while limbs.iter().any(|&l| l != 0) {
        let mut rem = 0u64;
        for limb in limbs.iter_mut() {
            let cur = rem * BASE + *limb;
            *limb = cur >> 32;
            rem = cur & 0xFFFF_FFFF;
        }
        words.push(rem as u32);
        let lead = limbs.iter().position(|&l| l != 0).unwrap_or(limbs.len());
        limbs.drain(..lead);
    }
    let mut out = String::new();
    for (i, w) in words.iter().rev().enumerate() {
        if i == 0 {
            let _ = write!(out, "{w:X}");
        } else {
            let _ = write!(out, "{w:08X}");
        }
    }
    if out.len() < 2 {
        out.insert(0, '0');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dec3(n: &Num) -> String {
        let mut out = Vec::new();
        n.write_dec3(&mut out);
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn small_formats() {
        assert_eq!(dec3(&Num::Small(1)), "001");
        assert_eq!(dec3(&Num::Small(42)), "042");
        assert_eq!(dec3(&Num::Small(1000)), "1000");
        assert_eq!(Num::Small(1).hex2(), "01");
        assert_eq!(Num::Small(300).hex2(), "12C");
    }

    #[test]
    fn big_formats() {
        let n = Num::Big("99999999999999999999".into());
        assert_eq!(dec3(&n), "99999999999999999999");
        assert_eq!(n.hex2(), "56BC75E2D630FFFFF");
        let p = Num::Big(format!("1{}", "0".repeat(30)).into());
        assert_eq!(p.hex2(), "C9F2C9CD04674EDEA40000000");
    }
}
