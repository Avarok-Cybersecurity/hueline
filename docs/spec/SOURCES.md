# Sources and clean-room record

## Black-box environment

- A separate spec workspace (not part of the hueline repository) with a fresh virtual
  environment: CPython 3.13.3 (Homebrew), macOS on Apple M3 Max (arm64).
- `pip install ansi2html==1.9.5 pytest` → ansi2html 1.9.5 (wheel from PyPI), pytest 9.2.0.
- CLI runs used `COLUMNS=80`, `LC_ALL=C.UTF-8`, `PYTHONIOENCODING` unset.

## Sources used

| Source | Version / URL | Used for |
|---|---|---|
| Installed `ansi2html-1.9.5.dist-info/METADATA` | 1.9.5 | identity, classifiers, README text, extras |
| `entry_points.txt`, `top_level.txt`, `WHEEL`, `licenses/LICENSE` (name only), `RECORD` (file names only) | 1.9.5 | entry point, module layout |
| README | PyPI page / METADATA long description | usage, licence statement |
| `docs/index.md`, `docs/api.md`, `docs/changelog.md` | repo tag `v1.9.5` | documentation, history (truecolour, OSC 8, VT100, pruning of unused CSS) |
| `man/ansi2html.1.txt` (manual page source) | tag `v1.9.5` | CLI documentation |
| `tox.ini`, `pyproject.toml` (test configuration sections) | tag `v1.9.5` | how upstream runs pytest |
| Repository file listing (names only, via the GitHub git-trees API) | commit `5816c4b6de806b509cbfd1ddf092c656874eaa69` | test file names, layout |
| GitHub releases v1.9.2–v1.9.5 release notes | https://github.com/pycontribs/ansi2html/releases | "truecolor: only add each color once (#259/#260)", "osc8: ensure proper escaping (#263)" |
| GitHub tags list | same repo | tag → commit pin |
| Python documentation (`argparse`, `int` max-digit limit, `io` newline translation) | docs.python.org, 3.13 | explaining observed CLI and digit-limit behaviour |
| Wikipedia, "ANSI escape code", 8-bit colour section | fetched 2026-12-24 | 256-colour cube and grey formula |
| xterm `XTerm-col.ad` (colour resource defaults) | ThomasDickey/xterm-snapshots, master | `xterm` palette verification |
| Solarized README palette table | altercation/solarized, master | `solarized` palette verification |
| Dracula specification, ANSI colours | https://spec.draculatheme.com/ (1.2.2) | `dracula` palette comparison |
| Tango palette (desktop-project colour guidelines, from memory of the published values) | — | `mint-terminal` comparison (flagged as partially verified in 05) |

## Classes of commands run

- `dir()`, `inspect.signature()`, `inspect.getdoc()` / `__doc__`, `repr()` and `vars()` of
  public modules, classes, functions, instances and module-level values.
- Calling `Ansi2HTMLConverter(...).convert/prepare/apply_regex/produce_headers/do_linkify/
  handle_osc_links`, every `ansi2html.style` function and `ansi2html.util.read_to_unicode`
  on inputs written for this spec, recording results and exception types/messages.
- Running the `ansi2html` console script and `python -m ansi2html` with chosen argv/stdin
  (subprocess), including a streaming test with a held-open stdin.
- Calling `ansi2html.converter.main()` in-process with `io.StringIO` streams.
- A reference model written from the observations in the spec workspace, fuzz-compared
  against the real package on 31,000 seeded random inputs (zero mismatches) and on all
  `convert`/`produce_headers` golden cases.
- Cloning the upstream repository at tag `v1.9.5` **only to run its test suite** with
  pytest against the real package, plus a `sitecustomize` instrumentation of the
  *package's* modules (attribute reads, `subprocess.Popen` arguments, the `main()` call
  environment) while the suite ran. The test module and fixture files were never opened,
  printed or diffed.
- Timing runs (`performance-claims.md`).
- `gh api` for releases, tags and the file tree.

## Explicitly NOT read

- Any `.py` file of ansi2html, installed or in the repository: `__init__.py`,
  `__main__.py`, `_version.py`, `converter.py`, `style.py`, `util.py`. No
  `inspect.getsource`, no disassembly, no `.pyc` inspection.
- The sdist and wheel contents beyond the dist-info metadata listed above.
- `tests/test_ansi2html.py` and the fixtures `tests/ansicolor*.txt|html`,
  `tests/produce_headers.txt` (run, never opened).
- Pull-request diffs and commits (only release-note titles were read), blog posts or
  answers that quote the implementation.

## Incidental exposure, disclosed

When an uncaught exception escaped from the package during probing (for example an invalid
`--output-encoding`, or inline LaTeX without a colour), Python printed a traceback that
includes the file name, line number and the text of the failing source line. Those lines
were not transcribed into this spec and were not used to derive behaviour; the spec and
`cli.jsonl` record only the exception type and message (the last traceback line). Repr
values of public instance attributes include the patterns of the converter's compiled
regular expressions; they are recorded in `01-api.md` as public values, and the
behaviour is specified independently by probes.
