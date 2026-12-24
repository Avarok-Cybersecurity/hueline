//! The SGR attribute state (spec 03b §3) and its class list (§4).

use crate::bignum::Num;
use crate::params::small_at;

/// A foreground or background colour slot value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Color {
    /// 30-37 / 90-97 (foreground) or 40-47 / 100-107 (background): class `ansi<code>`.
    Basic(u8),
    /// A bare 38/48 with no usable colour: class `ansi38` / `ansi48`.
    Bare(u8),
    /// `38;5;n` / `48;5;n`: class `ansi38-n`.
    Index(u8, Num),
    /// `38;2;r;g;b` / `48;2;r;g;b`: class `ansi38-RRRGGGBBB` (`%03d` each).
    True(u8, Num, Num, Num),
}

/// The attribute state that spans are derived from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub intensity: Option<u8>,
    pub italic: bool,
    pub blink: Option<u8>,
    pub underline: bool,
    pub crossed: bool,
    pub hidden: bool,
    pub negative: bool,
    pub fg: Option<Color>,
    pub bg: Option<Color>,
}

/// One class of a span's class list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class<'a> {
    /// `ansi1`, `ansi2`, `ansi3`, `ansi4`, `ansi5`, `ansi6`, `ansi8`, `ansi9`.
    Attr(u8),
    InvBackground,
    InvForeground,
    /// `ansi<colour>` or, when `inv`, `inv<colour>`.
    Color {
        inv: bool,
        color: &'a Color,
    },
}

/// A truecolour rule to register: `(is_foreground, code 38|48, r, g, b)`.
pub type TrueColor<'a> = (bool, u8, &'a Num, &'a Num, &'a Num);

impl State {
    /// Applies `fields[start..]` left to right; `register` is called for each truecolour
    /// colour as it is applied.
    pub fn apply(&mut self, fields: &[Num], start: usize, register: &mut dyn FnMut(TrueColor<'_>)) {
        let mut i = start;
        while i < fields.len() {
            let Some(code) = small_at(fields, i) else {
                i += 1;
                continue;
            };
            if code == 38 || code == 48 {
                i += self.extended(fields, i, code as u8, register);
                continue;
            }
            match code {
                1 | 2 => self.intensity = Some(code as u8),
                22 => self.intensity = None,
                3 => self.italic = true,
                23 => self.italic = false,
                4 => self.underline = true,
                24 => self.underline = false,
                5 | 6 => self.blink = Some(code as u8),
                25 => self.blink = None,
                7 => self.negative = true,
                27 => self.negative = false,
                8 => self.hidden = true,
                28 => self.hidden = false,
                9 => self.crossed = true,
                29 => self.crossed = false,
                30..=37 | 90..=97 => self.fg = Some(Color::Basic(code as u8)),
                39 => self.fg = None,
                40..=47 | 100..=107 => self.bg = Some(Color::Basic(code as u8)),
                49 => self.bg = None,
                _ => {}
            }
            i += 1;
        }
    }

    /// An extended colour at `i`; returns how many fields it consumed.
    fn extended(
        &mut self,
        fields: &[Num],
        i: usize,
        base: u8,
        register: &mut dyn FnMut(TrueColor<'_>),
    ) -> usize {
        let (color, used) = match (fields.get(i + 1), small_at(fields, i + 1)) {
            (Some(_), Some(5)) => match fields.get(i + 2) {
                Some(n) => (Color::Index(base, n.clone()), 3),
                None => return 1,
            },
            (Some(_), Some(2)) => match (fields.get(i + 2), fields.get(i + 3), fields.get(i + 4)) {
                (Some(r), Some(g), Some(b)) => {
                    register((base == 38, base, r, g, b));
                    (Color::True(base, r.clone(), g.clone(), b.clone()), 5)
                }
                _ => return 1,
            },
            _ => (Color::Bare(base), 1),
        };
        if base == 38 {
            self.fg = Some(color);
        } else {
            self.bg = Some(color);
        }
        used
    }

    /// The class list, in the fixed order of spec 03b §4; returns how many entries of `out`
    /// were filled.
    pub fn classes<'a>(&'a self, out: &mut [Class<'a>; 8]) -> usize {
        let mut n = 0;
        let mut push = |c: Class<'a>| {
            out[n] = c;
            n += 1;
        };
        if let Some(level) = self.intensity {
            push(Class::Attr(level));
        }
        if self.italic {
            push(Class::Attr(3));
        }
        if let Some(rate) = self.blink {
            push(Class::Attr(rate));
        }
        if self.underline {
            push(Class::Attr(4));
        }
        if self.crossed {
            push(Class::Attr(9));
        }
        if self.hidden {
            push(Class::Attr(8));
        }
        let inv = self.negative;
        match (&self.fg, inv) {
            (Some(color), _) => push(Class::Color { inv, color }),
            (None, true) => push(Class::InvBackground),
            (None, false) => {}
        }
        match (&self.bg, inv) {
            (Some(color), _) => push(Class::Color { inv, color }),
            (None, true) => push(Class::InvForeground),
            (None, false) => {}
        }
        n
    }
}
