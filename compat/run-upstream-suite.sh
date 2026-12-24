#!/usr/bin/env bash
# Run ansi2html 1.9.5's own test suite (LGPL-3.0-or-later) against hueline.
#
# The suite is cloned at the pinned tag (commit checked) into a scratch directory, run there
# through the test-only `ansi2html` shim in compat/shim (a re-export of hueline) and an
# `ansi2html` console wrapper on PATH, and deleted. It is never committed to this repository,
# and nobody working on hueline reads it: only pass/fail and assertion messages are looked at.
#
# Usage: compat/run-upstream-suite.sh [PYTEST ARGS]   (uses `python` on PATH)
#        PYTHON=/path/to/python compat/run-upstream-suite.sh
# The interpreter must have hueline and pytest installed, and not the original ansi2html.
set -euo pipefail

PY="${PYTHON:-python}"
# An absolute path: the suite runs from the clone, and the wrapper names it in its shebang.
PY="$("$PY" -c 'import sys; print(sys.executable)')"
REPO="https://github.com/pycontribs/ansi2html"
TAG="v1.9.5"
COMMIT="5816c4b6de806b509cbfd1ddf092c656874eaa69"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

if "$PY" -c 'import importlib.metadata as m, sys; m.distribution("ansi2html"); sys.exit(0)' 2>/dev/null; then
  echo "the real ansi2html is installed for $PY; use an environment without it" >&2
  exit 1
fi

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

git clone --quiet --depth 1 --branch "$TAG" "$REPO" "$work/upstream" 2>/dev/null
actual="$(git -C "$work/upstream" rev-parse HEAD)"
if [ "$actual" != "$COMMIT" ]; then
  echo "tag $TAG resolved to $actual, expected $COMMIT" >&2
  exit 1
fi

# The suite starts the `ansi2html` console script; this wrapper behaves as an installed one.
mkdir -p "$work/bin"
printf '#!%s\nfrom ansi2html.converter import main\nmain()\n' "$PY" > "$work/bin/ansi2html"
chmod +x "$work/bin/ansi2html"

export PYTHONPATH="$here/shim${PYTHONPATH:+:$PYTHONPATH}"
export PATH="$work/bin:$PATH"
resolved="$("$PY" -c 'import ansi2html, hueline; print(ansi2html.Ansi2HTMLConverter is hueline.Ansi2HTMLConverter)')"
if [ "$resolved" != "True" ]; then
  echo "ansi2html does not resolve to the hueline shim" >&2
  exit 1
fi

cd "$work/upstream"
"$PY" -m pytest -ra -p no:cacheprovider -W error::FutureWarning tests "$@"
