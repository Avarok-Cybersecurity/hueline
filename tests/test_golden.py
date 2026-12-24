"""Replays every recorded case of docs/spec/golden.jsonl (library) and cli.jsonl (command line)
against the installed hueline, following the replay rules of docs/spec/test-suite.md."""

import base64
import json
import os
import re
import subprocess
import sys
from pathlib import Path
from typing import Any, Callable, Dict, List

import pytest

import hueline
from hueline import style

SPEC = Path(__file__).resolve().parent.parent / "docs" / "spec"


def _jsonl(name: str) -> List[Dict[str, Any]]:
    # Split on "\n" only: str.splitlines() would also split at U+2028 inside JSON strings.
    text = (SPEC / name).read_text("utf-8")
    return [json.loads(line) for line in text.split("\n") if line]


GOLDEN = _jsonl("golden.jsonl")
CLI = _jsonl("cli.jsonl")

# The recorded runs named the program "ansi2html"; argparse takes the name from argv[0].
RUN_AS_ANSI2HTML = "import sys; sys.argv[0] = 'ansi2html'; from hueline.converter import main; main()"
RECORDED_ON = (3, 13, 3)
# The cases were recorded with CPython's default limit on int() digit strings; an interpreter with
# another limit (or none, as before 3.9.14/3.10.7) parses long SGR parameters differently.
RECORDED_INT_LIMIT = 4300
INT_LIMIT = getattr(sys, "get_int_max_str_digits", lambda: 0)()
LONG_DIGIT_RUN = re.compile(r"\d{%d,}" % (RECORDED_INT_LIMIT + 1))


def outcome(fn: Callable[[], Any]) -> Dict[str, Any]:
    try:
        return {"output": fn()}
    except Exception as e:  # the exception type and message are part of the interface
        return {"error": {"type": type(e).__name__, "message": str(e)}}


def call(conv: hueline.Ansi2HTMLConverter, name: str, text: str, args: Dict[str, Any]) -> Any:
    if name == "convert":
        return conv.convert(text, **args)
    if name == "produce_headers":
        return conv.produce_headers()
    if name == "prepare":
        attrs = dict(conv.prepare(text, **args))
        attrs["styles"] = sorted(attrs["styles"])
        return attrs
    if name == "apply_regex":
        body, used = conv.apply_regex(text)
        return [body, sorted(used)]
    raise AssertionError(name)


def replay(case: Dict[str, Any]) -> Any:
    style.pop_truecolor_styles()
    name = case["call"]
    if name.startswith("style."):
        fn = getattr(style, name[len("style.") :])
        return outcome(lambda: [str(r) for r in fn(**case["args"])] if name == "style.get_styles" else fn(**case["args"]))
    if name != "sequence":
        return outcome(lambda: call(hueline.Ansi2HTMLConverter(**case["options"]), name, case["input"], case["args"]))
    converters: Dict[int, hueline.Ansi2HTMLConverter] = {}
    results = []
    for step in case["args"]["steps"]:
        index = step["converter"]
        if index not in converters:
            converters[index] = hueline.Ansi2HTMLConverter(**step["options"])
        conv = converters[index]
        if step["call"] == "registry_keys":
            results.append({"output": list(style.truecolor_rules)})
        elif step["call"] == "set":
            setattr(conv, step["args"]["name"], step["args"]["value"])
            results.append({"output": None})
        else:
            results.append(outcome(lambda: call(conv, step["call"], step["input"], step["args"])))
    return {"output": results}


@pytest.mark.parametrize("case", GOLDEN, ids=[c["id"] for c in GOLDEN])
def test_golden(case: Dict[str, Any]) -> None:
    if INT_LIMIT != RECORDED_INT_LIMIT and LONG_DIGIT_RUN.search(json.dumps(case, ensure_ascii=False)):
        pytest.skip(f"recorded with an int() digit limit of {RECORDED_INT_LIMIT}; this interpreter's is {INT_LIMIT}")
    want = {"error": case["error"]} if "error" in case else {"output": case["output"]}
    assert replay(case) == want


def _version_dependent(case: Dict[str, Any]) -> bool:
    # argparse's help, usage and error wording changes between CPython releases.
    return "usage:" in case.get("stdout", "") + case.get("stderr", "")


def _from_argparse(case: Dict[str, Any]) -> bool:
    return case["exit_code"] == 2 or bool({"-h", "--help", "-V", "--version"} & set(case["argv"]))


@pytest.mark.parametrize("case", CLI, ids=[c["id"] for c in CLI])
def test_cli(case: Dict[str, Any]) -> None:
    if _version_dependent(case) and sys.version_info[:3] != RECORDED_ON:
        pytest.skip("argparse output was recorded on CPython 3.13.3")
    stdin = base64.b64decode(case["stdin_b64"]) if "stdin_b64" in case else case["stdin"].encode("utf-8")
    env = {k: v for k, v in os.environ.items() if k != "PYTHONIOENCODING"}
    env.update(COLUMNS="80", LC_ALL="C.UTF-8")
    run = subprocess.run(
        [sys.executable, "-c", RUN_AS_ANSI2HTML, *case["argv"]], input=stdin, capture_output=True, env=env, timeout=60
    )
    want = base64.b64decode(case["stdout_b64"]) if "stdout_b64" in case else case["stdout"].encode("utf-8")
    stdout, stderr = run.stdout, run.stderr.decode("utf-8")
    if sys.platform == "win32":
        # Help, version, usage errors and tracebacks go through text-mode streams, which
        # write "\r\n" on Windows; conversions write bytes and are compared untouched.
        stderr = stderr.replace("\r\n", "\n")
        if _from_argparse(case):
            stdout = stdout.replace(b"\r\n", b"\n")
    assert stdout == want
    assert run.returncode == case["exit_code"]
    if case.get("stderr_is_traceback"):
        assert stderr.rstrip("\n").split("\n")[-1] == case["stderr_last_line"]
    else:
        assert stderr == case["stderr"]
