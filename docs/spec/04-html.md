# 04 — HTML output structure

## 1. Full document (`convert(text)` / `full=True`, `latex=False`)

Exact template; `{…}` are substitutions, everything else is literal, `\n` is a newline:

```
<!DOCTYPE HTML PUBLIC "-//W3C//DTD HTML 4.01 Transitional//EN" "http://www.w3.org/TR/html4/loose.dtd">\n
<html>\n
<head>\n
<meta http-equiv="Content-Type" content="text/html; charset={output_encoding}">\n
<title>{title}</title>\n
<style type="text/css">\n
{style rules, one per line, joined with \n}\n
</style>\n
</head>\n
<body class="body_foreground body_background" style="font-size: {font_size};" >\n
<pre class="ansi2html-content">\n
{body}\n
</pre>\n
</body>\n
\n
</html>\n
```

(Each displayed line above is one output line; the body line is followed by exactly one
`\n` before `</pre>`; there is an empty line between `</body>` and `</html>`; the document
ends with `</html>\n`. Note the space before `>` in the `<body>` tag.)

- `title`, `font_size`, `output_encoding` are inserted with `str()` and **no escaping**:
  `title='T<&>"x'` → `<title>T<&>"x</title>`; `title='a%sb{0}'` is inserted literally.
- The template is the same for `inline=True`.
- `{style rules}` — the "used" style block, see §5.

Example, `convert('\x1b[31mhi')`:

```
...<style type="text/css">
.ansi2html-content { display: inline; white-space: pre-wrap; word-wrap: break-word; }
.body_foreground { color: #AAAAAA; }
.body_background { background-color: #000000; }
.inv_foreground { color: #000000; }
.inv_background { background-color: #AAAAAA; }
.ansi31 { color: #aa0000; }
</style>
</head>
<body class="body_foreground body_background" style="font-size: normal;" >
<pre class="ansi2html-content">
<span class="ansi31">hi</span>
</pre>
</body>

</html>
```

## 2. Fragment (`full=False`)

Just the body (after `markup_lines` and `ensure_trailing_newline`). `''` → `''`.

## 3. Spans

State machine over the token stream (see `03-sgr.md` for recognition, `03b` for the class
list):

- Plain text runs are emitted as is.
- On **every** SGR sequence (including ones that change nothing, unknown codes, and resets):
  1. if a span is open, emit `</span>` and mark it closed;
  2. compute the class list; if it is non-empty, add each class to the *used* set and emit
     an opening tag, marking a span open.
     - class mode: `<span class="C1 C2 …">` (single spaces)
     - inline mode: `<span style="…">` (§6)
- Non-SGR CSI sequences and OSC links never open or close spans.
- At the end of the input (after cursor-up deletions), if a span is open emit `</span>`.

Consequences (all observed):

| Input | Fragment |
|---|---|
| `\x1b[31mA\x1b[31mB` | `<span class="ansi31">A</span><span class="ansi31">B</span>` |
| `\x1b[31mA\x1b[53mB` | `<span class="ansi31">A</span><span class="ansi31">B</span>` |
| `\x1b[31m\x1b[32mB` | `<span class="ansi31"></span><span class="ansi32">B</span>` |
| `\x1b[31m` | `<span class="ansi31"></span>` |
| `A\x1b[31m` | `A<span class="ansi31"></span>` |
| `\x1b[31mA\x1b[0m\x1b[0mB` | `<span class="ansi31">A</span>B` |
| `A\x1b[1m\x1b[22mB` | `A<span class="ansi1"></span>B` |
| `\x1b[31mA\x1b[Kx` | `<span class="ansi31">Ax</span>` |
| `\x1b[31mA\nB\x1b[0m` | `<span class="ansi31">A\nB</span>` (spans cross lines) |
| `\x1b[31mA\x1b[mB\x1b[32m` | `<span class="ansi31">A</span>B<span class="ansi32"></span>` |
| `\x1b[1;31mbr\x1b[0m x` | `<span class="ansi1 ansi31">br</span> x` |
| `\x1b[31mA\x1b[1mB\x1b[22mC\x1b[39mD` | `<span class="ansi31">A</span><span class="ansi1 ansi31">B</span><span class="ansi31">C</span>D` |

Spans are never nested by the SGR machinery (links and `markup_lines` wrappers are the only
nesting).

## 4. HTML escaping (`escaped=True`, HTML mode)

Before anything else, the whole input has `&` → `&amp;`, `<` → `&lt;`, `>` → `&gt;`
applied (in that order, so existing entities are double-escaped: `a&amp;b` →
`a&amp;amp;b`). Quotes are **not** escaped in text: `a<b>&"'` → `a&lt;b&gt;&amp;"'`.
Because escaping precedes sequence recognition, a `>` or `<` inside an escape sequence
stays escaped in the literal output (`\x1b[>X` → `\x1b[&gt;X`). With `escaped=False` the
text is untouched: `a<b>&` → `a<b>&`. In LaTeX mode no escaping happens regardless of
`escaped`.

Non-ASCII text is passed through as Unicode (`é€😀` unchanged); there is no entity
encoding.

## 5. The used-class style block (full HTML)

The style section of a full document is, one rule per line:

1. the first 5 rules of the sheet, always: `.ansi2html-content …`, `.body_foreground …`,
   `.body_background …`, `.inv_foreground …`, `.inv_background …`;
2. then every rule of the full static sheet (all 1101 rules of `get_styles(dark_bg,
   line_wrap, scheme)`, in sheet order — **including those first five again**) whose class
   name is in the used set;
3. then every rule in the global truecolour registry (registry order) whose key is in the
   used set.

So `inv_foreground`/`inv_background` appear twice when inverse video was used:

```
convert('\x1b[31mx\x1b[38;5;100my\x1b[38;2;1;2;3mz\x1b[7mw\x1b[48;2;9;9;9mq\x1b[38mk\x1b[0m\x1b[4ml')
→ style lines after the fixed five:
.inv_foreground { color: #000000; }
.ansi4 { text-decoration: underline; }
.ansi31 { color: #aa0000; }
.ansi38-100 { color: #878700; }
.ansi38-001002003 { color: #010203; }
```

Used classes with no rule (`ansi38`, `inv38-001002003`, `ansi38-256`, …) contribute
nothing. The used set comes from every span opened during scanning, including spans later
deleted by cursor-up. The rule texts and sheet order are in `05-css.md`.

In inline mode the same block is produced (the used set is filled the same way), except
that truecolour rules are usually missing because inline rendering drains the registry
(§6).

## 6. Inline styles (`inline=True`)

The opening tag is `<span style="D">` where `D` is built from the class list: for each class
in order, if it has a rule in the converter's `styles` table, append that rule's
declarations (`prop: value`, in the rule's own order); join all with `'; '`. Classes with no
rule are skipped; if none match, `style=""`.

Before building `D`, every rule in the global truecolour registry is moved into the
converter's `styles` table and the registry is emptied (this happens on every SGR event that
produces a non-empty class list; golden `seq-inline-drains-registry`).

| Params | Inline span |
|---|---|
| `1` | `<span style="font-weight: bold">` |
| `7` | `<span style="background-color: #AAAAAA; color: #000000">` |
| `7;31` | `<span style="background-color: #aa0000; color: #000000">` |
| `1;3;4;9` | `<span style="font-weight: bold; font-style: italic; text-decoration: underline; text-decoration: line-through">` |
| `5;4` | `<span style="text-decoration: blink; text-decoration: underline">` |
| `31;42` | `<span style="color: #aa0000; background-color: #00aa00">` |
| `48;5;5` / `48;5;100` | `background-color: #E850A8` / `background: #878700` |
| `38;2;1;2;3` / `48;2;1;2;3` | `color: #010203` / `background-color: #010203` |
| `38`, `48`, `38;5;300`, `7;38;2;1;2;3` | `style=""` |
| `1;31` with `dark_bg=False` | `font-weight: bold; color: #aa0000` (bold does not brighten) |

The table is built at construction from `dark_bg`, `line_wrap`, `scheme`; later attribute
changes do not affect inline styles.

Continue with `04b-html-features.md` for links, linkify, `markup_lines`, newline handling
and the remaining options.
