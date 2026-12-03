# real_diff: Java v.Nu vs vnu-rs on real pages

Snapshots real pages into local Postgres, validates each with both validators, and groups the
differences by root cause so agents can fix them group by group.

Needs: the Java oracle (`make oracle-up`, http://127.0.0.1:8899), the `global-postgres` container
(override with `REAL_DIFF_DSN`), and `uv`. Data lives in schema `vnu_diff` only; each script
creates it from `schema.sql` if missing.

## Commands

Run from this directory.

```sh
# 1. Schema (optional: every script applies it).
psql postgresql://postgres:postgres@127.0.0.1:5432/default_db -f schema.sql

# 2. Snapshot pages once: Tranco top 1500, homepage + 2 same-origin links per site.
#    --domains is the total wanted in the DB, so re-running adds only the missing sites.
uv run -q --with 'psycopg[binary]' python fetch.py --domains 250

# 3. Validate every page with both validators as a new run (git sha = HEAD).
#    Builds vnu-cli from HEAD and starts `vnu --server` on a free port unless RUST_VNU_URL is set.
uv run -q --with 'psycopg[binary]' python run.py --note "what changed"

# 4. Markdown summary of the latest run (or --run-id N) to GlobalBrain Artifacts/vnu-rs/real-diff/.
uv run -q --with 'psycopg[binary]' python report.py
```

`make real-diff` runs steps 3 and 4.

## Data

- `pages`: HTML is stored decoded as text and sent to both validators as UTF-8.
- `results`: raw messages per validator, `ms` = wall time of the HTTP POST, `error` when the
  validator did not check the page (HTTP failure, timeout 60 s, crash, Java "Resource size exceeds limit.").
- `mismatches`: compared like `make oracle` (crates/vnu-oracle): the set of message texts of
  errors and warnings (infos without subType warning are ignored).
- `groups`: one row per `signature` = side | type | text, with quoted values, ids, URLs and numbers
  replaced; element and attribute names stay. `status`, `owner` and `notes` are yours: runs never
  change them; a group missing from the latest run gets count 0.

Claim a group before working on it:

```sql
UPDATE vnu_diff.groups SET status = 'in_progress', owner = '<agent>' WHERE signature = '...';
```
