#!/usr/bin/env python3
"""CSS differential run: vnu-rs vs Java v.Nu on crates/vnu-oracle/corpus-css.

Runs oracle_diff over the CSS corpus, saves the output as
run-<UTC timestamp>.txt in the runs directory, compares it with the previous
saved run and prints totals, regressions (files that were OK and now DIFF),
newly fixed files, and the most common missing/extra message patterns.

Usage:
  scripts/css_diff.py                 # run cargo, save, compare
  scripts/css_diff.py --input FILE    # analyse a saved run instead of running cargo
  scripts/css_diff.py --no-save       # run and compare, do not save

Env: CSS_DIFF_DIR overrides the runs directory; VNU_ORACLE_URL is passed to oracle_diff.
"""

import argparse
import collections
import datetime
import os
import re
import subprocess
import sys

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CORPUS = "crates/vnu-oracle/corpus-css"
RUNS_DIR = os.environ.get(
    "CSS_DIFF_DIR",
    os.path.expanduser("~/GlobalBrain/GlobalBrain/Artifacts/vnu-rs/css-diff"),
)
TOP = 30


def run_oracle_diff():
    cmd = ["cargo", "run", "--release", "-q", "-p", "vnu-oracle", "--bin", "oracle_diff", CORPUS]
    proc = subprocess.run(cmd, cwd=REPO, capture_output=True, text=True)
    if proc.returncode != 0:
        sys.stderr.write(proc.stderr)
        sys.exit(f"oracle_diff failed with exit code {proc.returncode}")
    return proc.stdout


def parse(text):
    """Return {file: {"ok": bool, "missing": [...], "extra": [...]}}."""
    files, cur = {}, None
    for line in text.splitlines():
        if line.startswith("OK   "):
            cur = None
            files[line[5:].strip()] = {"ok": True, "missing": [], "extra": []}
        elif line.startswith("DIFF "):
            cur = files[line[5:].strip()] = {"ok": False, "missing": [], "extra": []}
        elif cur is not None and line.startswith("   missing: "):
            cur["missing"].append(line[len("   missing: "):])
        elif cur is not None and line.startswith("   extra:   "):
            cur["extra"].append(line[len("   extra:   "):])
    return files


def normalize(msg):
    return re.sub(r"“[^”]*”", "“…”", msg)


def totals(files):
    ok = sum(f["ok"] for f in files.values())
    missing = sum(len(f["missing"]) for f in files.values())
    extra = sum(len(f["extra"]) for f in files.values())
    return ok, len(files) - ok, missing, extra


def previous_run(before=None):
    """Latest saved run, or the latest one saved before the run file named `before`."""
    if not os.path.isdir(RUNS_DIR):
        return None
    runs = sorted(f for f in os.listdir(RUNS_DIR) if f.startswith("run-") and f.endswith(".txt"))
    if before:
        runs = [f for f in runs if f < os.path.basename(before)]
    return os.path.join(RUNS_DIR, runs[-1]) if runs else None


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--input", help="analyse this saved run instead of running cargo")
    ap.add_argument("--no-save", action="store_true", help="do not save the run")
    args = ap.parse_args()

    if args.input:
        text = open(args.input, encoding="utf-8").read()
        prev_path = previous_run(before=args.input)
        saved = args.input
    else:
        text = run_oracle_diff()
        prev_path = previous_run()
        saved = None
        if not args.no_save:
            os.makedirs(RUNS_DIR, exist_ok=True)
            stamp = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
            saved = os.path.join(RUNS_DIR, f"run-{stamp}.txt")
            with open(saved, "w", encoding="utf-8") as f:
                f.write(text)

    cur = parse(text)
    prev = parse(open(prev_path, encoding="utf-8").read()) if prev_path else None

    ok, diff, missing, extra = totals(cur)
    print(f"files: {len(cur)}  OK: {ok}  DIFF: {diff}  missing msgs: {missing}  extra msgs: {extra}")
    if saved:
        print(f"run file: {saved}")
    if prev is None:
        print("previous run: none (baseline)")
    else:
        pok, pdiff, pmissing, pextra = totals(prev)
        print(f"previous: {prev_path}")
        print(f"  OK {pok} -> {ok} ({ok - pok:+d}), missing {pmissing} -> {missing} "
              f"({missing - pmissing:+d}), extra {pextra} -> {extra} ({extra - pextra:+d})")

        broken = sorted(n for n, f in cur.items() if not f["ok"] and n in prev and prev[n]["ok"])
        fixed = sorted(n for n, f in cur.items() if f["ok"] and n in prev and not prev[n]["ok"])
        worse = sorted(
            n for n, f in cur.items()
            if not f["ok"] and n in prev and not prev[n]["ok"]
            and (set(f["missing"]) - set(prev[n]["missing"]) or set(f["extra"]) - set(prev[n]["extra"]))
        )
        print(f"\nREGRESSIONS (OK -> DIFF): {len(broken)}")
        for n in broken:
            print(f"  {n}")
            for m in cur[n]["missing"]:
                print(f"      missing: {m}")
            for m in cur[n]["extra"]:
                print(f"      extra:   {m}")
        print(f"\nDIFF files with new missing/extra messages: {len(worse)}")
        for n in worse:
            new = [("missing", m) for m in cur[n]["missing"] if m not in prev[n]["missing"]]
            new += [("extra", m) for m in cur[n]["extra"] if m not in prev[n]["extra"]]
            print(f"  {n}")
            for kind, m in new:
                print(f"      {kind + ':':8} {m}")
        print(f"\nNewly fixed (DIFF -> OK): {len(fixed)}")
        for n in fixed:
            print(f"  {n}")
        added, removed = sorted(set(cur) - set(prev)), sorted(set(prev) - set(cur))
        if added or removed:
            print(f"\ncorpus changed: +{len(added)} files, -{len(removed)} files")

    patterns = collections.Counter()
    example = {}
    for name, f in cur.items():
        for kind in ("missing", "extra"):
            for m in f[kind]:
                key = (kind, normalize(m))
                patterns[key] += 1
                example.setdefault(key, name)
    print(f"\nTop {TOP} message patterns (of {len(patterns)}):")
    print(f"{'count':>6}  {'kind':7}  pattern  [example file]")
    for (kind, pat), count in patterns.most_common(TOP):
        print(f"{count:>6}  {kind:7}  {pat}  [{example[(kind, pat)]}]")


if __name__ == "__main__":
    main()
