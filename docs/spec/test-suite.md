# Test suites: upstream (black-box) and the golden files

## 1. The upstream ansi2html test suite

The upstream tests were **not read**. Everything below comes from the repository file
listing, the tox/pyproject configuration, running the suite, and instrumenting the package
(not the tests) while the suite ran.

### Pin

- Repository: `https://github.com/pycontribs/ansi2html`
- Tag: `v1.9.5` → commit `5816c4b6de806b509cbfd1ddf092c656874eaa69`

### Files (names only)

`tests/test_ansi2html.py` (the only test module), and data files `tests/ansicolor.txt`,
`tests/ansicolor.html`, `tests/ansicolor_eix.txt`, `tests/ansicolor_eix.html`,
`tests/produce_headers.txt`. Runner configuration: `tox.ini` (`python -m pytest -ra
--cov=src/ …`, `PYTHONWARNINGS=error::FutureWarning`), test extra `pytest`, `pytest-cov`.

### Test ids (41, one class `TestAnsi2HTML`)

`test_linkify, test_not_linkify, test_osc_link, test_osc_link_latex, test_osc_link_scheme,
test_osc_link_quote_escaped, test_osc_link_quote_unescaped, test_conversion,
test_conversion_as_command, test_unicode, test_inline_as_command, test_partial_as_command,
test_headers_as_command, test_partial, test_inline, test_produce_headers,
test_escaped_implicit, test_escaped_explicit, test_unescaped, test_markup_lines,
test_no_markup_lines, test_issue_25, test_italic, test_hidden_text, test_lighter_text,
test_blinking_text, test_inverse_text, test_cross_line_state, test_scheme,
test_latex_inline, test_latex_title, test_latex_linkify, test_truecolor,
test_truecolor_inline, test_truecolor_once, test_truecolor_malformed,
test_256_color_malformed, test_x_bit_color_malformed, test_command_script,
test_command_input_output_encoding, test_command_module`.

### Result against the real package (CPython 3.13.3, pytest 9.x, macOS arm64)

- With the venv's `bin/` on `PATH`: **41 passed, 0 skipped, 0 failed**.
- Without the `ansi2html` script on `PATH`: 39 passed, 2 failed
  (`test_command_script`, `test_command_input_output_encoding` → `FileNotFoundError`
  for `'ansi2html'`). The CLI script must be installed and on `PATH`.

### What the suite touches (instrumented, black-box)

Module attributes read from the package during collection/run:
`ansi2html.Ansi2HTMLConverter`, `ansi2html.converter.main`,
`ansi2html.util.read_to_unicode`, and the constants
`ANSI_VISIBILITY_ON/OFF`, `ANSI_NEGATIVE_ON/OFF`, `ANSI_INTENSITY_INCREASED/REDUCED/NORMAL`,
`ANSI_BLINK_SLOW/FAST/OFF` from `ansi2html.converter`.

Subprocesses started by the suite:
- `['ansi2html', '--version']`
- `['ansi2html', '--inline', '--input-encoding=utf-16', '--output-encoding=utf-32']`
- `[sys.executable, '-m', 'ansi2html', '--version']`

In-process calls of `ansi2html.converter.main()` (8): with `sys.argv` set to
`['ansi2html']`, `['ansi2html', '--inline']`, `['ansi2html', '--partial']`,
`['ansi2html', '--headers']`, and `sys.stdin`/`sys.stdout` replaced by `io.StringIO`
(for `--headers`, stdin is pytest's no-read placeholder, so it must not be read).
`--version` raises `SystemExit(0)`; other calls return normally.

The tests also compare against `tests/produce_headers.txt` and the `ansicolor*.html`
fixtures, so `produce_headers()` and full conversion must be byte-exact.

### CI job for hueline

1. Build and install hueline so that `import ansi2html` resolves to it, providing the
   modules `ansi2html`, `ansi2html.converter`, `ansi2html.style`, `ansi2html.util`,
   `ansi2html.__main__`, `ansi2html._version`, and a console script named `ansi2html` (the
   compatibility shim package may be a thin Python layer over the Rust extension).
2. Make sure the real ansi2html is **not** installed in that environment.
3. At job time: `git clone --depth 1 --branch v1.9.5 https://github.com/pycontribs/ansi2html upstream`
   and verify `git -C upstream rev-parse HEAD` equals `5816c4b6de806b509cbfd1ddf092c656874eaa69`.
   Do not vendor the tests into the hueline repository (they are LGPL).
4. Run from inside the checkout, with the environment's `bin/` on `PATH`:
   `python -m pytest -ra -p no:cacheprovider tests` (add
   `-W error::FutureWarning` to mirror tox). Run from the checkout root: the package
   lives under `src/`, which is not on `sys.path`, so the installed hueline is imported.
5. Require 41 passed. Run on every supported CPython (3.10–3.14) — argparse help text
   differs between versions and the suite exercises the CLI.

## 2. Golden files in this directory

### `golden.jsonl` — 1209 API cases

One JSON object per line (UTF-8, `ensure_ascii=False`):

```
{"id": str, "options": {constructor kwargs}, "call": str, "args": {...}, "input": str,
 "output": <value>}        # or "error": {"type": str, "message": str} instead of output
```

`call` values and how to replay them (always **call
`ansi2html.style.pop_truecolor_styles()` first** and use a fresh converter):

| `call` | Replay | `output` |
|---|---|---|
| `convert` | `Ansi2HTMLConverter(**options).convert(input, **args)` | `str` |
| `produce_headers` | `Ansi2HTMLConverter(**options).produce_headers()` | `str` |
| `prepare` | `….prepare(input, **args)` | dict; `styles` as a sorted list |
| `apply_regex` | `….apply_regex(input)` | `[body, sorted(classes)]` |
| `style.<fn>` | `ansi2html.style.<fn>(**args)` | return value; for `style.get_styles` the list of `str(rule)` |
| `sequence` | `args.steps`: list of `{converter: int, call, input, args, options}`; a converter index is created with its step's `options` the first time it appears and reused after; `call` is `convert`, `produce_headers`, `registry_keys` (`list(ansi2html.style.truecolor_rules)`) or `set` (`setattr(conv, args.name, args.value)`); the registry is cleared only once, before step 1 | list of `{"output": …}` / `{"error": …}`, one per step (`set` → `null`) |

`error.message` is `str(exception)`. Id families: `sgr-single-*`, `sgr-onoff-*`,
`combo-*`, `ext-*`, `zero-*`, `sep-*`, `digits-*`, `final-*`, `csi-other-*`, `raw-*`,
`span-*`, `cursor-*`, `box-*`, `osc-*`, `linkify-*`, `escape-*`, `newline-*`, `markup-*`,
`inline-*`, `latex-*`, `full-*`, `headers-*`, `error-*`, `prepare-*`, `apply-regex-*`,
`style-*`, `seq-*`, and 400 fuzz cases `fuzz-20261224-NNN` generated with
`random.Random(20261224)` (random SGR sequences, text fragments, cursor/erase codes, VT100
and OSC fragments, and random options).

### `cli.jsonl` — 209 CLI cases

`{"id", "argv": [...], "stdin": str | "stdin_b64": base64, "stdout": str | "stdout_b64":
base64, "exit_code": int, "stderr": str}`; for uncaught exceptions `"stderr_is_traceback":
true` and `"stderr_last_line"` instead of `stderr` (compare only that last line). Recorded
by running the installed console script as a subprocess with `COLUMNS=80`,
`LC_ALL=C.UTF-8`, `PYTHONIOENCODING` unset, on CPython 3.13.3. The `fuzz-4242-*` cases
use `random.Random(4242)`. Help/usage/error text is CPython-3.13 argparse output.
