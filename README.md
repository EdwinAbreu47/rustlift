# RustLift

**Universal High-Performance Engine Powered by Rust.**  
*"Make existing software faster."*

RustLift permite a aplicaciones desarrolladas en Python (y en el futuro .NET, TypeScript, Java) delegar operaciones intensivas en CPU a un motor nativo optimizado en Rust sin reescribir la aplicación.

## Estado Actual (Fase 1 — MVP)

- **Implementado**:
  - `rustlift-core`: manejo de errores y configuración base.
  - `rustlift-json`: parsing, serialización, validación estructural y procesamiento por lotes en Rust.
  - `rustlift` (Python): bindings nativos con PyO3 y Maturin (`rustlift.json.loads`, `dumps`, `loads_batch`, `dumps_batch`, `validate`).
- **Planificado**:
  - Motores de validación de esquemas y transformación de colecciones.
  - Integraciones con Django, Django REST Framework y FastAPI.
  - Bindings para .NET, Node.js y Java.

Ver [ROADMAP.md](ROADMAP.md) para más detalles.

## Inicio Rápido (Python)

```python
import rustlift

data = rustlift.json.loads('{"service": "rustlift", "active": true, "items": [1, 2, 3]}')
serialized = rustlift.json.dumps(data)
is_valid = rustlift.json.validate('{"ok": true}')
```

## Instalación Local para Desarrollo

Consulta [DEVELOPMENT.md](DEVELOPMENT.md) para compilar el módulo nativo con `maturin develop --release`, ejecutar los tests (`cargo test` y `pytest`) y correr los benchmarks reproducibles.

## Licencia

Apache License 2.0. Ver [LICENSE](LICENSE).
