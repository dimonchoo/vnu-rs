"""Build the real-page SVG corpus from vnu_diff.pages (read only).

Each top-level inline <svg> in a stored page becomes a standalone SVG file, two ways:
  corpus/real/ - html5lib parses the page (as a browser would) and the <svg> subtree is
                 written back as namespace-correct XML: tests the schema and hand rules.
  corpus/raw/  - the source text from <svg to its matching </svg>, with xmlns and
                 xmlns:xlink added when missing: tests XML well-formedness handling too.
Files are deduplicated by SHA-256, then one file is kept per shape (the set of element and
attribute names it uses); the name is the hash prefix.

Usage: uv run --with html5lib scripts/xml_diff/svg/extract.py [--limit-pages N]
"""
import argparse
import hashlib
import json
import pathlib
import re
import subprocess

import html5lib

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE / "corpus"
SVG_NS = "http://www.w3.org/2000/svg"
XLINK_NS = "http://www.w3.org/1999/xlink"
XML_NS = "http://www.w3.org/XML/1998/namespace"
XMLNS_NS = "http://www.w3.org/2000/xmlns/"
PREFIXES = {XLINK_NS: "xlink", XML_NS: "xml", XMLNS_NS: "xmlns"}
MAX_BYTES = 50_000  # skip giant embedded illustrations


def pages():
    sql = (
        "SELECT json_build_object('id', id, 'html', html)::text FROM vnu_diff.pages"
        " WHERE html ILIKE '%<svg%' ORDER BY id"
    )
    out = subprocess.run(
        ["docker", "exec", "global-postgres", "psql", "-U", "postgres", "-d", "default_db", "-At", "-c", sql],
        check=True, capture_output=True,
    ).stdout.decode("utf-8", errors="replace")
    for line in out.split("\n"):  # not splitlines(): pages hold U+2028 and friends
        if line.strip():
            yield json.loads(line)


def esc(text, attr=False):
    text = text.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
    if attr:
        text = text.replace('"', "&quot;").replace("\n", "&#10;").replace("\t", "&#9;")
    return text


def split_tag(tag):
    if tag.startswith("{"):
        ns, local = tag[1:].split("}", 1)
        return ns, local
    return None, tag


def serialize(el, parent_ns, out):
    tag = el.tag
    if not isinstance(tag, str):  # comment
        out.append(f"<!--{(el.text or '').replace('--', '- -')}-->")
        out.append(esc(el.tail or ""))
        return
    ns, local = split_tag(tag)
    attrs = []
    if ns != parent_ns:
        attrs.append(f' xmlns="{ns or ""}"')
    for name, value in el.attrib.items():
        ans, alocal = split_tag(name)
        if ans == XMLNS_NS:
            continue  # declared below as needed
        if ans:
            alocal = f"{PREFIXES.get(ans, 'ns')}:{alocal}"
        attrs.append(f' {alocal}="{esc(value, True)}"')
    out.append(f"<{local}{''.join(attrs)}>")
    out.append(esc(el.text or ""))
    for child in el:
        serialize(child, ns, out)
    out.append(f"</{local}>")


def to_xml(svg_el):
    out = []
    serialize(svg_el, None, out)
    xml = "".join(out)
    # The root carries xmlns="..."; add xmlns:xlink when used.
    if "xlink:" in xml:
        xml = xml.replace(f'<svg xmlns="{SVG_NS}"', f'<svg xmlns="{SVG_NS}" xmlns:xlink="{XLINK_NS}"', 1)
    return xml


def top_level_svgs(root):
    """<svg> elements in the SVG namespace that are not inside another svg."""
    stack = [root]
    while stack:
        el = stack.pop()
        if el.tag == f"{{{SVG_NS}}}svg":
            yield el
            continue
        stack.extend(reversed(list(el)))


TAG = re.compile(r"<(/?)svg\b[^>]*?(/?)>", re.I)


def raw_svgs(html):
    depth, start = 0, None
    for m in TAG.finditer(html):
        closing, selfclosing = m.group(1), m.group(2)
        if not closing:
            if selfclosing:
                if depth == 0:
                    yield html[m.start():m.end()]
                continue
            if depth == 0:
                start = m.start()
            depth += 1
        elif depth:
            depth -= 1
            if depth == 0:
                yield html[start:m.end()]


def fix_raw(text):
    head_end = text.find(">")
    head = text[:head_end]
    if not re.search(r"\sxmlns\s*=", head):
        head = re.sub(r"^<svg", f'<svg xmlns="{SVG_NS}"', head, flags=re.I)
    if "xlink:" in text and not re.search(r"\sxmlns:xlink\s*=", head):
        head = re.sub(r"^<svg", f'<svg xmlns:xlink="{XLINK_NS}"', head, flags=re.I)
    return head + text[head_end:]


TAG_NAME = re.compile(r"<([A-Za-z][\w:.-]*)")
ATTR_NAME = re.compile(r"\s([A-Za-z_:][\w:.-]*)\s*=")


def shape(xml):
    """Element and attribute names used: files with the same shape test the same rules."""
    return frozenset(TAG_NAME.findall(xml)), frozenset(ATTR_NAME.findall(xml))


def keep(kind, xml, picked, page_id):
    """First file of each shape wins; identical files (same SHA-256) count once."""
    data = xml.encode("utf-8")
    if len(data) > MAX_BYTES:
        return
    picked[kind].setdefault(shape(xml), (hashlib.sha256(data).hexdigest(), data, page_id))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--limit-pages", type=int)
    args = ap.parse_args()
    picked = {"real": {}, "raw": {}}
    for n, page in enumerate(pages()):
        if args.limit_pages and n >= args.limit_pages:
            break
        html = page["html"]
        tree = html5lib.parse(html, treebuilder="etree", namespaceHTMLElements=True)
        for el in top_level_svgs(tree):
            keep("real", to_xml(el), picked, page["id"])
        for raw in raw_svgs(html):
            keep("raw", fix_raw(raw), picked, page["id"])
    index = []
    for kind, by_shape in picked.items():
        d = OUT / kind
        d.mkdir(parents=True, exist_ok=True)
        for f in d.glob("*.svg"):
            f.unlink()
        for h, data, page_id in by_shape.values():
            name = f"{kind}/{h[:16]}.svg"
            if not (OUT / name).exists():
                (OUT / name).write_bytes(data)
                index.append({"file": name, "page_id": page_id, "bytes": len(data)})
        print(kind, sum(1 for i in index if i["file"].startswith(kind)))
    (OUT / "index.json").write_text(json.dumps(index, indent=0))


if __name__ == "__main__":
    main()
