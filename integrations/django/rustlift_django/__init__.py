"""Optional Django integration for RustLift with automatic fallback."""

from __future__ import annotations

from typing import Any

from django.conf import settings
from django.http import HttpResponse, JsonResponse
import rustlift

DEFAULT_SETTINGS: dict[str, Any] = {
    "ENABLED": True,
    "JSON_ENGINE": "rust",
    "BATCH_PROCESSING": True,
    "PARALLEL_THRESHOLD": 1000,
}


def get_rustlift_settings() -> dict[str, Any]:
    """Return merged RUSTLIFT Django settings."""
    user_cfg = getattr(settings, "RUSTLIFT", {})
    if not isinstance(user_cfg, dict):
        return dict(DEFAULT_SETTINGS)
    merged = dict(DEFAULT_SETTINGS)
    merged.update(user_cfg)
    return merged


class RustLiftJsonResponse(HttpResponse):
    """Drop-in replacement for ``django.http.JsonResponse`` using RustLift.

    Automatically falls back to ``django.http.JsonResponse`` when RustLift is
    disabled, ``safe=True`` is violated, or ``data`` contains types not
    directly supported by ``rustlift.json.dumps``.
    """

    def __init__(
        self,
        data: Any,
        encoder: Any = None,
        safe: bool = True,
        json_dumps_params: dict[str, Any] | None = None,
        **kwargs: Any,
    ) -> None:
        cfg = get_rustlift_settings()
        can_use_rust = (
            cfg.get("ENABLED", True)
            and cfg.get("JSON_ENGINE", "rust") == "rust"
            and encoder is None
            and not json_dumps_params
            and (not safe or isinstance(data, dict))
        )

        if can_use_rust:
            try:
                content = rustlift.json.dumps_bytes(data)
                kwargs.setdefault("content_type", "application/json")
                super().__init__(content=content, **kwargs)
                return
            except (TypeError, ValueError):
                pass

        fallback = JsonResponse(
            data,
            encoder=encoder,
            safe=safe,
            json_dumps_params=json_dumps_params,
            **kwargs,
        )
        super().__init__(
            content=fallback.content,
            status=fallback.status_code,
            content_type=fallback.get("Content-Type", "application/json"),
        )


def _build_db_url(scheme: str, settings_dict: dict[str, Any], default_port: int) -> str:
    from urllib.parse import quote_plus

    user = quote_plus(str(settings_dict.get("USER", "")))
    password = quote_plus(str(settings_dict.get("PASSWORD", "")))
    host = str(settings_dict.get("HOST") or "localhost")
    port = str(settings_dict.get("PORT") or default_port)
    name = str(settings_dict.get("NAME", ""))
    auth = f"{user}:{password}@" if password else (f"{user}@" if user else "")
    return f"{scheme}://{auth}{host}:{port}/{name}"


def execute_queryset_json_bytes(queryset: Any) -> bytes | None:
    """Execute a Django QuerySet (with or without parameters) directly in Rust if supported."""
    cfg = get_rustlift_settings()
    if not (cfg.get("ENABLED", True) and cfg.get("JSON_ENGINE", "rust") == "rust"):
        return None
    try:
        from django.db import connections

        conn = connections[queryset.db]
        sql, params = queryset.query.sql_with_params()
        sql_params = list(params) if params else None

        if conn.vendor == "sqlite":
            db_name = str(conn.settings_dict.get("NAME", ""))
            if db_name and db_name != ":memory:":
                return rustlift.sql.query_json_bytes(db_name, sql, sql_params)
        elif conn.vendor == "postgresql":
            dsn = _build_db_url("postgres", conn.settings_dict, 5432)
            return rustlift.sql.postgres_query_json_bytes(dsn, sql, sql_params)
        elif conn.vendor == "mysql":
            url = _build_db_url("mysql", conn.settings_dict, 3306)
            return rustlift.sql.mysql_query_json_bytes(url, sql, sql_params)
    except Exception:
        return None
    return None


def queryset_json_response(queryset: Any, **kwargs: Any) -> HttpResponse:
    """Serialize a Django QuerySet to JSON using RustLift when possible.

    Extracts the SQL compiled by Django's ORM (`queryset.query.sql_with_params()`)
    and executes it directly in Rust for parameterless SQLite, PostgreSQL, or
    MySQL queries, falling back automatically to
    ``RustLiftJsonResponse(list(queryset), safe=False)``.
    """
    payload = execute_queryset_json_bytes(queryset)
    if payload is not None:
        kwargs.setdefault("content_type", "application/json")
        return HttpResponse(content=payload, **kwargs)

    return RustLiftJsonResponse(list(queryset), safe=False, **kwargs)


__all__ = [
    "RustLiftJsonResponse",
    "execute_queryset_json_bytes",
    "get_rustlift_settings",
    "queryset_json_response",
]
