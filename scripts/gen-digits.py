"""Regenerate crates/hueline-core/data/decimal.ranges: the Unicode decimal digits (category Nd)
that Python's regex ``\\d`` and ``int()`` accept, as inclusive hex ranges, one per line."""

import sys
import unicodedata
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "crates" / "hueline-core" / "data" / "decimal.ranges"


def ranges() -> list:
    found = [c for c in range(sys.maxunicode + 1) if unicodedata.category(chr(c)) == "Nd"]
    out = []
    start = prev = found[0]
    for c in found[1:]:
        if c != prev + 1:
            out.append((start, prev))
            start = c
        prev = c
    out.append((start, prev))
    return out


if __name__ == "__main__":
    text = "".join(f"{a:x} {b:x}\n" for a, b in ranges())
    if "--check" in sys.argv:
        if OUT.read_text() != text:
            sys.exit(f"{OUT} is stale (Unicode {unicodedata.unidata_version}); rerun without --check")
    else:
        OUT.write_text(text)
