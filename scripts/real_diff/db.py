"""Postgres connection for the real_diff scripts (local global-postgres container)."""
import os
import pathlib

import psycopg

DSN = os.environ.get("REAL_DIFF_DSN", "postgresql://postgres:postgres@127.0.0.1:5432/default_db")
SCHEMA_SQL = pathlib.Path(__file__).with_name("schema.sql")


def connect():
    conn = psycopg.connect(DSN, autocommit=True)
    conn.execute(SCHEMA_SQL.read_text())
    return conn
