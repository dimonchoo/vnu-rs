"""Write a markdown summary of one run (default: latest) to GlobalBrain Artifacts.

Usage: report.py [--run-id N] [--out PATH]
"""
import argparse
import datetime
import pathlib

import db

OUT_DIR = pathlib.Path("/Users/dmytrobuhaiov/GlobalBrain/GlobalBrain/Artifacts/vnu-rs/real-diff")


def pct(values, p):
    if not values:
        return "-"
    values = sorted(values)
    return values[min(len(values) - 1, round(p / 100 * (len(values) - 1)))]


def cell(text, width=160):
    text = text.replace("|", "\\|").replace("\n", " ")
    return text if len(text) <= width else text[: width - 1] + "…"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--run-id", type=int)
    ap.add_argument("--out")
    args = ap.parse_args()
    conn = db.connect()
    q = lambda sql, *p: conn.execute(sql, p).fetchall()

    run = q("SELECT id, git_sha, started_at, note FROM vnu_diff.runs WHERE id = coalesce(%s, (SELECT max(id) FROM vnu_diff.runs))", args.run_id)
    if not run:
        raise SystemExit("no runs")
    run_id, sha, started, note = run[0]

    sites, pages = q("SELECT (SELECT count(*) FROM vnu_diff.sites), (SELECT count(*) FROM vnu_diff.pages)")[0]
    per_page = q(
        """
        SELECT r.page_id, bool_or(r.error IS NOT NULL),
               NOT EXISTS (SELECT 1 FROM vnu_diff.mismatches m WHERE m.run_id = r.run_id AND m.page_id = r.page_id)
        FROM vnu_diff.results r WHERE r.run_id = %s GROUP BY r.run_id, r.page_id
        """,
        run_id,
    )
    failed = sum(1 for _, err, _ in per_page if err)
    ok = len(per_page) - failed
    matched = sum(1 for _, err, clean in per_page if not err and clean)
    mism_total, java_only, rust_only = q(
        "SELECT count(*), count(*) FILTER (WHERE side = 'java_only'), count(*) FILTER (WHERE side = 'rust_only')"
        " FROM vnu_diff.mismatches WHERE run_id = %s",
        run_id,
    )[0]
    n_groups = q("SELECT count(*) FROM vnu_diff.groups WHERE last_run_id = %s AND count > 0", run_id)[0][0]

    lines = [
        f"# vnu-rs real-site parity: run {run_id}",
        "",
        f"- Date: {started:%Y-%m-%d %H:%M} · git `{sha}`",
        f"- Run note: {note}",
        f"- Corpus: {sites} sites (Tranco top list), {pages} pages (homepage + up to 2 same-origin links)",
        f"- Pages validated by both: {ok}; failed (either validator errored): {failed}",
        f"- Exact match (same set of error + warning texts, as `make oracle`): {matched}/{ok}"
        + (f" = {100 * matched / ok:.1f}%" if ok else ""),
        f"- Mismatched messages: {mism_total} (java_only {java_only}, rust_only {rust_only}) in {n_groups} groups",
        "",
        "## Timings (ms per page)",
        "",
        "Wall time of one HTTP POST from run.py to the validator server on localhost: request upload,"
        " parse + validate, JSON serialization, response. Java runs in Docker (`vnu-java-oracle`, port-forwarded);"
        " Rust is `vnu --server` from the same git sha, native. Both are hit concurrently by the run's workers.",
        "",
        "| Validator | Pages | Median | p95 | Max | Errors |",
        "|---|---|---|---|---|---|",
    ]
    for v in ("java", "rust"):
        ms = [r[0] for r in q("SELECT ms FROM vnu_diff.results WHERE run_id = %s AND validator = %s AND error IS NULL", run_id, v)]
        errs = q("SELECT count(*) FROM vnu_diff.results WHERE run_id = %s AND validator = %s AND error IS NOT NULL", run_id, v)[0][0]
        lines.append(f"| {v} | {len(ms)} | {pct(ms, 50)} | {pct(ms, 95)} | {max(ms) if ms else '-'} | {errs} |")

    lines += ["", "## Top 30 groups", "", "| # | Side | Pages | Count | Status | Signature | Sample |", "|---|---|---|---|---|---|---|"]
    top = q(
        """
        SELECT g.side, g.pages, g.count, g.status, g.signature, p.url
        FROM vnu_diff.groups g LEFT JOIN vnu_diff.pages p ON p.id = g.sample_page_id
        WHERE g.last_run_id = %s AND g.count > 0 ORDER BY g.pages DESC, g.count DESC LIMIT 30
        """,
        run_id,
    )
    for i, (side, gp, cnt, status, sig, url) in enumerate(top, 1):
        sig_text = sig.split("|", 2)[2]
        msg_type = sig.split("|", 2)[1]
        lines.append(f"| {i} | {side} | {gp} | {cnt} | {status} | `{msg_type}` {cell(sig_text)} | {url} |")

    lines += ["", "## Validator errors (crashes, timeouts)", ""]
    errs = q(
        """
        SELECT r.validator, p.url, r.error FROM vnu_diff.results r JOIN vnu_diff.pages p ON p.id = r.page_id
        WHERE r.run_id = %s AND r.error IS NOT NULL ORDER BY r.validator, p.url
        """,
        run_id,
    )
    lines += [f"- {v}: {url}: `{cell(e, 200)}`" for v, url, e in errs] or ["None."]
    lines += [
        "",
        "Java's servlet rejects bodies over its size limit (about 2 MiB of UTF-8): \"Resource size exceeds limit.\","
        " or a reset/broken pipe when it closes the socket before reading the whole upload.",
    ]
    lines += [
        "",
        "## Working the groups",
        "",
        "Data: Postgres `global-postgres`, schema `vnu_diff` (`groups.status` open/in_progress/fixed/wontfix, `owner`, `notes`)."
        " Scripts and commands: `scripts/real_diff/README.md` in the vnu-rs repo.",
        "",
    ]

    out = pathlib.Path(args.out) if args.out else OUT_DIR / f"summary-{datetime.date.today():%Y-%m-%d}.md"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(lines))
    print(out)


if __name__ == "__main__":
    main()
