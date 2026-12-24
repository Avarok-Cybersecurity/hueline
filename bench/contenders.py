"""The packages compared. Each contender builds one converter per thread from the workload's
options and converts one document per call, the way callers use these libraries."""

import io
from dataclasses import dataclass
from importlib.metadata import version
from typing import Any, Callable, Dict

Convert = Callable[[str], str]


@dataclass(frozen=True)
class Contender:
    id: str
    version: str
    make: Callable[[Dict[str, Any], bool], Convert]


def _ansi2html_like(module: str) -> Callable[[Dict[str, Any], bool], Convert]:
    def make(options: Dict[str, Any], full: bool) -> Convert:
        mod = __import__(module)
        converter = mod.Ansi2HTMLConverter(**options)
        return lambda doc: converter.convert(doc, full=full)
    return make


def _rich(options: Dict[str, Any], full: bool) -> Convert:
    from rich.console import Console
    from rich.text import Text

    def convert(doc: str) -> str:
        console = Console(record=True, file=io.StringIO(), width=10_000, color_system="truecolor")
        console.print(Text.from_ansi(doc), end="")
        return console.export_html(inline_styles=bool(options.get("inline")), code_format="{code}" if not full else None)
    return convert


def load(name: str) -> Contender:
    if name == "hueline":
        return Contender("hueline", version("hueline"), _ansi2html_like("hueline"))
    if name == "ansi2html":
        return Contender("ansi2html", version("ansi2html"), _ansi2html_like("ansi2html"))
    if name == "rich":
        return Contender("rich", version("rich"), _rich)
    raise SystemExit(f"unknown contender {name}")
