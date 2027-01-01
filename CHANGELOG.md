# Changelog

All notable changes to hueline are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Documentation

- Every shown install line pins the exact version, and [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md) counts the
  dependencies on all levels beside those of ansi2html. CI checks the pins.

## [0.1.0] - 2026-12-25

### Added

- The ansi2html 1.9.5 interface: `Ansi2HTMLConverter` with all eleven options and `convert()`,
  `prepare()`, `apply_regex()`, `produce_headers()`, `do_linkify()` and `handle_osc_links()`;
  the `converter`, `style` and `util` modules with their constants, helpers and the process-wide
  truecolour registry; and the `hueline` command with ansi2html's flags.
- A Rust core: one pass over the input into one buffer, HTML and LaTeX output, the 1,101-rule
  style sheet built once; the GIL is released during conversion.
- Proof: ansi2html's own test suite (41 tests) run in CI, 1,209 recorded behaviours, 209
  command-line cases, differential tests against ansi2html, property tests and a fuzz target.
- Benchmarks against ansi2html 1.9.5 and rich 15.0.0.

[Unreleased]: https://github.com/Avarok-Cybersecurity/hueline/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Avarok-Cybersecurity/hueline/releases/tag/v0.1.0
