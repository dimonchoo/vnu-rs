-- Real-site parity data: Java v.Nu vs vnu-rs. Idempotent; touches only schema vnu_diff.
CREATE SCHEMA IF NOT EXISTS vnu_diff;

CREATE TABLE IF NOT EXISTS vnu_diff.sites (
    domain text PRIMARY KEY,
    rank   int  NOT NULL
);

CREATE TABLE IF NOT EXISTS vnu_diff.pages (
    id           bigserial PRIMARY KEY,
    site         text NOT NULL REFERENCES vnu_diff.sites(domain),
    url          text NOT NULL UNIQUE,
    fetched_at   timestamptz NOT NULL DEFAULT now(),
    http_status  int,
    content_type text,
    html         text NOT NULL,
    sha256       text NOT NULL
);

CREATE TABLE IF NOT EXISTS vnu_diff.runs (
    id         bigserial PRIMARY KEY,
    git_sha    text NOT NULL,
    started_at timestamptz NOT NULL DEFAULT now(),
    note       text
);

CREATE TABLE IF NOT EXISTS vnu_diff.results (
    run_id    bigint NOT NULL REFERENCES vnu_diff.runs(id) ON DELETE CASCADE,
    page_id   bigint NOT NULL REFERENCES vnu_diff.pages(id) ON DELETE CASCADE,
    validator text   NOT NULL CHECK (validator IN ('java', 'rust')),
    messages  jsonb,
    ms        int,
    error     text,
    PRIMARY KEY (run_id, page_id, validator)
);

CREATE TABLE IF NOT EXISTS vnu_diff.mismatches (
    run_id    bigint NOT NULL REFERENCES vnu_diff.runs(id) ON DELETE CASCADE,
    page_id   bigint NOT NULL REFERENCES vnu_diff.pages(id) ON DELETE CASCADE,
    side      text   NOT NULL CHECK (side IN ('java_only', 'rust_only')),
    type      text   NOT NULL,
    message   text   NOT NULL,
    signature text   NOT NULL
);
CREATE INDEX IF NOT EXISTS mismatches_run_sig ON vnu_diff.mismatches (run_id, signature);

-- One row per root cause. count = occurrences in the latest run, pages = distinct pages.
-- status/owner/notes are set by people and agents; run.py never overwrites them.
CREATE TABLE IF NOT EXISTS vnu_diff.groups (
    signature      text PRIMARY KEY,
    side           text,
    sample_page_id bigint REFERENCES vnu_diff.pages(id) ON DELETE SET NULL,
    count          int  NOT NULL DEFAULT 0,
    pages          int  NOT NULL DEFAULT 0,
    status         text NOT NULL DEFAULT 'open'
                   CHECK (status IN ('open', 'in_progress', 'fixed', 'wontfix')),
    owner          text,
    notes          text,
    last_run_id    bigint,
    updated_at     timestamptz NOT NULL DEFAULT now()
);
