# 02 — The `ansi2html` command

Console script `ansi2html` = `ansi2html.__main__:main`; `python -m ansi2html` is the same.
`main()` takes no arguments, reads `sys.argv[1:]`, standard input and writes standard output.
All cases below are in `cli.jsonl` (209 cases, recorded with `COLUMNS=80`, `LC_ALL=C.UTF-8`,
CPython 3.13.3).

## Help text (exact, `COLUMNS=80`)

`ansi2html -h` / `--help` prints this to stdout and exits 0 (30 lines, trailing newline;
note the trailing space after `usage:`):

```
usage: 
$ ls --color=always | ansi2html > directories.html
$ sudo tail /var/log/messages | ccze -A | ansi2html > logs.html
$ task burndown | ansi2html > burndown.html

options:
  -h, --help            show this help message and exit
  -V, --version         show program's version number and exit
  -p, --partial         Process lines as them come in. No headers are
                        produced.
  -L, --latex           Export as LaTeX instead of HTML.
  -i, --inline          Inline style without headers or template.
  -H, --headers         Just produce the <style> tag.
  -f, --font-size SIZE  Set the global font size in the output.
  -l, --light-background
                        Set output to 'light background' mode.
  -W, --no-line-wrap    Disable line wrapping.
  -a, --linkify         Transform URLs into <a> links.
  -u, --unescape        Do not escape XML tags found in the input.
  -m, --markup-lines    Surround lines with <span id='line-n'>..</span>.
  --input-encoding ENCODING
                        Specify input encoding
  --output-encoding ENCODING
                        Specify output encoding
  -s, --scheme SCHEME   Specify color palette scheme. Default: 'ansi2html'.
                        Choices: ['ansi2html', 'dracula', 'mint-terminal',
                        'osx', 'osx-basic', 'osx-solid-colors', 'solarized',
                        'xterm']
  -t, --title OUTPUT_TITLE
                        Specify output title
```

This is standard Python `argparse` output: the usage text is the three example lines given
as a raw usage string; wrapping follows the terminal width (`COLUMNS`). At `COLUMNS=200`
the `-p` help and the `-s` help each fit on one line. Older Pythons format some details
differently (e.g. `-f SIZE, --font-size SIZE`, `optional arguments:`), so a drop-in that
wants identical help on every interpreter should delegate to `argparse` with the same
parser definition rather than print a fixed string.

## Options

| Flag | Dest / effect | Default |
|---|---|---|
| `-h, --help` | print help, exit 0 | |
| `-V, --version` | print `"%(prog)s 1.9.5"` + newline to stdout, exit 0. `prog` is the basename of `sys.argv[0]`: `ansi2html 1.9.5`; via `python -m ansi2html` it prints `__main__.py 1.9.5` | |
| `-p, --partial` | fragment output (`full=False`). Despite the help text, input is **not** processed line by line: the whole of stdin is read first and converted at once (cross-line state is kept) | off |
| `-L, --latex` | `latex=True` | off |
| `-i, --inline` | `inline=True` **and** fragment output (no template, no headers) | off |
| `-H, --headers` | print `produce_headers()` only; stdin is not read; takes precedence over every other mode flag | off |
| `-f, --font-size SIZE` | `font_size=SIZE` | `normal` |
| `-l, --light-background` | `dark_bg=False` | off |
| `-W, --no-line-wrap` | `line_wrap=False` | off |
| `-a, --linkify` | `linkify=True` | off |
| `-u, --unescape` | `escaped=False` | off |
| `-m, --markup-lines` | `markup_lines=True` | off |
| `--input-encoding ENCODING` | codec used to decode stdin | `utf-8` |
| `--output-encoding ENCODING` | codec used to encode stdout; also passed as `output_encoding` (the HTML `<meta charset>`) | `utf-8` |
| `-s, --scheme SCHEME` | `scheme=SCHEME`; `choices` = the 8 scheme names | `ansi2html` |
| `-t, --title OUTPUT_TITLE` | `title=OUTPUT_TITLE` (only visible in full output) | empty |

Standard `argparse` conveniences apply: unambiguous long-option prefixes (`--part`,
`--sch xterm`), `--opt=value`, combined short flags (`-pi`, `-pL`, `-Hl`).

## Behaviour

1. Parse arguments. On error, argparse prints the usage block (as in the help, first four
   lines) then `<prog>: error: <message>` to **stderr** and exits **2**. Messages observed:
   - `ansi2html: error: unrecognized arguments: in1.txt` (no positional arguments exist;
     also `--bogus`, `-x`)
   - `ansi2html: error: argument -f/--font-size: expected one argument` (same pattern for
     `-t/--title`, `-s/--scheme`, `--input-encoding`)
   - `ansi2html: error: argument -s/--scheme: invalid choice: 'foo' (choose from ansi2html, dracula, mint-terminal, osx, osx-basic, osx-solid-colors, solarized, xterm)`
     (Python 3.13 wording; 3.12 and older quote each choice)
2. Build `Ansi2HTMLConverter(latex=-L, inline=-i, dark_bg=not -l, line_wrap=not -W,
   font_size=-f, linkify=-a, escaped=not -u, markup_lines=-m,
   output_encoding=--output-encoding, scheme=-s, title=-t)`.
3. If `-H`: write `produce_headers()` (no extra newline) and finish.
4. Read **all** of stdin. When `sys.stdin` has a `.buffer` (a real stream), the bytes are
   decoded with `--input-encoding` and error handler `replace` (invalid bytes become
   U+FFFD), with universal-newline translation (`\r\n` and lone `\r` both become `\n`).
   When `sys.stdin` has no `.buffer` (e.g. `io.StringIO`), its text is read as is: no
   newline translation, `--input-encoding` ignored.
5. Convert with `ensure_trailing_newline=True`, `full = not (-p or -i)`.
6. Write the result. With a real stdout (has `.buffer`) the text is encoded with
   `--output-encoding` (strict) and written as bytes; with a text-only stdout (e.g.
   `io.StringIO`) the `str` is written directly and the encoding is ignored. Nothing is
   appended (the trailing newline comes from step 5 / the template).
7. Return `None` (exit status 0). `main()` itself does not call `sys.exit` on success.

Uncaught exceptions propagate as a Python traceback on stderr with exit status **1**
(`cli.jsonl` records only the last line):

| Case | Last stderr line |
|---|---|
| `-p --output-encoding ascii` with `é€` | `UnicodeEncodeError: 'ascii' codec can't encode characters in position 0-1: ordinal not in range(128)` |
| `--input-encoding bogus` | `LookupError: unknown encoding: bogus` |
| `--output-encoding bogus` | `LookupError: unknown encoding: bogus` |

## Probe pairs (stdin → stdout, exit 0)

Input `b'\x1b[31mA\nB'`:

| argv | stdout |
|---|---|
| `-p` | `<span class="ansi31">A\nB</span>\n` |
| `-i` | `<span style="color: #aa0000">A\nB</span>\n` |
| `-p -L` | `\textcolor{ansi31}{A\nB}\n` |
| `-p -m` | `<span id="line-0"><span class="ansi31">A</span>\n<span id="line-1">B</span></span>\n` |
| (none) | full HTML whose `<pre>` content is `<span class="ansi31">A\nB</span>\n` + template `\n` |

Other inputs with `-p`: `b''` → `b''`; `b'x'` → `x\n`; `b'\n'` → `\n`;
`b'a\rb\r\nc\n'` → `a\nb\nc\n`; `b'\xff\xfe\n'` → `��\n` (UTF-8 bytes
`ef bf bd ef bf bd 0a`); `-p --input-encoding latin-1` with `b'\xe9\xff\n'` →
`éÿ\n`; `-p --output-encoding utf-16` with `b'x\n'` → `b'\xff\xfex\x00\n\x00'` (BOM
included); full output with `--output-encoding latin-1` contains
`<meta http-equiv="Content-Type" content="text/html; charset=latin-1">`.

`-H` output is byte-identical to `Ansi2HTMLConverter(dark_bg=..., line_wrap=..., scheme=...)
.produce_headers()` (37259 bytes for defaults in a fresh process, ending
`.inv48-255 { color: #eeeeee; }\n</style>\n`); `-L` and `-i` do not change it.

## Streaming

There is no streaming: with stdin held open after one line, nothing is written until EOF,
for every mode, even with `PYTHONUNBUFFERED=1`.

## In-process use (upstream suite)

The upstream tests call `ansi2html.converter.main()` directly after replacing `sys.argv`,
`sys.stdin` and `sys.stdout` with `io.StringIO` objects (observed by instrumentation, see
`test-suite.md`). A drop-in `main` must therefore look up `sys.stdin` / `sys.stdout` /
`sys.argv` at call time and support text-only streams as described in steps 4 and 6.
Observed in-process: argv `['ansi2html', '-p']`, stdin `'\x1b[31mA\r\nB'` → stdout
`'<span class="ansi31">A\r\nB</span>\n'`; `--output-encoding latin-1` with `'é'` → `'é\n'`.
