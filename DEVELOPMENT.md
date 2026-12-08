# Guía de Desarrollo — RustLift

## Requisitos Previos

- **Rust Stable**: `rustc` y `cargo` (probado con `1.100.0`).
- **Python 3.11+**: probado con `Python 3.12 (64-bit)`.
- **Herramientas Python**: `maturin`, `pytest`, `pytest-benchmark`.

## Configuración del Entorno Local (Windows PowerShell)

```powershell
# 1. Crear y activar entorno virtual
py -3.12 -m venv .venv
.\.venv\Scripts\Activate.ps1

# 2. Instalar dependencias de desarrollo
pip install maturin pytest pytest-benchmark

# 3. Compilar e instalar el paquete Python en modo release
maturin develop --release --manifest-path bindings/python/Cargo.toml
```

## Comandos de Verificación

### Rust
```powershell
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo bench -p rustlift-json
```

### Python
```powershell
pytest bindings/python/tests -v
python benchmarks/json/bench_python_json.py
python examples/python/basic_json.py
```
