"""The small public types of ``hueline.converter``."""

from typing import Set, TypedDict


class Attributes(TypedDict):
    dark_bg: bool
    line_wrap: bool
    font_size: str
    body: str
    styles: Set[str]


class OSC_Link:
    def __init__(self, url: str, text: str) -> None:
        self.url = url
        self.text = text


class CursorMoveUp:
    pass


for _cls in (Attributes, OSC_Link, CursorMoveUp):
    _cls.__module__ = __name__.rsplit(".", 1)[0] + ".converter"
