"""Test-only shim: makes ``import ansi2html`` resolve to hueline so that ansi2html's own test
suite can run against it (compat/run-upstream-suite.sh). Never installed or shipped."""

import sys

import hueline
from hueline import Ansi2HTMLConverter, __version__  # noqa: F401
from hueline import _version, converter, style, util  # noqa: F401

for _name in ("converter", "style", "util", "_version"):
    sys.modules[__name__ + "." + _name] = sys.modules["hueline." + _name]

__all__ = hueline.__all__
