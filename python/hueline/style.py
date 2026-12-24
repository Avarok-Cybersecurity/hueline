"""Colour schemes, CSS rules, the static style sheet and the process-global truecolour registry."""

from typing import Any, Dict, List, Tuple

from . import _hueline

#: Palette name → sixteen colour strings (normal 0-7, bright 8-15).
SCHEME: Dict[str, Tuple[str, ...]] = {name: tuple(colors) for name, colors in _hueline.SCHEMES}


class Rule:
    """A CSS rule: ``str(Rule('.x', color='red'))`` is ``'.x { color: red; }'``."""

    def __init__(self, klass: str, **kw: str) -> None:
        self.klass = klass
        items = [(name.replace("_", "-"), value) for name, value in sorted(kw.items())]
        self.kw = "; ".join(f"{name}: {value}" for name, value in items)
        self.kwl = [(name, value[1:]) for name, value in items]

    def __str__(self) -> str:
        return "%s { %s; }" % (self.klass, self.kw)


def _palette(scheme: str) -> List[str]:
    if scheme not in SCHEME:
        raise ValueError("Unsupported color scheme {!r}".format(scheme))
    return list(SCHEME[scheme])


def _dark(dark_bg: Any) -> bool:
    # ansi2html indexes a pair with dark_bg: None raises TypeError, 2 raises IndexError.
    return (False, True)[dark_bg]


def _rules(dark_bg: bool, line_wrap: bool, palette: List[str]) -> List[Rule]:
    rules = _hueline.static_rules(dark_bg, line_wrap, palette)
    return [Rule(klass, **{prop.replace("-", "_"): value for prop, value in decls}) for klass, decls in rules]


def get_styles(dark_bg: bool = True, line_wrap: bool = True, scheme: str = "ansi2html") -> List[Rule]:
    palette = _palette(scheme)
    return _rules(_dark(dark_bg), bool(line_wrap), palette)


def intensify(color: str, dark_bg: bool, amount: int = 64) -> str:
    if not dark_bg:
        amount = -amount
    channels = [min(255, max(0, int(color[i : i + 2], 16) + amount)) for i in (1, 3, 5)]
    return "#%02x%02x%02x" % tuple(channels)


def color_component(x: int) -> int:
    """Implements the 6x6x6 color cube values of 8bit mode described at
    https://en.wikipedia.org/wiki/ANSI_escape_code#8-bit"""
    if x == 0:
        return 0
    return 0x37 + (0x28 * x)


def color(r: int, g: int, b: int) -> str:
    return "#%02x%02x%02x" % (color_component(r), color_component(g), color_component(b))


def level(grey: int) -> str:
    """Implements 24 grey values of 8bit mode described at
    https://en.wikipedia.org/wiki/ANSI_escape_code#8-bit"""
    v = 8 + 10 * grey
    return "#%02x%02x%02x" % (v, v, v)


def index(r: int, g: int, b: int) -> str:
    """Implements the 6x6x6 color cube location of 8bit mode described at
    https://en.wikipedia.org/wiki/ANSI_escape_code#8-bit"""
    return str(16 + (r * 36) + (g * 6) + b)


def index2(grey: int) -> str:
    """Implements 24 grey location of 8bit mode described at
    https://en.wikipedia.org/wiki/ANSI_escape_code#8-bit"""
    return str(232 + grey)


#: Truecolour rules registered by conversions, shared by every converter in the process.
truecolor_rules: Dict[str, Rule] = {}


def add_truecolor_style_rule(is_foreground: bool, ansi_code: int, r: int, g: int, b: int, parameter: str) -> None:
    key = "ansi%d-%s" % (ansi_code, parameter)
    if key in truecolor_rules:
        return
    truecolor_rules[key] = _truecolor_rule(key, is_foreground, "#%02X%02X%02X" % (r, g, b))


def pop_truecolor_styles() -> Dict[str, Rule]:
    styles = dict(truecolor_rules)
    truecolor_rules.clear()
    return styles


def _truecolor_rule(key: str, is_foreground: bool, value: str) -> Rule:
    # The registry entry for a conversion's truecolour colour (see add_truecolor_style_rule).
    if is_foreground:
        return Rule("." + key, color=value)
    return Rule("." + key, background_color=value)
