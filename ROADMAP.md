# Roadmap de RustLift

Este documento distingue explícitamente entre lo **Implementado**, **Experimental** y **Planificado**.

## Fase 1: Fundación (Completada)
- [x] Estructura de monorepo con Cargo Workspace.
- [x] `rustlift-core`: errores estructurados (`RustLiftError`) y configuración base.
- [x] `rustlift-json`: parsing, serialización, validación estructural, reutilización de buffers y operaciones por lotes.
- [x] `bindings/python`: paquete `rustlift` con PyO3 y Maturin (`rustlift.json`).
- [x] Suite de tests en Rust (`cargo test`) y Python (`pytest`).
- [x] Benchmarks reproducibles (`criterion` y `bench_python_json.py`).

## Fase 2: Procesamiento de Datos (Completada en núcleo Rust)
- [x] Optimización directa de `rustlift.json` en Python (sin `serde_json::Value` intermedio).
- [x] `rustlift-validation`: compilación de esquemas y validación masiva.
- [x] `rustlift-transform`: filter, projection, grouping, sorting, deduplication, aggregation.
- [x] `rustlift-parallel`: integración con Rayon y umbrales configurables.
- [ ] `rustlift-simd`: evaluación experimental de SIMD con fallback seguro.

## Fase 3: Ecosistema Django (Completada para Django y DRF)
- [x] `rustlift-django` y `rustlift-drf` (opt-in, fallback automático).
- [ ] Integración con FastAPI.
- [x] Benchmarks de renderizado DRF (`bench_drf_json.py`).

## Fase 4: Producción y CI/CD (Completada)
- [x] GitHub Actions multiplataforma (`.github/workflows/ci.yml`).
- [x] Documentación de producción (`CONTRIBUTING.md`, `SECURITY.md`, `PERFORMANCE.md`, `API.md`).
- [ ] Publicación de wheels en PyPI (pendiente de credenciales/release).

## Fase 5: Multilenguaje (Planificado)
- [ ] .NET (C ABI / P/Invoke).
- [ ] TypeScript / Node.js (`napi-rs`).
- [ ] Java (JNI / Panama).

## Fase 6: Optimización Transparente (Planificado)
- [ ] Selección en tiempo de ejecución basada en tamaño de datos y coste de transferencia.
