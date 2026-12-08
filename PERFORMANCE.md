# Rendimiento y Benchmarks — RustLift

## Metodología

- Mismo hardware y misma sesión de ejecución.
- Warm-up previo (`5` iteraciones) antes de medir (`20` iteraciones).
- Verificación de equivalencia funcional antes de registrar tiempos.
- Métrica reportada: mediana (`p50`) en milisegundos.

## Resultados Reales Medidos (Windows x86_64, Python 3.12.0, RustLift 0.1.0)

### 1. Python `json` stdlib vs `rustlift.json` (`benchmarks/json/bench_python_json.py`)

| Registros | Operación | `stdlib json` p50 (ms) | `rustlift.json` p50 (ms) |
|----------:|-----------|-----------------------:|-------------------------:|
| 10        | `loads`   | 0.010                  | 0.007                    |
| 10        | `dumps`   | 0.012                  | 0.005                    |
| 100       | `loads`   | 0.087                  | 0.070                    |
| 100       | `dumps`   | 0.103                  | 0.039                    |
| 1000      | `loads`   | 0.941                  | 0.805                    |
| 1000      | `dumps`   | 0.996                  | 0.423                    |
| 10000     | `loads`   | 10.687                 | 10.761                   |
| 10000     | `dumps`   | 10.814                 | 4.229                    |

### 2. DRF `JSONRenderer` vs `RustLiftJSONRenderer` (`benchmarks/django/bench_drf_json.py`)

| Registros | DRF `JSONRenderer` p50 (ms) | `RustLiftJSONRenderer` p50 (ms) |
|----------:|----------------------------:|--------------------------------:|
| 10        | 0.010                       | 0.004                           |
| 100       | 0.073                       | 0.025                           |
| 1000      | 0.695                       | 0.219                           |
| 10000     | 7.325                       | 3.025                           |

## Reproducción

```powershell
.\.venv\Scripts\python.exe benchmarks/json/bench_python_json.py
.\.venv\Scripts\python.exe benchmarks/django/bench_drf_json.py
```
