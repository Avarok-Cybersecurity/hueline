"""Seeded random ANSI text and converter options for the differential tests."""

import random
from typing import Any, Dict, List

WORDS = ["a", "hi", "x y", "<b>", "&amp;", "é€😀", "\t", "\r", "\r\n", "\n", "\n", "q", "jklmn", '"q"', "'"]
URLS = ["http://a.b/c?d=e&f", "https://x/(y)", "mailto:a@b", "news:x", "ftp://f/%41%zz", "HTTP://A", "javascript:x"]
DIGITS = ["3", "31", "0", "00", "038", "３１", "٣", "99999999999999999999", "1" * 30]


def _number(rng: random.Random) -> str:
    roll = rng.random()
    if roll < 0.55:
        return str(rng.choice([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 21, 22, 23, 24, 25, 27, 28, 29, 39, 49, 53, 58]
                              + list(range(30, 38)) + list(range(40, 48)) + list(range(90, 98))
                              + list(range(100, 108))))
    if roll < 0.75:
        return rng.choice(["38", "48"])
    if roll < 0.9:
        return str(rng.randrange(0, 300))
    return rng.choice(DIGITS)


def sgr(rng: random.Random) -> str:
    parts: List[str] = []
    for _ in range(rng.randrange(0, 7)):
        n = _number(rng)
        if n in ("38", "48") and rng.random() < 0.8:
            kind = rng.choice(["5", "2"])
            count = 1 if kind == "5" else 3
            n += ";" + kind + "".join(";" + str(rng.randrange(0, 300)) for _ in range(rng.randrange(0, count + 1)))
        parts.append(n)
    seps = [";"] * 12 + [":", ";;", "::", ";:"]
    text = ""
    for i, p in enumerate(parts):
        text += (rng.choice(seps) if i else "") + p
    if rng.random() < 0.05:
        text = rng.choice([";", ":"]) + text
    return "\x1b[" + text + rng.choice("mmmmmmM")


def fragment(rng: random.Random) -> str:
    roll = rng.random()
    if roll < 0.35:
        return sgr(rng)
    if roll < 0.62:
        return rng.choice(WORDS)
    if roll < 0.68:
        return "\x1b[" + rng.choice(["", "1", "2", "1;2", "٣"]) + "A"
    if roll < 0.74:
        return "\x1b[" + rng.choice(["", "2", "31;1"]) + rng.choice("KHJabZ`[{@") + rng.choice(["", "x"])
    if roll < 0.8:
        url = rng.choice(URLS + ["", 'http://x/"<>'])
        text = rng.choice(["t", "a\x07b", "<&>", "q", "\x1b[31mz"])
        end = rng.choice(["\x1b]8;;\x07"] * 4 + ["", "\x1b\\"])
        return "\x1b]8;;" + url + "\x07" + text + end
    if roll < 0.86:
        return rng.choice(["\x1b(0", "\x1b(B", "\x1b(A", "\x1b)0"])
    if roll < 0.93:
        return " " + rng.choice(URLS) + rng.choice([" ", ".", ", ", ")", "\n"])
    return rng.choice(["\x1b", "\x1b[", "\x1b[?25l", "\x1b]0;t\x07", "\x00\x7f\x08", "\x1b[1 q", "\x1b[38;2;-1;0;0m"])


def text(rng: random.Random) -> str:
    return "".join(fragment(rng) for _ in range(rng.randrange(0, 30)))


SCHEMES = ["ansi2html", "dracula", "mint-terminal", "osx", "osx-basic", "osx-solid-colors", "solarized", "xterm"]


def options(rng: random.Random) -> Dict[str, Any]:
    chosen: Dict[str, Any] = {}
    for name in ("latex", "inline", "linkify", "markup_lines"):
        if rng.random() < 0.3:
            chosen[name] = True
    for name in ("dark_bg", "line_wrap", "escaped"):
        if rng.random() < 0.25:
            chosen[name] = False
    if rng.random() < 0.4:
        chosen["scheme"] = rng.choice(SCHEMES)
    if rng.random() < 0.15:
        chosen["title"] = rng.choice(["T", "a<b>&", "T{}"])
    if rng.random() < 0.15:
        chosen["font_size"] = rng.choice(["12px", "large"])
    return chosen
