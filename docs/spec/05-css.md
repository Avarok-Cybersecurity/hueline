# 05 — Style sheet, `produce_headers()` and palettes

All 32 `(scheme, dark_bg, line_wrap)` combinations of `produce_headers()` are in
`golden.jsonl` (`headers-<scheme>-<dark>-<wrap>`), each 1103 lines.

## 1. `produce_headers()` format

```
<style type="text/css">\n
{rule}\n            (1101 static rules, order below)
{rule}\n            (then every truecolour registry rule, registry order)
</style>\n
```

i.e. `'<style type="text/css">\n' + '\n'.join(rules) + '\n</style>\n'`. A rule prints as
`.{class} { {prop}: {value}; }` (see `Rule` in `01b-api-style.md`). In a fresh process
(empty registry) the default output is 37,259 characters.

## 2. Static sheet order (`get_styles(dark_bg, line_wrap, scheme)`)

With `p[0..15]` = the scheme palette, `F,B` = `#AAAAAA,#000000` if `dark_bg` else
`#000000,#AAAAAA`, `W` = `pre-wrap` if `line_wrap` else `pre`:

| # | Rules |
|---|---|
| 1 | `.ansi2html-content { display: inline; white-space: W; word-wrap: break-word; }` |
| 2 | `.body_foreground { color: F; }` |
| 3 | `.body_background { background-color: B; }` |
| 4 | `.inv_foreground { color: B; }` |
| 5 | `.inv_background { background-color: F; }` |
| 6–13 | `.ansi1 { font-weight: bold; }` `.ansi2 { font-weight: lighter; }` `.ansi3 { font-style: italic; }` `.ansi4 { text-decoration: underline; }` `.ansi5 { text-decoration: blink; }` `.ansi6 { text-decoration: blink; }` `.ansi8 { visibility: hidden; }` `.ansi9 { text-decoration: line-through; }` |
| 14–29 | for n = 30…37 (k = n−30): `.ansi{n} { color: p[k]; }` then `.inv{n} { background-color: p[k]; }` |
| 30–45 | for n = 40…47: `.ansi{n} { background-color: p[k]; }` then `.inv{n} { color: p[k]; }` |
| 46–61 | for n = 90…97 (k = n−90+8): `.ansi{n} { color: p[k]; }` then `.inv{n} { background-color: p[k]; }` |
| 62–77 | for n = 100…107 (k = n−100+8): `.ansi{n} { background-color: p[k]; }` then `.inv{n} { color: p[k]; }` |
| 78–109 | for k = 0…15: `.ansi38-{k} { color: p[k]; }` then `.inv38-{k} { background-color: p[k]; }` |
| 110–141 | for k = 0…15: `.ansi48-{k} { background-color: p[k]; }` then `.inv48-{k} { color: p[k]; }` |
| 142–1101 | 240 groups of four for the 256-colour indices 16…255 (below) |

Each 256-colour group for index `n` with colour `c` is exactly:

```
.ansi38-{n} { color: c; }
.inv38-{n} { background: c; }
.ansi48-{n} { background: c; }
.inv48-{n} { color: c; }
```

(note `background:` here, versus `background-color:` for indices 0–15).

**Colour and emission order for 16…255 — standard xterm formula.** The 6×6×6 cube uses
component levels `[0, 95, 135, 175, 215, 255]` (`0` for 0, else `55 + 40·i`), index
`n = 16 + 36r + 6g + b`, colour `#%02x%02x%02x` (lower case). The groups are emitted with
**g outermost, then r, then b**: n = 16…21, 52…57, 88…93, 124…129, 160…165, 196…201,
22…27, 58…63, …, 231. Then the 24 greys n = 232…255 in ascending order with value
`8 + 10·(n−232)` per channel (`#080808` … `#eeeeee`). This matches the standard xterm 256-colour
definition as described in Wikipedia "ANSI escape code", section 8-bit (cube `16 + 36r + 6g + b`,
levels `0` or `55 + 40i`, greys `8 + 10k`). Indices 16–255 are
the same for every scheme; 0–15 come from the scheme palette.

Truecolour rules: `.ansi38-RRRGGGBBB { color: #RRGGBB; }` /
`.ansi48-RRRGGGBBB { background-color: #RRGGBB; }`, upper-case hex (`01b-api-style.md`).

## 3. Palettes (`ansi2html.style.SCHEME`)

Exact strings, index 0–15 (case as stored; the CSS output uses them verbatim):

| idx | ansi2html | xterm | mint-terminal | solarized | dracula | osx | osx-basic | osx-solid-colors |
|---|---|---|---|---|---|---|---|---|
| 0 | `#000316` | `#000000` | `#2E3436` | `#262626` | `#2E3436` | `#000000` | `#000000` | `#000000` |
| 1 | `#aa0000` | `#cd0000` | `#CC0000` | `#d70000` | `#FF5555` | `#c23621` | `#800000` | `#990000` |
| 2 | `#00aa00` | `#00cd00` | `#4E9A06` | `#5f8700` | `#50FA7B` | `#25bc24` | `#008000` | `#00a600` |
| 3 | `#aa5500` | `#cdcd00` | `#C4A000` | `#af8700` | `#F1FA8C` | `#adad27` | `#808000` | `#999900` |
| 4 | `#0000aa` | `#0000ee` | `#3465A4` | `#0087ff` | `#BD93F9` | `#492ee1` | `#000080` | `#0000b3` |
| 5 | `#E850A8` | `#cd00cd` | `#75507B` | `#af005f` | `#FF79C6` | `#d338d3` | `#800080` | `#b300b3` |
| 6 | `#00aaaa` | `#00cdcd` | `#06989A` | `#00afaf` | `#8BE9FD` | `#33bbc8` | `#008080` | `#00a6b3` |
| 7 | `#F5F1DE` | `#e5e5e5` | `#D3D7CF` | `#e4e4e4` | `#BFBFBF` | `#cbcccd` | `#808080` | `#bfbfbf` |
| 8 | `#7f7f7f` | `#7f7f7f` | `#555753` | `#1c1c1c` | `#4D4D4D` | `#404040` | `#666666` | `#666666` |
| 9 | `#ff0000` | `#ff0000` | `#EF2929` | `#d75f00` | `#FF6E67` | `#ff7661` | `#e60000` | `#e60000` |
| 10 | `#00ff00` | `#00ff00` | `#8AE234` | `#585858` | `#5AF78E` | `#65fc64` | `#00d900` | `#00d900` |
| 11 | `#ffff00` | `#ffff00` | `#FCE94F` | `#626262` | `#F4F99D` | `#eded67` | `#e6e600` | `#e6e600` |
| 12 | `#5c5cff` | `#5c5cff` | `#729FCF` | `#808080` | `#CAA9FA` | `#896eff` | `#0000ff` | `#0000ff` |
| 13 | `#ff00ff` | `#ff00ff` | `#AD7FA8` | `#5f5faf` | `#FF92D0` | `#ff78ff` | `#e600e6` | `#e600e6` |
| 14 | `#00ffff` | `#00ffff` | `#34E2E2` | `#8a8a8a` | `#9AEDFE` | `#73fbff` | `#00e6e6` | `#00e6e6` |
| 15 | `#ffffff` | `#ffffff` | `#EEEEEC` | `#ffffd7` | `#E6E6E6` | `#ffffff` | `#e6e6e6` | `#e6e6e6` |

Key order in the dict: `ansi2html, dracula, mint-terminal, osx, osx-basic,
osx-solid-colors, solarized, xterm` (this is also the `--scheme` choices order).

### Independent sources for the palettes

| Scheme | Verdict |
|---|---|
| `xterm` | **All 16 match** xterm's documented defaults in its `XTerm-col.ad` resource file (`color0..15`: black, red3, green3, yellow3, blue2, magenta3, cyan3, gray90, gray50, red, green, yellow, `rgb:5c/5c/ff`, magenta, cyan, white → X11 RGB values `#cd0000 #00cd00 #cdcd00 #0000ee #cd00cd #00cdcd #e5e5e5 #7f7f7f`). |
| `solarized` | **All 16 match** the xterm-256 approximations published in Solarized's README palette table, assigned per its 16-colour terminal mapping: 0 base02, 1 red, 2 green, 3 yellow, 4 blue, 5 magenta, 6 cyan, 7 base2, 8 base03, 9 orange, 10 base01, 11 base00, 12 base0, 13 violet, 14 base1, 15 base3. |
| `mint-terminal` | **Matches the Tango palette** used by GNOME/Mint terminals: Aluminium (`#2E3436 #555753 #D3D7CF #EEEEEC`), Scarlet Red, Chameleon, Butter, Sky Blue, Plum (dark/light pairs as listed). The two cyans `#06989A`/`#34E2E2` are the terminal-palette additions; not checked against a primary source in this pass. |
| `dracula` | **Partial.** Indices 1–6 match the Dracula specification's ANSI colours (`#FF5555 #50FA7B #F1FA8C #BD93F9 #FF79C6 #8BE9FD`). Index 0 is the Tango black `#2E3436` (Dracula spec: `#21222C`); 7–15 (`#BFBFBF #4D4D4D #FF6E67 #5AF78E #F4F99D #CAA9FA #FF92D0 #9AEDFE #E6E6E6`) differ from the spec (`#F8F8F2 #6272A4 #FF6E6E #69FF94 #FFFFA5 #D6ACFF #FF92DF #A4FFFF #FFFFFF`). **Flag:** these values were found only in this package's output. |
| `ansi2html` | Indices 1, 2, 3, 4, 6 equal the classic VGA/CGA values (`#aa0000 #00aa00 #aa5500 #0000aa #00aaaa`) and 8–15 equal xterm's bright colours; **0 `#000316`, 5 `#E850A8`, 7 `#F5F1DE` were found only in this package's output.** |
| `osx` | Presumably macOS Terminal.app colours; **no independent source was checked — treat all 16 as found only in this package's output.** |
| `osx-basic`, `osx-solid-colors` | **Found only in this package's output** (presumably Terminal.app "Basic"/"Solid Colors" profiles; not verified). |

A drop-in must use the exact strings in the table regardless of source.

## 4. The fixed body/inverse colours

`#AAAAAA` and `#000000` (upper case) are fixed and independent of the scheme; only their
roles swap with `dark_bg`:

| Rule | `dark_bg=True` | `dark_bg=False` |
|---|---|---|
| `.body_foreground { color: … }` | `#AAAAAA` | `#000000` |
| `.body_background { background-color: … }` | `#000000` | `#AAAAAA` |
| `.inv_foreground { color: … }` | `#000000` | `#AAAAAA` |
| `.inv_background { background-color: … }` | `#AAAAAA` | `#000000` |

## 5. Interaction with the truecolour registry

- `produce_headers()` appends **all** registry entries, including ones registered by other
  converters earlier in the process (`seq-truecolor-registry`); it does not clear them.
- Full-document conversion lists only registry entries whose key is in the used set
  (`04-html.md` §5); it does not clear them.
- Inline conversions drain the registry (`04-html.md` §6), so a later `produce_headers()`
  on any converter no longer lists those rules (`seq-inline-drains-registry`).
- Registry order is first-registration order across the whole process
  (`seq-registry-order`).
