"""Benchmark: Python sqlite3 + json.dumps vs rustlift.sql.query_json_bytes."""

import json
import sqlite3
import statistics
import tempfile
import time
from pathlib import Path

import rustlift


def setup_db(path: Path, n: int) -> None:
    conn = sqlite3.connect(path)
    conn.execute("CREATE TABLE records (id INTEGER PRIMARY KEY, name TEXT, score REAL, active INTEGER)")
    conn.executemany(
        "INSERT INTO records (id, name, score, active) VALUES (?, ?, ?, ?)",
        [(i, f"user_{i}", i * 1.25, i % 2) for i in range(n)],
    )
    conn.commit()
    conn.close()


def py_sqlite_json(db_path: str, sql: str) -> bytes:
    conn = sqlite3.connect(f"file:{db_path}?mode=ro", uri=True)
    conn.row_factory = sqlite3.Row
    rows = [dict(r) for r in conn.execute(sql).fetchall()]
    conn.close()
    return json.dumps(rows).encode("utf-8")


def measure(fn, iterations: int = 15, warmup: int = 3) -> float:
    for _ in range(warmup):
        fn()
    timings = []
    for _ in range(iterations):
        t0 = time.perf_counter()
        fn()
        timings.append((time.perf_counter() - t0) * 1000.0)
    return statistics.median(timings)


def main() -> None:
    sql = "SELECT id, name, score, active FROM records"
    print("-" * 72)
    print(f"{'Rows':>8} | {'Python sqlite3+json p50 (ms)':>28} | {'rustlift.sql p50 (ms)':>22}")
    print("-" * 72)
    with tempfile.TemporaryDirectory() as tmp:
        for size in (100, 1000, 10000):
            db_path = Path(tmp) / f"bench_{size}.db"
            setup_db(db_path, size)
            t_py = measure(lambda: py_sqlite_json(str(db_path), sql))
            t_rl = measure(lambda: rustlift.sql.query_json_bytes(str(db_path), sql))
            print(f"{size:>8} | {t_py:>28.3f} | {t_rl:>22.3f}")


if __name__ == "__main__":
    main()
