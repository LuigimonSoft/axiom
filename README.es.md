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

## Flujo reproducible para agentes (experimental)

Fuente de referencia: `02e8f553562c9a7b70614d755fb8cf8024dbac61`. Prepara un checkout nuevo y separado de ese commit, con directorio de compilación nuevo, sin reset ni clean del trabajo existente. El HEAD que contiene esta guía puede ser posterior; cualquier revalidación posterior requiere su propio SHA y evidencia. Desde la raíz del checkout de referencia, verifica SHA y estado limpio antes de compilar correctamente allí; no uses un binario anterior. Registra las herramientas reales y la compilación; el estado limpio no demuestra procedencia del artefacto. Los resultados siguientes son expectativas, no observaciones ni certificación. Usa una sesión nueva de shell compatible con POSIX y un directorio temporal local de confianza; conserva los archivos y no reutilices rutas ni sobrescribas evidencias. Detente ante cualquier fallo de preparación, lanzamiento, redirección, escritura o captura, o flujo ausente; no interpretes fallos del shell como estados AXIOM. Los estados guardados son candidatos a estados AXIOM: comprueba también los flujos y descarta la captura si hay indicios de fallo del shell o de escritura.

```sh
reference=02e8f553562c9a7b70614d755fb8cf8024dbac61
actual=$(git rev-parse HEAD) || exit 1
[ "$actual" = "$reference" ] || exit 1
dirty=$(git status --porcelain) || exit 1
[ -z "$dirty" ] || exit 1
rustc -vV || exit 1
cargo -V || exit 1
cargo build --release --locked || exit 1
work=$(mktemp -d) || exit 1
printf '%s\n' "$work" || exit 1
capture() {
    name=$1
    shift
    [ -x "$1" ] || exit 1
    (
        exec 3>"$work/$name.stdout" 4>"$work/$name.stderr" || exit 1
        if "$@" >&3 2>&4; then
            status=0
        else
            status=$?
        fi
        case "$status" in
            0|1|2) ;;
            *) exit 1 ;;
        esac
        [ -f "$work/$name.stdout" ] && [ -f "$work/$name.stderr" ] || exit 1
        printf '%s\n' "$status" >"$work/$name.status" || exit 1
    ) || exit 1
}
capture run ./target/release/axiom run examples/add.axm --a 12 --b 4
capture graph ./target/release/axiom graph examples/add.axm
capture print ./target/release/axiom print examples/add.axm
```

Expectativas: los tres terminan con estado 0 y stderr vacío. Run emite `{"ok":"16"}` más LF; graph emite la envoltura canónica más LF; print emite fuente determinista terminada en LF. La proyección estructural conserva el nombre y el orden de operandos; la normalizada omite el nombre y ordena las referencias solo para add/mul. Las proyecciones hash excluyen el LF final. Ninguna identidad AXS es la identidad AXIR separada ni una prueba general de equivalencia. Véase [Identidad AXS](specification/axs-identity.md).

El BASE siguiente es un ejemplo público independiente copiado, llamado bridge, no la unidad addition anterior ni una traducción generada por CLI. Para exportación programática, véase [Graph::lower_axir_p0](specification/axs-axir-lowering.md), disponible solo como biblioteca. Los archivos locales regulares siguientes contienen bytes exactos sin LF.

```sh
printf '%s' '{"contract":"p0.2","effects":[],"inputs":["I64","I64"],"instructions":[{"args":[{"input":0},{"input":1}],"id":"result","op":"checked.add","type":"I64"}],"return":{"node":"result"},"return_type":"Result<I64,ArithmeticError>","schema":"axir-p0-v1","unit":"bridge"}' >"$work/base.json" || exit 1
printf '%s' '["-7","3"]' >"$work/input.json" || exit 1
printf '%s' '["9223372036854775807","1"]' >"$work/overflow.json" || exit 1
capture validate ./target/release/axiom axir validate "$work/base.json"
```

Antes de ejecutar cualquiera de las dos evaluaciones, inspecciona los archivos guardados de validate: estado 0, envoltura con `"valid":true` y `base_identity`, y stderr vacío. Detente si falta algún archivo o hay discrepancia. Solo entonces continúa:

```sh
capture evaluate ./target/release/axiom axir evaluate "$work/base.json" "$work/input.json"
capture overflow ./target/release/axiom axir evaluate "$work/base.json" "$work/overflow.json"
```

Expectativas: validate termina con estado 0, `"valid":true` y un campo `base_identity`; evaluate termina con estado 0 y `{"ok":"-4"}`; overflow termina con estado 2, regla `EVAL.OVERFLOW`, rango `[0,9,0,1]` y sin valor de éxito. Las tres respuestas normales carecen de LF final y tienen stderr vacío. Las envolturas de error aritmético legado pueden terminar con estado 0; no todos los errores legados lo hacen. Los errores de programa AXIR terminan con estado 2. Los fallos AXIR de uso, lectura o transporte de salida terminan con estado 1: el uso informa por stderr, el fallo de lectura emite INTERNAL.FAILURE de emergencia por stdout más stderr y el fallo de salida puede dejar stdout incompleto. INTERNAL.FAILURE heredado de request/patch puede terminar con estado 2. Inspecciona tanto el estado como la envoltura; véase [AXIR P0.2](specification/axir-p0.md).

Antes de adoptar cualquier candidato de patch, revísalo y valídalo independientemente; la validación satisfactoria o la identidad por sí solas no establecen equivalencia. No lo apliques ni hagas commit automáticamente. Para el traspaso entre agentes, conserva el SHA exacto de la fuente, las herramientas, el comando, los bytes de entrada, el estado observado y stdout/stderr originales, el cambio propuesto y la revisión independiente. Excluye credenciales y fixtures privados. Este flujo no añade garantías de recursos, certificación, benchmark ni ahorros medidos de tokens o tiempo.

### Revisión local finita de AXIR opcional (piloto experimental)

Para un ejecutable AXIOM ya compilado y confiable, la herramienta opcional de
Python 3 y biblioteca estándar recoge evidencia de un parche AXIR **aportado por
el usuario** y una lista finita y ordenada de entradas explícitas. No genera,
aplica, edita, confirma ni aprueba cambios. Usa únicamente los recursos existentes
de Linux/macOS, con rutas locales absolutas, confiables y estables: ejecutable,
base, parche, directorio de salida existente y 1–64 archivos de entrada. El
directorio debe estar separado del trabajo revisado; conserva la evidencia para
revisión humana. La forma posicional (sustituye cada marcador por una ruta
absoluta) es:

```text
python3 scripts/axir_review.py ABS_EXE ABS_BASE ABS_PATCH ABS_OUTPUT_PARENT ABS_INPUT [ABS_INPUT ...]
```

La herramienta copia los bytes suministrados a un directorio privado nuevo,
valida la base, solicita un candidato estructural a la CLI AXIR existente,
valida el candidato y observa la evaluación de base/candidato en orden para
cada entrada aportada. Conserva stdout/stderr crudos y metadatos separados por
intento, además de un informe legible. El primer fallo fatal impide llamadas
posteriores; un error aritmético comprobado del programa puede ser una
observación completada. El código de salida 0 significa que se observaron todos
los pares finitos (con o sin diferencias observadas), no que el parche sea
correcto; 1 significa incompleto. Un prefijo parcial nunca equivale a un resultado
completo sin cambios. No se garantiza equivalencia global, prueba de reparación,
seguridad, aislamiento, rendimiento ni API pública.

El piloto admite un subconjunto JSON ASCII imprimible más estrecho que el
producto; el rechazo local del subconjunto es incompleto, no un diagnóstico del
producto. Límites operativos: 30 segundos por proceso, 600 segundos para la
ventana de etapas con procesos, 4 MiB de stdout y 64 KiB de stderr por llamada,
64 MiB de captura acumulada, 1 MiB de candidato serializado; límites de origen
de 128 MiB para ejecutable, 2 MiB para base, 256 KiB para parche y 64 KiB por
entrada. No hay límite temporal estricto ante bloqueos del sistema de archivos
o del SO. Se confía en el ejecutable, entorno y jerarquía de directorios
aportados; no es un aislamiento adversarial ni de red. No se aplica nada a los
originales ni se elimina automáticamente la evidencia.

El piloto público R01–R13 M1 de expectativas independientes es independiente de
las pruebas ordinarias del producto; requiere los 33 fixtures con pins
independientes, un ejecutable explícito y un directorio absoluto de pruebas
confiable. Por perfil se prevén 57 llamadas AXIR, 52 respuestas aceptadas, 10
pares completados, 6 diferencias observadas y 13 clasificaciones de flujo. El
roster opcional de fallos/seam queda fuera de este piloto; la preparación por sí
sola no acredita medición ni resultado de pruebas.
