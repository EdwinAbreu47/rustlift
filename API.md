# Referencia de API — RustLift

## `rustlift.json`

- `loads(data: str | bytes) -> Any`: Parsea una cadena JSON o bytes UTF-8 a objetos Python. Lanza `ValueError` ante JSON vacío/inválido y `TypeError` ante tipos no soportados.
- `dumps(obj: Any) -> str`: Serializa objetos Python (`dict`, `list`, `str`, `int`, `float`, `bool`, `None`) a JSON. Rechaza `NaN`/`Infinity` con `ValueError` y claves no-string o tipos no serializables con `TypeError`.
- `validate(data: str | bytes) -> bool`: Devuelve `True` si `data` es JSON estructuralmente válido, `False` en caso contrario.
- `loads_batch(items: list[str | bytes]) -> list[Any]`: Parsea una lista de documentos JSON.
- `dumps_batch(items: list[Any]) -> list[str]`: Serializa una lista de objetos Python reutilizando un buffer interno.

## `rustlift_django`

- `RustLiftJsonResponse(data, encoder=None, safe=True, json_dumps_params=None, **kwargs)`: Reemplazo compatible de `django.http.JsonResponse` con fallback automático.
- `get_rustlift_settings() -> dict[str, Any]`: Devuelve la configuración `settings.RUSTLIFT` combinada con los valores por defecto.

## `rustlift_drf`

- `RustLiftJSONRenderer`: Renderer compatible con `rest_framework.renderers.JSONRenderer` con fallback automático.
- `RustLiftJSONParser`: Parser compatible con `rest_framework.parsers.JSONParser` que lanza `rest_framework.exceptions.ParseError` ante JSON inválido.
