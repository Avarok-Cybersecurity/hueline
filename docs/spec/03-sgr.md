# 03 — Escape sequences: what is recognised

Only four families of escape sequences are recognised. Everything else — including other
ESC sequences, C0 controls, `\r`, backspace — passes through unchanged (HTML-escaped if it
is `&`, `<`, `>`). Probes are `convert(x, full=False)` with default options.

## 1. CSI sequences: `ESC [ params final`

Recognised exactly when the text matches: `ESC`, `[`, then zero or more characters each of
which is a Unicode decimal digit (category Nd, e.g. `0-9`, `３`, `٣`, `𝟑`) or `;` or `:`,
then **one** final character in the code-point range `A`(0x41)…`z`(0x7A) — i.e. ASCII
letters plus ``[ \ ] ^ _ ` ``. The match is leftmost, non-overlapping, scanning left to
right; parameter characters are consumed greedily.

| Final | Action |
|---|---|
| `m` or `M` | SGR — update attribute state and re-emit spans (`03b-sgr-params.md`) |
| `A` | cursor up — delete preceding output tokens (below); parameters ignored |
| any other final in the range | sequence deleted, no other effect, does not touch spans |

Not recognised (left in the output literally): private/intermediate forms such as
`ESC[?25l`, `ESC[1 q`, `ESC[1"`, `ESC[>X` (and `>` is escaped: → `\x1b[&gt;X`), finals
outside the range such as `{` or `@`, parameters with `-` or superscripts (`ESC[¹m`),
`ESC[` at end of input, a lone `ESC`.

| Probe | Output |
|---|---|
| `a\x1b[31Mb` | `a<span class="ansi31">b</span>` |
| `a\x1b[31Zb`, `a\x1b[31[b`, `a\x1b[31` + "`" + `b` | `ab` |
| `a\x1b[31{b` | `a\x1b[31{b` |
| `\x1b[31;1HX`, `\x1b[2JX`, `\x1b[KX` | `X` |
| `\x1b[31` | `\x1b[31` |
| `a\x1b[b` | `a` (`b` is a final with empty parameters) |
| `\x1b[31a` | `` (empty) |
| `\x1b[３１mX`, `\x1b[٣١mX` | `<span class="ansi31">X</span>` |
| `\x1b[1;2AX`, `\x1b[٣AX` | `X` (cursor up) |
| lower-case `a`: `a\nb\n\x1b[1ac` | `a\nb\nc` (deleted, not cursor up) |

Deleted non-SGR CSI sequences still split the text into separate tokens, which matters for
cursor-up (`a\n\x1b[Kb\x1b[Ac` → `a\nc`).

## 2. Cursor up (`ESC [ … A`)

Model the output as a list of tokens in order: non-empty plain-text runs (the text between
two recognised CSI sequences / OSC links, after linkify), span open/close markup strings,
and OSC link tokens. Empty text runs produce no token. On each cursor-up:

1. remove the last token (if any);
2. then keep removing the last token while the list is non-empty and the last token does
   **not contain** `\n` (link tokens and span markup never contain `\n`).

The count parameter is ignored (`ESC[A`, `ESC[2A`, `ESC[9A`, `ESC[0A` are identical). The
span state is **not** rolled back, so markup can become unbalanced. A span still open at the
end is closed after all deletions.

| Probe | Output |
|---|---|
| `a\nb\x1b[1Ac` | `c` |
| `a\nb\n\x1b[1Ac` | `c` (one text token, removed whole) |
| `abc\x1b[Ad` | `d` |
| `a\n\x1b[31mb\n\x1b[1Ac` | `a\nc</span>` |
| `a\n\x1b[31mb\x1b[0m\n\x1b[1Ac` | `a\nc` |
| `a\nb\x1b[31mc\x1b[Ad` | `a\nbd</span>` (stops at a token that merely contains `\n`) |
| `a\n\x1b[1mb\n\x1b[22mc\n\x1b[2Ad` | `a\n<span class="ansi1">b\nd` |
| `a\n\x1b[31mb\n\x1b[1A\x1b[32mc` | `a\n</span><span class="ansi32">c</span>` |
| `\x1b[31m\x1b[A` | `</span>` |
| `progress 10%\n\x1b[1Aprogress 20%\n\x1b[1Aprogress 30%\n` | `progress 30%\n` |
| `p\n` + link + `\n\x1b[Aq` | `p\nq` |
| `a\n\x1b[K\x1b[Ab` | `b` (no empty token between `K` and `A`) |

Classes of spans removed by cursor-up still count as "used" for the style block
(`\x1b[32m\x1b[A` in full mode lists `.ansi32`).

## 3. OSC 8 hyperlinks

Recognised only in the exact form `ESC ] 8 ; ; URL BEL TEXT ESC ] 8 ; ; BEL`, where `URL`
and `TEXT` are the shortest possible runs (non-greedy) of characters other than `\n`.
Matching is done after HTML escaping and VT100 mapping, and before CSI scanning; the link
becomes one opaque token whose `TEXT` is **not** scanned for CSI sequences or linkified.

Not recognised (left literally): `ST` (`ESC \`) terminators, link parameters
(`ESC]8;id=1;…`), unterminated links, links whose URL or text spans a newline, other OSC
commands (`ESC]0;title BEL`).

| Probe | Output |
|---|---|
| `\x1b]8;;http://x/\x07txt\x1b]8;;\x07` | `<a href="http://x/">txt</a>` |
| `\x1b[31m` + that link + `z` | `<span class="ansi31"><a href="http://x/">txt</a>z</span>` |
| `\x1b]8;;http://x/?a=1&b=<2>"\x07t<&>\x1b]8;;\x07` | `<a href="http://x/?a=1&amp;b=&lt;2&gt;&quot;">t&lt;&amp;&gt;</a>` |
| `\x1b]8;;\x07t\x1b]8;;\x07` | `<a href="#">t</a>` |
| `\x1b]8;;u\x07a\x1b[31mb\x1b]8;;\x07` | `<a href="#">a\x1b[31mb</a>` |
| `\x1b]8;;u\x07\x1b]8;;v\x07t\x1b]8;;\x07` | `<a href="#">\x1b]8;;v\x07t</a>` |
| `\x1b]8;;http://x\x07a\x07b\x1b]8;;\x07` | `<a href="http://x">a\x07b</a>` |
| `\x1b]8;;u\x07a\nb\x1b]8;;\x07` | unchanged (newline) |

URL handling (HTML): the URL is kept only if it starts with `http://`, `https://`, `ftp://`,
`ftps://`, `gopher://`, `telnet://`, `nntp://`, `mailto:` or `news:` (case-sensitive, at
position 0), otherwise it becomes `#`; then `"` → `&quot;`. `'` is not escaped. Examples:
`HTTP://x`, `file:///etc`, `javascript:alert(1)`, `data:…`, `/rel`, `#frag`, `ssh://x`,
` http://x` → `#`; `http://` and `mailto:` alone are kept. With `escaped=False` `<` stays
raw but `"` still becomes `&quot;`. LaTeX: `\href{URL}{TEXT}`, raw URL, no scheme check
(`06-latex.md`).

## 4. VT100 line-drawing (`ESC ( 0` / `ESC ( B`)

Designators `ESC ( 0` and `ESC ( B` (only `0` and `B`) are removed. Split the (already
HTML-escaped) text at the designators into segments `S0, D1, S1, D2, S2, …, Dn, Sn`. Each
segment `Si` (i ≥ 1) whose preceding designator is `0` is mapped character by character —
`j┘ k┐ l┌ m└ n┼ q─ t├ u┤ v┴ w┬ x│`, others unchanged — **unless it is the last segment**
`Sn`. Mapping happens before OSC/CSI recognition, so it can destroy sequences.

| Probe | Output |
|---|---|
| `\x1b(0qx\x1b(Bqx` | `─│qx` |
| `\x1b(0q` | `q` (last segment never mapped) |
| `\x1b(0q\x1b(0q` | `─q` |
| `\x1b(0q\x1b(0x\x1b(0j` | `─│j` |
| `\x1b(0abcjklmnqtuvwx~` + "`" + `\x1b(B` | `abc┘┐┌└┼─├┤┴┬│~` + "`" |
| `\x1b(0<&>\x1b(B` | `&┌├;&a└p;&g├;` (maps the entity letters) |
| `\x1b(0\x1b[31mq\x1b(B` | `\x1b[31└─` (`m` mapped, CSI destroyed) |
| `\x1b(0` + link to `http://x` with text `q` + `\x1b(B` | `<a href="#">─</a>` |
| `\x1b(A`, `\x1b(1q`, `\x1b)0q` | unchanged |

The table is `ansi2html.converter.VT100_BOX_CODES` (keys are `hex(ord(ch))`).

## 5. Everything else

C0/C1 controls and other bytes are copied verbatim: `abc\rdef` → `abc\rdef`, `ab\x08c` →
`ab\x08c`, `a\tb\x00c\x7fd\x0ce\x0bf` unchanged. There is no handling of carriage return,
backspace, tabs, `ESC[...J`/`K` erase semantics or cursor motion other than `A`.
