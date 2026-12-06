"""Diff Java v.Nu vs vnu-rs on corpus/ (XHTML and SVG, XML-level cases).

Usage: python3 diff.py [--no-build]
Java: POST raw bytes to JAVA_VNU_URL (default the :8899 oracle) as application/xhtml+xml or
image/svg+xml with charset=utf-8, 4 requests at a time.
Rust: target/release/vnu --format json, .xhtml files by extension (CheckMode::Xhtml), .svg files
with --svg (CheckMode::Svg); the server has no SVG mode (image/svg+xml falls back to HTML).
Writes out/results.json (per file) and out/groups.md (grouped diffs).

Compare: like crates/vnu-oracle, errors and warnings only (infos without subType warning are
dropped). A file is an exact match when the multisets of (type/subType, lastLine, lastColumn,
message) are equal; a text match when the sets of message texts are equal (the oracle rule).
"""
import argparse
import collections
import concurrent.futures
import json
import os
import pathlib
import re
import subprocess
import urllib.request

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CORPUS = HERE / "corpus"
OUT = HERE / "out"
JAVA_URL = os.environ.get("JAVA_VNU_URL", "http://127.0.0.1:8899/?out=json")
CONTENT_TYPE = {"xhtml": "application/xhtml+xml; charset=utf-8", "svg": "image/svg+xml; charset=utf-8"}


def java(path):
    req = urllib.request.Request(
        JAVA_URL, data=path.read_bytes(), method="POST",
        headers={"Content-Type": CONTENT_TYPE[path.suffix[1:]]},
    )
    with urllib.request.urlopen(req, timeout=60) as resp:
        return json.loads(resp.read().decode("utf-8"))["messages"]


def rust(kind, paths):
    """One CLI run per kind; messages come back tagged with file: URLs."""
    args = [str(ROOT / "target/release/vnu"), "--format", "json", "--exit-zero-always"]
    if kind == "svg":
        args.append("--svg")
    proc = subprocess.run(args + [str(p) for p in paths], capture_output=True)
    data = json.loads(proc.stdout.decode("utf-8") or proc.stderr.decode("utf-8"))
    by_file = collections.defaultdict(list)
    for m in data["messages"]:
        url = m.pop("url", "")
        by_file[pathlib.Path(url.removeprefix("file:")).name].append(m)
    return by_file


def reportable(messages):
    return [m for m in messages if m.get("type") != "info" or m.get("subType") == "warning"]


def mtype(m):
    return m.get("type", "error") + (f"/{m['subType']}" if m.get("subType") else "")


def key(m):
    return (mtype(m), m.get("lastLine"), m.get("lastColumn"), m.get("message", ""))


# Same grouping rule as scripts/real_diff/run.py signature(): names stay, values become "…".
QUOTED = re.compile(r"“([^”]*)”")
IDENT = re.compile(r"[A-Za-z][A-Za-z0-9:_=-]{0,40}")


def signature(side, msg_type, text):
    # XML parser messages: the found/expected character and code points are values too.
    text = re.sub(r"\((found|expected) “[^”]*”\)", r"(\1 “…”)", text)
    text = re.sub(r"U\+[0-9A-Fa-f]+", "U+X", text)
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


HTML_TOKENIZER = (
    "Saw “", "Bogus comment", "Garbage after", "End tag", "Bad character", "No digits",
    "Character reference", "Named character reference", "Quote ", "A slash", "End of file",
    "Stray ", "The document has no root element", "Duplicate attribute", "not mappable to XML",
    "Unclosed element", "Unclosed elements", "Non-space characters", "Attribute value missing",
    "Expected a public identifier", "Almost standards", "Quirky doctype", "Obsolete doctype",
    "Legacy doctype", "Missing space", "Unquoted attribute", "Element name", "Attribute name",
    "Bad start tag", "Self-closing syntax", "Text after", "Forbidden code point", "Astral non-character",
    "Character reference outside", "Malformed", "is not a legal", "Premature end of comment",
    "Consecutive hyphens", "Unexpected", "Comment", "CDATA", "Lone surrogate",
)
V_NU_GLUE = ("XML document with no namespace", "Cannot find preset", "not an appropriate Content-Type",
             "Using the preset", "Consider adding a “lang”", "xml-stylesheet", "Error reading")
SCHEMA = ("not allowed", "missing required", "completely-unknown", "Bad value", "missing a required",
          "is missing one or more", "must not", "must have", "not appear", "Attribute “")


def category(side, mt, text):
    """xml-parser: well-formedness/encoding (Java Ælfred2, or Rust's HTML tokenizer standing in);
    schema: RELAX NG content model/attributes; hand-rule: v.Nu glue and checkers."""
    if mt == "error/fatal" or "encoding" in text or "control character" in text or text.startswith("Saw a "):
        return "xml-parser"
    if any(t in text for t in V_NU_GLUE):
        return "hand-rule"
    if any(t in text for t in SCHEMA):
        return "schema"
    if side == "rust-only" and any(t in text for t in HTML_TOKENIZER):
        return "xml-parser"
    return "other"


def compare(name, jmsgs, rmsgs):
    j, r = reportable(jmsgs), reportable(rmsgs)
    jk, rk = collections.Counter(map(key, j)), collections.Counter(map(key, r))
    missing = list((jk - rk).elements())  # Java only
    extra = list((rk - jk).elements())    # Rust only
    # Same type and text, other position: one "pos" item instead of a missing + extra pair.
    pos = []
    for mk in list(missing):
        for ek in extra:
            if mk[0] == ek[0] and mk[3] == ek[3]:
                pos.append((mk, ek))
                missing.remove(mk)
                extra.remove(ek)
                break
    return {
        "file": name,
        "exact": not missing and not extra and not pos,
        "text_match": {m["message"] for m in j} == {m["message"] for m in r},
        "java_fatal": any(m.get("subType") == "fatal" for m in j),
        "java_valid": not any(m.get("type") == "error" for m in jmsgs),
        "rust_valid": not any(m.get("type") in ("error", "non-document-error") for m in rmsgs),
        "missing": missing, "extra": extra, "pos": pos,
        "java": jmsgs, "rust": rmsgs,
    }


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--no-build", action="store_true")
    args = ap.parse_args()
    if not args.no_build:
        subprocess.run(["cargo", "build", "--release", "-p", "vnu-cli"], cwd=ROOT, check=True)
    files = {kind: sorted((CORPUS / kind).glob(f"*.{kind}")) for kind in ("xhtml", "svg")}
    all_files = files["xhtml"] + files["svg"]
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        java_out = dict(zip((f"{p.parent.name}/{p.name}" for p in all_files), pool.map(java, all_files)))
    results = []
    for kind, paths in files.items():
        rust_out = rust(kind, paths)
        for p in paths:
            name = f"{kind}/{p.name}"
            results.append(compare(name, java_out[name], rust_out.get(p.name, [])))
    OUT.mkdir(exist_ok=True)
    (OUT / "results.json").write_text(json.dumps(results, ensure_ascii=False, indent=1))
    write_groups(results)


def write_groups(results):
    groups = collections.defaultdict(list)  # signature -> [(file, java msg, rust msg)]
    for res in results:
        seen = set()
        for k in res["missing"]:
            sig = signature("java-only", k[0], k[3])
            if sig not in seen:
                seen.add(sig)
                groups[sig].append((res["file"], k, None))
        for k in res["extra"]:
            sig = signature("rust-only", k[0], k[3])
            if sig not in seen:
                seen.add(sig)
                groups[sig].append((res["file"], None, k))
        for jk, rk in res["pos"]:
            sig = signature("position", jk[0], jk[3])
            if sig not in seen:
                seen.add(sig)
                groups[sig].append((res["file"], jk, rk))
    lines = []
    for kind in ("xhtml", "svg", ""):
        sub = [r for r in results if r["file"].startswith(kind)]
        label = kind or "all"
        exact = sum(r["exact"] for r in sub)
        text = sum(r["text_match"] for r in sub)
        fatal = [r for r in sub if r["java_fatal"]]
        lines.append(
            f"- {label}: {len(sub)} files, exact {exact} ({exact * 100 / len(sub):.1f}%), "
            f"text-only {text} ({text * 100 / len(sub):.1f}%), Java fatal in {len(fatal)} "
            f"(exact {sum(r['exact'] for r in fatal)}), validity agrees "
            f"{sum(r['java_valid'] == r['rust_valid'] for r in sub)}"
        )
    cats = collections.Counter()
    for sig, items in groups.items():
        side, mt, text = sig.split("|", 2)
        cats[category(side, mt, text)] += len(items)
    lines.append("- diff items by category (group x file): " + ", ".join(f"{k} {v}" for k, v in cats.most_common()))
    lines.append("")
    for sig, items in sorted(groups.items(), key=lambda kv: (-len(kv[1]), kv[0])):
        f, jk, rk = items[0]
        side, mt, text = sig.split("|", 2)
        lines.append(f"### {len(items)} | {category(side, mt, text)} | {sig}")
        lines.append(f"- e.g. `{f}`" + (f" ({len(items)} files: " + ", ".join(i[0].split('/')[1] for i in items[1:6]) + (" …" if len(items) > 6 else "") + ")" if len(items) > 1 else ""))
        if jk:
            lines.append(f"- Java: {jk[0]} {jk[1]}:{jk[2]} {jk[3]}")
        if rk:
            lines.append(f"- Rust: {rk[0]} {rk[1]}:{rk[2]} {rk[3]}")
        lines.append("")
    (OUT / "groups.md").write_text("\n".join(lines))
    print("\n".join(lines[:4]))
    print(f"groups: {len(groups)}")


if __name__ == "__main__":
    main()
