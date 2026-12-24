# 02 Architecture

```
python/hueline/          the public Python package (converter, style, util, CLI)
  └─ hueline._hueline    PyO3 extension (crates/hueline-py), abi3, CPython >= 3.9
       └─ hueline-core   pure Rust: no I/O, no mutable global state, no unsafe
```

## hueline-core

One pass over the input (`scan.rs`): HTML escaping and VT100 line-drawing mapping, then OSC 8
links and CSI sequences from left to right, with text runs between them. SGR parameter strings
become integer lists (`params.rs`, with arbitrary-size integers in `bignum.rs`, because Python's
`int()` accepts any length up to the interpreter's digit limit). The attribute state
(`state.rs`) produces the class list of each span; the span machine (`spans.rs`) closes and opens
spans as the state changes. Output goes into one byte buffer kept as a list of token offsets
(`emit.rs`), so a cursor-up sequence can delete trailing pieces exactly as ansi2html does. Used
classes are a bitset over the static classes plus the names of dynamic ones (`used.rs`).

The static style sheet (`sheet.rs`, 1,101 rules in a fixed order), the palettes (`palette.rs`)
and the inline style table (`inline.rs`) are generated from one table each. `post.rs` applies
`markup_lines` and the trailing-newline rule; `document.rs` wraps a body in the HTML or LaTeX
template.

The only state ansi2html keeps across converters, the truecolour registry, is modelled by
`registry.rs` and passed into each conversion explicitly; the core itself holds no mutable global state (the static sheet is a constant table built once).

## hueline-py

A thin binding: it converts Python arguments into explicit `Options`, copies the process-wide
truecolour rules in and out around each call (the Python dict stays the single source of truth,
and is written back even when a conversion raises), builds an inline converter's style table
once at construction, and releases the GIL while the core runs.

## python/hueline

The public names, defaults and argument checking, the `Rule` class and colour helpers of
`style`, and the command line, built with Python's `argparse` so its help and error text follow
the running interpreter the way ansi2html's does.
