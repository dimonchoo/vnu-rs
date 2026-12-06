"""Summarise out/results.json (from diff.py) as markdown: totals, message families, root-cause categories.

A family is a mismatching message with quoted values and numbers blanked, per side
(java_only / rust_only). Each family gets a category:
  xml-parser - well-formedness: Java's XML parser stops (error/fatal) or the html5ever tokenizer
               reports HTML-syntax errors / folds name case where an XML parser would not;
  schema     - what Java's RELAX NG preset (svg-xhtml5-rdf-mathml.rnc) checks and Rust does not;
  hand-rule  - Rust's own rules fire, or word a message differently, where Java does not.

Usage: uv run --with "psycopg[binary]" python scripts/xml_diff/svg/report.py > out/report.md
"""
import collections
import json
import pathlib
import re

from diff import kind_of

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE / "out"

# Rust tokenizer messages that an XML parser would replace with its own well-formedness errors.
HTML_SYNTAX = re.compile(
    r"^(Duplicate attribute|End tag “|Quote “|“.” in an unquoted attribute value|No space between attributes"
    r"|The document has no root element|End of file|Forbidden code point|Saw “<\?”|No “[^”]*” element in scope"
    r"|Stray end tag|Bad character)"
)
RUST_HAND = re.compile(
    r"^(When the attribute “xml:lang”|Bad value “[^”]*” for the attribute “xmlns|Duplicate ID|Bad value “[^”]*” for attribute “[^”]*” on element"
    r"|The “[^”]*” role does not affect|Attribute “[^”]*” not allowed here|Element “[^”]*” not allowed in this context)"
)


def norm(msg):
    return re.sub(r"\d+", "N", re.sub(r"“[^”]*”", "“…”", msg))


def category(side, mtype, msg, attr_case_folded):
    if mtype == "error/fatal":
        return "xml-parser"
    if side == "rust_only" and HTML_SYNTAX.search(msg):
        return "xml-parser"
    if attr_case_folded or msg.startswith("Saw a control character"):
        return "xml-parser"
    if side == "rust_only":
        return "hand-rule"
    return "schema"


def case_folded(msg):
    """Java rejects a mixed-case SVG name written in lower case (viewbox); html5ever fixes the case."""
    m = re.match(r"Attribute “([^”]*)” not allowed on SVG element", msg)
    return bool(m) and m.group(1) in FOLDED


# SVG attribute names with capitals (html5ever's adjust-SVG-attributes table), lower-cased.
FOLDED = {a.lower() for a in (
    "attributeName attributeType baseFrequency baseProfile calcMode clipPathUnits contentScriptType "
    "contentStyleType diffuseConstant edgeMode externalResourcesRequired filterRes filterUnits glyphRef "
    "gradientTransform gradientUnits kernelMatrix kernelUnitLength keyPoints keySplines keyTimes "
    "lengthAdjust limitingConeAngle markerHeight markerUnits markerWidth maskContentUnits maskUnits "
    "numOctaves pathLength patternContentUnits patternTransform patternUnits pointsAtX pointsAtY "
    "pointsAtZ preserveAlpha preserveAspectRatio primitiveUnits refX refY repeatCount repeatDur "
    "requiredExtensions requiredFeatures specularConstant specularExponent spreadMethod startOffset "
    "stdDeviation stitchTiles surfaceScale systemLanguage tableValues targetX targetY textLength viewBox "
    "viewTarget xChannelSelector yChannelSelector zoomAndPan").split()}


def main():
    results = json.loads((OUT / "results.json").read_text())
    totals = collections.defaultdict(collections.Counter)
    families = {}
    file_cats = collections.defaultdict(collections.Counter)
    attr_names = collections.Counter()
    for r in results:
        kind = r["file"].split("/")[0]
        t = totals[kind]
        t["files"] += 1
        t["exact"] += r["exact"]
        if r["exact"]:
            continue
        java = collections.Counter((kind_of(m), m["message"]) for m in r["java"])
        rust = collections.Counter((kind_of(m), m["message"]) for m in r["rust"])
        java_fatal = any(k == "error/fatal" for k, _ in java)
        cats = set()
        seen_attr = set()
        for side, diff, other in (("java_only", java - rust, r["rust"]), ("rust_only", rust - java, r["java"])):
            for mtype, msg in diff:
                folded = case_folded(msg)
                cat = category(side, mtype, msg, folded)
                # After a fatal error Java stops: Rust's later messages are not comparable.
                if side == "rust_only" and java_fatal:
                    cat = "xml-parser"
                cats.add(cat)
                key = (side, mtype, norm(msg) + (" [name case folded by html5ever]" if folded else ""))
                f = families.setdefault(key, {"files": set(), "cat": cat, "example": r["file"], "msg": msg,
                                              "other": [m["message"] for m in other][:2]})
                f["files"].add(r["file"])
                m = re.match(r"Attribute “([^”]*)” not allowed on SVG element", msg)
                if side == "java_only" and m:
                    a = m.group(1)
                    seen_attr.add("data-*" if a.startswith("data-") else ("case-folded" if folded else a))
        for a in seen_attr:
            attr_names[a] += 1
        main_cat = "xml-parser" if "xml-parser" in cats else ("schema" if "schema" in cats else "hand-rule")
        file_cats[kind][main_cat] += 1
        for c in cats:
            file_cats[kind]["any:" + c] += 1

    print("## Totals\n")
    print("| set | files | exact | % |")
    print("|---|---:|---:|---:|")
    all_f = sum(t["files"] for t in totals.values())
    all_e = sum(t["exact"] for t in totals.values())
    for kind in ("upstream", "edge", "real", "raw"):
        t = totals[kind]
        if t["files"]:
            print(f"| {kind} | {t['files']} | {t['exact']} | {100 * t['exact'] / t['files']:.1f} |")
    print(f"| **all** | {all_f} | {all_e} | {100 * all_e / all_f:.1f} |")

    print("\n## Mismatched files by root cause\n")
    print("Main cause: xml-parser if any well-formedness diff, else schema if any, else hand-rule.\n")
    print("| set | mismatched | main: xml-parser | main: schema | main: hand-rule "
          "| any xml-parser | any schema | any hand-rule |")
    print("|---|---:|---:|---:|---:|---:|---:|---:|")
    for kind in ("upstream", "edge", "real", "raw"):
        c, t = file_cats[kind], totals[kind]
        if t["files"]:
            print(f"| {kind} | {t['files'] - t['exact']} | {c['xml-parser']} | {c['schema']} | {c['hand-rule']} "
                  f"| {c['any:xml-parser']} | {c['any:schema']} | {c['any:hand-rule']} |")

    print("\n## Message families by file count\n")
    print("| # | files | side | type | category | family | example | Java vs Rust on that file |")
    print("|---:|---:|---|---|---|---|---|---|")
    ordered = sorted(families.items(), key=lambda kv: (-len(kv[1]["files"]), kv[0]))
    for i, ((side, mtype, fam), f) in enumerate(ordered, 1):
        other_side = "Rust" if side == "java_only" else "Java"
        other = "; ".join(f["other"]) or "(nothing)"
        cell = lambda s: s.replace("|", "\\|")[:180]
        print(f"| {i} | {len(f['files'])} | {side} | {mtype} | {f['cat']} | {cell(fam)} | `{f['example']}` "
              f"| {side.split('_')[0].capitalize()}: {cell(f['msg'])} / {other_side}: {cell(other)} |")

    print("\n## “Attribute … not allowed on SVG element” (Java only) by attribute, files\n")
    print(", ".join(f"{a} {n}" for a, n in attr_names.most_common(30)))


if __name__ == "__main__":
    main()
