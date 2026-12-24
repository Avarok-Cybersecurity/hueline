# Performance: claims and black-box measurements

## Claims in upstream material

None. The README, docs (`docs/index.md`, `docs/api.md`), changelog, man page and release
notes for 1.9.x make no speed or memory claims.

## Measurements of ansi2html 1.9.5

- Machine: Apple M3 Max, macOS, arm64; CPython 3.13.3; single thread; ansi2html 1.9.5
  from PyPI (pure Python).
- Method: `time.perf_counter()` around one call (or one loop), **median of 5 runs**, the
  truecolour registry cleared before each run. Min/max given for spread.
- `uptime` load averages: before `12.22 16.43 18.91`, after `11.64 16.24 18.83`. The machine
  was shared with other work; absolute numbers are indicative, ratios are more reliable.

### Inputs (generators in the spec workspace, seeded; reproducible)

- **Coloured log, 1 MB** (`random.Random(42)`, 1,000,067 chars): lines
  `ESC[2m<timestamp>ESC[0m ESC[1;<31|32|33|36>m<LEVEL>ESC[0m <4–12 words>\n`, words drawn
  from a small list that includes `<tag>` and `&amp` (so escaping is exercised).
- **256-colour heavy, 1 MB** (`random.Random(7)`, 1,000,010 chars): repeated
  `ESC[38;5;<0-255>;48;5;<0-255>m` + 1–6 letters, newline with probability 0.05.
- **Plain text, 1 MB** (`random.Random(3)`, 1,000,039 chars): 10 random words per line, no
  escapes.
- **Tiny strings**: 1,000 strings of 100 chars, each `ESC[3Nmword ESC[0m` repeated and cut
  at 100 (`random.Random(99)`).

### Results (ms)

| Case | Median | Min | Max |
|---|---|---|---|
| log 1 MB, full, classes | 105.4 | 104.0 | 110.1 |
| log 1 MB, fragment, classes | 102.7 | 101.2 | 103.9 |
| log 1 MB, fragment, inline | 110.5 | 108.8 | 111.9 |
| log 1 MB, full, inline | 111.4 | 111.1 | 112.5 |
| log 1 MB, fragment, LaTeX | 100.2 | 99.3 | 101.7 |
| log 1 MB, fragment, linkify | 175.5 | 173.9 | 177.0 |
| 256-colour 1 MB, fragment | 215.2 | 214.0 | 215.7 |
| 256-colour 1 MB, full | 215.2 | 215.0 | 220.1 |
| plain 1 MB, fragment | 1.7 | 1.7 | 1.8 |
| plain 1 MB, full | 3.1 | 2.9 | 3.3 |
| 1,000 × 100 B, fragment, one converter | 33.1 | 33.0 | 33.9 |
| 1,000 × 100 B, fragment, new converter each | 35.0 | 34.6 | 35.7 |
| `produce_headers()` × 1 | 1.4 | 1.3 | 1.5 |
| `produce_headers()` × 100 | 138.2 | 137.1 | 141.0 |
| `Ansi2HTMLConverter(inline=True)` construction × 100 | 161.8 | 156.1 | 172.5 |

### Observations

- Throughput on escape-dense input is about 10 MB/s (log) and 5 MB/s (256-colour); cost
  scales with the number of escape sequences, not with bytes. Plain text is almost free
  (about 600 MB/s), so a fast path for runs without `ESC` matters less than per-sequence
  cost.
- Full vs fragment costs the same apart from the style block (about 1–2 ms).
- `produce_headers()` costs about 1.4 ms per call (it rebuilds 1101 rules every time);
  constructing an inline converter costs about 1.6 ms (it builds the same table).
- Per-call overhead for small strings is about 33 µs.
- No memory measurements were taken.

These are the baselines a "much faster" claim for hueline must be measured against, with the
same generators and the same median-of-5 method.
