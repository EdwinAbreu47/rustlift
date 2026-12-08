"""Reproducible benchmark for validation & transform pipelines: Python vs RustLift."""

import re
import statistics
import time

import rustlift

NAME_RE = re.compile(r"^[a-zA-Z0-9_]+$")


def make_records(n: int) -> list[dict]:
    return [
        {
            "id": i,
            "name": f"user_{i}",
            "age": 20 + (i % 50),
            "role": "eng" if i % 2 == 0 else "sales",
            "score": float(i % 100),
            "active": True,
        }
        for i in range(n)
    ]


def py_validate_batch(records: list[dict]) -> list[list[str]]:
    out = []
    for r in records:
        errs = []
        name = r.get("name")
        if not isinstance(name, str) or len(name) < 3 or not NAME_RE.match(name):
            errs.append("invalid name")
        age = r.get("age")
        if not isinstance(age, int) or age < 0 or age > 150:
            errs.append("invalid age")
        out.append(errs)
    return out


def measure(fn, iterations: int = 10, warmup: int = 3) -> float:
    for _ in range(warmup):
        fn()
    timings = []
    for _ in range(iterations):
        t0 = time.perf_counter()
        fn()
        timings.append((time.perf_counter() - t0) * 1000.0)
    return statistics.median(timings)


def main() -> None:
    schema = {
        "name": {"type": "str", "min_len": 3, "pattern": r"^[a-zA-Z0-9_]+$"},
        "age": {"type": "int", "min": 0, "max": 150},
    }
    print("-" * 72)
    print(f"{'Size':>8} | {'Op':>12} | {'Python p50 (ms)':>16} | {'RustLift p50 (ms)':>18}")
    print("-" * 72)
    for size in (100, 1000, 10000):
        records = make_records(size)
        t_py_val = measure(lambda: py_validate_batch(records))
        t_rl_val = measure(lambda: rustlift.validation.validate_batch(records, schema))
        print(f"{size:>8} | {'validate':>12} | {t_py_val:>16.3f} | {t_rl_val:>18.3f}")

        t_py_sort = measure(lambda: sorted(records, key=lambda x: x["score"], reverse=True))
        t_rl_sort = measure(lambda: rustlift.transform.sort_by(records, "score", descending=True))
        print(f"{size:>8} | {'sort_by':>12} | {t_py_sort:>16.3f} | {t_rl_sort:>18.3f}")


if __name__ == "__main__":
    main()
