"""Convert HTML test inputs to well-formed XHTML for the Java vs vnu-rs XHTML diff.

Sources:
  oracle-conv            crates/vnu-oracle/corpus/*.html (all)
  upstream-html-conv     validator-upstream/tests/html/**/*.html (random sample, fixed seed)
  oracle-conv-selfclose  oracle-conv, but empty non-void elements written as <p/> (probe)

Each file is parsed with html5lib (the HTML5 tree builder), rebuilt as an lxml tree with
HTML elements in the XHTML namespace (SVG/MathML keep their own), serialized as XML with
explicit end tags for empty non-void HTML elements (XHTML 1.0 Appendix C style) and
re-parsed strictly. Files that cannot be expressed as well-formed namespaced XML (bad names,
"--" in comments, control characters, prefixed attributes with no namespace, ...) are skipped.

Run from the repo root:
  uv run -q --with lxml --with html5lib python scripts/xml_diff/xhtml_conv/convert.py
"""

import argparse
import json
import pathlib
import random
import re
import xml.etree.ElementTree as ET

import html5lib
from lxml import etree

ROOT = pathlib.Path(__file__).resolve().parents[3]
HERE = pathlib.Path(__file__).resolve().parent
UPSTREAM = pathlib.Path("/Users/dmytrobuhaiov/DevTools/validator-upstream/tests")

XHTML = "http://www.w3.org/1999/xhtml"
SVG = "http://www.w3.org/2000/svg"
MATHML = "http://www.w3.org/1998/Math/MathML"
XLINK = "http://www.w3.org/1999/xlink"
XML_NS = "http://www.w3.org/XML/1998/namespace"
XMLNS = "http://www.w3.org/2000/xmlns/"
DOCTYPE = re.compile(rb"<!doctype", re.I)
VOID = {"area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr"}


def split(tag):
    if tag.startswith("{"):
        ns, local = tag[1:].split("}", 1)
        return ns, local
    return None, tag


def build(src, parent, self_close):
    """Copy an xml.etree tree from html5lib into lxml under `parent` (None = new root)."""
    if src.tag is ET.Comment:
        text = src.text or ""
        if "--" in text or text.endswith("-"):
            raise ValueError("comment not representable in XML")
        node = etree.Comment(text)
        parent.append(node)
        node.tail = src.tail
        return node
    ns, local = split(src.tag)
    ns = ns or XHTML
    nsmap = None
    if parent is None:
        nsmap = {None: XHTML}
    elif split(parent.tag)[0] != ns:
        nsmap = {None: ns}
    if parent is None:
        node = etree.Element(f"{{{ns}}}{local}", nsmap=nsmap)
    else:
        node = etree.SubElement(parent, f"{{{ns}}}{local}", nsmap=nsmap)
    for name, value in src.attrib.items():
        ans, alocal = split(name)
        if ans == XMLNS or (ans is None and (alocal == "xmlns" or alocal.startswith("xmlns:"))):
            continue  # namespace declarations come from nsmap
        if ans is None and alocal.startswith("xml:"):
            ans, alocal = XML_NS, alocal[4:]
        node.set(f"{{{ans}}}{alocal}" if ans else alocal, value)
    node.text = src.text
    if not self_close and ns == XHTML and local not in VOID and not node.text and len(src) == 0:
        node.text = ""  # lxml then writes <p></p>, not <p/> (html5ever ignores "/>" on non-void HTML elements)
    for child in src:
        build(child, node, self_close)
    if parent is not None:
        node.tail = src.tail
    return node


def convert(raw, self_close=False):
    """Return XHTML bytes or raise."""
    doc = html5lib.parse(raw, treebuilder="etree", namespaceHTMLElements=True)
    root = build(doc, None, self_close)
    # lxml declares xlink/xml prefixes itself (as ns0/ns1 for unknown ones): give xlink a nice one.
    etree.cleanup_namespaces(root, top_nsmap={"xlink": XLINK})
    body = etree.tostring(root, encoding="utf-8", xml_declaration=False)
    if re.search(rb"<[A-Za-z0-9_.-]+:|xmlns:(?!xlink=)", body):
        raise ValueError("needs a generated namespace prefix")
    head = b"<!DOCTYPE html>\n" if DOCTYPE.search(raw[:2048]) else b""
    out = head + body + b"\n"
    etree.fromstring(out, etree.XMLParser(resolve_entities=False, recover=False, no_network=True))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--sample", type=int, default=1000)
    ap.add_argument("--seed", type=int, default=20261206)
    args = ap.parse_args()

    oracle = sorted((ROOT / "crates/vnu-oracle/corpus").glob("*.html"))
    upstream = sorted((UPSTREAM / "html").rglob("*.html"))
    rng = random.Random(args.seed)
    if len(upstream) > args.sample:
        upstream = sorted(rng.sample(upstream, args.sample))

    stats = {}
    for source, files, base, self_close in (
        ("oracle-conv", oracle, ROOT / "crates/vnu-oracle/corpus", False),
        ("upstream-html-conv", upstream, UPSTREAM / "html", False),
        # Probe: same oracle inputs with empty elements written as <p/>.
        ("oracle-conv-selfclose", oracle, ROOT / "crates/vnu-oracle/corpus", True),
    ):
        out_dir = HERE / "corpus" / source
        out_dir.mkdir(parents=True, exist_ok=True)
        for old in out_dir.glob("*.xhtml"):
            old.unlink()
        kept, skipped = 0, {}
        for path in files:
            rel = path.relative_to(base).as_posix()
            try:
                xhtml = convert(path.read_bytes(), self_close)
            except Exception as e:  # noqa: BLE001 - any failure means "not well-formed XHTML"
                reason = f"{type(e).__name__}: {e}".split(",")[0][:80]
                skipped.setdefault(reason, []).append(rel)
                continue
            name = rel[: -len(".html")].replace("/", "__") + ".xhtml"
            (out_dir / name).write_bytes(xhtml)
            kept += 1
        stats[source] = {
            "inputs": len(files),
            "kept": kept,
            "skipped": {k: {"count": len(v), "example": v[0]} for k, v in sorted(skipped.items(), key=lambda kv: -len(kv[1]))},
        }
        print(f"{source}: {kept}/{len(files)} well-formed")
    (HERE / "corpus" / "convert_stats.json").write_text(json.dumps(stats, indent=2, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main()
