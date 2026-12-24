"""The converter: ANSI escape sequences to HTML or LaTeX (ansi2html 1.9.5's ``converter``)."""

import argparse  # noqa: F401
import io  # noqa: F401
import re
import sys
from collections import OrderedDict  # noqa: F401
from importlib.metadata import version  # noqa: F401
from typing import Any, Dict, Iterator, List, Optional, Set, Tuple, Union  # noqa: F401

from . import _hueline, style
from ._cli import main
from ._types import Attributes, CursorMoveUp, OSC_Link
from .style import SCHEME, Rule, add_truecolor_style_rule, get_styles, pop_truecolor_styles  # noqa: F401

__all__ = ["Ansi2HTMLConverter", "Attributes", "CursorMoveUp", "OSC_Link", "main"]

ANSI_FULL_RESET = 0
ANSI_INTENSITY_INCREASED = 1
ANSI_INTENSITY_REDUCED = 2
ANSI_STYLE_ITALIC = 3
ANSI_UNDERLINE_ON = 4
ANSI_BLINK_SLOW = 5
ANSI_BLINK_FAST = 6
ANSI_NEGATIVE_ON = 7
ANSI_VISIBILITY_OFF = 8
ANSI_CROSSED_OUT_ON = 9
ANSI_INTENSITY_NORMAL = 22
ANSI_STYLE_NORMAL = 23
ANSI_UNDERLINE_OFF = 24
ANSI_BLINK_OFF = 25
ANSI_NEGATIVE_OFF = 27
ANSI_VISIBILITY_ON = 28
ANSI_CROSSED_OUT_OFF = 29
ANSI_FOREGROUND_CUSTOM_MIN = 30
ANSI_FOREGROUND_CUSTOM_MAX = 37
ANSI_FOREGROUND = 38
ANSI_FOREGROUND_DEFAULT = 39
ANSI_BACKGROUND_CUSTOM_MIN = 40
ANSI_BACKGROUND_CUSTOM_MAX = 47
ANSI_BACKGROUND = 48
ANSI_BACKGROUND_DEFAULT = 49
ANSI_FOREGROUND_HIGH_INTENSITY_MIN = 90
ANSI_FOREGROUND_HIGH_INTENSITY_MAX = 97
ANSI_BACKGROUND_HIGH_INTENSITY_MIN = 100
ANSI_BACKGROUND_HIGH_INTENSITY_MAX = 107
ANSI_256_COLOR_ID = 5
ANSI_TRUECOLOR_ID = 2

VT100_BOX_CODES = {hex(ord(src)): box for src, box in _hueline.VT100_BOX}

# The public patterns of ansi2html's instances; matching itself is done by the Rust core.
_VT100_BOX_CODES_PROG = re.compile("\033\\(([B0])")
_ANSI_CODES_PROG = re.compile("\033\\[([\\d;:]*)([a-zA-z])")
_URL_MATCHER = re.compile(
    r"(((((https?|ftps?|gopher|telnet|nntp)://)|(mailto:|news:))(%[0-9A-Fa-f]{2}|[-()_.!~*\';/?#:@&=+$,A-Za-z0-9])+)([).!\';/?:,][\s])?)"
)
_OSC_LINK_RE = re.compile("\033\\]8;;(.*?)\007(.*?)\033\\]8;;\007")

_int_limit = getattr(sys, "get_int_max_str_digits", lambda: 0)


def map_vt100_box_code(char: str) -> str:
    char_hex = hex(ord(char))
    return VT100_BOX_CODES.get(char_hex, char)


class Ansi2HTMLConverter:
    """Convert Ansi color codes to CSS+HTML

    Example:

    >>> conv = Ansi2HTMLConverter()
    >>> ansi = " ".join(sys.stdin.readlines())
    >>> html = conv.convert(ansi)
    """

    def __init__(
        self,
        latex: bool = False,
        inline: bool = False,
        dark_bg: bool = True,
        line_wrap: bool = True,
        font_size: str = "normal",
        linkify: bool = False,
        escaped: bool = True,
        markup_lines: bool = False,
        output_encoding: str = "utf-8",
        scheme: str = "ansi2html",
        title: str = "",
    ) -> None:
        self.latex = latex
        self.inline = inline
        self.dark_bg = dark_bg
        self.line_wrap = line_wrap
        self.font_size = font_size
        self.linkify = linkify
        self.escaped = escaped
        self.markup_lines = markup_lines
        self.output_encoding = output_encoding
        self.scheme = scheme
        self.title = title
        self.hyperref = False
        self.vt100_box_codes_prog = _VT100_BOX_CODES_PROG
        self.ansi_codes_prog = _ANSI_CODES_PROG
        self.url_matcher = _URL_MATCHER
        self.osc_link_re = _OSC_LINK_RE
        self._table: Optional[_hueline.InlineTable] = None
        if self.inline:
            rules, table = _inline_table(style._dark(dark_bg), bool(line_wrap), style._palette(scheme))
            self.styles = dict(rules)
            self._table = table.fresh()

    def _run(self, ansi: str) -> Tuple[_hueline.Conversion, bool]:
        latex = bool(self.latex)
        if not isinstance(ansi, str):
            _reject(ansi, bool(self.escaped) and not latex)
        table = self._table if self.inline else None
        missing = type(self).__name__ if self.inline and table is None else None
        styles = self.__dict__.get("styles") if table is not None else None
        conv = _hueline.convert(
            ansi, latex, bool(self.escaped), bool(self.linkify), _int_limit(), table, missing,
            style.truecolor_rules, style._truecolor_rule, styles,
        )
        if latex and conv.links:
            self.hyperref = True
        return conv, latex

    def apply_regex(self, ansi: str) -> Tuple[str, Set[str]]:
        conv, latex = self._run(ansi)
        used = set(conv.used_names())
        return conv.body(bool(self.markup_lines) and not latex, False), used

    def prepare(self, ansi: str = "", ensure_trailing_newline: bool = False) -> Attributes:
        """Load the contents of 'ansi' into this object"""
        conv, latex = self._run(ansi)
        used = set(conv.used_names())
        body = conv.body(bool(self.markup_lines) and not latex, bool(ensure_trailing_newline))
        self._attrs: Attributes = {
            "dark_bg": self.dark_bg,
            "line_wrap": self.line_wrap,
            "font_size": self.font_size,
            "body": body,
            "styles": used,
        }
        return self._attrs

    def convert(self, ansi: str, full: bool = True, ensure_trailing_newline: bool = False) -> str:
        r"""
        :param ansi: ANSI sequence to convert.
        :param full: Whether to include the full HTML document or only the body.
        :param ensure_trailing_newline: Ensures that ``\n`` character is present at the end of the output.
        """
        conv, latex = self._run(ansi)
        markup = bool(self.markup_lines) and not latex
        etn = bool(ensure_trailing_newline)
        if not full:
            return conv.body(markup, etn)
        palette = style._palette(self.scheme)
        dark = style._dark(self.dark_bg)
        if latex:
            return conv.latex(etn, str(self.title), bool(self.hyperref))
        return conv.html(
            markup, etn, str(self.output_encoding), str(self.title), str(self.font_size),
            dark, bool(self.line_wrap), palette, style.truecolor_rules,
        )

    def produce_headers(self) -> str:
        palette = style._palette(self.scheme)
        extra = [str(rule) for rule in style.truecolor_rules.values()]
        return _hueline.headers(style._dark(self.dark_bg), bool(self.line_wrap), palette, extra)

    def do_linkify(self, line: str) -> str:
        return _hueline.linkify(line, bool(self.latex))

    def handle_osc_links(self, part: OSC_Link) -> str:
        if self.latex:
            self.hyperref = True
            return _hueline.osc_link(part.url, part.text, True)
        return _hueline.osc_link(part.url, part.text, False)


_INLINE: Dict[Tuple[bool, bool, Tuple[str, ...]], Tuple[Dict[str, Rule], _hueline.InlineTable]] = {}


def _inline_table(dark_bg: bool, line_wrap: bool, palette: List[str]) -> Tuple[Dict[str, Rule], _hueline.InlineTable]:
    # The 1,101 rules and the core's table depend only on these three values; each inline
    # converter gets a copy of the dict and a table sharing the static part.
    key = (dark_bg, line_wrap, tuple(palette))
    if key not in _INLINE:
        rules = {rule.klass[1:]: rule for rule in style._rules(dark_bg, line_wrap, palette)}
        _INLINE[key] = (rules, _hueline.InlineTable(dark_bg, line_wrap, palette))
    return _INLINE[key]


def _reject(ansi: Any, escaping: bool) -> None:
    # Fail on a non-str exactly where ansi2html does: its first str operation on the input.
    if escaping:
        ansi.replace("&", "&amp;")
    _VT100_BOX_CODES_PROG.split(ansi)
    raise TypeError("expected str, got {}".format(type(ansi).__name__))
