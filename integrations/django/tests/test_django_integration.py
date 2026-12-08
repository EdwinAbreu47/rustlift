import datetime
import json

import django
from django.conf import settings
from django.core.serializers.json import DjangoJSONEncoder
from django.test import override_settings

if not settings.configured:
    settings.configure(SECRET_KEY="test-key", RUSTLIFT={"ENABLED": True})
    django.setup()

from rustlift_django import RustLiftJsonResponse, queryset_json_response  # noqa: E402


def test_rustlift_json_response_equivalence() -> None:
    payload = {"service": "rustlift", "active": True, "count": 3}
    resp = RustLiftJsonResponse(payload)
    assert resp.status_code == 200
    assert resp["Content-Type"] == "application/json"
    assert json.loads(resp.content) == payload


def test_rustlift_json_response_fallback_on_datetime() -> None:
    payload = {"today": datetime.date(2026, 12, 7)}
    resp = RustLiftJsonResponse(payload, encoder=DjangoJSONEncoder)
    assert resp.status_code == 200
    assert json.loads(resp.content) == {"today": "2026-12-07"}


@override_settings(RUSTLIFT={"ENABLED": False})
def test_rustlift_json_response_disabled_falls_back() -> None:
    payload = {"ok": True}
    resp = RustLiftJsonResponse(payload)
    assert json.loads(resp.content) == payload


def test_queryset_json_response_fallback_on_iterable() -> None:
    rows = [{"id": 1, "name": "A"}, {"id": 2, "name": "B"}]
    resp = queryset_json_response(rows)
    assert resp.status_code == 200
    assert json.loads(resp.content) == rows
