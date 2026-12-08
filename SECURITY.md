# Política de Seguridad — RustLift

## Garantías de Seguridad en FFI

- **Cero `panic!` atravesando FFI**: Todas las funciones del núcleo devuelven `Result<T, RustLiftError>`, el cual se mapea a excepciones estándar de Python (`ValueError`, `TypeError`).
- **Minimización de `unsafe`**: El núcleo y los bindings de Python de RustLift están implementados en Rust seguro sin bloques `unsafe` propios.
- **Dependencias fijadas**: Las versiones de dependencias se mantienen reproducibles mediante `Cargo.lock`.

## Reporte de Vulnerabilidades

Si encuentras una vulnerabilidad de seguridad, por favor repórtala de forma privada a los mantenedores del proyecto antes de abrir un issue público.
