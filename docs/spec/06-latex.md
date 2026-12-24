# 06 — LaTeX output (`latex=True`)

LaTeX mode reuses the whole pipeline of chapters 03–04 with these differences:

- **No escaping at all** (whatever `escaped` is): `a{b}c\d&e%f$g#h_i^j~k<l>m"` is copied
  verbatim. Output may therefore not compile; that is observed behaviour.
- `markup_lines` is ignored.
- Span open/close markup is replaced (below); VT100 mapping, OSC recognition, CSI
  recognition, cursor-up and `ensure_trailing_newline` behave as in HTML.
- `linkify` produces `\url{M}` instead of `<a href="M">M</a>`.
- OSC 8 links render as `\href{URL}{TEXT}` with the raw URL (no scheme check, no `&quot;`),
  and rendering a link sets `self.hyperref = True` permanently for that converter.

## 1. Spans

On every SGR sequence: if a group is open emit `}`; if the class list is non-empty emit
`\textcolor{C1 C2 …}{` (class names joined by single spaces, exactly the HTML class list)
and mark a group open. At the end, close an open group with `}`.

| Input (fragment) | Output |
|---|---|
| `\x1b[31mhi\n\x1b[1;4mb` | `\textcolor{ansi31}{hi\n}\textcolor{ansi1 ansi4 ansi31}{b}` |
| `\x1b[7mx` | `\textcolor{inv_background inv_foreground}{x}` |
| `\x1b[31;42;1;3;4;5;9;8mx` | `\textcolor{ansi1 ansi3 ansi5 ansi4 ansi9 ansi8 ansi31 ansi42}{x}` |
| `\x1b[38;5;100mx\x1b[38;2;1;2;3my` | `\textcolor{ansi38-100}{x}\textcolor{ansi38-001002003}{y}` |
| `\x1b(0q\x1b(B` | `─` |
| `x\n\x1b[Ay` | `y` |
| OSC link `http://x/` / `txt` | `\href{http://x/}{txt}` |
| `see http://a.b x`, `linkify=True` | `see \url{http://a.b} x` |

No colour definitions for these class names are ever emitted.

## 2. Inline LaTeX (`latex=True, inline=True`)

The opening markup is `\textcolor[HTML]{HEX}{`, where `HEX` is taken from the class list:
for each class in order, look the class up in the converter's `styles` table — **a class
with no rule raises `KeyError`** with the class name (message `'ansi38'`, i.e. `repr`) — and
collect the values of declarations whose property is exactly `color`, each without its first
character (`#`). `HEX` is the first collected value. If none was collected (the class list
has no foreground-type colour) → `IndexError: list index out of range`. Truecolour rules are
drained into the table first, exactly as for inline HTML.

| Params | Inline LaTeX fragment for `x` |
|---|---|
| `31`, `1;31`, `3;31`, `8;31`, `31;42` | `\textcolor[HTML]{aa0000}{x}` |
| `91`, `1;94` | `\textcolor[HTML]{ff0000}{x}`, `\textcolor[HTML]{5c5cff}{x}` |
| `38;5;5` / `38;5;100` / `38;2;1;2;3` | `E850A8` / `878700` / `010203` |
| `7`, `7;31` | `\textcolor[HTML]{000000}{x}` (from `inv_foreground`) |
| `7;42` | `\textcolor[HTML]{00aa00}{x}` (from `inv42`) |
| `1`, `2`, `3`, `4`, `5`, `6`, `8`, `9`, `41`, `101`, `48;5;100`, `48;2;1;2;3`, `1;44` | `IndexError: list index out of range` |
| `38`, `48`, `38;5;300` | `KeyError: 'ansi38'`, `KeyError: 'ansi48'`, `KeyError: 'ansi38-300'` |
| `a\x1b[0mb\x1b[mc` (no classes) | `abc` |

With `dark_bg=False` the inverse colours swap (`7` → `AAAAAA`).

## 3. Full LaTeX document (`full=True`)

Exact template (`{…}` substitutions):

```
\documentclass{scrartcl}\n
\usepackage[utf8]{inputenc}\n
\usepackage{fancyvrb}\n
\usepackage[usenames,dvipsnames]{xcolor}\n
% \definecolor{red-sd}{HTML}{7ed2d2}\n
{H}\n
\title{{title}}\n
\n
\fvset{commandchars=\\\{\}}\n
\n
\begin{document}\n
\n
\begin{Verbatim}\n
{body}\n
\end{Verbatim}\n
\end{document}\n
```

- `{H}` is `\usepackage{hyperref}` when `self.hyperref` is `True` **after** the body was
  built (a link removed by cursor-up does not set it), otherwise empty — the line itself
  (its `\n`) is always present.
- `{title}` is `str(title)`, unescaped (`title='T{}'` → `\title{T{}}`).
- The `\fvset` line is literally `\fvset{commandchars=\\\{\}}`.
- `font_size`, `dark_bg`, `line_wrap`, `output_encoding` do not appear. **But** a full
  conversion still validates `scheme`: `latex=True, scheme='nope'` →
  `ValueError: Unsupported color scheme 'nope'` (fragment conversion does not).
- The body gets one template `\n` after it, as in HTML; with
  `ensure_trailing_newline=True` a non-empty body not ending in `\n` gets one first.

Example, `Ansi2HTMLConverter(latex=True).convert('\x1b[31mx')`:

```
\documentclass{scrartcl}
\usepackage[utf8]{inputenc}
\usepackage{fancyvrb}
\usepackage[usenames,dvipsnames]{xcolor}
% \definecolor{red-sd}{HTML}{7ed2d2}

\title{}

\fvset{commandchars=\\\{\}}

\begin{document}

\begin{Verbatim}
\textcolor{ansi31}{x}
\end{Verbatim}
\end{document}
```

With an OSC link the sixth line reads `\usepackage{hyperref}`, and every later full
conversion on the same instance keeps it (`seq-hyperref-sticky`), even for plain input.
`linkify` (`\url`) does not set `hyperref`.

`produce_headers()` on a LaTeX converter returns the HTML `<style>` block unchanged
(`headers-latex`); the CLI's `-H -L` prints the HTML block.
