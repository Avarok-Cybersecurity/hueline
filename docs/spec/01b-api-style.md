# 01b — Public API: `ansi2html.style` and `ansi2html.util`

All behaviour below was recorded by calling the functions with chosen arguments
(golden ids `style-*`).

## `ansi2html.style`

### `SCHEME: dict[str, tuple[str, ...]]`

Eight palettes of 16 colour strings each, in this key order:
`ansi2html, dracula, mint-terminal, osx, osx-basic, osx-solid-colors, solarized, xterm`.
Index 0–7 are the normal colours (black, red, green, yellow, blue, magenta, cyan, white),
8–15 the bright ones. The exact strings (case preserved — some are upper-case) are listed in
`05-css.md`. `ansi2html.converter.SCHEME` is the same object.

### `class Rule(klass: str, **kw: str) -> None`

A CSS rule. Observed attributes after `Rule('.x', color='red', background_color='#fff')`:

| Attribute | Value |
|---|---|
| `klass` | `'.x'` (as given, normally with leading dot) |
| `kw` | `'background-color: #fff; color: red'` — keyword names sorted ascending, `_` replaced by `-`, each `name: value`, joined by `'; '` |
| `kwl` | `[('background-color', 'fff'), ('color', 'ed')]` — same order, value with its **first character dropped** (meant to strip `#`; applies to any value) |

`str(rule)` → `'%s { %s; }' % (klass, kw)`:
`'.x { background-color: #fff; color: red; }'`. With no keywords: `Rule('.y')` →
`'.y { ; }'`. `Rule('.z', font_weight='bold', text_decoration='underline', a_b_c='1')` →
`'.z { a-b-c: 1; font-weight: bold; text-decoration: underline; }'`. No custom `__repr__`,
`__eq__` or `__hash__` (identity semantics).

The LaTeX-inline renderer reads colour values from `kwl` (hence `aa0000` without `#`).

### `get_styles(dark_bg: bool = True, line_wrap: bool = True, scheme: str = 'ansi2html') -> List[Rule]`

Returns the 1101 static rules (no truecolour rules) in the order given in `05-css.md`.
Unknown scheme → `ValueError: Unsupported color scheme 'nope'`.

### Colour helpers (pure functions)

| Function | Behaviour (all observed) |
|---|---|
| `color_component(x: int) -> int` | `0` if `x == 0`, else `55 + 40*x` (no range check: `-1`→`15`, `6`→`295`, `-5`→`-145`). Docstring: `Implements the 6x6x6 color cube values of 8bit mode described at\nhttps://en.wikipedia.org/wiki/ANSI_escape_code#8-bit` |
| `color(r: int, g: int, b: int) -> str` | `'#%02x%02x%02x'` of the three `color_component`s: `(0,0,0)`→`'#000000'`, `(5,5,5)`→`'#ffffff'`, `(1,2,3)`→`'#5f87af'`, `(6,0,0)`→`'#1270000'` |
| `index(r: int, g: int, b: int) -> str` | `str(16 + 36*r + 6*g + b)`: `(1,2,3)`→`'67'`, `(6,0,0)`→`'232'`. Docstring: `Implements the 6x6x6 color cube location of 8bit mode described at\nhttps://en.wikipedia.org/wiki/ANSI_escape_code#8-bit` |
| `level(grey: int) -> str` | `'#%02x%02x%02x'` of `v = 8 + 10*grey` thrice: `0`→`'#080808'`, `23`→`'#eeeeee'`, `24`→`'#f8f8f8'`. Docstring: `Implements 24 grey values of 8bit mode described at\nhttps://en.wikipedia.org/wiki/ANSI_escape_code#8-bit` |
| `index2(grey: int) -> str` | `str(232 + grey)`. Docstring: `Implements 24 grey location of 8bit mode described at\nhttps://en.wikipedia.org/wiki/ANSI_escape_code#8-bit` |
| `intensify(color: str, dark_bg: bool, amount: int = 64) -> str` | Parses `color[1:3]`, `color[3:5]`, `color[5:7]` as hex bytes; adds `amount` (dark_bg truthy) or subtracts it (falsy); clamps each to 0..255; returns lower-case `'#%02x%02x%02x'`. `('#aa0000', True)`→`'#ea4040'`, `('#E850A8', True)`→`'#ff90e8'`, `('#ffffff', False)`→`'#bfbfbf'`, `('#ffffff', False, 200)`→`'#373737'`. Short input fails on the first empty slice: `'#abc'`/`'red'` → `ValueError: invalid literal for int() with base 16: ''`. Not used by any rendering path observed. |

### Truecolour registry (module-global state)

- `truecolor_rules: dict[str, Rule]` — starts `{}`. Shared by every converter in the
  process.
- `add_truecolor_style_rule(is_foreground: bool, ansi_code: int, r: int, g: int, b: int, parameter: str) -> None`
  — registers key `'ansi%d-%s' % (ansi_code, parameter)` with a `Rule('.' + key, ...)`
  whose single declaration is `color` (foreground) or `background-color` (background), value
  `'#%02X%02X%02X' % (r, g, b)` (upper-case; values > 255 give longer strings, e.g. 300 →
  `12C`). If the key exists the call is a no-op (insertion order of first registration is
  kept). Example: `(True, 38, 1, 2, 3, '001002003')` → key `ansi38-001002003`, rule
  `.ansi38-001002003 { color: #010203; }`; `(False, 48, 255, 0, 16, 'abc')` → key
  `ansi48-abc`, rule `.ansi48-abc { background-color: #FF0010; }`.
- `pop_truecolor_styles() -> Dict[str, Rule]` — returns a dict with the current entries
  (same order) and empties the registry.

How conversions read and write the registry is specified in `03b-sgr-params.md` (writing)
and `05-css.md` (reading). Golden runners must call `pop_truecolor_styles()` before every
case (`test-suite.md`).

Other module attributes (imports, not API): `Dict`, `List`.

## `ansi2html.util`

### `read_to_unicode(obj: BinaryIO) -> List[str]`

Reads `obj` line by line (binary lines, split only on `\n`, endings kept; a lone `\r` stays
inside a line), decodes each line as UTF-8 strictly, and returns the list. Because each line
is decoded separately, a decode error reports the position *within that line*:

| Input bytes | Result |
|---|---|
| `b'a\r\nb\rc\nd'` | `['a\r\n', 'b\rc\n', 'd']` |
| `b''` | `[]` |
| `b'x'` | `['x']` |
| `b'\xc3\xa9\n\xff\n'` | `UnicodeDecodeError: 'utf-8' codec can't decode byte 0xff in position 0: invalid start byte` |

The upstream suite imports this function. The CLI does not use it (it uses its own
decoding, see `02-cli.md`).

Other module attributes (imports, not API): `BinaryIO`, `List`.
