"""Opt-in runtime optimizer that selects between RustLift and stdlib json."""

from __future__ import annotations

import json as _stdlib_json
from typing import Any

from rustlift._rustlift import json as _rust_json


class AdaptiveJsonOptimizer:
    """Selects between RustLift and Python stdlib json based on payload size."""

    def __init__(self, min_loads_bytes: int = 512, min_dumps_items: int = 10) -> None:
        self.min_loads_bytes = min_loads_bytes
        self.min_dumps_items = min_dumps_items
        self.rust_calls = 0
        self.fallback_calls = 0

    def loads(self, data: str | bytes) -> Any:
        size = len(data)
        if size >= self.min_loads_bytes:
            self.rust_calls += 1
            return _rust_json.loads(data)
        self.fallback_calls += 1
        return _stdlib_json.loads(data)

    def dumps(self, obj: Any) -> str:
        use_rust = isinstance(obj, (list, dict)) and len(obj) >= self.min_dumps_items
        if use_rust:
            try:
                res = _rust_json.dumps(obj)
                self.rust_calls += 1
                return res
            except (TypeError, ValueError):
                pass
        self.fallback_calls += 1
        return _stdlib_json.dumps(obj)

    def get_diagnostics(self) -> dict[str, int]:
        return {
            "rust_calls": self.rust_calls,
            "fallback_calls": self.fallback_calls,
            "min_loads_bytes": self.min_loads_bytes,
            "min_dumps_items": self.min_dumps_items,
        }
