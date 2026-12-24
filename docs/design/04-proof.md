# 04 Proof

hueline's claim is "the same output as ansi2html 1.9.5". Five independent checks support it, and
each was shown to fail against deliberately broken code before it was trusted.

| Check | What it runs | Where |
|---|---|---|
| ansi2html's own suite | its 41 tests at tag v1.9.5 (commit `5816c4b`), fetched when the job runs and never committed, against hueline through a test-only shim under `compat/` | `compat/run-upstream-suite.sh`, `.github/workflows/upstream-suite.yml` |
| Recorded behaviours | 1,209 API cases and 209 command-line cases from `docs/spec/` replayed byte for byte, from Python and (for the 1,147 cases the core can run alone) from Rust | `tests/test_golden.py`, `crates/hueline-core/tests/` |
| Differential testing | seeded random input and options compared with ansi2html 1.9.5 installed side by side, including multi-converter sessions that exercise the shared truecolour state | `tests/test_differential.py` |
| Properties | no panic on arbitrary input; balanced spans where ansi2html balances them; text without escapes equals its HTML-escaped form | `crates/hueline-core/tests/props.rs` |
| Fuzzing | a `cargo-fuzz` target over the converter | `fuzz/fuzz_targets/convert.rs` |

## Negative controls

Each check went red when the code was broken on purpose, and green again after the change was
reverted (confirmed with an empty `git diff`): a wrong CSS property name in the style sheet
(71 Rust and 74 Python golden failures, 3 upstream failures), an escape left out (the
passthrough property), the last span left open (the balance property), an unchecked colour index
(the no-panic property, after its generator was strengthened to emit realistic SGR runs), a
missed carriage-return translation in the CLI (12 CLI cases), SGR 21 handled as underline-off
(the differential test and 9 golden cases), a file over 250 lines, an `unsafe` mention and a
local path (`scripts/guards.sh`), and formatting, lint and dependency-licence breaks (rustfmt,
clippy, cargo-deny).

## How the specification was produced

`docs/spec/` was written by a separate author from ansi2html's documentation, Python's
documentation, the ECMA-48 and xterm references and black-box runs of the installed package,
without reading its source or its tests. It was committed before any implementation. The
implementation was written from that specification and the standards alone; ansi2html was used
only as a black-box oracle in tests and benchmarks. See [NOTICE](../../NOTICE).
