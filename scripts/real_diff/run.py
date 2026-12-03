"""Validate every stored page with Java v.Nu and vnu-rs, store results, mismatches and groups.

Usage: run.py [--note TEXT] [--workers 4] [--limit N]
Java: JAVA_VNU_URL (default the :8899 oracle container, `make oracle-up`).
Rust: RUST_VNU_URL, or else this script builds vnu-cli from HEAD and starts `vnu --server` on a free port.
"""
import argparse
import concurrent.futures
import json
import os
import pathlib
import re
import socket
import subprocess
import time
import urllib.parse
import urllib.request

import db

ROOT = pathlib.Path(__file__).resolve().parents[2]
JAVA_URL = os.environ.get("JAVA_VNU_URL", "http://127.0.0.1:8899/?out=json")
JAVA_HOST = urllib.parse.urlsplit(JAVA_URL).netloc
TIMEOUT = 60


def validate(endpoint, html):
    """POST like scripts/audit_site.py. Returns (messages, ms, error)."""
    req = urllib.request.Request(
        endpoint,
        data=html.encode("utf-8"),
        # Java's reader cuts text where Jetty's 8192-byte network buffers end, and
        # the first one also holds the request head: send both validators the
        # same head, whatever port vnu-rs listens on.
        headers={"Content-Type": "text/html; charset=utf-8", "Host": JAVA_HOST},
        method="POST",
    )
    t0 = time.perf_counter()
    try:
        with urllib.request.urlopen(req, timeout=TIMEOUT) as resp:
            body = resp.read()
        ms = int((time.perf_counter() - t0) * 1000)
        msgs = json.loads(body.decode("utf-8", errors="replace")).get("messages", [])
    except Exception as e:
        return None, None, f"{type(e).__name__}: {e}"[:500]
    # The document was not checked (e.g. Java's "Resource size exceeds limit.").
    io_errors = [m.get("message", "") for m in msgs if m.get("type") == "non-document-error"]
    if io_errors:
        return msgs, ms, "non-document-error: " + "; ".join(io_errors)[:480]
    return msgs, ms, None


def reportable(messages):
    """Same filter as crates/vnu-oracle compare(): errors and warnings, not plain infos; keyed by text."""
    out = {}
    for m in messages:
        if m.get("type") != "info" or m.get("subType") == "warning":
            t = m.get("type", "error") + (f"/{m['subType']}" if m.get("subType") else "")
            out.setdefault(m.get("message", ""), t)
    return out


QUOTED = re.compile(r"“([^”]*)”")
IDENT = re.compile(r"[A-Za-z][A-Za-z0-9:_=-]{0,40}")  # names and role=x selectors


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


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def start_rust():
    subprocess.run(["cargo", "build", "--release", "-p", "vnu-cli"], cwd=ROOT, check=True)
    port = free_port()
    proc = subprocess.Popen(
        [str(ROOT / "target/release/vnu"), "--server", str(port)],
        cwd=ROOT, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    )
    url = f"http://127.0.0.1:{port}/?out=json"
    for _ in range(50):
        if validate(url, "<!doctype html><title>t</title>")[2] is None:
            return proc, url
        time.sleep(0.2)
    proc.kill()
    raise SystemExit("vnu-rs server did not start")


def git_sha():
    sha = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    dirty = subprocess.run(["git", "diff", "--quiet", "HEAD", "--", "crates"], cwd=ROOT).returncode
    return sha + ("-dirty" if dirty else "")


def check_page(page_id, html, rust_url):
    java = validate(JAVA_URL, html)
    rust = validate(rust_url, html)
    return page_id, java, rust


def store(conn, run_id, page_id, java, rust):
    for name, (msgs, ms, err) in (("java", java), ("rust", rust)):
        conn.execute(
            "INSERT INTO vnu_diff.results (run_id, page_id, validator, messages, ms, error)"
            " VALUES (%s, %s, %s, %s, %s, %s)",
            (run_id, page_id, name, json.dumps(msgs).replace("\\u0000", "") if msgs is not None else None, ms, err),
        )
    if java[2] or rust[2]:
        return None
    j, r = reportable(java[0]), reportable(rust[0])
    rows = [("java_only", j[t], t) for t in j.keys() - r.keys()]
    rows += [("rust_only", r[t], t) for t in r.keys() - j.keys()]
    with conn.cursor() as cur:
        cur.executemany(
            "INSERT INTO vnu_diff.mismatches (run_id, page_id, side, type, message, signature)"
            " VALUES (%s, %s, %s, %s, %s, %s)",
            [(run_id, page_id, side, t, msg, signature(side, t, msg)) for side, t, msg in rows],
        )
    return not rows


def upsert_groups(conn, run_id):
    conn.execute(
        """
        INSERT INTO vnu_diff.groups (signature, side, sample_page_id, count, pages, last_run_id, updated_at)
        SELECT signature, min(side), min(page_id), count(*), count(DISTINCT page_id), %(run)s, now()
        FROM vnu_diff.mismatches WHERE run_id = %(run)s GROUP BY signature
        ON CONFLICT (signature) DO UPDATE SET
            side = EXCLUDED.side, sample_page_id = EXCLUDED.sample_page_id, count = EXCLUDED.count,
            pages = EXCLUDED.pages, last_run_id = EXCLUDED.last_run_id, updated_at = now()
        """,
        {"run": run_id},
    )
    # Groups gone from this run keep their status; their counts drop to zero.
    conn.execute(
        "UPDATE vnu_diff.groups SET count = 0, pages = 0, last_run_id = %(run)s, updated_at = now()"
        " WHERE last_run_id IS DISTINCT FROM %(run)s",
        {"run": run_id},
    )


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--note", default="")
    ap.add_argument("--workers", type=int, default=4)
    ap.add_argument("--limit", type=int, help="only the first N pages (pilot)")
    args = ap.parse_args()

    conn = db.connect()
    proc = None
    rust_url = os.environ.get("RUST_VNU_URL")
    if not rust_url:
        proc, rust_url = start_rust()
    try:
        note = f"{args.note} workers={args.workers} java={JAVA_URL} rust={rust_url}".strip()
        run_id = conn.execute(
            "INSERT INTO vnu_diff.runs (git_sha, note) VALUES (%s, %s) RETURNING id", (git_sha(), note)
        ).fetchone()[0]
        sql = "SELECT id, html FROM vnu_diff.pages ORDER BY id"
        pages = conn.execute(sql + (f" LIMIT {int(args.limit)}" if args.limit else "")).fetchall()
        print(f"run {run_id}: {len(pages)} pages, rust at {rust_url}")
        matched = failed = done = 0
        with concurrent.futures.ThreadPoolExecutor(max_workers=args.workers) as pool:
            futures = [pool.submit(check_page, pid, html, rust_url) for pid, html in pages]
            for fut in concurrent.futures.as_completed(futures):
                page_id, java, rust = fut.result()
                ok = store(conn, run_id, page_id, java, rust)
                done += 1
                matched += ok is True
                failed += ok is None
                if ok is None:
                    print(f"  page {page_id}: java={java[2]} rust={rust[2]}")
                if done % 25 == 0 or done == len(pages):
                    print(f"[{done}/{len(pages)}] match={matched} failed={failed}")
        upsert_groups(conn, run_id)
        print(f"run {run_id} done: {matched}/{done - failed} exact match, {failed} failed")
    finally:
        if proc:
            proc.terminate()


if __name__ == "__main__":
    main()
