# Changelog

Todos los cambios notables de **RustLift** se documentarán en este archivo.

## [0.1.0-alpha] - 2026-12-07
### Añadido
- Inicialización del monorepo con Cargo Workspace.
- Documentación base: `ARCHITECTURE.md`, `ROADMAP.md`, `DEVELOPMENT.md`, `LICENSE` (Apache 2.0).
- `rustlift-core`: errores estructurados (`RustLiftError`) y configuración base.
- `rustlift-json`: motor JSON con `loads_str`, `dumps_value`, `dumps_value_into`, `validate_json`, `loads_batch`, `dumps_batch`.
- `bindings/python`: paquete `rustlift` con submódulo `rustlift.json` mediante PyO3 y Maturin.
- Tests unitarios en Rust y tests de equivalencia/casos límite en Python (`pytest`).
- Benchmarks reproducibles en Rust (`criterion`) y Python (`benchmarks/json/bench_python_json.py`).
- Optimización directa de `rustlift.json` en Python sin `serde_json::Value` intermedio.
- Crates `rustlift-parallel`, `rustlift-validation` y `rustlift-transform`.
- Integraciones opcionales `rustlift-django` y `rustlift-drf` con fallback automático y benchmark DRF.
- Workflow CI/CD multiplataforma (`.github/workflows/ci.yml`) y documentación (`CONTRIBUTING.md`, `SECURITY.md`, `PERFORMANCE.md`, `API.md`).
