# hueline design

hueline converts text with ANSI escape sequences into HTML or LaTeX, with the interface and the
output of the Python package ansi2html 1.9.5, from a Rust core. These notes describe how it is
built and how its claims are proven. The chapters:

| Chapter | What it covers |
|---|---|
| [01 Interface](design/01-interface.md) | the exact interface matched, where it is specified, what differs |
| [02 Architecture](design/02-architecture.md) | the pure Rust core, the PyO3 binding, the Python package, state ownership |
| [03 Speed](design/03-speed.md) | why it is faster: the mechanism and where the time went before |
| [04 Proof](design/04-proof.md) | the upstream suite, recorded behaviours, differential and property tests, fuzzing, negative controls |
| [05 Benchmarks](design/05-bench.md) | workloads, method, machine and the raw data |

The behaviour being matched is written down in [`docs/spec/`](spec/), a black-box specification
produced before any implementation existed (see [NOTICE](../NOTICE)). Item-by-item compatibility
is in [COMPAT.md](COMPAT.md).

## Rules the code follows

- The core (`crates/hueline-core`) performs no I/O, holds no mutable global state and has no implicit
  defaults: every option is an explicit field; the Python layer supplies ansi2html's documented
  defaults.
- `#![forbid(unsafe_code)]` in both crates; every tracked source file is at most 250 lines
  (`scripts/guards.sh`, run in CI).
- One source for each fact: the palettes and the static style sheet are generated from one
  table each; the benchmark charts and tables are generated from the committed JSON Lines.
- Every check was shown to fail once against deliberately broken code before it was trusted.

## Fuzzing

`fuzz/` holds one cargo-fuzz target. It runs for two minutes on every change and for half an hour every week, with
overflow checks on, from the seeds and what earlier runs collected.

- `convert`: any text with any options: the output is UTF-8, text without escapes gives the same HTML as its escaped form, and a second run gives the same bytes.

Without a target: the command line, several conversions in a row with one converter, and the Python layer.
