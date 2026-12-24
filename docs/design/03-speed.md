# 03 Speed

## What the measurements show about ansi2html

ansi2html is pure Python. Its public interface exposes compiled regular expressions for escape
sequences, links and line drawing, and marker classes (`OSC_Link`, `CursorMoveUp`) for the pieces
a conversion is built from. Black-box timings (docs/spec/performance-claims.md) show its cost
growing with the number of escape sequences rather than with the bytes: 1 MB of plain text takes
about 1.7 ms, while 1 MB of coloured log takes about 103 ms and 1 MB of 256-colour output about
215 ms. The time goes into per-sequence work in the interpreter, which a compiled single pass
removes.

## What hueline does instead

- **One pass, one buffer.** The Rust core walks the input once and appends output bytes to one
  growing buffer. Text runs are copied (and escaped) directly; spans are written from a small
  attribute state, with no intermediate list of pieces.
- **No per-sequence objects.** SGR parameters are parsed in place into integers (big integers
  only when a parameter is longer than a machine word allows); the attribute state is a plain
  struct, and the classes in use are a bitset.
- **Fixed tables, built once.** The 1,101-rule style sheet, the palettes and an inline
  converter's style table are built once (the sheet per process, the inline table per converter)
  instead of on every call.
- **One crossing per call.** Python calls into Rust once per `convert()`, with the input string
  and the options, and receives one string; the GIL is released meanwhile, so threads convert in
  parallel.

The prediction made before the benchmark (docs/spec/performance-claims.md measured ansi2html at
about 103 ms for a 1 MB coloured log; a Rust ANSI-to-HTML converter takes about 10 ms on similar
input) was 10-20x on one thread. The measured results are in the README's benchmark table and in
[05 Benchmarks](05-bench.md).

## What is not faster

Python-side work that ansi2html's interface requires stays in Python: argument checking, the
`Rule` objects returned by `get_styles()`, and copying the process-wide truecolour rules in and
out of each call when they exist. For tiny inputs the fixed cost of a Python method call is a
larger share of the total, so the speed-up on 100-byte strings is smaller than on large ones.
