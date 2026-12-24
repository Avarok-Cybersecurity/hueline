//! The eight colour schemes (spec 05 §3) and the VT100 line-drawing table (spec 01, 03 §4).

/// Sixteen colour strings: the normal colours 0-7, then the bright ones 8-15.
pub type Palette = [&'static str; 16];

/// Every scheme, in the key order of ansi2html's `SCHEME` dict (also the CLI's choices order).
pub const SCHEMES: [(&str, Palette); 8] = [
    (
        "ansi2html",
        [
            "#000316", "#aa0000", "#00aa00", "#aa5500", "#0000aa", "#E850A8", "#00aaaa", "#F5F1DE",
            "#7f7f7f", "#ff0000", "#00ff00", "#ffff00", "#5c5cff", "#ff00ff", "#00ffff", "#ffffff",
        ],
    ),
    (
        "dracula",
        [
            "#2E3436", "#FF5555", "#50FA7B", "#F1FA8C", "#BD93F9", "#FF79C6", "#8BE9FD", "#BFBFBF",
            "#4D4D4D", "#FF6E67", "#5AF78E", "#F4F99D", "#CAA9FA", "#FF92D0", "#9AEDFE", "#E6E6E6",
        ],
    ),
    (
        "mint-terminal",
        [
            "#2E3436", "#CC0000", "#4E9A06", "#C4A000", "#3465A4", "#75507B", "#06989A", "#D3D7CF",
            "#555753", "#EF2929", "#8AE234", "#FCE94F", "#729FCF", "#AD7FA8", "#34E2E2", "#EEEEEC",
        ],
    ),
    (
        "osx",
        [
            "#000000", "#c23621", "#25bc24", "#adad27", "#492ee1", "#d338d3", "#33bbc8", "#cbcccd",
            "#404040", "#ff7661", "#65fc64", "#eded67", "#896eff", "#ff78ff", "#73fbff", "#ffffff",
        ],
    ),
    (
        "osx-basic",
        [
            "#000000", "#800000", "#008000", "#808000", "#000080", "#800080", "#008080", "#808080",
            "#666666", "#e60000", "#00d900", "#e6e600", "#0000ff", "#e600e6", "#00e6e6", "#e6e6e6",
        ],
    ),
    (
        "osx-solid-colors",
        [
            "#000000", "#990000", "#00a600", "#999900", "#0000b3", "#b300b3", "#00a6b3", "#bfbfbf",
            "#666666", "#e60000", "#00d900", "#e6e600", "#0000ff", "#e600e6", "#00e6e6", "#e6e6e6",
        ],
    ),
    (
        "solarized",
        [
            "#262626", "#d70000", "#5f8700", "#af8700", "#0087ff", "#af005f", "#00afaf", "#e4e4e4",
            "#1c1c1c", "#d75f00", "#585858", "#626262", "#808080", "#5f5faf", "#8a8a8a", "#ffffd7",
        ],
    ),
    (
        "xterm",
        [
            "#000000", "#cd0000", "#00cd00", "#cdcd00", "#0000ee", "#cd00cd", "#00cdcd", "#e5e5e5",
            "#7f7f7f", "#ff0000", "#00ff00", "#ffff00", "#5c5cff", "#ff00ff", "#00ffff", "#ffffff",
        ],
    ),
];

/// The palette of a scheme name (case-sensitive), if it is one of [`SCHEMES`].
pub fn scheme(name: &str) -> Option<&'static Palette> {
    SCHEMES.iter().find(|(n, _)| *n == name).map(|(_, p)| p)
}

/// VT100 special graphics (`ESC ( 0`): source letter → box-drawing character, in the insertion
/// order of ansi2html's `VT100_BOX_CODES`.
pub const VT100_BOX: [(u8, char); 11] = [
    (b'q', '─'),
    (b't', '├'),
    (b'u', '┤'),
    (b'v', '┴'),
    (b'w', '┬'),
    (b'x', '│'),
    (b'j', '┘'),
    (b'k', '┐'),
    (b'l', '┌'),
    (b'm', '└'),
    (b'n', '┼'),
];

/// The box-drawing replacement of an ASCII byte, if it has one.
pub fn vt100_box(byte: u8) -> Option<char> {
    VT100_BOX.iter().find(|(b, _)| *b == byte).map(|(_, c)| *c)
}

/// The fixed body/inverse colours `(foreground, background)`; only their roles swap with
/// `dark_bg` (spec 05 §4).
pub fn body_colors(dark_bg: bool) -> (&'static str, &'static str) {
    if dark_bg {
        ("#AAAAAA", "#000000")
    } else {
        ("#000000", "#AAAAAA")
    }
}

/// The `#rrggbb` colour of a 256-colour index 16..=255 (xterm cube and grey ramp, lower case).
pub fn cube_color(index: u8) -> String {
    let v = if index >= 232 {
        let g = 8 + 10 * u32::from(index - 232);
        (g, g, g)
    } else {
        let n = u32::from(index - 16);
        let level = |x: u32| if x == 0 { 0 } else { 55 + 40 * x };
        (level(n / 36), level((n / 6) % 6), level(n % 6))
    };
    format!("#{:02x}{:02x}{:02x}", v.0, v.1, v.2)
}
