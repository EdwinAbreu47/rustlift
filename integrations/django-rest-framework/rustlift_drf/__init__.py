"""Optional Django REST Framework renderers and parsers powered by RustLift."""

from __future__ import annotations

from typing import Any

from rest_framework.exceptions import ParseError
from rest_framework.parsers import BaseParser, JSONParser
from rest_framework.renderers import BaseRenderer, JSONRenderer
import rustlift
from rustlift_django import get_rustlift_settings


class RustLiftJSONRenderer(BaseRenderer):
    """DRF JSONRenderer accelerated by ``rustlift.json.dumps`` with fallback."""

    media_type = "application/json"
    format = "json"
    charset = "utf-8"

    def __init__(self) -> None:
        self._fallback = JSONRenderer()

    def render(
        self,
        data: Any,
        accepted_media_type: str | None = None,
        renderer_context: dict[str, Any] | None = None,
    ) -> bytes:
        if data is None:
            return b""

        cfg = get_rustlift_settings()
        if cfg.get("ENABLED", True) and cfg.get("JSON_ENGINE", "rust") == "rust":
            try:
                return rustlift.json.dumps_bytes(data)
            except (TypeError, ValueError):
                pass

        return self._fallback.render(data, accepted_media_type, renderer_context)


class RustLiftJSONParser(BaseParser):
    """DRF JSONParser accelerated by ``rustlift.json.loads`` with fallback."""

    media_type = "application/json"

    def __init__(self) -> None:
        self._fallback = JSONParser()

    def parse(
        self,
        stream: Any,
        media_type: str | None = None,
        parser_context: dict[str, Any] | None = None,
    ) -> Any:
        cfg = get_rustlift_settings()
        if cfg.get("ENABLED", True) and cfg.get("JSON_ENGINE", "rust") == "rust":
            raw = stream.read()
            if isinstance(raw, bytes):
                raw_bytes = raw
            else:
                raw_bytes = str(raw).encode("utf-8")
            try:
                return rustlift.json.loads(raw_bytes)
            except (TypeError, ValueError) as exc:
                raise ParseError(f"JSON parse error - {exc}") from exc

        return self._fallback.parse(stream, media_type, parser_context)


__all__ = ["RustLiftJSONRenderer", "RustLiftJSONParser"]
