"""Benchmark workloads, generated deterministically (fixed seeds, no network).

Each workload is a list of documents plus the converter options and the convert() arguments
used for it. The generators write terminal output of the kinds people convert: a coloured
build/test log, the same log converted with inline styles, 256-colour and truecolour output,
plain text with no escapes, and many short coloured lines converted one call at a time.
"""

import random
from dataclasses import dataclass, field
from typing import Any, Callable, Dict, List

MB = 1_000_000
ESC = "\x1b["
WORDS = ("compiling", "running", "test", "ok", "warning", "error", "module", "passed", "failed",
         "src/lib.rs", "assert", "expected", "found", "network", "cache", "fetch", "build", "done")


@dataclass(frozen=True)
class Workload:
    name: str
    docs: List[str]
    options: Dict[str, Any] = field(default_factory=dict)
    full: bool = True


def _words(rng: random.Random, n: int) -> str:
    return " ".join(rng.choice(WORDS) for _ in range(n))


def _log_line(rng: random.Random) -> str:
    level = rng.choice(((32, "INFO"), (33, "WARN"), (31, "ERROR"), (36, "DEBUG"), (35, "TRACE")))
    parts = [f"{ESC}2m{rng.randrange(10**6):06d}{ESC}0m ", f"{ESC}1;{level[0]}m{level[1]:<5}{ESC}0m "]
    for _ in range(rng.randrange(1, 4)):
        colour = rng.choice((31, 32, 33, 34, 35, 36, 37, 90, 91, 92, 93, 94))
        style = rng.choice(("", "1;", "4;", "3;", "7;"))
        parts.append(f"{_words(rng, rng.randrange(2, 6))} {ESC}{style}{colour}m{_words(rng, rng.randrange(1, 4))}{ESC}0m ")
    if rng.random() < 0.1:
        parts.append(f"{ESC}42;30m PASS {ESC}49;39m")
    return "".join(parts).rstrip() + "\n"


def _deep_line(rng: random.Random) -> str:
    parts = []
    for _ in range(rng.randrange(3, 8)):
        if rng.random() < 0.5:
            sgr = f"38;5;{rng.randrange(256)}"
        else:
            sgr = f"38;2;{rng.randrange(256)};{rng.randrange(256)};{rng.randrange(256)}"
        if rng.random() < 0.3:
            sgr += f";48;5;{rng.randrange(256)}"
        parts.append(f"{ESC}{sgr}m{_words(rng, rng.randrange(1, 4))}")
    return " ".join(parts) + f"{ESC}0m\n"


def _plain_line(rng: random.Random) -> str:
    return _words(rng, rng.randrange(4, 14)) + "\n"


def _fill(line: Callable[[random.Random], str], seed: int, size: int) -> str:
    rng, out, n = random.Random(seed), [], 0
    while n < size:
        s = line(rng)
        out.append(s)
        n += len(s.encode("utf-8"))
    return "".join(out)


def _tiny(seed: int, count: int) -> List[str]:
    rng = random.Random(seed)
    return [_log_line(rng)[:100] for _ in range(count)]


BUILDERS: Dict[str, Callable[[], Workload]] = {
    "log": lambda: Workload("log", [_fill(_log_line, 1, MB)]),
    "log-inline": lambda: Workload("log-inline", [_fill(_log_line, 1, MB)], {"inline": True}),
    "256-colour": lambda: Workload("256-colour", [_fill(_deep_line, 2, MB)]),
    "plain": lambda: Workload("plain", [_fill(_plain_line, 3, MB)]),
    "tiny-lines": lambda: Workload("tiny-lines", _tiny(4, 1000), {}, False),
}
NAMES = tuple(BUILDERS)


def load(name: str) -> Workload:
    return BUILDERS[name]()
