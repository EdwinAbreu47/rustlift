"""Reproducible benchmark comparing Python stdlib json vs rustlift.json."""

import json
import statistics
import sys
import time

import rustlift


def make_records(n: int) -> list[dict]:
    return [
        {
            "id": i,
            "name": f"user_{i}",
            "active": i % 2 == 0,
            "score": i * 1.25,
            "tags": ["alpha", "beta", "gamma"],
        }
        for i in range(n)
    ]


def measure(fn, iterations: int = 20, warmup: int = 5) -> dict[str, float]:
    for _ in range(warmup):
        fn()
    timings_ms: list[float] = []
    for _ in range(iterations):
        t0 = time.perf_counter()
        fn()
        timings_ms.append((time.perf_counter() - t0) * 1000.0)
    timings_ms.sort()
    p50 = statistics.median(timings_ms)
    p95 = timings_ms[int(0.95 * (len(timings_ms) - 1))]
    p99 = timings_ms[int(0.99 * (len(timings_ms) - 1))]
    return {"p50_ms": p50, "p95_ms": p95, "p99_ms": p99}


def main() -> None:
    print(f"Python: {sys.version.split()[0]}")
    print(f"RustLift: {rustlift.__version__}")
    print("-" * 72)
    print(f"{'Size':>8} | {'Op':>10} | {'stdlib p50 (ms)':>15} | {'rustlift p50 (ms)':>17}")
    print("-" * 72)

    for size in (10, 100, 1000, 10000):
        records = make_records(size)
        json_str = json.dumps(records)

        # Verify functional equivalence before measuring
        assert rustlift.json.loads(json_str) == json.loads(json_str)

        std_loads = measure(lambda: json.loads(json_str))
        rl_loads = measure(lambda: rustlift.json.loads(json_str))
        print(f"{size:>8} | {'loads':>10} | {std_loads['p50_ms']:>15.3f} | {rl_loads['p50_ms']:>17.3f}")

        std_dumps = measure(lambda: json.dumps(records))
        rl_dumps = measure(lambda: rustlift.json.dumps(records))
        print(f"{size:>8} | {'dumps':>10} | {std_dumps['p50_ms']:>15.3f} | {rl_dumps['p50_ms']:>17.3f}")


if __name__ == "__main__":
    main()
