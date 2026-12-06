"""Markdown report of out/results.jsonl (written by diff.py).

Groups here are "families": the norm-level signature of diff.py with every quoted name or value
replaced, counted in distinct files per source. Usage (repo root):
  python3 scripts/xml_diff/xhtml_conv/report.py [OUT.md]
"""

import collections
import json
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from diff import compare, kind, norm, reportable  # noqa: E402

SOURCES = ("oracle-conv", "upstream-html-conv", "upstream-xhtml", "oracle-conv-selfclose")
QUOTED = re.compile(r"“[^”]*”")
TOP = 25
PARSER_HINTS = (
    # html5ever tokenizer / tree builder messages (vnu-rs) and XML parser messages (Java).
    "Stray ", "End tag", "Start tag", "Saw ", "Unclosed element", "No space between", "Bad character",
    "Self-closing", "not closed", "Non-space", "Duplicate attribute", "quirks", "Character reference",
    "character reference", "Unescaped", "Comment", "Garbage", "must be terminated", "well-formed",
    "entity", "markup", "Content is not allowed", "prolog", "XML document structures", "element type",
    "Premature end", "doctype", "Doctype", "DOCTYPE", "Unclosed", "Forbidden code point", "NULL character",
    "Attribute name", "Element name", "End of file", "xml-stylesheet", "xmlns",
)
SCHEMA_HINTS = (
    "not allowed as child", "not allowed on “", "Bad value", "missing required", "missing one or more",
    "Text not allowed", "is missing a required instance", "not allowed here", "not allowed at this point",
    "Element “", "Attribute “", "Unexpected element", "Unexpected attribute",
)
# Java messages produced by its Schematron assertions or custom checkers (not RELAX NG).
CHECKER_HINTS = ("The element “", "must not appear as a descendant", "duplicate ID", "first occurrence",
                 "Discarding unrecognized token", "Consider adding", "Normalization Form", "Table cell",
                 "Style rule", "Rule “", "obsolete", "completely-unknown", "Potentially bad value",
                 "must have valid JSON", "cannot have more than one", "Unsupported SVG version")


def family(sig):
    return QUOTED.sub("“…”", sig)


def category(fam):
    side, _, text = fam.split("|", 2)
    if any(h in text for h in PARSER_HINTS) or text.startswith(("Saw a control", "Unmatched", "Astral")):
        return "xml-parser"
    if side == "pos":
        return "position"
    if any(h in text for h in CHECKER_HINTS):
        return "hand-rule"
    if any(h in text for h in SCHEMA_HINTS):
        return "schema"
    return "hand-rule"


def matches(fam, msg):
    """Does this message belong to the family (same kind and normalized text shape)?"""
    _, typ, text = fam.split("|", 2)
    shape = re.sub(r"\d+", "N", QUOTED.sub("“…”", norm(msg.get("message", ""))))
    return kind(msg) == typ and shape == text


def fmt(m):
    return f"`{kind(m)} L{m.get('lastLine')}:{m.get('firstColumn')}-{m.get('lastColumn')}` {m.get('message', '')}"


def example(row, fam):
    side = fam.split("|", 1)[0]
    java = [m for m in reportable(row["java"]) if matches(fam, m)]
    rust = [m for m in reportable(row["rust"]) if matches(fam, m)]
    lines = {m.get("lastLine") for m in java + rust}
    if side == "java-only":
        rust = [m for m in reportable(row["rust"]) if m.get("lastLine") in lines]
    elif side == "rust-only":
        java = [m for m in reportable(row["java"]) if m.get("lastLine") in lines]
    j = "<br>".join(fmt(m) for m in java[:2]) or "(nothing on that line)"
    r = "<br>".join(fmt(m) for m in rust[:2]) or "(nothing on that line)"
    return j.replace("|", "\\|"), r.replace("|", "\\|")


def main():
    rows = [json.loads(line) for line in (HERE / "out/results.jsonl").open()]
    convert = json.loads((HERE / "corpus/convert_stats.json").read_text())
    out = []
    out += ["## Totals", "",
            "| source | files | strict text = | norm text = | norm full = (counts+positions) |",
            "|---|---|---|---|---|"]
    per_source = {}
    for source in SOURCES:
        srows = [r for r in rows if r["source"] == source and "error" not in r]
        if not srows:
            continue
        fams = collections.defaultdict(list)
        st = nt = nf = 0
        for r in srows:
            st += compare(r["java"], r["rust"])[0]
            t_eq, f_eq, sigs = compare(r["java"], r["rust"], norm)
            nt += t_eq
            nf += f_eq
            for f in sorted({family(s) for s in sigs}):
                fams[f].append(r)
        n = len(srows)
        pct = lambda k: f"{k} ({100 * k / n:.1f}%)"  # noqa: E731
        out.append(f"| {source} | {n} | {pct(st)} | {pct(nt)} | {pct(nf)} |")
        per_source[source] = fams
    out.append("")
    out.append("Conversion (inputs kept as well-formed XHTML): " + "; ".join(
        f"{s} {v['kept']}/{v['inputs']}" for s, v in convert.items()) + ".")
    out.append("")

    cat_files = {}
    for source, fams in per_source.items():
        out += [f"## Groups: {source} (top {TOP} of {len(fams)} families)", "",
                "| files | category | family (norm signature) | example | Java | Rust |", "|---|---|---|---|---|---|"]
        cats = collections.defaultdict(set)
        for i, (fam, frows) in enumerate(sorted(fams.items(), key=lambda kv: (-len(kv[1]), kv[0]))):
            cat = category(fam)
            cats[cat].update(r["file"] for r in frows)
            if i >= TOP:
                continue
            j, r = example(frows[0], fam)
            out.append(f"| {len(frows)} | {cat} | {fam.replace('|', ' \\| ')} | {frows[0]['file']} | {j} | {r} |")
        out.append("")
        cat_files[source] = {c: len(f) for c, f in sorted(cats.items(), key=lambda kv: -len(kv[1]))}
    out += ["## Files touched per category", "", "| source | " + " | ".join(
        ("xml-parser", "schema", "hand-rule", "position")) + " |", "|---|---|---|---|---|"]
    for source, cats in cat_files.items():
        out.append(f"| {source} | " + " | ".join(str(cats.get(c, 0)) for c in (
            "xml-parser", "schema", "hand-rule", "position")) + " |")
    out.append("")
    text = "\n".join(out) + "\n"
    if len(sys.argv) > 1:
        pathlib.Path(sys.argv[1]).write_text(text)
    else:
        print(text)


if __name__ == "__main__":
    main()
