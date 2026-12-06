"""Validate every corpus/*.xhtml with Java v.Nu and vnu-rs as application/xhtml+xml, store raw results.

Usage (from this directory): python3 diff.py [--workers 4] [--limit N] [--force]
Java: JAVA_VNU_URL (default the :8899 oracle). Rust: RUST_VNU_URL, or else this script starts
../../../target/release/vnu --server on a free port (build it first: cargo build --release -p vnu-cli).
Writes results/<id>.json = {"java": {messages, ms, error}, "rust": {...}}; existing files are skipped
unless --force. report.py turns them into numbers and groups.
"""
import argparse
import concurrent.futures
import json
import os
import pathlib
import socket
import subprocess
import time
import urllib.parse
import urllib.request

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CORPUS = HERE / "corpus"
RESULTS = HERE / "results"
JAVA_URL = os.environ.get("JAVA_VNU_URL", "http://127.0.0.1:8899/?out=json")
JAVA_HOST = urllib.parse.urlsplit(JAVA_URL).netloc
CONTENT_TYPE = "application/xhtml+xml; charset=utf-8"
TIMEOUT = 120


def validate(endpoint, body):
    req = urllib.request.Request(
        endpoint, data=body, method="POST",
        # Same request head for both validators, as scripts/real_diff/run.py does.
        headers={"Content-Type": CONTENT_TYPE, "Host": JAVA_HOST},
    )
    t0 = time.perf_counter()
    try:
        with urllib.request.urlopen(req, timeout=TIMEOUT) as resp:
            data = resp.read()
        ms = int((time.perf_counter() - t0) * 1000)
        msgs = json.loads(data.decode("utf-8", errors="replace")).get("messages", [])
    except Exception as e:
        return {"messages": None, "ms": None, "error": f"{type(e).__name__}: {e}"[:500]}
    io = [m.get("message", "") for m in msgs if m.get("type") == "non-document-error"]
    return {"messages": msgs, "ms": ms, "error": ("non-document-error: " + "; ".join(io))[:500] if io else None}


def start_rust():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]
    proc = subprocess.Popen([str(ROOT / "target/release/vnu"), "--server", str(port)],
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    url = f"http://127.0.0.1:{port}/?out=json"
    for _ in range(50):
        if validate(url, b"<html xmlns='http://www.w3.org/1999/xhtml'/>")["error"] is None:
            return proc, url
        time.sleep(0.2)
    proc.kill()
    raise SystemExit("vnu-rs server did not start")


def check(path, rust_url):
    body = path.read_bytes()
    result = {"java": validate(JAVA_URL, body), "rust": validate(rust_url, body)}
    (RESULTS / f"{path.stem}.json").write_text(json.dumps(result, ensure_ascii=False), encoding="utf-8")
    return path.stem, result


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--workers", type=int, default=4)  # the shared Java oracle takes at most 4 from us
    ap.add_argument("--limit", type=int)
    ap.add_argument("--force", action="store_true")
    args = ap.parse_args()
    RESULTS.mkdir(exist_ok=True)
    files = sorted(CORPUS.glob("*.xhtml"), key=lambda p: int(p.stem))
    if not args.force:
        files = [p for p in files if not (RESULTS / f"{p.stem}.json").exists()]
    files = files[: args.limit] if args.limit else files
    proc, rust_url = (None, os.environ["RUST_VNU_URL"]) if "RUST_VNU_URL" in os.environ else start_rust()
    print(f"{len(files)} files, java={JAVA_URL} rust={rust_url}", flush=True)
    try:
        with concurrent.futures.ThreadPoolExecutor(max_workers=args.workers) as pool:
            done = 0
            for fut in concurrent.futures.as_completed([pool.submit(check, p, rust_url) for p in files]):
                stem, r = fut.result()
                done += 1
                for side in ("java", "rust"):
                    if r[side]["error"]:
                        print(f"  {stem} {side}: {r[side]['error'][:160]}", flush=True)
                if done % 50 == 0 or done == len(files):
                    print(f"[{done}/{len(files)}]", flush=True)
    finally:
        if proc:
            proc.terminate()


if __name__ == "__main__":
    main()
