# 03b — SGR parameters and the attribute state machine

The rules below were inferred from ~1,000 hand probes and then checked by a reference
model in the spec workspace against the real package on 31,000 seeded random inputs
(seeds 1–4 × 4000, 10–15 × 2500, with random options) with zero mismatches.

## 1. Parameter string → list of integers

Let `P` be the parameter characters of an `m`/`M` sequence.

1. If `P` is empty → **full reset** (step 3 with an empty list after a reset).
2. Collapse every run of `;` into one `;` and every run of `:` into one `:`; split on both
   `;` and `:`. If any field is empty → **full reset; the rest of the sequence is ignored**.
   (So leading/trailing separators reset, `;;` and `::` inside are harmless, but `;:`/`:;`
   adjacent reset.)
3. Convert every field with Python `int()` semantics (any Unicode decimal digits, leading
   zeros allowed). If a field has more than 4300 digits (CPython's default
   `int_max_str_digits`) conversion fails → **full reset; rest ignored**.

| Params (after a prior `ESC[1m` bold) | Result for the following text |
|---|---|
| `` (`ESC[m`), `;`, `;31`, `31;`, `::31`, `31::`, `4;;`, `1;:31`, `1:;31`, `38;2;:4:1:1` | reset → unstyled |
| `31;;1`, `1;;;31`, `1::31`, `38;5;;1` (= `38;5;1`) | as if the empty fields were absent |
| `31:1`, `38:5:196`, `38:2:1:2:3`, `4:3` | `:` acts exactly like `;` |
| `0031`, `00000000000000000031`, 4300-digit `0…031` | `31` |
| 4301-digit number anywhere | reset |

## 2. Where the reset point is

A `0` resets everything before it in the same sequence — but zeros that sit inside an
extended-colour group do not count. Scan the integer list left to right with index `i`:

- if `v[i]` is 38 or 48: if `v[i+1]` exists and equals 5, skip 3 elements; otherwise
  (next is 2, anything else, or absent) skip 5 elements;
- else if `v[i] == 0`: remember `i` as the reset point; advance 1;
- else advance 1.

If a reset point `k` was found: reset the state and apply only `v[k+1:]`. Otherwise apply
all of `v` to the current state.

| Params | Classes | Why |
|---|---|---|
| `31;0` | none | reset last |
| `1;0;31` | `ansi31` | |
| `38;0;1` | `ansi1 ansi38` | the 0 is inside the 5-wide group after 38 |
| `38;9;1;1;0` / `38;9;1;1;1;0` | `ansi1 ansi9 ansi38` / none | 0 at offset 4 vs 5 |
| `38;5;1;0` | none | group after `38;5` is only 3 wide |
| `38;5;0` | `ansi38-0` | 0 is the colour index |
| `38;2;1;1;0` | `ansi38-001001000` | |
| `38;5;38;0;3` | `ansi3` | `38;5;38` is a group; the next 0 resets |

## 3. Applying codes (left to right)

| Code | Effect |
|---|---|
| 0 | no effect here (handled in §2) |
| 1, 2 | intensity := 1 or 2 (one slot: last wins) |
| 22 | intensity := none |
| 3 / 23 | italic on / off |
| 4 / 24 | underline on / off |
| 5, 6 | blink := 5 or 6 (one slot) |
| 25 | blink := none |
| 7 / 27 | negative (inverse) on / off |
| 8 / 28 | hidden on / off |
| 9 / 29 | crossed-out on / off |
| 30–37, 90–97 | foreground := that code |
| 39 | foreground := none |
| 40–47, 100–107 | background := that code |
| 49 | background := none |
| 38 / 48 | extended colour, below (foreground for 38, background for 48) |
| anything else (10–21, 26, 50–89 except listed, 98, 99, 108+, huge numbers, …) | ignored |

21 (double underline), 53 (overline) and 58 (underline colour) are ignored: `58;5;1` →
`ansi1 ansi5` because 58 is skipped and 5 and 1 are applied as plain codes.

**Extended colour** at position `i` (`c` = 38 or 48), with `n = v[i+1]`:

- `n == 5`: if `v[i+2]` exists, colour := `"c-" + str(v[i+2])` (any integer, e.g.
  `38-196`, `38-999`, `38-99999999999999999999`, leading zeros dropped) and advance 3;
  otherwise skip only the 38/48 (advance 1 — the 5 is then applied as blink).
- `n == 2`: if `v[i+2..i+4]` all exist, colour := `"c-%03d%03d%03d" % (r, g, b)` (values
  above 999 simply print wider: `38-1000000000`), **register** a truecolour rule
  (`01b-api-style.md`) keyed `"ansi" + colour` with `#%02X%02X%02X`, and advance 5;
  otherwise skip only the 38/48 (advance 1).
- otherwise (next exists but is neither 5 nor 2, or there is no next): colour := `"38"` /
  `"48"` (a bare code with no CSS rule) and advance 1 — the next element is processed
  normally.

| Params | Classes |
|---|---|
| `38;5` / `48;5` | `ansi5` |
| `38;2` / `38;2;1` / `38;2;1;2` | `ansi2` / `ansi1` / `ansi2` |
| `38;2;1;2;3;4` | `ansi4 ansi38-001002003` |
| `38;5;1;2` | `ansi2 ansi38-1` |
| `38;9;1`, `38;6;1` | `ansi1 ansi9 ansi38`, `ansi1 ansi6 ansi38` |
| `38`, `38;0`, `31;38` | `ansi38` |
| `38;5;1;38;5` | `ansi5 ansi38-1` |
| `38;5;38;5;1` | `ansi1 ansi5 ansi38-38` |
| `38;2;300;0;0` | `ansi38-300000000` |

Registration happens when the code is applied, even if a later code in the same sequence
clears the colour (`38;2;1;2;3;39` registers `ansi38-001002003`), and not at all for codes
discarded by an earlier-found reset point (`38;2;7;7;7;0` registers nothing).
Golden: `seq-registry-reset-in-same-seq`.

## 4. State → class list

After every SGR sequence, compute the class list in this fixed order:

1. intensity: `ansi1` or `ansi2`
2. `ansi3` (italic)
3. blink: `ansi5` or `ansi6`
4. `ansi4` (underline)
5. `ansi9` (crossed out)
6. `ansi8` (hidden)
7. foreground slot, 8. background slot:
   - not inverse: `ansi<fg>` if set; `ansi<bg>` if set (`ansi31`, `ansi38-196`,
     `ansi48-001002003`, `ansi38`)
   - inverse: `inv<fg>` if fg set else `inv_background`; then `inv<bg>` if bg set else
     `inv_foreground`

| Params | Classes |
|---|---|
| `4;1;31;42` (any order) | `ansi1 ansi4 ansi31 ansi42` |
| `9;8;7;6;5;4;3;2` | `ansi2 ansi3 ansi5 ansi4 ansi9 ansi8 inv_background inv_foreground` |
| `7` | `inv_background inv_foreground` |
| `7;31` / `7;42` / `7;31;42` | `inv31 inv_foreground` / `inv_background inv42` / `inv31 inv42` |
| `7;38;5;1` | `inv38-1 inv_foreground` |
| `7;8;1;31;44` | `ansi1 ansi8 inv31 inv44` |

The class list feeds the span emitter (`04-html.md`). Inverse-mode classes for truecolour
(`inv38-…`) and for indexes ≥ 256 have no CSS rule anywhere; that is observed behaviour.
