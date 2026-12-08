import json
import pytest
import rustlift


@pytest.mark.parametrize(
    "payload",
    [
        '{"name": "RustLift", "version": 1, "active": true}',
        '[1, 2, 3, "four", null, false]',
        '"simple string"',
        "42",
        "3.14159",
        "true",
        "null",
        "{}",
        "[]",
        '{"unicode": "Hola 🚀 世界", "nested": {"a": [1, {"b": true}]}}',
    ],
)
def test_loads_equivalence_with_stdlib(payload: str) -> None:
    assert rustlift.json.loads(payload) == json.loads(payload)
    assert rustlift.json.loads(payload.encode("utf-8")) == json.loads(payload)


@pytest.mark.parametrize(
    "obj",
    [
        {"name": "RustLift", "count": 10, "ok": True, "missing": None},
        [1, 2.5, "text", False, None, {"nested": [1, 2]}],
        {},
        [],
        "unicode 🚀",
        12345,
        True,
        None,
    ],
)
def test_dumps_roundtrip_equivalence(obj) -> None:
    dumped = rustlift.json.dumps(obj)
    assert json.loads(dumped) == obj
    assert rustlift.json.loads(dumped) == obj


def test_empty_and_invalid_json_raise_value_error() -> None:
    for bad in ["", "   ", "{invalid}", "[1, 2,", '{"a": }']:
        with pytest.raises(ValueError):
            rustlift.json.loads(bad)
        assert rustlift.json.validate(bad) is False


def test_validate_valid_json() -> None:
    assert rustlift.json.validate('{"ok": true}') is True
    assert rustlift.json.validate(b"[1, 2, 3]") is True


def test_type_errors() -> None:
    with pytest.raises(TypeError):
        rustlift.json.loads(123)  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        rustlift.json.dumps({1: "non-string key"})
    with pytest.raises(TypeError):
        rustlift.json.dumps(object())


def test_nan_and_infinity_rejected() -> None:
    with pytest.raises(ValueError):
        rustlift.json.dumps(float("nan"))
    with pytest.raises(ValueError):
        rustlift.json.dumps(float("inf"))


def test_batch_operations() -> None:
    items = [{"id": i, "active": i % 2 == 0} for i in range(100)]
    dumped = rustlift.json.dumps_batch(items)
    assert len(dumped) == 100
    loaded = rustlift.json.loads_batch(dumped)
    assert loaded == items
