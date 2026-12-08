import json
import sqlite3
from pathlib import Path

import pytest
import rustlift


def test_sql_query_json_bytes_equivalence(tmp_path: Path) -> None:
    db_file = tmp_path / "test.db"
    conn = sqlite3.connect(db_file)
    conn.execute("CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT, score REAL)")
    conn.executemany(
        "INSERT INTO users (id, name, score) VALUES (?, ?, ?)",
        [(1, "Alice", 9.5), (2, "Bob", 8.0)],
    )
    conn.commit()
    conn.close()

    raw_bytes = rustlift.sql.query_json_bytes(
        str(db_file), "SELECT id, name, score FROM users ORDER BY id"
    )
    assert isinstance(raw_bytes, bytes)
    assert json.loads(raw_bytes) == [
        {"id": 1, "name": "Alice", "score": 9.5},
        {"id": 2, "name": "Bob", "score": 8.0},
    ]


def test_sql_invalid_query_raises_value_error(tmp_path: Path) -> None:
    db_file = tmp_path / "empty.db"
    sqlite3.connect(db_file).close()
    with pytest.raises(ValueError):
        rustlift.sql.query_json_bytes(str(db_file), "SELECT * FROM nonexistent")


def test_postgres_and_mysql_invalid_dsn_raise_value_error() -> None:
    with pytest.raises(ValueError):
        rustlift.sql.postgres_query_json_bytes("invalid-dsn", "SELECT 1")
    with pytest.raises(ValueError):
        rustlift.sql.mysql_query_json_bytes("invalid-url", "SELECT 1")
