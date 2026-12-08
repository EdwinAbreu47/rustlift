# Arquitectura de RustLift

> **Estado**: Fase 1 (Fundación) — Núcleo Rust + Motor JSON + Bindings Python (PyO3/Maturin).

## 1. Visión General

**RustLift** ("Make existing software faster") es un monorepo diseñado con una separación estricta entre:
1. **Núcleo nativo en Rust (`crates/`)**: independiente de cualquier lenguaje o framework anfitrión.
2. **Bindings nativos (`bindings/`)**: adaptadores delgados que exponen el núcleo a ecosistemas como Python (PyO3), y en el futuro .NET, Node.js y Java.
3. **Integraciones de frameworks (`integrations/`)**: adaptadores opt-in (planificados para Django, DRF, FastAPI).

```mermaid
flowchart TD
    PyApp["Aplicación Python / Framework"] --> PyBinding["bindings/python (PyO3 + Maturin)"]
    PyBinding --> JsonEngine["crates/rustlift-json"]
    JsonEngine --> Core["crates/rustlift-core"]
    Core -.->|"Futuro"| ValEngine["rustlift-validation (Planificado)"]
    Core -.->|"Futuro"| TransEngine["rustlift-transform (Planificado)"]
```

## 2. Frontera FFI y Estrategia de GIL (Python)

- **Sin `panic!` a través de FFI**: Todas las funciones públicas del núcleo devuelven `Result<T, RustLiftError>`. El binding Python convierte `RustLiftError` en excepciones Python apropiadas (`ValueError`, `TypeError`, `RuntimeError`).
- **Liberación del GIL (`py.detach` / `Python::allow_threads`)**:
  - Durante el parsing de cadenas JSON (`loads`, `loads_batch`, `validate`), la lectura de `&str` y el parsing a `serde_json::Value` pueden ejecutarse fuera del GIL cuando la entrada ya ha sido extraída a memoria Rust.
  - La construcción de objetos Python (`PyDict`, `PyList`, `PyString`, etc.) requiere adquirir el GIL y se realiza de forma segura dentro del contexto `Python<'py>`.
- **Cero `unsafe` innecesario**: La Fase 1 no requiere bloques `unsafe` en el núcleo ni en los bindings de Python.

## 3. Ownership y Gestión de Memoria

- El núcleo (`rustlift-json`) ofrece variantes con reutilización de buffers (`dumps_value_into(&Value, &mut Vec<u8>)`) para evitar asignaciones repetidas en procesamiento por lotes.
- Los datos devueltos a Python son propiedad del intérprete Python una vez convertidos; las estructuras intermedias de Rust se liberan inmediatamente al salir del ámbito.

## 4. Decisiones de Diseño

- **Cargo Workspace**: Permite compartir versiones de dependencias (`serde`, `serde_json`, `thiserror`, `pyo3`, `criterion`) y compilar/testear todo el proyecto de forma unificada.
- **No crear módulos vacíos**: Solo se crean crates y paquetes con funcionalidad real, compilable y testeada.
