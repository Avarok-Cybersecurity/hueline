"""The command line: ansi2html's ``main()``, a filter from standard input to standard output."""

import argparse
import sys

from ._version import compat_version


def _parser(usage: str) -> argparse.ArgumentParser:
    from .style import SCHEME

    p = argparse.ArgumentParser(usage=usage)
    p.add_argument("-V", "--version", action="version", version="%(prog)s " + compat_version)
    p.add_argument("-p", "--partial", dest="partial", default=False, action="store_true",
                   help="Process lines as them come in. No headers are produced.")
    p.add_argument("-L", "--latex", dest="latex", default=False, action="store_true",
                   help="Export as LaTeX instead of HTML.")
    p.add_argument("-i", "--inline", dest="inline", default=False, action="store_true",
                   help="Inline style without headers or template.")
    p.add_argument("-H", "--headers", dest="headers", default=False, action="store_true",
                   help="Just produce the <style> tag.")
    p.add_argument("-f", "--font-size", dest="font_size", metavar="SIZE", default="normal",
                   help="Set the global font size in the output.")
    p.add_argument("-l", "--light-background", dest="light_background", default=False,
                   action="store_true", help="Set output to 'light background' mode.")
    p.add_argument("-W", "--no-line-wrap", dest="no_line_wrap", default=False,
                   action="store_true", help="Disable line wrapping.")
    p.add_argument("-a", "--linkify", dest="linkify", default=False, action="store_true",
                   help="Transform URLs into <a> links.")
    p.add_argument("-u", "--unescape", dest="escaped", default=True, action="store_false",
                   help="Do not escape XML tags found in the input.")
    p.add_argument("-m", "--markup-lines", dest="markup_lines", default=False,
                   action="store_true", help="Surround lines with <span id='line-n'>..</span>.")
    p.add_argument("--input-encoding", dest="input_encoding", metavar="ENCODING",
                   default="utf-8", help="Specify input encoding")
    p.add_argument("--output-encoding", dest="output_encoding", metavar="ENCODING",
                   default="utf-8", help="Specify output encoding")
    choices = list(SCHEME.keys())
    p.add_argument("-s", "--scheme", dest="scheme", metavar="SCHEME", default="ansi2html",
                   choices=choices,
                   help="Specify color palette scheme. Default: %r. Choices: %r" % ("ansi2html", choices))
    p.add_argument("-t", "--title", dest="output_title", default="", help="Specify output title")
    return p


def main() -> None:
    """
$ ls --color=always | ansi2html > directories.html
$ sudo tail /var/log/messages | ccze -A | ansi2html > logs.html
$ task burndown | ansi2html > burndown.html
"""
    from .converter import Ansi2HTMLConverter

    opts = _parser(main.__doc__ or "").parse_args()
    conv = Ansi2HTMLConverter(
        latex=opts.latex,
        inline=opts.inline,
        dark_bg=not opts.light_background,
        line_wrap=not opts.no_line_wrap,
        font_size=opts.font_size,
        linkify=opts.linkify,
        escaped=opts.escaped,
        markup_lines=opts.markup_lines,
        output_encoding=opts.output_encoding,
        scheme=opts.scheme,
        title=opts.output_title,
    )
    if opts.headers:
        _write(conv.produce_headers(), opts.output_encoding)
        return
    stdin = sys.stdin
    if hasattr(stdin, "buffer"):
        # A real stream: decode with the input encoding, invalid bytes replaced, universal
        # newlines (as a text wrapper over the bytes would read them).
        text = stdin.buffer.read().decode(opts.input_encoding, "replace")
        text = text.replace("\r\n", "\n").replace("\r", "\n")
    else:
        text = stdin.read()
    full = not (opts.partial or opts.inline)
    _write(conv.convert(text, full=full, ensure_trailing_newline=True), opts.output_encoding)


def _write(output: str, encoding: str) -> None:
    stdout = sys.stdout
    if hasattr(stdout, "buffer"):
        stdout.buffer.write(output.encode(encoding))
        stdout.flush()
    else:
        stdout.write(output)


main.__module__ = __name__.rsplit(".", 1)[0] + ".converter"
