# Compatibility with ansi2html 1.9.5

hueline reproduces the public interface of the Python package
[ansi2html 1.9.5](https://pypi.org/project/ansi2html/1.9.5/) (LGPL-3.0-or-later). Every public
name of `ansi2html`, `ansi2html.converter`, `ansi2html.style` and `ansi2html.util` has a row
here. "Same" means the same name, signature, defaults, return value, output bytes, exceptions
and messages, checked by the tests named in the last column.

Migration is one import:

```diff
- from ansi2html import Ansi2HTMLConverter
+ from hueline import Ansi2HTMLConverter
```

or, for code that uses the submodules, `import hueline as ansi2html` (`hueline.converter`,
`hueline.style` and `hueline.util` mirror ansi2html's modules).

Evidence: ansi2html's own test suite at tag v1.9.5 (41 tests) runs unmodified against hueline in
CI (`upstream-suite.yml`); `tests/test_golden.py` replays the 1,209 recorded behaviours of
`docs/spec/golden.jsonl` and the 209 command-line cases of `docs/spec/cli.jsonl`;
`tests/test_differential.py` compares hueline with ansi2html 1.9.5 on seeded random input and
options (100,000 cases locally, 0 differences).

## `ansi2html` (package)

| Name | hueline | Status |
|---|---|---|
| `Ansi2HTMLConverter` | `hueline.Ansi2HTMLConverter` | same |
| `__version__` | hueline's own version (`0.1.0`) | differs: names hueline's release; `hueline._version.compat_version` is `"1.9.5"` |
| `converter`, `style`, `util` submodules | `hueline.converter`, `hueline.style`, `hueline.util` | same |

## `Ansi2HTMLConverter`

| Item | Status | Notes |
|---|---|---|
| constructor: `latex`, `inline`, `dark_bg`, `line_wrap`, `font_size`, `linkify`, `escaped`, `markup_lines`, `output_encoding`, `scheme`, `title` | same | defaults, lazy `scheme` validation and the `inline=True` style table built at construction |
| `convert(ansi, full=True, ensure_trailing_newline=False)` | same | HTML and LaTeX, full document and fragment; quirks kept (cursor-up, line drawing after escaping, parameter parsing, 4,300-digit limit) |
| `prepare(ansi='', ensure_trailing_newline=False)` | same | returns the `Attributes` dict |
| `apply_regex(ansi)` | same | |
| `produce_headers()` | same | includes the process-wide truecolour rules, as ansi2html does |
| `do_linkify(line)` | same | |
| `handle_osc_links(part)` | same | sets `hyperref` after a LaTeX link, as ansi2html does |
| attributes `latex`, `inline`, `dark_bg`, `line_wrap`, `font_size`, `linkify`, `escaped`, `markup_lines`, `output_encoding`, `scheme`, `title`, `hyperref` | same | |
| attributes `vt100_box_codes_prog`, `ansi_codes_prog`, `url_matcher`, `osc_link_re` | same | compiled regexes with the same patterns; hueline's conversion does not read them, so replacing them on an instance changes nothing (ansi2html would use the replacement) |
| attribute `styles` (inline mode) | same at construction | the dict is filled and updated as in ansi2html; edits a caller makes to it are not read back by the Rust core |
| private `_url_matcher_broad` and other `_`-prefixed members | not provided | not part of the public interface |

## `ansi2html.converter` module-level names

| Name | Status |
|---|---|
| `ANSI_*` integer constants (34 names) | same values |
| `SCHEME`, `Rule`, `get_styles`, `add_truecolor_style_rule`, `pop_truecolor_styles` re-exports | same objects as `hueline.style` |
| `VT100_BOX_CODES`, `map_vt100_box_code(char)` | same, including the `TypeError` for a string that is not one character |
| `OSC_Link(url, text)`, `CursorMoveUp()`, `Attributes` (TypedDict) | same |
| `main()` | same flags and output; accepts text-only streams in process, as ansi2html's suite uses it |
| `version` (re-export of `importlib.metadata.version`) | same |

## `ansi2html.style`

| Name | Status |
|---|---|
| `SCHEME` (eight palettes) | same values (see "Palettes" below) |
| `Rule(klass, **kw)`, its `klass`, `kw`, `kwl`, `__str__` | same, including keyword order and the first character dropped from `kwl` values |
| `get_styles(dark_bg=True, line_wrap=True, scheme='ansi2html')` | same 1,101 rules in the same order |
| `color_component`, `color`, `index`, `level`, `index2`, `intensify` | same, including out-of-range arithmetic and the `ValueError` for short colours |
| `add_truecolor_style_rule(...)`, `pop_truecolor_styles()` (process-wide registry) | same; the registry is shared by every converter in the process, as in ansi2html |

## `ansi2html.util`

| Name | Status |
|---|---|
| `read_to_unicode(obj)` | same, including `UnicodeDecodeError` on invalid UTF-8 |

## Command line

| Item | Status |
|---|---|
| command name | differs: `hueline` (ansi2html installs `ansi2html`); `python -m hueline` also works |
| flags `-p/--partial`, `-L/--latex`, `-i/--inline`, `-H/--headers`, `-f/--font-size`, `-l/--light-background`, `-W/--no-line-wrap`, `-a/--linkify`, `-u/--unescape`, `-m/--markup-lines`, `--input-encoding`, `--output-encoding`, `-s/--scheme`, `-t/--title` | same, built with `argparse` |
| `--version` | prints `<prog> 1.9.5`, the behaviour it reproduces |
| `--help` text | same on CPython 3.13; argparse words some messages differently on other Python versions, as it does for ansi2html |
| stdin/stdout encoding, `-p` reading all of stdin first, exit codes, error messages | same |

## Palettes

`xterm` and `solarized` match their published sources; `mint-terminal` and `dracula` match them
for most entries; the remaining values (three entries of the default `ansi2html` palette and the
`osx`, `osx-basic` and `osx-solid-colors` schemes) were taken from ansi2html's observable CSS
output. They are colour values, reproduced so the output is identical.

## Platform and runtime

| Item | hueline | ansi2html 1.9.5 |
|---|---|---|
| Python | CPython 3.9-3.14 (abi3 wheels) | 3.10+ per its metadata |
| Wheels | Linux x86_64/aarch64 (manylinux, musllinux), macOS arm64/x86_64, Windows x64 | pure Python |
| Unicode digits accepted in parameters | Unicode 15.1 table (CPython 3.13) | the running interpreter's table |
| Threads | conversion releases the GIL | holds the GIL |
