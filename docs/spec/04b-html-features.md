# 04b — HTML features: links, linkify, line markup, newlines, options

## 1. OSC 8 link rendering

A link token renders as `<a href="U">TEXT</a>` (rules for `U` in `03-sgr.md` §3). Link
tokens are rendered *after* cursor-up processing; `TEXT` has already been HTML-escaped with
the rest of the input (and VT100-mapped), and is not scanned for escapes or linkified.
Links sit inside whatever span is open: `\x1b[31m` + link + `z` →
`<span class="ansi31"><a href="http://x/">txt</a>z</span>`. Same output in inline mode
apart from the span tag. `markup_lines` wraps around it normally.

## 2. `linkify=True`

Each plain-text token (text between recognised CSI sequences / links, after escaping and
VT100 mapping) has every match of `url_matcher` (`01-api.md`) replaced by
`<a href="M">M</a>`, where `M` is the full match. Matching runs on the **escaped** text, so
`&amp;`, `&lt;…&gt;` sequences can be swallowed into URLs. Practical description of a match:
a scheme `http://`, `https://`, `ftp://`, `ftps://`, `gopher://`, `telnet://`, `nntp://`
(lower case only) or `mailto:`/`news:`, followed by one or more characters from
``A-Z a-z 0-9 - ( ) _ . ! ~ * ' ; / ? # : @ & = + $ ,`` or `%XX` hex escapes. Whitespace,
`"`, `<`, `>`, `%` not followed by two hex digits, and non-ASCII characters end the URL.
Trailing punctuation is kept in the link.

| Input (`linkify=True`, fragment) | Output |
|---|---|
| `see http://example.com/a?b=c&d=e. ok` | `see <a href="http://example.com/a?b=c&amp;d=e.">http://example.com/a?b=c&amp;d=e.</a> ok` |
| `<b>http://e.com</b>` | `&lt;b&gt;<a href="http://e.com&lt;/b&gt;">http://e.com&lt;/b&gt;</a>` |
| `(http://a.b/c)` | `(<a href="http://a.b/c)">http://a.b/c)</a>` |
| `http://a.b/c, next` | `<a href="http://a.b/c,">http://a.b/c,</a> next` |
| `http://a.b/%zz` | `<a href="http://a.b/">http://a.b/</a>%zz` |
| `http://a.b/"q"` | `<a href="http://a.b/">http://a.b/</a>"q"` |
| `http://a.b/'q'` | `<a href="http://a.b/'q'">http://a.b/'q'</a>` |
| `www.example.com`, `HTTP://A.B`, `http://` | unchanged |
| `http://a.b/` + `\x1b[31mc` | `<a href="http://a.b/">http://a.b/</a><span class="ansi31">c</span>` |
| `mailto:a@b.c news:x ftp://f` | each wrapped, e.g. `<a href="news:x">news:x</a>` |
| `http://e.com` with `escaped=False` | `<a href="http://e.com">http://e.com</a>` |

The link `href` is not further escaped or validated.

## 3. `markup_lines=True` (HTML only)

After the body is assembled (spans closed), split it on `\n` only and join
`<span id="line-N">LINE</span>` with `\n`, N counting from 0. Every split piece is wrapped,
including a final empty piece. SGR spans are not re-balanced, so wrappers and colour spans
interleave. Ignored in LaTeX mode.

| Input | Fragment |
|---|---|
| `` | `<span id="line-0"></span>` |
| `a\n` | `<span id="line-0">a</span>\n<span id="line-1"></span>` |
| `a\r\nb` | `<span id="line-0">a\r</span>\n<span id="line-1">b</span>` |
| `a\rb`, `a\x0bb\x0cc\x85d e` | one line each (only `\n` splits) |
| `\x1b[31ma\nb\x1b[0m\nc` | `<span id="line-0"><span class="ansi31">a</span>\n<span id="line-1">b</span></span>\n<span id="line-2">c</span>` |

## 4. Trailing newlines

- Fragment: the body exactly; `ensure_trailing_newline=True` appends `\n` when the body is
  non-empty and does not already end with `\n` (checked after `markup_lines`).
- Full: the template always adds one `\n` after the body; `ensure_trailing_newline` is
  applied to the body first, so `'a'` gives `a\n` (plain) / `a\n\n` (etn) inside `<pre>`.

| Input | frag | frag + etn | `<pre>` content, full | full + etn |
|---|---|---|---|---|
| `` | `` | `` | `\n` | `\n` |
| `a` | `a` | `a\n` | `a\n` | `a\n\n` |
| `a\n` | `a\n` | `a\n` | `a\n\n` | `a\n\n` |
| `a\r` | `a\r` | `a\r\n` | `a\r\n` | `a\r\n\n` |
| `\x1b[31ma\n` | `<span class="ansi31">a\n</span>` | `…</span>\n` | `…</span>\n` | `…</span>\n\n` |
| `a\n\x1b[0m` | `a\n` | `a\n` | `a\n\n` | `a\n\n` |

## 5. Options that only touch the style sheet or template

- `dark_bg` — swaps the two colours of the four `body_*`/`inv_*` rules (`05-css.md`);
  also used by inline inverse colours. No effect on fragments in class mode.
- `line_wrap` — `white-space: pre-wrap` vs `pre` in `.ansi2html-content`. No effect on
  fragments.
- `font_size` — `style="font-size: {font_size};"` on `<body>`.
- `title` — `<title>{title}</title>`.
- `output_encoding` — `charset={output_encoding}` in `<meta>`; the return value is still a
  Python `str`.
- `scheme` — the 16 base colours (`05-css.md`).

## 6. Things that are never produced

No `<br>`, no `&nbsp;`, no `&quot;` in text, no attribute other than `class`/`style`/`id`/
`href`, no closing of spans at line ends, no merging of adjacent identical spans, no
removal of empty spans.
