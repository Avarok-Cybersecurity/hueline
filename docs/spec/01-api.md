# 01 — Public API: `ansi2html` and `ansi2html.converter`

Names, signatures and defaults below are taken from `dir()`, `inspect.signature()` and
docstrings of the installed 1.9.5 package. Signatures are reproduced exactly, including the
type annotations shown by `inspect.signature`.

## `ansi2html` (package)

- `__all__ = ('Ansi2HTMLConverter', '__version__')` (a tuple).
- `Ansi2HTMLConverter` — the same class object as `ansi2html.converter.Ansi2HTMLConverter`.
- `__version__ = '1.9.5'`.
- Attributes `converter`, `style`, `_version` (submodules) are present after import.

## `class Ansi2HTMLConverter`

```
Ansi2HTMLConverter(latex: bool = False, inline: bool = False, dark_bg: bool = True,
                   line_wrap: bool = True, font_size: str = 'normal', linkify: bool = False,
                   escaped: bool = True, markup_lines: bool = False,
                   output_encoding: str = 'utf-8', scheme: str = 'ansi2html',
                   title: str = '') -> None
```

`__module__` is `'ansi2html.converter'`. All parameters may be passed positionally in this
order. An unknown keyword raises
`TypeError: Ansi2HTMLConverter.__init__() got an unexpected keyword argument 'foo'`.

Class docstring (exact):

```
Convert Ansi color codes to CSS+HTML

Example:

>>> conv = Ansi2HTMLConverter()
>>> ansi = " ".join(sys.stdin.readlines())
>>> html = conv.convert(ansi)
```

### Constructor options

| Option | Default | Effect (details in chapters 03–06) |
|---|---|---|
| `latex` | `False` | Emit LaTeX (`\textcolor{...}{...}`, LaTeX template) instead of HTML. Disables HTML escaping and `markup_lines`. |
| `inline` | `False` | Spans carry `style="..."` instead of `class="..."`. Builds a private style table at construction (so an invalid `scheme` raises here). With `latex` → `\textcolor[HTML]{RRGGBB}{`. |
| `dark_bg` | `True` | Selects the body/inverse colours: dark = fg `#AAAAAA` on bg `#000000`; light swaps them. Affects the style block and inline inverse colours only. |
| `line_wrap` | `True` | `white-space: pre-wrap` (True) or `pre` (False) in the `.ansi2html-content` rule. |
| `font_size` | `'normal'` | Inserted verbatim (`str()`) into `style="font-size: %s;"` on `<body>` in full HTML. |
| `linkify` | `False` | Turn URLs in plain text into `<a href>` (HTML) or `\url{}` (LaTeX). |
| `escaped` | `True` | HTML-escape `&`, `<`, `>` in the input (HTML mode only). |
| `markup_lines` | `False` | Wrap every output line in `<span id="line-N">…</span>` (HTML mode only). |
| `output_encoding` | `'utf-8'` | Only inserted into the `<meta ... charset=%s>` of full HTML; `convert` always returns `str`. |
| `scheme` | `'ansi2html'` | Palette name, one of the keys of `ansi2html.style.SCHEME`. Validated lazily (see below). |
| `title` | `''` | Inserted verbatim (`str()`, **not escaped**) into `<title>` or `\title{}`. |

Values are not type-checked; they are used with Python truthiness or `str()` formatting.
`title=None` renders `<title>None</title>`; `font_size=12` renders `font-size: 12;`.
`dark_bg=None` makes any style-sheet generation raise
`TypeError: tuple indices must be integers or slices, not NoneType` (golden: none; recorded
here only).

**Scheme validation.** An unknown scheme raises
`ValueError: Unsupported color scheme 'nope'` (message uses `repr` of the name) whenever a
style sheet is built: at construction if `inline=True`; in `convert(..., full=True)` (HTML
*and* LaTeX); in `produce_headers()`. A fragment conversion in class mode never builds the
sheet and succeeds (`golden: error-scheme-*`). Names are case-sensitive (`'XTERM'` fails).

### Instance attributes (as set by `__init__`)

`latex, inline, dark_bg, line_wrap, font_size, linkify, escaped, markup_lines,
output_encoding, scheme, title` (the options, stored as given), and:

| Attribute | Value |
|---|---|
| `hyperref` | `False`; becomes `True` (and stays `True`) after a LaTeX conversion renders an OSC 8 link (see `06-latex.md`). |
| `vt100_box_codes_prog` | compiled regex, `repr`: `re.compile('\x1b\\(([B0])')` |
| `ansi_codes_prog` | compiled regex, `repr`: `re.compile('\x1b\\[([\\d;:]*)([a-zA-z])')` (note the `A-z` range, which also admits `[ \ ] ^ _ \``; `\d` is Unicode-aware) |
| `url_matcher` | compiled regex, `repr`: `re.compile("(((((https?|ftps?|gopher|telnet|nntp)://)|(mailto:|news:))(%[0-9A-Fa-f]{2}|[-()_.!~*\\';/?#:@&=+$,A-Za-z0-9])+)([).!\\';/?:,][\\s])?)")` |
| `osc_link_re` | compiled regex, `repr`: `re.compile('\x1b\\]8;;(.*?)\x07(.*?)\x1b\\]8;;\x07')` |
| `styles` | only when `inline=True`: `dict` mapping class name (no leading dot) → `ansi2html.style.Rule`, built from `get_styles(dark_bg, line_wrap, scheme)` at construction; 1101 entries; truecolour rules are merged into it during conversion. |

All compiled patterns have `flags == 32` (`re.UNICODE`). Their reprs are public values; the
behaviour they imply is pinned by probes in 03/04. A private `_url_matcher_broad` and
`_attrs` also exist; `_attrs` holds the last `prepare()` result.

**Mutating attributes after construction:** class-mode rendering and the templates read the
attributes at call time (setting `scheme`, `dark_bg`, `line_wrap`, `font_size`, `title`,
`latex` later is honoured — golden `seq-attr-mutation`, `seq-attr-latex-later`). Inline
styles are frozen at construction (`seq-inline-frozen-at-construction`). Setting
`inline = True` on a converter built with `inline=False` makes the next conversion that
opens a span raise `AttributeError: 'Ansi2HTMLConverter' object has no attribute 'styles'`
(`seq-attr-inline-later`).

### `convert(self, ansi: str, full: bool = True, ensure_trailing_newline: bool = False) -> str`

Docstring: `:param ansi: ANSI sequence to convert.\n:param full: Whether to include the full
HTML document or only the body.\n:param ensure_trailing_newline: Ensures that ``\n``
character is present at the end of the output.`

- `full` truthy → complete document (HTML template, or LaTeX template if `latex`).
  Falsy → the body only. See `04-html.md` for exact templates.
- `ensure_trailing_newline` truthy → after body construction (and after `markup_lines`), if
  the body is non-empty and does not end with `\n`, append `\n`. This is a check on the
  *output* body: `'\x1b[31ma\n'` → `'<span class="ansi31">a\n</span>\n'`.
- No state is carried between calls on the same instance (SGR state starts clean each call;
  `seq-no-state-between-calls`) — except the module-global truecolour registry and the
  sticky `hyperref` flag.
- Wrong input types (default options): `bytes` → `TypeError: a bytes-like object is
  required, not 'str'`; with `escaped=False` or `latex=True` → `TypeError: cannot use a string
  pattern on a bytes-like object`; `None` → `AttributeError: 'NoneType' object has no
  attribute 'replace'`; `int` → `AttributeError: 'int' object has no attribute 'replace'`.

### `prepare(self, ansi: str = '', ensure_trailing_newline: bool = False) -> Attributes`

Docstring: `Load the contents of 'ansi' into this object`. Returns a plain `dict` (an
`Attributes` TypedDict) with exactly these keys, and stores it in `self._attrs`:

| Key | Value |
|---|---|
| `dark_bg`, `line_wrap`, `font_size` | the instance attributes |
| `body` | the fragment `convert(ansi, full=False, ensure_trailing_newline=...)` would return |
| `styles` | `set[str]` of every class name placed on any opened span (see 04, "used classes") |

`prepare()` with no argument → `{'dark_bg': True, 'line_wrap': True, 'font_size': 'normal',
'body': '', 'styles': set()}`.

### `apply_regex(self, ansi: str) -> Tuple[str, Set[str]]`

Returns `(body, used_classes)`: the body *before* `markup_lines` and
`ensure_trailing_newline` (golden `apply-regex-markup-not-applied`), and the used-class set.

### `produce_headers(self) -> str`

Returns the complete `<style>` block for the instance's `dark_bg`, `line_wrap`, `scheme`
(ignores `latex`, `inline`): see `05-css.md`. Includes every rule of the module-global
truecolour registry at the end.

### `do_linkify(self, line: str) -> str`

Replaces every `url_matcher` match in `line` with `<a href="M">M</a>` (or `\url{M}` when
`latex`), where `M` is the whole match. No escaping is done. Example:
`do_linkify('see http://a.b/c x')` → `'see <a href="http://a.b/c">http://a.b/c</a> x'`.

### `handle_osc_links(self, part: OSC_Link) -> str`

- HTML: `<a href="U">TEXT</a>`. `U` is the link URL if it starts with one of
  `http://`, `https://`, `ftp://`, `ftps://`, `gopher://`, `telnet://`, `nntp://`, `mailto:`,
  `news:` (case-sensitive prefix test), else `#`; then every `"` in `U` becomes `&quot;`
  (nothing else is escaped here). `TEXT` is inserted as is.
- LaTeX: `\href{URL}{TEXT}` with the raw URL (no scheme check), and sets `self.hyperref = True`.

### Other module-level names in `ansi2html.converter`

| Name | Kind | Value / signature |
|---|---|---|
| `ANSI_FULL_RESET` 0, `ANSI_INTENSITY_INCREASED` 1, `ANSI_INTENSITY_REDUCED` 2, `ANSI_STYLE_ITALIC` 3, `ANSI_UNDERLINE_ON` 4, `ANSI_BLINK_SLOW` 5, `ANSI_BLINK_FAST` 6, `ANSI_NEGATIVE_ON` 7, `ANSI_VISIBILITY_OFF` 8, `ANSI_CROSSED_OUT_ON` 9 | `int` | as listed |
| `ANSI_INTENSITY_NORMAL` 22, `ANSI_STYLE_NORMAL` 23, `ANSI_UNDERLINE_OFF` 24, `ANSI_BLINK_OFF` 25, `ANSI_NEGATIVE_OFF` 27, `ANSI_VISIBILITY_ON` 28, `ANSI_CROSSED_OUT_OFF` 29 | `int` | as listed |
| `ANSI_FOREGROUND_CUSTOM_MIN` 30, `ANSI_FOREGROUND_CUSTOM_MAX` 37, `ANSI_FOREGROUND` 38, `ANSI_FOREGROUND_DEFAULT` 39, `ANSI_BACKGROUND_CUSTOM_MIN` 40, `ANSI_BACKGROUND_CUSTOM_MAX` 47, `ANSI_BACKGROUND` 48, `ANSI_BACKGROUND_DEFAULT` 49 | `int` | as listed |
| `ANSI_FOREGROUND_HIGH_INTENSITY_MIN` 90, `..._MAX` 97, `ANSI_BACKGROUND_HIGH_INTENSITY_MIN` 100, `..._MAX` 107, `ANSI_256_COLOR_ID` 5, `ANSI_TRUECOLOR_ID` 2 | `int` | as listed |
| `SCHEME`, `Rule`, `get_styles`, `add_truecolor_style_rule`, `pop_truecolor_styles` | re-exports | identical objects from `ansi2html.style` |
| `VT100_BOX_CODES` | `dict` | `{'0x71': '─', '0x74': '├', '0x75': '┤', '0x76': '┴', '0x77': '┬', '0x78': '│', '0x6a': '┘', '0x6b': '┐', '0x6c': '┌', '0x6d': '└', '0x6e': '┼'}` (insertion order as shown) |
| `map_vt100_box_code(char: str) -> str` | function | `VT100_BOX_CODES.get(hex(ord(char)), char)` semantics: `'q'`→`'─'`, `'a'`→`'a'`; a string that is not one character raises `TypeError: ord() expected a character, but string of length 2 found` (length varies) |
| `OSC_Link(url: str, text: str) -> None` | class | plain object with attributes `url`, `text`; missing argument → standard `TypeError` |
| `CursorMoveUp()` | class | marker object, no attributes, takes no arguments |
| `Attributes` | `TypedDict` | keys `dark_bg: bool, line_wrap: bool, font_size: str, body: str, styles: Set[str]`, all required |
| `main() -> None` | function | the CLI (`02-cli.md`); docstring is the three usage lines shown in `--help` |
| `version(distribution_name: 'str') -> 'str'` | function | re-export of `importlib.metadata.version` |
| `_State`, `_needs_extra_newline`, `_html_template`, `_latex_template` | private | not part of the contract; templates are specified by output in `04-html.md` / `06-latex.md` |

Also present as module attributes (imports, not API): `argparse`, `io`, `re`, `sys`,
`OrderedDict`, `TypedDict`, `Iterator`, `List`, `Optional`, `Set`, `Tuple`, `Union`,
`annotations`.

`ansi2html.style` and `ansi2html.util` are specified in `01b-api-style.md`.
