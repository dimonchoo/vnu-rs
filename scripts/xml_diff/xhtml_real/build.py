"""Build an XHTML corpus from the real pages in vnu_diff.pages (read only).

Each page under 1.5 MB is parsed with html5lib (the HTML parsing algorithm, XHTML namespace on
HTML elements, SVG/MathML namespaces on foreign content) and written out by the small XML
serializer below:
- xmlns is declared on <html> and wherever the namespace changes (svg, math), xmlns:xlink only on
  elements with xlink:* attributes; source xmlns* attributes are dropped;
- xlink:* and xml:* attributes keep their prefix; other attribute names that are not XML NCNames
  (e.g. @click, :src, v-on:click, fb:like) are dropped; bad element names (o:p) get '-' for bad chars;
- script and style text is escaped (&lt; &amp; only), not CDATA; '--' in comments becomes '- -';
- characters not allowed in XML 1.0 are removed.
Output must re-parse as namespace-well-formed XML (lxml), else the page is dropped.

Usage (from this directory):
  uv run -q --with lxml --with html5lib python build.py
Writes corpus/<page id>.xhtml and corpus/index.tsv (id, url, bytes, dropped attrs, renamed elements).
"""
import json
import pathlib
import re
import subprocess
import sys
import warnings

import html5lib
from lxml import etree

HERE = pathlib.Path(__file__).resolve().parent
CORPUS = HERE / "corpus"
MAX_BYTES = 1_500_000
SQL = (
    "SELECT json_build_object('id', id, 'url', url, 'html', html) FROM vnu_diff.pages"
    f" WHERE octet_length(html) < {MAX_BYTES} ORDER BY id"
)
XHTML = "http://www.w3.org/1999/xhtml"
XLINK = "http://www.w3.org/1999/xlink"
XML_NS = "http://www.w3.org/XML/1998/namespace"
XMLNS = "http://www.w3.org/2000/xmlns/"
NCNAME = re.compile(r"[A-Za-z_][\w.\-]*\Z")
BAD_XML_CHARS = re.compile("[\x00-\x08\x0b\x0c\x0e-\x1f￾￿\ud800-\udfff]")


def fetch_pages():
    out = subprocess.run(
        ["docker", "exec", "global-postgres", "psql", "-U", "postgres", "-d", "default_db", "-At", "-c", SQL],
        check=True, capture_output=True,
    ).stdout.decode("utf-8")
    for line in out.split("\n"):  # not splitlines(): pages hold U+2028 etc.
        if line.strip():
            yield json.loads(line)


def esc_text(s):
    # '>' stays literal (as hand-written XHTML has it, e.g. CSS child combinators) except in ']]>'.
    return BAD_XML_CHARS.sub("", s).replace("&", "&amp;").replace("<", "&lt;").replace("]]>", "]]&gt;")


def esc_attr(s):
    return (esc_text(s).replace('"', "&quot;")
            .replace("\t", "&#9;").replace("\n", "&#10;").replace("\r", "&#13;"))


def split(tag):
    if tag.startswith("{"):
        ns, local = tag[1:].split("}", 1)
        return ns, local
    return "", tag


class Writer:
    def __init__(self):
        self.out = []
        self.dropped_attrs = 0
        self.renamed = 0

    def element_name(self, local):
        if NCNAME.match(local):
            return local
        self.renamed += 1
        name = re.sub(r"[^\w.\-]", "-", local)
        return name if NCNAME.match(name) else "x-" + name

    def attrs(self, el):
        parts = []
        if any(split(k)[0] == XLINK for k in el.attrib):
            parts.append(f' xmlns:xlink="{XLINK}"')
        for key, value in el.attrib.items():
            ns, local = split(key)
            if ns == XMLNS or (not ns and (local == "xmlns" or local.startswith("xmlns:"))):
                continue  # declared by the serializer
            if ns == XLINK:
                name = "xlink:" + local
            elif ns == XML_NS:
                name = "xml:" + local
            elif not ns and NCNAME.match(local):
                name = local
            else:
                self.dropped_attrs += 1
                continue
            parts.append(f' {name}="{esc_attr(value)}"')
        return "".join(parts)

    def write(self, el, parent_ns, root=False):
        tag = el.tag
        if not isinstance(tag, str):  # comment (html5lib etree uses the Comment factory)
            text = BAD_XML_CHARS.sub("", el.text or "")
            while "--" in text:
                text = text.replace("--", "- -")
            if text.endswith("-"):
                text += " "
            self.out.append(f"<!--{text}-->")
            self.out.append(esc_text(el.tail or ""))
            return
        ns, local = split(tag)
        name = self.element_name(local)
        decl = ""
        if root:
            decl = f' xmlns="{ns}"'
        elif ns != parent_ns:
            decl = f' xmlns="{ns}"'
        self.out.append(f"<{name}{decl}{self.attrs(el)}")
        if len(el) == 0 and not el.text:
            self.out.append("/>")
        else:
            self.out.append(">" + esc_text(el.text or ""))
            for child in el:
                self.write(child, ns)
            self.out.append(f"</{name}>")
        self.out.append(esc_text(el.tail or ""))


def to_xhtml(html):
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        root = html5lib.parse(html, treebuilder="etree", namespaceHTMLElements=True)
    w = Writer()
    w.write(root, None, root=True)
    xml = "<!DOCTYPE html>\n" + "".join(w.out) + "\n"
    etree.fromstring(xml.encode("utf-8"), etree.XMLParser(resolve_entities=False, huge_tree=True))
    return xml, w


def main():
    CORPUS.mkdir(exist_ok=True)
    total = kept = 0
    rows = []
    for page in fetch_pages():
        total += 1
        try:
            xml, w = to_xhtml(page["html"])
        except Exception as e:
            print(f"drop {page['id']}: {type(e).__name__}: {str(e)[:120]}", file=sys.stderr)
            continue
        (CORPUS / f"{page['id']}.xhtml").write_text(xml, encoding="utf-8")
        rows.append(f"{page['id']}\t{page['url']}\t{len(xml.encode('utf-8'))}\t{w.dropped_attrs}\t{w.renamed}")
        kept += 1
    (CORPUS / "index.tsv").write_text("\n".join(rows) + "\n", encoding="utf-8")
    print(f"{kept}/{total} pages converted to well-formed XHTML in {CORPUS}")


if __name__ == "__main__":
    main()
