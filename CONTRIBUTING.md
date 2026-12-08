# Contribuir a RustLift

¡Gracias por tu interés en contribuir a **RustLift**!

## Configuración del Entorno

Consulta [DEVELOPMENT.md](DEVELOPMENT.md) para instalar Rust Stable, Python 3.11+, `maturin` y `pytest`.

## Estándares de Código

- **Rust**:
  - Formateo obligatorio con `cargo fmt`.
  - Cero advertencias con `cargo clippy --workspace --all-targets -- -D warnings`.
  - Todos los tests deben pasar: `cargo test --workspace`.
  - No introducir bloques `unsafe` sin justificación documentada.
- **Python**:
  - Type hints y docstrings en todas las APIs públicas.
  - Tests de equivalencia y casos límite en `pytest`.
- **Benchmarks**:
  - Nunca afirmar mejoras de rendimiento sin pruebas reproducibles en el mismo hardware y con los mismos datos.

## Pull Requests

1. Crea una rama descriptiva desde `main`.
2. Asegúrate de que CI (`rust` y `python`) pase completamente.
3. Actualiza `CHANGELOG.md` si el cambio afecta a la API pública.
