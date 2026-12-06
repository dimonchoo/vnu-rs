"""Numbers and diff groups from results/*.json (written by diff.py).

Usage (from this directory): python3 report.py [--out FILE.md] [--examples N]
Compare like crates/vnu-oracle and scripts/real_diff: errors and warnings only (plain infos are
ignored), keyed by message text. A page is
- text match: same set of message texts on both sides (the oracle_diff / real_diff metric);
- strict match: same multiset of (type, subType, text, lastLine, firstColumn, lastColumn);
- position-only: text match but not strict match;
- wording match: same set after norm() (Java's "XHTML element", ": reason" and suppression
  suffixes, duplicate-ID wording), so the rest is a real content-model/datatype/check gap.
Content groups use real_diff's signature() on norm() text; wording groups list raw texts that
only differ in wording; position groups list norm() texts found on both sides of a page whose
positions differ. category() is a rough origin tag, checked by hand in the report.
"""
import argparse
import collections
import json
import pathlib
import re

HERE = pathlib.Path(__file__).resolve().parent
RESULTS = HERE / "results"
CORPUS = HERE / "corpus"

QUOTED = re.compile(r"“([^”]*)”")
IDENT = re.compile(r"[A-Za-z][A-Za-z0-9:_=-]{0,40}")


def signature(side, msg_type, text):
    """Copy of scripts/real_diff/run.py signature(): names stay, values/ids/URLs/numbers become placeholders."""
    parts, last = [], 0
    for m in QUOTED.finditer(text):
        before = text[last:m.start()]
        parts.append(re.sub(r"\d+", "N", before))
        value = m.group(1)
        is_value = re.search(r"(value|ID|id|fragment|URL|name|token|string)\s*$", before)
        keep = IDENT.fullmatch(value) and not is_value
        parts.append(f"“{value}”" if keep else "“…”")
        last = m.end()
    parts.append(re.sub(r"\d+", "N", text[last:]))
    return f"{side}|{msg_type}|{''.join(parts)}"


WORDING = [
    (re.compile(r"\b(?:XHTML|SVG|MathML) element “"), "element “"),
    (re.compile(r"^Element “"), "element “"),
    (re.compile(r"as child of element “"), "as child of “"),
    (re.compile(r" \(Suppressing further errors from this subtree\.\)"), ""),
    (re.compile(r"(for attribute “[^”]*” on element “[^”]*”):.*\Z", re.S), r"\1."),
    (re.compile(r"^Attribute “id” declares a duplicate ID value (“[^”]*”)\.$"), r"Duplicate ID \1."),
]


def norm(text):
    for rx, repl in WORDING:
        text = rx.sub(repl, text)
    return text


CATEGORIES = [
    # Rust reads XML with the HTML tokenizer: HTML-only syntax checks, no entity decoding in raw text
    # (&amp; / &lt; in <style> reach the CSS checker as is: "CSS: “amp”: Parse Error.").
    ("xml-parser", r"Bogus comment|not mappable to XML|after the first N bytes|^Saw |Stray |End tag|"
                   r"Self-closing|CSS: (“[^”]*”: )?Parse Error|CSS: Unrecognized\.$"),
    # Java: the RELAX NG schema (xhtml5-all.rnc) and its datatypes; Rust: partial hand rules.
    ("schema", r"not allowed as child|not allowed on element|is missing required attribute|"
               r"missing one or more of the following|missing a required instance|missing a required child|"
               r"^Bad value|cannot be used as an ID|not allowed in this context|"
               r"Text not allowed|Duplicate ID|first occurrence of the ID"),
]


def category(sig):
    _, msg_type, text = sig.split("|", 2)
    if text == "Too many messages.":
        return "other"
    if msg_type == "error/fatal":
        return "xml-parser"  # Java's XML parser stops (e.g. "Unmatched low surrogate."); Rust does not
    for name, rx in CATEGORIES:
        if re.search(rx, text):
            return name
    return "hand-rule"


def reportable(msgs):
    return [m for m in msgs if m.get("type") != "info" or m.get("subType") == "warning"]


def mtype(m):
    return m.get("type", "error") + (f"/{m['subType']}" if m.get("subType") else "")


def pos(m):
    return (m.get("lastLine"), m.get("firstColumn"), m.get("lastColumn"))


def full(m):
    return (mtype(m), m.get("message", "")) + pos(m)


def clip(text, n=240):
    return text if len(text) <= n else text[:n] + "…"


def fmt(m):
    if m is None:
        return "(nothing)"
    return f"{mtype(m)} L{m.get('lastLine')}:{m.get('firstColumn')}-{m.get('lastColumn')} {clip(m.get('message', ''))}"


def counterpart(msgs, m):
    """A message of the other side on the same line, to show next to the example."""
    same_line = [x for x in msgs if x.get("lastLine") == m.get("lastLine")]
    return same_line[0] if same_line else None


def load_index():
    idx = {}
    path = CORPUS / "index.tsv"
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines():
            f = line.split("\t")
            idx[f[0]] = f[1]
    return idx


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(HERE / "results" / "report.md"))
    ap.add_argument("--json", default=str(HERE / "results" / "groups.json"))
    args = ap.parse_args()
    urls = load_index()

    files = sorted(RESULTS.glob("[0-9]*.json"), key=lambda p: int(p.stem))
    stats = collections.Counter()
    groups = collections.defaultdict(lambda: {"pages": set(), "count": 0, "example": None})
    pos_groups = collections.defaultdict(lambda: {"pages": set(), "count": 0, "example": None})
    page_cats = collections.Counter()
    wording = collections.defaultdict(lambda: {"pages": set(), "count": 0, "example": None})
    failed = []
    for path in files:
        r = json.loads(path.read_text(encoding="utf-8"))
        page = path.stem
        if r["java"]["error"] or r["rust"]["error"]:
            failed.append((page, r["java"]["error"], r["rust"]["error"]))
            continue
        stats["checked"] += 1
        stats["java_ms"] += r["java"]["ms"]
        stats["rust_ms"] += r["rust"]["ms"]
        j, rs = reportable(r["java"]["messages"]), reportable(r["rust"]["messages"])
        stats["java_msgs"] += len(j)
        stats["rust_msgs"] += len(rs)
        jt = {m["message"]: m for m in j}
        rt = {m["message"]: m for m in rs}
        jn = {norm(t): m for t, m in jt.items()}
        rn = {norm(t): m for t, m in rt.items()}
        stats["wording_match"] += jn.keys() == rn.keys()
        stats["too_many"] += any(m["message"] == "Too many messages." for m in j + rs)
        cats = frozenset(category(signature(side, mtype(m), t))
                         for side, mine, other in (("java_only", jn, rn), ("rust_only", rn, jn))
                         for t, m in mine.items() if t not in other)
        page_cats[cats] += 1
        for side, mine, other in (("java_only", jt, rn), ("rust_only", rt, jn)):
            for text in mine.keys() - (rt.keys() if side == "java_only" else jt.keys()):
                if norm(text) in other:
                    g = wording[signature(side, mtype(mine[text]), text)]
                    g["pages"].add(page)
                    g["count"] += 1
                    if g["example"] is None:
                        o = other[norm(text)]
                        g["example"] = (page, *((clip(text), clip(o["message"])) if side == "java_only" else (clip(o["message"]), clip(text))))
        text_match = jt.keys() == rt.keys()
        strict = collections.Counter(map(full, j)) == collections.Counter(map(full, rs))
        stats["text_match"] += text_match
        stats["strict_match"] += strict
        stats["position_only"] += text_match and not strict
        stats["java_valid"] += not any(m.get("type") == "error" for m in j)
        stats["rust_valid"] += not any(m.get("type") == "error" for m in rs)
        for side, mine, other, other_list in (("java_only", jn, rn, rs), ("rust_only", rn, jn, j)):
            for text in mine.keys() - other.keys():
                m = mine[text]
                g = groups[signature(side, mtype(m), text)]
                g["pages"].add(page)
                g["count"] += 1
                if g["example"] is None:
                    c = counterpart(other_list, m)
                    g["example"] = (page, *((fmt(m), fmt(c)) if side == "java_only" else (fmt(c), fmt(m))))
        # Same text on both sides, different positions.
        jpos, rpos = collections.defaultdict(collections.Counter), collections.defaultdict(collections.Counter)
        for msgs, into in ((j, jpos), (rs, rpos)):
            for m in msgs:
                into[norm(m["message"])][pos(m)] += 1
        for text in jn.keys() & rn.keys():
            jp, rp = jpos[text], rpos[text]
            if jp == rp:
                continue
            g = pos_groups[signature("position", mtype(jn[text]), text)]
            g["pages"].add(page)
            g["count"] += 1
            if g["example"] is None:
                jl = sorted(jp.elements(), key=str)
                rl = sorted(rp.elements(), key=str)
                g["example"] = (page, f"{clip(text)} at {jl[:4]}{' …' if len(jl) > 4 else ''} ({len(jl)})",
                                f"at {rl[:4]}{' …' if len(rl) > 4 else ''} ({len(rl)})")

    n = stats["checked"]
    pct = lambda k: f"{stats[k]} ({100 * stats[k] / n:.1f}%)" if n else "0"
    out = [
        f"Results: {len(files)} files, {n} checked by both, {len(failed)} failed.",
        f"- text match (oracle_diff metric): {pct('text_match')}",
        f"- strict match (text + type + positions): {pct('strict_match')}",
        f"- position-only diff (texts equal, positions differ): {pct('position_only')}",
        f"- wording match (texts equal after norm(), positions ignored): {pct('wording_match')}",
        f"- valid (no errors): Java {stats['java_valid']}, Rust {stats['rust_valid']}",
        f"- reportable messages: Java {stats['java_msgs']}, Rust {stats['rust_msgs']}",
        f"- wall time: Java {stats['java_ms'] / 1000:.0f} s, Rust {stats['rust_ms'] / 1000:.0f} s",
        "",
    ]
    out.append(f"Pages that hit \"Too many messages.\" on either side (diff truncated): {stats['too_many']}")
    out.append("")
    out.append("Pages by the set of categories in their content diff (after norm()):")
    out.append("")
    out.append("| pages | categories |")
    out.append("|---:|---|")
    for cats, k in page_cats.most_common():
        out.append(f"| {k} | {' + '.join(sorted(cats)) or '(none: wording/position only)'} |")
    out.append("")
    if failed:
        out.append("Failed pages:")
        out += [f"- {p}: java={je} rust={re_}" for p, je, re_ in failed]
        out.append("")
    ranked = sorted(groups.items(), key=lambda kv: (-len(kv[1]["pages"]), kv[0]))
    out.append(f"Content groups: {len(ranked)} (java_only {sum(1 for s, _ in ranked if s.startswith('java'))}, "
               f"rust_only {sum(1 for s, _ in ranked if s.startswith('rust'))})")
    out.append("")
    by_cat = collections.Counter()
    for sig, g in ranked:
        by_cat[category(sig)] += g["count"]
    out.append("Messages per category: " + ", ".join(f"{k} {v}" for k, v in by_cat.most_common()))
    out.append("")
    out.append("| pages | count | category | signature | example |")
    out.append("|---:|---:|---|---|---|")
    for sig, g in ranked:
        page, jm, rm = g["example"]
        out.append(f"| {len(g['pages'])} | {g['count']} | {category(sig)} | `{sig}` | {page}: Java: {jm} / Rust: {rm} |".replace("\n", " "))
    out.append("")
    wranked = sorted(wording.items(), key=lambda kv: (-len(kv[1]["pages"]), kv[0]))
    out.append(f"Wording groups (raw text differs, same after norm()): {len(wranked)}")
    out.append("")
    out.append("| pages | count | signature | example Java / Rust |")
    out.append("|---:|---:|---|---|")
    for sig, g in wranked:
        page, jm, rm = g["example"]
        out.append(f"| {len(g['pages'])} | {g['count']} | `{sig}` | {page}: {jm} / {rm} |".replace("\n", " "))
    out.append("")
    pranked = sorted(pos_groups.items(), key=lambda kv: (-len(kv[1]["pages"]), kv[0]))
    out.append(f"Position groups (same text on both sides, other lastLine/firstColumn/lastColumn): {len(pranked)}")
    out.append("")
    out.append("| pages | count | signature | example (line, firstColumn, lastColumn) |")
    out.append("|---:|---:|---|---|")
    for sig, g in pranked:
        page, jm, rm = g["example"]
        out.append(f"| {len(g['pages'])} | {g['count']} | `{sig}` | {page}: Java {jm} / Rust {rm} |".replace("\n", " "))
    pathlib.Path(args.out).write_text("\n".join(out) + "\n", encoding="utf-8")
    dump = {
        "stats": dict(stats), "failed": failed,
        "wording_groups": [{"signature": s, "pages": len(g["pages"]), "count": g["count"], "example": g["example"]}
                           for s, g in sorted(wording.items(), key=lambda kv: -len(kv[1]["pages"]))],
        "groups": [{"signature": s, "category": category(s), "pages": len(g["pages"]), "count": g["count"], "example": g["example"],
                    "page_ids": sorted(g["pages"], key=int)} for s, g in ranked],
        "position_groups": [{"signature": s, "pages": len(g["pages"]), "count": g["count"], "example": g["example"],
                             "page_ids": sorted(g["pages"], key=int)} for s, g in pranked],
        "urls": {p: urls.get(p) for p in {x for _, g in ranked for x in g["pages"]}},
    }
    pathlib.Path(args.json).write_text(json.dumps(dump, ensure_ascii=False, indent=1), encoding="utf-8")
    print("\n".join(out[:9]))
    print(f"{len(ranked)} content groups, {len(pranked)} position groups -> {args.out}")


if __name__ == "__main__":
    main()
