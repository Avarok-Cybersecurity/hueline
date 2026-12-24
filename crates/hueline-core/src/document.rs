//! The full-document templates (spec 04 §1, 06 §3).

/// The strings substituted into the HTML template (already `str()`-ed, never escaped).
#[derive(Clone, Copy, Debug)]
pub struct HtmlDoc<'a> {
    pub output_encoding: &'a str,
    pub title: &'a str,
    pub font_size: &'a str,
}

/// The HTML document around `body`; `style` is a complete `<style ...>...</style>\n` block.
pub fn html(out: &mut Vec<u8>, doc: &HtmlDoc<'_>, style: &[u8], body: &[u8]) {
    out.extend_from_slice(
        b"<!DOCTYPE HTML PUBLIC \"-//W3C//DTD HTML 4.01 Transitional//EN\" \
\"http://www.w3.org/TR/html4/loose.dtd\">\n<html>\n<head>\n\
<meta http-equiv=\"Content-Type\" content=\"text/html; charset=",
    );
    out.extend_from_slice(doc.output_encoding.as_bytes());
    out.extend_from_slice(b"\">\n<title>");
    out.extend_from_slice(doc.title.as_bytes());
    out.extend_from_slice(b"</title>\n");
    out.extend_from_slice(style);
    out.extend_from_slice(
        b"</head>\n<body class=\"body_foreground body_background\" style=\"font-size: ",
    );
    out.extend_from_slice(doc.font_size.as_bytes());
    out.extend_from_slice(b";\" >\n<pre class=\"ansi2html-content\">\n");
    out.extend_from_slice(body);
    out.extend_from_slice(b"\n</pre>\n</body>\n\n</html>\n");
}

/// The LaTeX document around `body`.
pub fn latex(out: &mut Vec<u8>, title: &str, hyperref: bool, body: &[u8]) {
    out.extend_from_slice(
        b"\\documentclass{scrartcl}\n\\usepackage[utf8]{inputenc}\n\\usepackage{fancyvrb}\n\
\\usepackage[usenames,dvipsnames]{xcolor}\n% \\definecolor{red-sd}{HTML}{7ed2d2}\n",
    );
    if hyperref {
        out.extend_from_slice(b"\\usepackage{hyperref}");
    }
    out.extend_from_slice(b"\n\\title{");
    out.extend_from_slice(title.as_bytes());
    out.extend_from_slice(
        b"}\n\n\\fvset{commandchars=\\\\\\{\\}}\n\n\\begin{document}\n\n\\begin{Verbatim}\n",
    );
    out.extend_from_slice(body);
    out.extend_from_slice(b"\n\\end{Verbatim}\n\\end{document}\n");
}
