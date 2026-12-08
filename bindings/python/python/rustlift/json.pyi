from typing import Any

def loads(data: str | bytes) -> Any:
    """Parse a JSON string or UTF-8 bytes into Python objects."""
    ...

def dumps(obj: Any) -> str:
    """Serialize a Python object into a JSON string."""
    ...

def validate(data: str | bytes) -> bool:
    """Return True if data is structurally valid JSON, False otherwise."""
    ...

def loads_batch(items: list[str | bytes]) -> list[Any]:
    """Parse a list of JSON strings or bytes into a list of Python objects."""
    ...

def dumps_batch(items: list[Any]) -> list[str]:
    """Serialize a list of Python objects into a list of JSON strings."""
    ...
