"""Diff vnu-rs against Java v.Nu on the SVG corpus (image/svg+xml).

Java: POST each file to JAVA_VNU_URL (default the :8899 oracle) as image/svg+xml, at most 4 at once.
      Answers are cached in out/java.json; --refresh-java asks again.
Rust: target/release/vnu --svg --format json on batches of files (build it first).
Compared like crates/vnu-oracle and scripts/real_diff: errors and warnings only (plain infos
such as the preset line are dropped). A file is an exact match when both sides give the same
multiset of (type, subType, message, lastLine, lastColumn); a text match ignores positions.

Usage: uv run --with "psycopg[binary]" python scripts/xml_diff/svg/diff.py [--kinds upstream,edge,real,raw]
Writes out/results.json (per file) and out/groups.json (mismatch groups by page count).
"""
import argparse
import collections
import concurrent.futures
import json
import os
import pathlib
import subprocess
import sys
import urllib.request

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CORPUS = HERE / "corpus"
OUT = HERE / "out"
JAVA_URL = os.environ.get("JAVA_VNU_URL", "http://127.0.0.1:8899/?out=json")
RUST_BIN = ROOT / "target/release/vnu"
BATCH = 200

# Same grouping as real_diff; run.py imports db, so psycopg must be installed.
sys.path.insert(0, str(ROOT / "scripts/real_diff"))
from run import signature  # noqa: E402


def java_check(path):
    req = urllib.request.Request(
        JAVA_URL, data=path.read_bytes(), method="POST",
        headers={"Content-Type": "image/svg+xml; charset=utf-8"},
    )
    try:
        with urllib.request.urlopen(req, timeout=60) as resp:
            return json.loads(resp.read().decode("utf-8", errors="replace")).get("messages", [])
    except Exception as e:
        return [{"type": "harness-error", "message": f"{type(e).__name__}: {e}"}]


def rust_check(paths):
    out = {}
    for i in range(0, len(paths), BATCH):
        batch = paths[i:i + BATCH]
        proc = subprocess.run(
            [str(RUST_BIN), "--svg", "--format", "json", "--exit-zero-always", *map(str, batch)],
            capture_output=True, text=True,
        )
        report = json.loads(proc.stdout or proc.stderr)
        by_url = collections.defaultdict(list)
        for m in report.get("messages", []):
            by_url[m.get("url", "")].append(m)
        for p in batch:
            out[str(p.relative_to(CORPUS))] = by_url.get(f"file:{p}", [])
    return out


def kind_of(m):
    return m.get("type", "error") + (f"/{m['subType']}" if m.get("subType") else "")


def reportable(messages):
    return [m for m in messages if m.get("type") != "info" or m.get("subType") == "warning"]


def keys(messages, with_pos):
    return collections.Counter(
        (kind_of(m), m.get("message", "")) + ((m.get("lastLine"), m.get("lastColumn")) if with_pos else ())
        for m in reportable(messages)
    )


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--kinds", default="upstream,edge,real,raw")
    ap.add_argument("--refresh-java", action="store_true")
    args = ap.parse_args()
    kinds = args.kinds.split(",")
    paths = sorted(p for k in kinds for p in (CORPUS / k).glob("*.svg"))
    rels = [str(p.relative_to(CORPUS)) for p in paths]
    OUT.mkdir(exist_ok=True)

    cache_file = OUT / "java.json"
    java = {} if args.refresh_java or not cache_file.exists() else json.loads(cache_file.read_text())
    todo = [p for p, r in zip(paths, rels) if r not in java]
    with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
        for n, (rel, msgs) in enumerate(zip(
            (str(p.relative_to(CORPUS)) for p in todo), pool.map(java_check, todo)
        ), 1):
            java[rel] = msgs
            if n % 250 == 0:
                print(f"java {n}/{len(todo)}", flush=True)
    cache_file.write_text(json.dumps(java, ensure_ascii=False))
    rust = rust_check(paths)

    results, groups = [], {}
    totals = collections.defaultdict(collections.Counter)
    for rel in rels:
        kind = rel.split("/")[0]
        j, r = java[rel], rust[rel]
        harness = [m["message"] for m in j if m.get("type") == "harness-error"]
        exact = not harness and keys(j, True) == keys(r, True)
        text = not harness and keys(j, False) == keys(r, False)
        t = totals[kind]
        t["files"] += 1
        t["exact"] += exact
        t["text"] += text
        t["harness_error"] += bool(harness)
        t["java_valid"] += not any(m.get("type") in ("error", "non-document-error") for m in j)
        t["rust_valid"] += not any(m.get("type") in ("error", "non-document-error") for m in r)
        jk, rk = keys(j, False), keys(r, False)
        diffs = [("java_only", k) for k in jk - rk] + [("rust_only", k) for k in rk - jk]
        if text and not exact:
            diffs = [("position", k) for k in jk]
        for side, (mtype, msg) in diffs:
            sig = signature(side, mtype, msg)
            g = groups.setdefault(sig, {"signature": sig, "pages": set(), "kinds": collections.Counter(),
                                        "example": rel})
            if rel not in g["pages"]:
                g["pages"].add(rel)
                g["kinds"][kind] += 1
        results.append({"file": rel, "exact": exact, "text": text, "java": reportable(j), "rust": reportable(r)})

    ordered = sorted(groups.values(), key=lambda g: (-len(g["pages"]), g["signature"]))
    for g in ordered:
        g["count"] = len(g.pop("pages"))
        g["kinds"] = dict(g["kinds"])
    (OUT / "results.json").write_text(json.dumps(results, ensure_ascii=False, indent=1))
    (OUT / "groups.json").write_text(json.dumps(ordered, ensure_ascii=False, indent=1))
    (OUT / "totals.json").write_text(json.dumps(totals, indent=1))

    for kind, t in totals.items():
        print(f"{kind:9} files={t['files']:5} exact={t['exact']:5} ({100 * t['exact'] / t['files']:.1f}%) "
              f"text={t['text']:5} java_valid={t['java_valid']} rust_valid={t['rust_valid']} "
              f"harness_err={t['harness_error']}")
    print(f"{len(ordered)} groups; top 25:")
    for g in ordered[:25]:
        print(f"{g['count']:5}  {g['signature'][:160]}  e.g. {g['example']}")


if __name__ == "__main__":
    main()
