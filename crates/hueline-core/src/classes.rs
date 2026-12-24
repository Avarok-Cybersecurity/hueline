//! Class names: writing them, and the dense ids of the 1,098 classes that have a rule in the
//! static style sheet.

use crate::bignum::{write_u64, Num};
use crate::state::{Class, Color};

/// Number of classes with a static rule.
pub const STATIC_CLASSES: usize = 74 + 4 * 256;

const ATTRS: [u8; 8] = [1, 2, 3, 4, 5, 6, 8, 9];

fn basic_slot(code: u8) -> usize {
    match code {
        30..=37 => usize::from(code - 30),
        40..=47 => usize::from(code - 40) + 8,
        90..=97 => usize::from(code - 90) + 16,
        _ => usize::from(code - 100) + 24,
    }
}

/// The id of an `ansi<code>` (or `inv<code>`) basic colour class.
pub fn basic_id(code: u8, inv: bool) -> usize {
    10 + 2 * basic_slot(code) + usize::from(inv)
}

/// The id of `ansi38-n`, `inv38-n`, `ansi48-n` or `inv48-n` for n < 256.
pub fn index_id(base: u8, inv: bool, n: u8) -> usize {
    74 + (usize::from(base == 48) * 2 + usize::from(inv)) * 256 + usize::from(n)
}

/// The id of an attribute class `ansi1` ... `ansi9`.
pub fn attr_id(level: u8) -> usize {
    ATTRS.iter().position(|&a| a == level).unwrap_or(0)
}

pub const INV_BACKGROUND: usize = 8;
pub const INV_FOREGROUND: usize = 9;

/// The static id of a class, or `None` when the sheet has no rule for it.
pub fn static_id(class: &Class<'_>) -> Option<usize> {
    match class {
        Class::Attr(level) => Some(attr_id(*level)),
        Class::InvBackground => Some(INV_BACKGROUND),
        Class::InvForeground => Some(INV_FOREGROUND),
        Class::Color { inv, color } => match color {
            Color::Basic(code) => Some(basic_id(*code, *inv)),
            Color::Index(base, Num::Small(n)) if *n < 256 => Some(index_id(*base, *inv, *n as u8)),
            _ => None,
        },
    }
}

/// Appends a class name.
pub fn write_class(out: &mut Vec<u8>, class: &Class<'_>) {
    match class {
        Class::Attr(level) => {
            out.extend_from_slice(b"ansi");
            out.push(b'0' + level);
        }
        Class::InvBackground => out.extend_from_slice(b"inv_background"),
        Class::InvForeground => out.extend_from_slice(b"inv_foreground"),
        Class::Color { inv, color } => {
            out.extend_from_slice(if *inv { b"inv" } else { b"ansi" });
            match color {
                Color::Basic(code) | Color::Bare(code) => write_u64(out, u64::from(*code)),
                Color::Index(base, n) => {
                    write_u64(out, u64::from(*base));
                    out.push(b'-');
                    n.write_dec(out);
                }
                Color::True(base, r, g, b) => {
                    write_u64(out, u64::from(*base));
                    out.push(b'-');
                    r.write_dec3(out);
                    g.write_dec3(out);
                    b.write_dec3(out);
                }
            }
        }
    }
}

/// The name of a static class id.
pub fn static_name(id: usize) -> String {
    let mut out = Vec::new();
    write_static_name(&mut out, id);
    String::from_utf8_lossy(&out).into_owned()
}

/// Appends the name of a static class id.
pub fn write_static_name(out: &mut Vec<u8>, id: usize) {
    if id < 8 {
        write_class(out, &Class::Attr(ATTRS[id]));
    } else if id == INV_BACKGROUND {
        write_class(out, &Class::InvBackground);
    } else if id == INV_FOREGROUND {
        write_class(out, &Class::InvForeground);
    } else if id < 74 {
        let slot = (id - 10) / 2;
        let base = [30u8, 40, 90, 100][slot / 8];
        let color = Color::Basic(base + (slot % 8) as u8);
        let inv = (id - 10) % 2 == 1;
        write_class(out, &Class::Color { inv, color: &color });
    } else {
        let k = (id - 74) / 256;
        let color = Color::Index(
            if k >= 2 { 48 } else { 38 },
            Num::Small(((id - 74) % 256) as u64),
        );
        write_class(
            out,
            &Class::Color {
                inv: k % 2 == 1,
                color: &color,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_round_trip_through_names() {
        let names: Vec<String> = (0..STATIC_CLASSES).map(static_name).collect();
        let unique: std::collections::HashSet<&String> = names.iter().collect();
        assert_eq!(unique.len(), STATIC_CLASSES);
        assert_eq!(names[basic_id(31, false)], "ansi31");
        assert_eq!(names[basic_id(107, true)], "inv107");
        assert_eq!(names[index_id(48, true, 255)], "inv48-255");
        assert_eq!(names[attr_id(9)], "ansi9");
    }
}
