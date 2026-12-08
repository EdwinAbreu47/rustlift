"""Reproducible benchmark comparing DRF JSONRenderer vs RustLiftJSONRenderer."""

import statistics
import time

import django
from django.conf import settings

if not settings.configured:
    settings.configure(SECRET_KEY="bench-key", RUSTLIFT={"ENABLED": True})
    django.setup()

from rest_framework.renderers import JSONRenderer  # noqa: E402
from rustlift_drf import RustLiftJSONRenderer  # noqa: E402


def make_records(n: int) -> list[dict]:
    return [
        {"id": i, "name": f"user_{i}", "active": i % 2 == 0, "score": i * 1.5}
        for i in range(n)
    ]


def measure(fn, iterations: int = 20, warmup: int = 5) -> float:
    for _ in range(warmup):
        fn()
    timings = []
    for _ in range(iterations):
        t0 = time.perf_counter()
        fn()
        timings.append((time.perf_counter() - t0) * 1000.0)
    return statistics.median(timings)


def main() -> None:
    drf_renderer = JSONRenderer()
    rl_renderer = RustLiftJSONRenderer()

    print("-" * 64)
    print(f"{'Size':>8} | {'DRF JSONRenderer p50 (ms)':>25} | {'RustLift p50 (ms)':>18}")
    print("-" * 64)
    for size in (10, 100, 1000, 10000):
        data = make_records(size)
        t_drf = measure(lambda: drf_renderer.render(data))
        t_rl = measure(lambda: rl_renderer.render(data))
        print(f"{size:>8} | {t_drf:>25.3f} | {t_rl:>18.3f}")


if __name__ == "__main__":
    main()
