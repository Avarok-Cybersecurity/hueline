from typing import Callable, Dict, List, Optional, Sequence, Tuple

from .style import Rule

SCHEMES: List[Tuple[str, List[str]]]
VT100_BOX: List[Tuple[str, str]]

class InlineTable:
    def __init__(self, dark_bg: bool, line_wrap: bool, palette: Sequence[str]) -> None: ...
    def fresh(self) -> "InlineTable": ...

class Conversion:
    links: bool
    def body(self, markup: bool, trailing_newline: bool) -> str: ...
    def used_names(self) -> List[str]: ...
    def html(
        self,
        markup: bool,
        trailing_newline: bool,
        output_encoding: str,
        title: str,
        font_size: str,
        dark_bg: bool,
        line_wrap: bool,
        palette: Sequence[str],
        registry: Dict[str, Rule],
    ) -> str: ...
    def latex(self, trailing_newline: bool, title: str, hyperref: bool) -> str: ...

def convert(
    text: str,
    latex: bool,
    escaped: bool,
    linkify: bool,
    int_limit: int,
    table: Optional[InlineTable],
    inline_missing: Optional[str],
    registry: Dict[str, Rule],
    factory: Callable[[str, bool, str], Rule],
    styles: Optional[Dict[str, Rule]],
) -> Conversion: ...
def static_rules(dark_bg: bool, line_wrap: bool, palette: Sequence[str]) -> List[Tuple[str, List[Tuple[str, str]]]]: ...
def headers(dark_bg: bool, line_wrap: bool, palette: Sequence[str], extra: Sequence[str]) -> str: ...
def linkify(line: str, latex: bool) -> str: ...
def osc_link(url: str, text: str, latex: bool) -> str: ...
