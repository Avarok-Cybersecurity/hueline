# Announcing hueline 0.1.0: a drop-in replacement for ansi2html that converts 37× faster

hueline 0.1.0 is a drop-in replacement for the Python package ansi2html 1.9.5: it converts a 1 MB log full of ANSI terminal colours to HTML 37.0× faster than ansi2html on one thread (240 MB/s against 6.49 MB/s, Apple M3 Max, Python 3.13.3), with the same output in every check run so far.

By [Thomas Braun](https://thomaspbraun.com), founder of Avarok Cybersecurity and creator of the Citadel Protocol. Published 2026-12-24.

hueline turns text that contains ANSI escape sequences into HTML with CSS classes or inline styles,
or into LaTeX, under the same `Ansi2HTMLConverter` class with all eleven options, the same
`convert()`, `prepare()` and `produce_headers()`, the same `style` and `util` modules, the same
command-line flags and the same output as [ansi2html](https://pypi.org/project/ansi2html/) 1.9.5.
ansi2html's own 41-test suite passes unmodified against it. The core is written in Rust and releases
the GIL while it converts, so on 4 threads hueline is 141× faster than ansi2html. Install it with
`pip install hueline==0.1.0` ([PyPI](https://pypi.org/project/hueline/)); it needs CPython 3.9 or newer, has
no runtime dependencies, and is licensed MIT OR Apache-2.0.

## What is hueline?

Terminals, test runners, compilers and loggers print colour, bold, underline, 256-colour and
truecolour codes, and OSC 8 links, as escape sequences. ansi2html is how many CI dashboards, test
reports and notebook front ends show that output on a web page, and hueline does the same job with
ansi2html's interface and ansi2html's output.

```python
from hueline import Ansi2HTMLConverter

conv = Ansi2HTMLConverter()                     # dark background, CSS classes
html = conv.convert("\x1b[1;31mFAILED\x1b[0m tests/test_io.py::test_read")
fragment = conv.convert("\x1b[32mok\x1b[0m", full=False)
# '<span class="ansi32">ok</span>'
css = conv.produce_headers()                    # the <style> block for fragments
inline = Ansi2HTMLConverter(inline=True).convert("\x1b[4mlink\x1b[0m", full=False)
```

From the shell: `pytest --color=yes | hueline > report.html`, or `make 2>&1 | hueline -p` for a
fragment.

hueline is an independent implementation of ansi2html 1.9.5's public interface, written from a
behavioural specification of it and from the ECMA-48 and xterm references. It contains no code from
ansi2html, and owes that interface and the test suite it is checked against to ansi2html and its
authors.

## How do I switch from ansi2html to hueline?

Change one import. Nothing else has to change:

```diff
- from ansi2html import Ansi2HTMLConverter
+ from hueline import Ansi2HTMLConverter
```

Code that uses the submodules can import hueline under ansi2html's name: `import hueline as ansi2html`
gives `ansi2html.converter`, `ansi2html.style` and `ansi2html.util`. In `requirements.txt`, replace
`ansi2html==1.9.5` with `hueline==0.1.0`. The command is `hueline` instead of `ansi2html`, with the
same flags and the same output. Every public name, option, constant and flag has a row in
[the compatibility notes](https://hueline.avarok.net/docs/compat/), including the few documented
differences: the version attribute, the command name, and the regex attributes and inline `styles`
dict that the Rust core does not read back.

## How much faster is hueline than ansi2html?

On one thread, 37.0× on a 1 MB coloured log, 42.2× on the same log with inline styles, 16.5× on
1,000 short lines converted one call at a time, 9.52× on 256-colour and truecolour output and 6.78×
on plain text with no escape sequences. On 4 threads the log converts 141× faster, because
ansi2html, being pure Python, stays on one core.

| workload | threads | hueline 0.1.0 | ms/doc | ansi2html 1.9.5 | ms/doc | hueline × |
|---|---:|---:|---:|---:|---:|---:|
| coloured log, 1 MB | 1 | 240 MB/s | 4.17 ms | 6.49 MB/s | 154 ms | 37.00× |
| the same log, `inline=True` | 1 | 265 MB/s | 3.78 ms | 6.28 MB/s | 159 ms | 42.19× |
| 256-colour and truecolour, 1 MB | 1 | 50.9 MB/s | 19.6 ms | 5.35 MB/s | 187 ms | 9.52× |
| plain text, no escapes, 1 MB | 1 | 2,099 MB/s | 476 µs | 310 MB/s | 3.23 ms | 6.78× |
| 1,000 tiny lines, one call each | 1 | 82.6 MB/s | 1.14 µs | 5.00 MB/s | 18.9 µs | 16.52× |
| coloured log, 1 MB | 4 | 821 MB/s | 4.87 ms | 5.82 MB/s | 687 ms | 140.96× |
| coloured log, 1 MB | 16 | 752 MB/s | 21.3 ms | 5.97 MB/s | 2,680 ms | 126.03× |

MB/s counts the UTF-8 bytes of input text converted by all threads together; ms/doc is wall time per
document (for the tiny lines, per call) in one thread. "hueline ×" is hueline's MB/s divided by
ansi2html's; above 1× means hueline is faster. The log has timestamps, bold levels, coloured words,
underline, italic and inverse runs and background badges; every input is generated from fixed seeds.

The 16-thread row is lower than the 4-thread row. That is the machine, not hueline: it was shared
with other work during the run, the 1-minute load average reached 19.47 on 16 cores, and there were
no idle cores to scale into. The section on measurement below has the details.

## Where is the gain smallest?

Plain text with no escape sequences: ansi2html is already fast there (310 MB/s), and hueline is 6.78×
faster. Among coloured inputs, 256-colour and truecolour output gains least, 9.52×. The biggest
gains are on ordinary coloured logs, where ansi2html's cost grows with every colour change.

## How does hueline compare with rich?

[rich](https://pypi.org/project/rich/) 15.0.0 is in the benchmark too, through `Text.from_ansi` and
`Console.export_html`. rich is a much broader library, for rich text, tables, progress bars, syntax
highlighting and more in the terminal, and its HTML export produces its own format, not ansi2html's.
It is in the table as a reference point for the same input, not as a contest.

| workload | threads | hueline 0.1.0 | rich 15.0.0 | hueline × |
|---|---:|---:|---:|---:|
| coloured log, 1 MB | 1 | 240 MB/s | 1.95 MB/s | 123.19× |
| the same log, `inline=True` | 1 | 265 MB/s | 2.02 MB/s | 130.86× |
| 256-colour and truecolour, 1 MB | 1 | 50.9 MB/s | 1.52 MB/s | 33.50× |
| plain text, no escapes, 1 MB | 1 | 2,099 MB/s | 1.43 MB/s | 1463.69× |
| 1,000 tiny lines, one call each | 1 | 82.6 MB/s | 0.83 MB/s | 99.23× |
| coloured log, 1 MB | 4 | 821 MB/s | 1.78 MB/s | 460.50× |
| coloured log, 1 MB | 16 | 752 MB/s | 1.58 MB/s | 475.88× |

If you already use rich for its console, its HTML export is a natural fit. hueline is for code
already written against ansi2html, which keeps ansi2html's API and output and gets faster.

| library | version measured | API | licence | how it converts |
|---|---|---|---|---|
| hueline | 0.1.0 | ansi2html 1.9 | MIT OR Apache-2.0 | Rust single pass into one buffer, one call per document, GIL released |
| ansi2html | 1.9.5 | ansi2html | LGPL-3.0-or-later | pure Python |
| rich | 15.0.0 | its own (`Text.from_ansi`, `Console.export_html`) | MIT | pure Python; different HTML |

## Why is it faster?

ansi2html is pure Python, and its cost grows with every colour change, so a busy build log spends most
of its time in the interpreter. hueline does the work in Rust:

- **One crossing per call.** `convert()` passes the input string and the converter's options to the
  Rust core in one call.
- **One pass into one buffer.** The core walks the input once: it escapes HTML, maps VT100
  line-drawing characters, reads OSC 8 links and CSI sequences, parses SGR parameters in place, keeps
  the text attributes in a small state, and writes spans and text into a single buffer that a
  cursor-up sequence can trim, as ansi2html's does.
- **Tables built once.** The 1,101-rule style sheet and an inline converter's style table are built
  once, not per call.
- **Shared state kept where callers expect it.** The process-wide truecolour rules that ansi2html
  shares between converters stay in the same Python dict and are passed to the core explicitly.
- **The GIL is released** while the core runs, so a `ThreadPoolExecutor` scales across cores.

The design is written up in [the design notes](https://hueline.avarok.net/docs/design/).

## How do we know the output is identical?

- **ansi2html's own tests.** ansi2html's test suite at tag v1.9.5 (41 tests) runs unmodified against
  hueline in CI, on every change.
- **Recorded behaviours.** 1,209 recorded behaviours of ansi2html and 209 command-line cases are
  replayed byte for byte, from Python and, for the cases the core can run alone, from Rust.
- **Differential tests.** Seeded random input and options are converted by hueline and by ansi2html
  1.9.5 installed side by side and compared, including sessions with several converters that share
  the truecolour state: 100,000 cases, with no difference.
- **Properties and fuzzing.** No panic on arbitrary input, balanced spans where ansi2html balances
  them, and text without escapes equal to its HTML-escaped form; a fuzz target runs over the
  converter.
- **The benchmark itself.** Before anything is timed, hueline's output must equal ansi2html's on every
  benchmark document.
- **Negative controls.** Each check was run against deliberately broken code and shown to fail, then
  passed again once the change was reverted. The record is in
  [the proof chapter](https://hueline.avarok.net/docs/design/04-proof/).

So "identical output" here means no known difference, not a proof that there is none.

hueline ships one abi3 wheel per platform for CPython 3.9 or newer: Linux x86-64 and aarch64
(manylinux and musllinux), macOS arm64 and x86-64, and Windows x64. It is typed (`py.typed`).

## How was it measured?

Everything ran on one machine: an Apple M3 Max (16 cores, 64 GB), Darwin 27.2.0 arm64, with Python
3.13.3. `bench/run.py` measures hueline 0.1.0, ansi2html 1.9.5 and rich 15.0.0. hueline was installed
from a release-build wheel.

Each cell is the median of 5 fresh processes. A process builds one converter per thread, converts
every document once to warm up, then times one pass per thread. Within each repetition the three
libraries run back to back, so they see the same machine conditions. The machine was shared with
other work during the run: the highest 1-minute load average was 19.47 on 16 cores, and every line of
raw data records the load. So the one-thread ratios compare like with like, but absolute numbers
would be higher on an idle machine, and the 16-thread cell (752 MB/s) is below the 4-thread one
(821 MB/s).

The raw data is one JSON line per process in
[`bench/results/2026-12-24-apple-m3-max.jsonl`](https://github.com/Avarok-Cybersecurity/hueline/blob/HEAD/bench/results/2026-12-24-apple-m3-max.jsonl),
and every number in the README's table is generated from it. The method is in
[the benchmark chapter](https://hueline.avarok.net/docs/design/05-bench/).

## What do these numbers not prove?

- **One machine, and a busy one.** Every number comes from one Apple M3 Max under macOS with Python
  3.13.3, under a load of up to 19.47. Linux and Windows wheels are built and tested in CI but were
  not benchmarked.
- **The gain depends on the input.** 6.78× on plain text and 9.52× on 256-colour and truecolour output,
  against 37.0× on a coloured log. Inputs not measured here (very long single lines, LaTeX output,
  `linkify` on link-dense text) may differ.
- **No known difference is not proof of none.** The suite, the recorded behaviours and the
  differential tests found no output difference; that does not prove there are none.
- **Replacing a converter's regex attributes** (`ansi_codes_prog`, `url_matcher`, ...) or editing an
  inline converter's `styles` dict after construction changes ansi2html's behaviour but not hueline's.
- **Unicode digits in escape parameters** come from a fixed Unicode 15.1 table; ansi2html uses the
  running interpreter's.
- **It does not sanitise links.** With the default `escaped=True`, `&`, `<` and `>` are escaped, as in
  ansi2html. Link URLs and the `title` option pass through as ansi2html passes them; treat them as
  untrusted if the input is.

## Who builds hueline?

[hueline](https://hueline.avarok.net) is an open-source project of
[Avarok Cybersecurity](https://avarok.net), written by Thomas Braun. Avarok's main product is
[Citadel Workspace](https://work.avarok.net), a post-quantum, peer-to-peer collaborative workspace
built on the Citadel Protocol. hueline owes its interface and the test suite it is checked against to
ansi2html and its authors.

The source, issues and changelog are on
[GitHub](https://github.com/Avarok-Cybersecurity/hueline). Release notes and benchmark updates are
posted on [X at @tbraun96](https://x.com/tbraun96).
