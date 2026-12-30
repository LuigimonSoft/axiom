# AXIOM

[English](README.md) | [Español](README.es.md)

**Diseñado por la inteligencia. Verificado por evidencias. Ejecutado por el silicio.**

AXIOM es un proyecto experimental de lenguaje de programación nativo para IA, pensado para el desarrollo multiagente, la seguridad verificable, la depuración determinista y la ejecución nativa. Su desafío de ingeniería a largo plazo es implementar ML-KEM-768 en el propio AXIOM.

## Estado actual: candidato 0.2.1 en remediación (no publicado)

Este paquete Rust (con la dependencia SHA-256 sha2 fijada y sus dependencias transitivas) implementa aritmética comprobada de enteros de 64 bits con signo y una interfaz JSON de terminal. Todavía no es un compilador AXIOM, VM, sandbox ni implementación criptográfica. No se afirma disponer de pruebas formales ni mediciones en M4. Las evidencias de CI y M4 físico corresponden a sus commits exactos; este candidato requiere una nueva validación.

## Primeros pasos (Apple Silicon)

Instala las herramientas de Apple (`xcode-select --install`, si faltan) y Rust estable desde https://rustup.rs/. Se requiere Rust 1.70 o posterior. Desde la raíz del repositorio:

```sh
rustc -vV
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
file target/release/axiom
./target/release/axiom add 12 4
./target/release/axiom div 12 0
```

Host esperado: `aarch64-apple-darwin`. Binario esperado: Mach-O ARM64. JSON esperado: `{"ok":"16"}` y `{"error":"DIVISION_BY_ZERO"}`. Los enteros se devuelven como cadenas decimales para preservar toda la precisión I64.

## Estructura

- `src/lib.rs`: semántica aritmética.
- `src/main.rs`: adaptador de terminal.
- `tests/`: pruebas de límites, diferenciales deterministas y CLI.
- [Especificación aritmética (inglés)](specification/arithmetic.md): contrato compartido provisional.

La prueba diferencial está diseñada para comparar 40.324 operaciones contra una referencia i128, con semilla 42 y entradas orientadas a límites. No constituye una implementación independiente de Tesela ni una demostración formal.

## Hoja de ruta

1. Congelar la semántica y comparar independientemente con Tesela.
2. Implementar AXS, AXIR tipado y VM determinista.
3. Generar ejecutables ARM64 y vincular evidencias a los artefactos.
4. Incorporar aislamiento de depuración multiagente y autorización de release.
5. Añadir arreglos fijos, tipos secretos y operaciones criptográficas verificadas; implementar ML-KEM-768 con vectores oficiales y auditoría externa.

Apple Silicon es el primer destino. El fundador conserva la autoridad de publicación. La criptografía experimental no debe usarse en producción. La elección de licencia está pendiente de aprobación del fundador.

## Vista previa 0.2.0
[Especificación AXS](specification/axs-preview.md). Ejecuta `cargo fmt`, `cargo test --locked`, `cargo build --release --locked`. Después `./target/release/axiom run examples/add.axm --a 12 --b 4` y `./target/release/axiom graph examples/add.axm`.

Comparación (Python 3 solo transporte): `python3 interoperability/compare.py independent/tesela/results/cases.jsonl independent/tesela/results/spec.jsonl`. Consulta los registros de CI y auditoría asociados al SHA antes de aceptar el candidato. Aún no es un compilador completo.

## AXIR experimental (Gate I)

Interfaz experimental no certificada; no es una publicación ni sustituye AXS.

```sh
axiom axir --help
axiom axir validate BASE
axiom axir evaluate BASE INPUT
axiom axir patch BASE PATCH
```

Patch devuelve únicamente un candidato estructural, sin aplicar cambios ni demostrar equivalencia. Véase [AXIR P0.2](specification/axir-p0.md) para límites, compatibilidad y reversión.
