# 00 — Overview of the target: ansi2html 1.9.5

This is a black-box specification of the PyPI package **ansi2html 1.9.5**, written so that
an independent implementation (**hueline**, MIT OR Apache-2.0) can be a byte-exact drop-in.
It was produced clean-room: only metadata, documentation, release notes, file names and
observed behaviour were used (see `SOURCES.md`). Nothing here is derived from the original
implementation's source code.

## What it does

ansi2html converts text containing ANSI/ECMA-48 escape sequences (SGR colours and
attributes, a few cursor controls, OSC 8 hyperlinks, VT100 line-drawing mode) into:

- an HTML document or HTML fragment, styled by CSS classes or by inline `style=""`
  attributes, or
- a LaTeX document or fragment using `\textcolor`.

It ships a Python API (`Ansi2HTMLConverter`) and a command-line filter `ansi2html` that
reads standard input and writes standard output.

## Identity

| Item | Value |
|---|---|
| Distribution name | `ansi2html` |
| Version | `1.9.5` (`ansi2html.__version__ == "1.9.5"`, `ansi2html._version.version_tuple == (1, 9, 5)`) |
| Summary | `Convert text with ANSI color codes to HTML or to LaTeX` |
| Licence | LGPLv3+ (classifier `License :: OSI Approved :: GNU Lesser General Public License v3 or later (LGPLv3+)`) |
| Requires-Python | `>=3.10` (classifiers list 3.10, 3.11, 3.12, 3.13, 3.14) |
| Runtime dependencies | none |
| Extras | `docs` (mkdocs family), `test` (`pytest`, `pytest-cov`) |
| Homepage / repository | https://github.com/pycontribs/ansi2html (tag `v1.9.5`, commit `5816c4b6de806b509cbfd1ddf092c656874eaa69`) |
| Docs | https://ansi2html.readthedocs.io/ |
| Typed | ships `py.typed` |

## Entry points

`entry_points.txt`:

```
[console_scripts]
ansi2html = ansi2html.__main__:main
```

`python -m ansi2html` runs the same `main`. `ansi2html.__main__.main` is the same function
object as `ansi2html.converter.main` (both behave identically; the upstream suite calls
`ansi2html.converter.main` in-process, see `test-suite.md`).

## Module layout (public names only)

| Module | Role |
|---|---|
| `ansi2html` | `__all__ = ('Ansi2HTMLConverter', '__version__')`; also exposes submodules `converter`, `style`, `_version` as attributes |
| `ansi2html.converter` | the converter class, SGR code constants, helper types, `main()` (CLI) |
| `ansi2html.style` | colour schemes (`SCHEME`), CSS rule type (`Rule`), style-sheet builder (`get_styles`), colour helpers, the module-global truecolour rule registry |
| `ansi2html.util` | `read_to_unicode()` |
| `ansi2html.__main__` | `main` (console-script target) |
| `ansi2html._version` | `__version__`, `version`, `__version_tuple__`, `version_tuple`, `__commit_id__`/`commit_id` (`None`) |

The wheel's file list (from `RECORD`): `ansi2html/__init__.py`, `__main__.py`,
`_version.py`, `converter.py`, `style.py`, `util.py`, `py.typed`. A drop-in must provide
the same importable module paths.

## Chapter map

| File | Content |
|---|---|
| `01-api.md`, `01b-api-style.md` | every public name, signatures, defaults, errors |
| `02-cli.md` | the `ansi2html` command |
| `03-sgr.md`, `03b-sgr-params.md` | escape-sequence recognition and the SGR state machine |
| `04-html.md`, `04b-html-features.md` | output structure, spans, escaping, links, options |
| `05-css.md` | `produce_headers()`, the style block, palettes, 256-colour rules |
| `06-latex.md` | LaTeX output |
| `07-edge-cases.md` | edge cases with probe pairs |
| `golden.jsonl`, `cli.jsonl` | 1209 API cases and 209 CLI cases, recorded from the real package |
| `test-suite.md` | running the upstream suite against a replacement; golden file format |
| `performance-claims.md` | claims (none) and measured timings |
| `SOURCES.md` | sources, commands, what was not read |

## Conventions in this spec

- `ESC` is U+001B; `BEL` is U+0007. In examples `\x1b`, `\x07`, `\n` are Python-style
  escapes; quoted outputs are exact.
- "Probe" pairs are `input → output` recorded with `convert(input, full=False)` and default
  options unless stated.
- "Fragment" = `convert(..., full=False)`; "full" = `convert(..., full=True)` (default).
- Behaviour that looks like a bug is recorded as observed; the drop-in must reproduce it.

## Pipeline summary (observable order of effects)

Derived from probes whose results only make sense in this order (each step is evidenced in
`03-sgr.md`/`04-html.md`):

1. HTML-escape the whole input (`&`, `<`, `>`) when `escaped=True` and `latex=False`.
2. Apply VT100 line-drawing mode (`ESC(0` … `ESC(B`) to the escaped text.
3. Cut out OSC 8 hyperlinks (they become opaque link tokens).
4. Scan the remaining text for CSI sequences: SGR (`m`/`M`) drives the span state machine,
   `A` is cursor-up, every other recognised final byte is deleted.
5. Linkify plain-text tokens (if `linkify`).
6. Apply cursor-up deletions over the token list.
7. Render link tokens, join, close a still-open span.
8. `markup_lines` (HTML only), then `ensure_trailing_newline`, then the document template.
