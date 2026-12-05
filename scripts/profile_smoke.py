#!/usr/bin/env python3
"""Smoke test of vnu-rs server settings in Docker: answers and memory per setting.

For each setting it starts a temporary container of the image on a free port,
checks that POST /?out=json answers with JSON, sends a short load (the pages
one by one, then from 8 clients at once), records the server's RSS, waits for
the idle cache reset (VNU_IDLE_RESET_SECS + 5 s) and records the RSS again.
Then it removes the container and prints one table row per setting.

A setting is one string of space-separated tokens:
  NAME=VALUE    environment variable for the container (VNU_PROFILE=eco, ...)
  idle<=MB      RSS after the idle reset must be at most MB
  loaded<=MB    RSS right after the load must be at most MB
  peak<=MB      peak RSS (VmHWM) of the run must be at most MB
Every setting also expects all answers to be 200 with a JSON body.

Usage:
  scripts/profile_smoke.py                          # the default settings below
  scripts/profile_smoke.py --image vnu-rs:xprof \\
      --setting "VNU_PROFILE=eco idle<=30" --setting "VNU_PROFILE=max"
  scripts/profile_smoke.py --pages DIR --count 50 --seed 2

Pages: --pages, else $VNU_SMOKE_PAGES, else ../vnu-bench/pages-all or
../../vnu-bench/pages-all next to the repo. The exit code is 1 if any
expectation fails, 2 on a usage error.
"""

import argparse
import concurrent.futures
import json
import os
import pathlib
import random
import re
import socket
import subprocess
import sys
import time
import urllib.error
import urllib.request

REPO = pathlib.Path(__file__).resolve().parent.parent
# Limits: about 30% over what vnu-rs:latest (08f9da4, 8 CPUs) measured.
DEFAULT_SETTINGS = [
    "idle<=60 loaded<=190 peak<=290",
    "VNU_CACHE_MB=25 VNU_SERVER_WORKERS=1 idle<=30 loaded<=60 peak<=110",
    "VNU_CACHE_MB=0 VNU_SERVER_WORKERS=12 idle<=60 loaded<=160 peak<=240",
]
DEFAULT_IDLE_RESET_SECS = 30
IDLE_MARGIN_SECS = 5
CLIENTS = 8
ENV_RE = re.compile(r"^[A-Za-z_][A-Za-z0-9_]*=")
LIMIT_RE = re.compile(r"^(idle|loaded|peak)<=(\d+(?:\.\d+)?)$")


def usage_error(message):
    print(message, file=sys.stderr)
    sys.exit(2)


def parse_setting(text):
    env, limits = {}, {}
    for token in text.split():
        limit = LIMIT_RE.match(token)
        if limit:
            limits[limit.group(1)] = float(limit.group(2))
        elif ENV_RE.match(token):
            name, value = token.split("=", 1)
            env[name] = value
        else:
            usage_error(f"bad token {token!r} in setting {text!r}")
    label = " ".join(f"{k}={v}" for k, v in env.items()) or "default"
    return {"label": label, "env": env, "limits": limits}


def find_pages(arg):
    candidates = [arg] if arg else [os.environ.get("VNU_SMOKE_PAGES"),
                                    REPO.parent / "vnu-bench/pages-all",
                                    REPO.parent.parent / "vnu-bench/pages-all"]
    for c in candidates:
        if c and pathlib.Path(c).is_dir():
            return pathlib.Path(c)
    usage_error("pages directory not found: pass --pages DIR or set VNU_SMOKE_PAGES")


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def post(url, body):
    """Status of one POST, or 0 when the connection or the JSON body fails."""
    req = urllib.request.Request(url, data=body, method="POST",
                                 headers={"Content-Type": "text/html; charset=utf-8"})
    try:
        with urllib.request.urlopen(req, timeout=120) as resp:
            out = resp.read()
            status = resp.status
    except urllib.error.HTTPError as e:
        return e.code
    except OSError:
        return 0
    try:
        return status if "messages" in json.loads(out) else 0
    except ValueError:
        return 0


def docker(*args, check=True):
    return subprocess.run(["docker", *args], capture_output=True, text=True, check=check)


def rss_mb(name):
    """(VmRSS, VmHWM) of the server, PID 1 of the container, in MB."""
    status = docker("exec", name, "cat", "/proc/1/status").stdout
    kb = dict(re.findall(r"^(VmRSS|VmHWM):\s+(\d+) kB", status, re.M))
    return round(int(kb["VmRSS"]) / 1024, 1), round(int(kb["VmHWM"]) / 1024, 1)


def running(name):
    out = docker("inspect", "-f", "{{.State.Running}}", name, check=False).stdout
    return out.strip() == "true"


def load(url, bodies, clients):
    """(answers that were 200, requests per second)."""
    t0 = time.perf_counter()
    with concurrent.futures.ThreadPoolExecutor(clients) as pool:
        codes = list(pool.map(lambda b: post(url, b), bodies))
    secs = time.perf_counter() - t0
    return sum(c == 200 for c in codes), round(len(bodies) / secs, 1)


def run_setting(image, setting, bodies, index):
    name = f"vnu-smoke-{os.getpid()}-{index}"
    port = free_port()
    url = f"http://127.0.0.1:{port}/?out=json"
    env_args = [a for k, v in setting["env"].items() for a in ("-e", f"{k}={v}")]
    row = {"label": setting["label"], "ok": 0, "total": 2 * len(bodies), "errors": []}
    docker("run", "-d", "--rm", "--name", name, "-p", f"127.0.0.1:{port}:8888", *env_args, image)
    try:
        started = False
        for _ in range(100):
            if post(url, b"<!doctype html><title>t</title>") == 200:
                started = True
                break
            time.sleep(0.1)
        if not started:
            row["errors"].append("no JSON answer on /?out=json")
            return row
        ok1, row["c1"] = load(url, bodies, 1)
        ok8, row["c8"] = load(url, bodies, CLIENTS)
        row["ok"] = ok1 + ok8
        if not running(name):
            row["errors"].append("container exited under load")
            return row
        row["loaded"], row["peak"] = rss_mb(name)
        reset = int(setting["env"].get("VNU_IDLE_RESET_SECS", DEFAULT_IDLE_RESET_SECS))
        time.sleep(reset + IDLE_MARGIN_SECS)
        row["idle"], _ = rss_mb(name)
    finally:
        docker("rm", "-f", name, check=False)
    if row["ok"] != row["total"]:
        row["errors"].append(f"{row['total'] - row['ok']} answers not 200 with JSON")
    for key, limit in setting["limits"].items():
        if row.get(key) is not None and row[key] > limit:
            row["errors"].append(f"{key} RSS {row[key]} MB > {limit:g} MB")
    return row


def print_table(rows, settings):
    head = ["setting", "answers", "c1 req/s", f"c{CLIENTS} req/s", "loaded MB", "peak MB", "idle MB", "result"]
    lines = []
    for row, setting in zip(rows, settings):
        limits = setting["limits"]

        def mb(key):
            value = row.get(key)
            text = "-" if value is None else f"{value:g}"
            return f"{text} (<={limits[key]:g})" if key in limits else text

        lines.append([row["label"], f"{row['ok']}/{row['total']}", f"{row.get('c1', '-')}",
                      f"{row.get('c8', '-')}", mb("loaded"), mb("peak"), mb("idle"),
                      "FAIL: " + "; ".join(row["errors"]) if row["errors"] else "ok"])
    widths = [max(len(str(r[i])) for r in [head, *lines]) for i in range(len(head))]
    for r in [head, ["-" * w for w in widths], *lines]:
        print("  ".join(str(c).ljust(w) for c, w in zip(r, widths)).rstrip())


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--image", default="vnu-rs:latest")
    ap.add_argument("--setting", action="append", help="repeatable; default: the built-in three")
    ap.add_argument("--pages", help="directory of .html pages")
    ap.add_argument("--count", type=int, default=100, help="pages per load phase (default 100)")
    ap.add_argument("--seed", type=int, default=1, help="seed of the page sample (default 1)")
    args = ap.parse_args()

    settings = [parse_setting(s) for s in (args.setting or DEFAULT_SETTINGS)]
    pages = sorted(find_pages(args.pages).glob("*.html"))
    if not pages:
        usage_error("no .html pages found")
    sample = random.Random(args.seed).sample(pages, min(args.count, len(pages)))
    bodies = [p.read_bytes() for p in sample]
    print(f"image {args.image}, {len(bodies)} pages, c1 then c{CLIENTS}, idle check after reset + {IDLE_MARGIN_SECS} s",
          flush=True)

    rows = []
    for i, setting in enumerate(settings):
        print(f"[{i + 1}/{len(settings)}] {setting['label']} ...", flush=True)
        rows.append(run_setting(args.image, setting, bodies, i))
    print()
    print_table(rows, settings)
    sys.exit(1 if any(r["errors"] for r in rows) else 0)


if __name__ == "__main__":
    main()
