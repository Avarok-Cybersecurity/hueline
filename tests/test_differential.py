"""Differential tests: hueline against ansi2html 1.9.5, used as a black-box oracle.

The oracle must be installed in the test environment (``pip install ansi2html==1.9.5``);
without it these tests are skipped. Inputs and options are seeded and random; outputs,
exceptions and the truecolour registry are compared exactly.
"""

import os
import random
from typing import Any, Callable, Dict, List

import pytest

import ansigen
import hueline
import hueline.style

oracle = pytest.importorskip("ansi2html")
if oracle.Ansi2HTMLConverter is hueline.Ansi2HTMLConverter or oracle.__version__ != "1.9.5":
    pytest.skip("ansi2html 1.9.5 itself is required as the oracle", allow_module_level=True)
import ansi2html.style  # noqa: E402

CHUNKS = 8
# 8,000 seeds keep CI quick; HUELINE_DIFF_CASES=100000 searches deeper.
CASES_PER_CHUNK = int(os.environ.get("HUELINE_DIFF_CASES", "8000")) // CHUNKS
# The first seed; 0 replays the CI corpus, another value (HUELINE_DIFF_SEED) searches afresh.
FIRST_SEED = int(os.environ.get("HUELINE_DIFF_SEED", "0"))
LIBS = {"oracle": (oracle, ansi2html.style), "hueline": (hueline, hueline.style)}


def attempt(fn: Callable[[], Any]) -> Any:
    try:
        return fn()
    except Exception as e:  # the exception type and message are part of the interface
        return f"!!{type(e).__name__}: {e}"


def one_case(lib: str, text: str, chosen: Dict[str, Any], full: bool, etn: bool) -> List[Any]:
    module, style = LIBS[lib]
    style.pop_truecolor_styles()
    conv = attempt(lambda: module.Ansi2HTMLConverter(**chosen))
    if isinstance(conv, str):
        return [conv]
    out = [attempt(lambda: conv.convert(text, full=full, ensure_trailing_newline=etn))]
    out.append(attempt(lambda: (lambda a: (a["body"], sorted(a["styles"])))(conv.prepare(text, etn))))
    out.append(list(style.truecolor_rules))
    out.append(attempt(conv.produce_headers))
    out.append(conv.hyperref)
    return out


@pytest.mark.parametrize("chunk", range(CHUNKS))
def test_random_inputs_match(chunk: int) -> None:
    start = FIRST_SEED + chunk * CASES_PER_CHUNK
    for seed in range(start, start + CASES_PER_CHUNK):
        rng = random.Random(seed)
        text, chosen = ansigen.text(rng), ansigen.options(rng)
        full, etn = rng.random() < 0.3, rng.random() < 0.3
        want = one_case("oracle", text, chosen, full, etn)
        got = one_case("hueline", text, chosen, full, etn)
        assert got == want, f"seed={seed} text={text!r} options={chosen!r} full={full} etn={etn}"


def session(lib: str, rng: random.Random) -> List[Any]:
    """Several converters taking turns: the shared registry, inline drains, sticky hyperref."""
    module, style = LIBS[lib]
    style.pop_truecolor_styles()
    convs = [module.Ansi2HTMLConverter(**ansigen.options(rng)) for _ in range(3)]
    out: List[Any] = []
    for _ in range(12):
        conv = rng.choice(convs)
        text, full = ansigen.text(rng), rng.random() < 0.4
        out.append(attempt(lambda: conv.convert(text, full=full)))
        if rng.random() < 0.2:
            out.append(attempt(conv.produce_headers))
        out.append(list(style.truecolor_rules))
        out.append(conv.hyperref)
    return out


def test_sessions_match() -> None:
    for seed in range(FIRST_SEED, FIRST_SEED + 300):
        # Both libraries draw the same choices: each gets its own generator from the seed.
        want = session("oracle", random.Random(seed))
        got = session("hueline", random.Random(seed))
        assert got == want, f"session seed={seed}"


def test_helpers_match() -> None:
    rng = random.Random(7)
    for _ in range(2000):
        line = ansigen.text(rng)
        for latex in (False, True):
            a, b = oracle.Ansi2HTMLConverter(latex=latex), hueline.Ansi2HTMLConverter(latex=latex)
            assert hueline.converter.map_vt100_box_code(line[:1] or "q") == oracle.converter.map_vt100_box_code(line[:1] or "q")
            assert b.do_linkify(line) == a.do_linkify(line), repr(line)
            link_a = oracle.converter.OSC_Link(line, line[::-1])
            link_b = hueline.converter.OSC_Link(line, line[::-1])
            assert b.handle_osc_links(link_b) == a.handle_osc_links(link_a), repr(line)
