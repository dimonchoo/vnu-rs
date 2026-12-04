"""Postgres connection for the real_diff scripts (local global-postgres container)."""
import os
import pathlib

import psycopg

# The password comes from ~/.pgpass (or PGPASSWORD), never from this file.
DSN = os.environ.get("REAL_DIFF_DSN", "postgresql://postgres@127.0.0.1:5432/default_db")
SCHEMA_SQL = pathlib.Path(__file__).with_name("schema.sql")


def connect():
    conn = psycopg.connect(DSN, autocommit=True)
    conn.execute(SCHEMA_SQL.read_text())
    return conn
