# 07 — Edge cases (probe pairs)

All outputs are `convert(input, full=False)` with default options unless noted. Every row
here is also covered by a `golden.jsonl` case or follows directly from rules already
pinned there.

## Empty and escape-only input

| Input | Output |
|---|---|
| `` | `` (full: `<pre>` content is `\n`; with `markup_lines`: `<span id="line-0"></span>`) |
| `\x1b[m`, `\x1b[0m` | `` |
| `\x1b[31m` | `<span class="ansi31"></span>` |
| `\x1b[31m\x1b[0m` | `<span class="ansi31"></span>` |
| `\x1b[31m\x1b[0m\x1b[0m\x1b[0mx` | `<span class="ansi31"></span>x` |
| `\x1b[0m` ×5 + `x` + `\x1b[m` ×3 | `x` |
| `\x1b[A`, `x\x1b[A` | `` |
| `\x1b`, `\x1b[` | unchanged |

## Unterminated / malformed sequences

| Input | Output |
|---|---|
| `\x1b[31` | `\x1b[31` |
| `\x1b\x1b[31mX` | `\x1b<span class="ansi31">X</span>` |
| `\x1b[\x1b[31mX` | `\x1b[<span class="ansi31">X</span>` |
| `\x1b[3\x1b[1mX` | `\x1b[3<span class="ansi1">X</span>` |
| `\x1b[38;2;-1;0;0mX` | unchanged (`-` is not a parameter character) |
| `\x1b]8;;u\x07t` (no closing link) | unchanged |
| `\x1b(0q` (no `ESC(B`) | `q` |

## Huge parameters

| Input | Output |
|---|---|
| `\x1b[99999999999999999999mX` | `X` (unknown code, ignored; span logic still runs) |
| `\x1b[38;5;99999999999999999999mX` | `<span class="ansi38-99999999999999999999">X</span>` |
| `\x1b[38;2;99999999999999999999;0;0mX` | `<span class="ansi38-99999999999999999999000000">X</span>` |
| 4300 digits `0…031` | `<span class="ansi31">X</span>` |
| 4301 digits anywhere in the sequence | treated as a full reset (`\x1b[31mA` + that + `B` → `<span class="ansi31">A</span>B`) |
| `"1" * 5000` digits | reset |

The 4300-digit limit is CPython's default `sys.get_int_max_str_digits()`; it can be changed
by the user (`PYTHONINTMAXSTRDIGITS`, `sys.set_int_max_str_digits`). The goldens assume
the default.

## Unicode, CRLF, controls

| Input | Output |
|---|---|
| `é€😀` | unchanged |
| `﻿a​b` | unchanged |
| a lone surrogate `\ud800x` | unchanged (not representable in UTF-8 JSON, so not in goldens) |
| `\x1b[1;31mA\r\nB\r\n` | `<span class="ansi1 ansi31">A\r\nB\r\n</span>` (API keeps `\r`; only the CLI translates newlines) |
| `\r\n\r\n\r\n` | unchanged |
| `abc\rdef`, `ab\x08c` | unchanged (no overprint handling) |
| `a\tb\x00c\x7fd\x0ce\x0bf` | unchanged |
| `\x1b[３１mX` (full-width digits) | `<span class="ansi31">X</span>` |
| `\x1b[¹mX` | unchanged (superscript is not a decimal digit) |

## Bytes vs str and other types

`convert()` takes `str` only. `b'abc'` → `TypeError: a bytes-like object is required, not
'str'` (default options) or `TypeError: cannot use a string pattern on a bytes-like object`
(`escaped=False` or `latex=True`). `None`/`int` → `AttributeError: '<type>' object has no
attribute 'replace'`. Decoding bytes is the CLI's job (`02-cli.md`).

## Long input

No line-length or size limits were observed; 2,000,000 characters of plain text convert
to an identical string. Output is produced in one piece (no streaming API).

## Repeated / redundant SGR

Every SGR sequence closes and (if styled) reopens a span, even when nothing changes:
`\x1b[31mx\x1b[0m` ×3 → three separate `<span class="ansi31">x</span>`. Unknown codes
behave the same (`\x1b[31mA\x1b[53mB` → two spans).

## Global state hazards (must be reproduced)

1. The truecolour registry is process-global; `produce_headers()` reflects truecolour seen by
   any converter (`seq-truecolor-registry`).
2. Inline converters drain it (`seq-inline-drains-registry`).
3. `hyperref` is sticky per LaTeX converter (`seq-hyperref-sticky`).
4. Inline style tables are frozen at construction (`seq-inline-frozen-at-construction`).

## Option edge cases

| Options / call | Result |
|---|---|
| `scheme='nope'`, fragment | works (`<span class="ansi31">x</span>`) |
| `scheme='nope'`, full / `produce_headers()` / `inline=True` construction | `ValueError: Unsupported color scheme 'nope'` |
| `title=None` | `<title>None</title>` |
| `font_size=12` | `style="font-size: 12;"` |
| `output_encoding='bogus'` | `charset=bogus` in `<meta>`; no error |
| `dark_bg=0, line_wrap=0` | same as `False` |
| `latex=1` | same as `True` |
| `convert('x', full=0)` / `full=''` | fragment |
| `latex=True, inline=True` with `\x1b[1mx` | `IndexError: list index out of range` |
| `latex=True, inline=True` with `\x1b[38mx` | `KeyError: 'ansi38'` |

## Pass-through of things that look like markup

With `escaped=False`, input markup is emitted untouched and can break the document
(`<b>` stays `<b>`). OSC link URLs still get `"` → `&quot;`; nothing else is sanitised.
`title` is never escaped. These are compatibility requirements, not recommendations; a
security note in hueline's own documentation is appropriate.
