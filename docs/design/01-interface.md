# 01 Interface

hueline matches the public interface of ansi2html 1.9.5 (PyPI, LGPL-3.0-or-later): the
`Ansi2HTMLConverter` class with its eleven constructor options and six public methods, the
module-level names of `ansi2html.converter`, the `ansi2html.style` helpers and process-wide
truecolour registry, `ansi2html.util.read_to_unicode`, and the command line.

## Where the interface is written down

`docs/spec/` is the reference: `01-api.md` and `01b-api-style.md` (every public name, signature,
default, exception and message), `02-cli.md` (flags, help text, streams, exit codes), `03-sgr.md`
and `03b-sgr-params.md` (which escape sequences do what), `04-html.md` and `04b-html-features.md`
(the exact output structure), `05-css.md` (every style sheet), `06-latex.md` and
`07-edge-cases.md`. `golden.jsonl` and `cli.jsonl` hold 1,418 recorded input/output pairs.

## Python surface

`python/hueline/` mirrors ansi2html's modules one for one (`converter`, `style`, `util`), so both
`from hueline import Ansi2HTMLConverter` and `import hueline as ansi2html` work. The modules keep
ansi2html's documented quirks rather than correcting them, because callers depend on output
bytes: the process-wide truecolour rules shared by all converters, cursor-up deleting earlier
output pieces, VT100 line drawing applied after HTML escaping, the SGR parameter rules (an empty
field at either end resets), the link URL escaping, and the exceptions raised by inline LaTeX.

## Deliberate differences

Listed with reasons in [COMPAT.md](../COMPAT.md): the command is named `hueline`;
`hueline.__version__` is hueline's own version; the regex attributes on a converter are
informational (the Rust core does not read them back); edits to an inline converter's `styles`
dict are not read back; private members are not provided; Unicode digits come from a fixed
Unicode 15.1 table.
