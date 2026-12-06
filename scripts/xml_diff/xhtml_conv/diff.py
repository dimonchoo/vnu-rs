"""Diff vnu-rs against Java v.Nu on XHTML (Content-Type application/xhtml+xml).

Sources (see convert.py): corpus/oracle-conv, corpus/upstream-html-conv, corpus/oracle-conv-selfclose
and validator-upstream/tests/xhtml/**/*.xhtml in place (upstream-xhtml).

Two comparisons per file:
  text  like crates/vnu-oracle compare(): the set of message texts of errors and warnings
        (infos without subType warning are ignored).
  full  the multiset of (type/subType, message, lastLine, firstColumn, lastColumn) of errors and
        warnings: counts and positions must match too.

Writes out/results.jsonl (raw messages) and out/summary.json (totals and groups).
Each is done on raw texts and on "norm" texts (Java's XML-mode wording removed, see norm()).
Groups come from the norm level and use scripts/real_diff/run.py signature(): side | type | text
with values replaced. A "pos" group is a message both sides report with the same text but other
counts/positions. `--from-results` regroups out/results.jsonl without querying the validators.

Run from the repo root (Java oracle on :8899, max 4 requests at a time):
  cargo build --release -p vnu-cli
  python3 scripts/xml_diff/xhtml_conv/diff.py
"""

import collections
import concurrent.futures
import json
import os
import pathlib
import re
import socket
import subprocess
import sys
import time
import urllib.parse
import urllib.request

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]

UPSTREAM = pathlib.Path("/Users/dmytrobuhaiov/DevTools/validator-upstream/tests")
JAVA_URL = os.environ.get("JAVA_VNU_URL", "http://127.0.0.1:8899/?out=json")
JAVA_HOST = urllib.parse.urlsplit(JAVA_URL).netloc
CONTENT_TYPE = "application/xhtml+xml; charset=utf-8"
JAVA_WORKERS = 4
TIMEOUT = 60

# Copied from scripts/real_diff/run.py (which needs psycopg to import): same group keys.
QUOTED = re.compile(r"“([^”]*)”")
IDENT = re.compile(r"[A-Za-z][A-Za-z0-9:_=-]{0,40}")


def signature(side, msg_type, text):
    """Group key: element/attribute names stay, values, ids, URLs and numbers become placeholders."""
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


def post(url, body):
    req = urllib.request.Request(
        url, data=body, method="POST",
        headers={"Content-Type": CONTENT_TYPE, "Host": JAVA_HOST},
    )
    with urllib.request.urlopen(req, timeout=TIMEOUT) as resp:
        return json.loads(resp.read().decode("utf-8", errors="replace")).get("messages", [])


def start_rust():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]
    proc = subprocess.Popen(
        [str(ROOT / "target/release/vnu"), "--server", str(port)],
        cwd=ROOT, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    )
    url = f"http://127.0.0.1:{port}/?out=json"
    for _ in range(50):
        try:
            post(url, b"<html xmlns='http://www.w3.org/1999/xhtml'/>")
            return proc, url
        except OSError:
            time.sleep(0.2)
    proc.kill()
    raise SystemExit("vnu-rs server did not start")


def kind(m):
    return m.get("type", "error") + (f"/{m['subType']}" if m.get("subType") else "")


def reportable(msgs):
    return [m for m in msgs if m.get("type") != "info" or m.get("subType") == "warning"]


# Java names elements by namespace in XML mode ("XHTML element “p”", "SVG element “path”"),
# adds "(Suppressing further errors from this subtree.)" and datatype details after "Bad value …:".
# The "norm" level drops these so groups show what each side checks, not how it words it.
NS_ELEMENT = re.compile(r"\b(?:(?:XHTML|SVG|MathML) )?[Ee]lement “")
SUPPRESS = " (Suppressing further errors from this subtree.)"
BAD_VALUE = re.compile(r"^(Bad value “.*?” for attribute “[^”]*” on “[^”]*”)[.:].*$", re.S)


def norm(text):
    text = NS_ELEMENT.sub("“", text.replace(SUPPRESS, ""))
    return BAD_VALUE.sub(r"\1.", text)


def compare(java, rust, text_of=lambda t: t):
    """Return (text_equal, full_equal, groups) where groups is a set of signatures for this file."""
    jr, rr = reportable(java), reportable(rust)
    jt = {text_of(m.get("message", "")): kind(m) for m in jr}
    rt = {text_of(m.get("message", "")): kind(m) for m in rr}
    groups = set()
    for text in jt.keys() - rt.keys():
        groups.add(signature("java-only", jt[text], text))
    for text in rt.keys() - jt.keys():
        groups.add(signature("rust-only", rt[text], text))

    def full_key(m):
        return (kind(m), text_of(m.get("message", "")), m.get("lastLine"), m.get("firstColumn"), m.get("lastColumn"))

    jf, rf = collections.Counter(map(full_key, jr)), collections.Counter(map(full_key, rr))
    for key in (jf - rf) + (rf - jf):
        if key[1] in jt and key[1] in rt:
            groups.add(signature("pos", key[0], key[1]))
    return jt.keys() == rt.keys(), jf == rf, groups


def sources():
    out = {}
    for name in ("oracle-conv", "upstream-html-conv", "oracle-conv-selfclose"):
        out[name] = sorted((HERE / "corpus" / name).glob("*.xhtml"))
    out["upstream-xhtml"] = sorted((UPSTREAM / "xhtml").rglob("*.xhtml"))
    return out


def label(source, path):
    if source == "upstream-xhtml":
        return path.relative_to(UPSTREAM).as_posix()
    return f"{source}/{path.name}"


def main():
    out_dir = HERE / "out"
    out_dir.mkdir(exist_ok=True)
    if "--from-results" in sys.argv:  # regroup the last run without querying the validators
        rows = [json.loads(line) for line in (out_dir / "results.jsonl").open()]
    else:
        rows = query_all()
        with (out_dir / "results.jsonl").open("w") as f:
            for row in rows:
                f.write(json.dumps(row, ensure_ascii=False) + "\n")
    summarize(rows, out_dir)


def query_all():
    proc, rust_url = start_rust()
    rows = []
    try:
        jobs = [(s, p) for s, files in sources().items() for p in files]
        with concurrent.futures.ThreadPoolExecutor(JAVA_WORKERS) as pool:
            def run(job):
                source, path = job
                body = path.read_bytes()
                row = {"source": source, "file": label(source, path)}
                try:
                    row["java"] = post(JAVA_URL, body)
                    row["rust"] = post(rust_url, body)
                except Exception as e:  # noqa: BLE001
                    row["error"] = f"{type(e).__name__}: {e}"[:300]
                return row
            for i, row in enumerate(pool.map(run, jobs), 1):
                rows.append(row)
                if i % 200 == 0:
                    print(f"{i}/{len(jobs)}", flush=True)
    finally:
        proc.kill()
    return rows


def summarize(rows, out_dir):
    summary = {}
    for source in dict.fromkeys(r["source"] for r in rows):
        srows = [r for r in rows if r["source"] == source]
        totals = {"files": len(srows), "errors": 0, "text_equal": 0, "full_equal": 0,
                  "norm_text_equal": 0, "norm_full_equal": 0, "java_preset_info_missing_in_rust": 0}
        groups = collections.defaultdict(list)
        examples = {}
        for r in srows:
            if "error" in r:
                totals["errors"] += 1
                continue
            text_eq, full_eq, _ = compare(r["java"], r["rust"])
            totals["text_equal"] += text_eq
            totals["full_equal"] += full_eq
            text_eq, full_eq, sigs = compare(r["java"], r["rust"], norm)
            totals["norm_text_equal"] += text_eq
            totals["norm_full_equal"] += full_eq
            has_preset = lambda msgs: any(m.get("message", "").startswith("Using the preset") for m in msgs)  # noqa: E731
            totals["java_preset_info_missing_in_rust"] += has_preset(r["java"]) and not has_preset(r["rust"])
            for sig in sigs:
                groups[sig].append(r["file"])
                examples.setdefault(sig, r)
        checked = totals["files"] - totals["errors"]
        for k in ("text_equal", "full_equal", "norm_text_equal", "norm_full_equal"):
            totals[k + "_pct"] = round(100 * totals[k] / checked, 1) if checked else 0.0
        summary[source] = {
            "totals": totals,
            "groups": [
                {"signature": sig, "count": len(files), "example": files[0],
                 "java": example_msgs(examples[sig]["java"]), "rust": example_msgs(examples[sig]["rust"])}
                for sig, files in sorted(groups.items(), key=lambda kv: (-len(kv[1]), kv[0]))
            ],
        }
        t = totals
        print(f"{source}: {t['files']} files, {t['errors']} errors, text {t['text_equal']} ({t['text_equal_pct']}%), "
              f"full {t['full_equal']} ({t['full_equal_pct']}%), norm text {t['norm_text_equal']} "
              f"({t['norm_text_equal_pct']}%), norm full {t['norm_full_equal']} ({t['norm_full_equal_pct']}%), "
              f"groups {len(groups)}")
    (out_dir / "summary.json").write_text(json.dumps(summary, indent=1, ensure_ascii=False) + "\n")


def example_msgs(msgs):
    return [f"{kind(m)} L{m.get('lastLine')}:{m.get('firstColumn')}-{m.get('lastColumn')} {m.get('message', '')}"
            for m in reportable(msgs)]


if __name__ == "__main__":
    main()
