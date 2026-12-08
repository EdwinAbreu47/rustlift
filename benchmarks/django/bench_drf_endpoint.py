"""End-to-end DRF endpoint benchmark comparing JSONRenderer vs RustLiftJSONRenderer."""

import datetime
import decimal
import statistics
import time
import uuid

import django
from django.conf import settings

if not settings.configured:
    settings.configure(
        SECRET_KEY="bench-e2e-key",
        ROOT_URLCONF=__name__,
        ALLOWED_HOSTS=["*"],
        REST_FRAMEWORK={"UNAUTHENTICATED_USER": None},
        RUSTLIFT={"ENABLED": True},
    )
    django.setup()

from django.urls import path  # noqa: E402
from rest_framework.renderers import JSONRenderer  # noqa: E402
from rest_framework.response import Response  # noqa: E402
from rest_framework.test import APIClient  # noqa: E402
from rest_framework.views import APIView  # noqa: E402
from rustlift_drf import RustLiftJSONRenderer  # noqa: E402


def make_payload(n: int) -> list[dict]:
    uid = uuid.UUID("12345678-1234-5678-1234-567812345678")
    now = datetime.datetime(2026, 12, 7, 19, 0, 0)
    price = decimal.Decimal("19.99")
    return [
        {
            "id": i,
            "uid": uid,
            "created_at": now,
            "price": price,
            "active": i % 2 == 0,
        }
        for i in range(n)
    ]


CURRENT_DATA: list[dict] = []


class StdView(APIView):
    renderer_classes = [JSONRenderer]

    def get(self, request):
        return Response(CURRENT_DATA)


class RustLiftView(APIView):
    renderer_classes = [RustLiftJSONRenderer]

    def get(self, request):
        return Response(CURRENT_DATA)


urlpatterns = [
    path("std/", StdView.as_view()),
    path("rustlift/", RustLiftView.as_view()),
]


def measure(fn, iterations: int = 15, warmup: int = 3) -> float:
    for _ in range(warmup):
        fn()
    timings = []
    for _ in range(iterations):
        t0 = time.perf_counter()
        resp = fn()
        assert resp.status_code == 200
        timings.append((time.perf_counter() - t0) * 1000.0)
    return statistics.median(timings)


def main() -> None:
    global CURRENT_DATA
    client = APIClient()
    print("-" * 68)
    print(f"{'Size':>8} | {'DRF Endpoint p50 (ms)':>22} | {'RustLift Endpoint p50 (ms)':>26}")
    print("-" * 68)
    for size in (100, 1000, 10000):
        CURRENT_DATA = make_payload(size)
        t_std = measure(lambda: client.get("/std/"))
        t_rl = measure(lambda: client.get("/rustlift/"))
        print(f"{size:>8} | {t_std:>22.3f} | {t_rl:>26.3f}")


if __name__ == "__main__":
    main()
