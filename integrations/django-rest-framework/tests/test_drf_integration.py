import io
import json

import django
from django.conf import settings
from django.test import override_settings
import pytest

if not settings.configured:
    settings.configure(SECRET_KEY="test-key", RUSTLIFT={"ENABLED": True})
    django.setup()

from rest_framework.exceptions import ParseError  # noqa: E402
from rest_framework.renderers import JSONRenderer  # noqa: E402
from rest_framework.utils.serializer_helpers import ReturnDict, ReturnList  # noqa: E402
from rustlift_drf import RustLiftJSONParser, RustLiftJSONRenderer  # noqa: E402


def test_drf_renderer_equivalence() -> None:
    import datetime
    import decimal
    import uuid

    data = {
        "users": [{"id": 1, "name": "Alice"}, {"id": 2, "name": "Bob"}],
        "created": datetime.date(2026, 12, 7),
        "uid": uuid.UUID("12345678-1234-5678-1234-567812345678"),
        "price": decimal.Decimal("19.99"),
    }
    drf_bytes = JSONRenderer().render(data)
    rl_bytes = RustLiftJSONRenderer().render(data)
    assert json.loads(rl_bytes) == json.loads(drf_bytes)


def test_drf_renderer_none_returns_empty_bytes() -> None:
    assert RustLiftJSONRenderer().render(None) == b""


@override_settings(RUSTLIFT={"ENABLED": False})
def test_drf_renderer_disabled_fallback() -> None:
    data = {"ok": True}
    assert json.loads(RustLiftJSONRenderer().render(data)) == data


def test_drf_parser_valid_and_invalid() -> None:
    parser = RustLiftJSONParser()
    stream = io.BytesIO(b'{"id": 42, "active": true}')
    assert parser.parse(stream) == {"id": 42, "active": True}

    bad_stream = io.BytesIO(b"{invalid")
    with pytest.raises(ParseError):
        parser.parse(bad_stream)


def test_drf_renderer_return_list_and_dict() -> None:
    ret_list = ReturnList([{"id": 1, "name": "Prod A"}], serializer=None)
    ret_dict = ReturnDict({"id": 2, "name": "Prod B"}, serializer=None)
    assert json.loads(RustLiftJSONRenderer().render(ret_list)) == [{"id": 1, "name": "Prod A"}]
    assert json.loads(RustLiftJSONRenderer().render(ret_dict)) == {"id": 2, "name": "Prod B"}
