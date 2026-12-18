# AXIOM Research 001 — Rattle

**Fecha:** 2026-12-18 · **Investigador:** Nexo · **Método:** lectura estática selectiva mediante GitHub. No se compiló Rattle ni se ejecutaron sus pruebas. No es una auditoría exhaustiva ni una reverificación de teoremas.

Fuente: [anthropics/rattle @ 3237c1496bb7566637d2bacf51c67d8c984d4e56](https://github.com/anthropics/rattle/commit/3237c1496bb7566637d2bacf51c67d8c984d4e56), publicación inicial 2026-12-17; único commit reportado en la historia pública consultada. Citar este SHA antes de comparar otras revisiones.

## 1. Hallazgo central y alcance

Rattle es un lenguaje de propósito general de sistemas, similar a Rust, con contratos formales y backend x86-64 Linux. Tres subsistemas: Rattle (compilador, lógica, bibliotecas), AnTT (verificador de términos de prueba) y x86-model (modelo formal en Lean y AnTT).

Flujo: código fuente → frontend confiado → MIR formal → backend con teoremas de refinamiento → bytes ejecutables ELF → modelo x86/Linux. AnTT comprueba obligaciones a un lado del flujo, no constituye un runtime de inferencia. La corrección del frontend no está demostrada porque la semántica formal empieza en MIR. La corrección del backend de fuente no implica automáticamente que el binario de compilación, su bootstrap, linker o dependencias estén verificados. Rattle es una preview de investigación, declara que no está auditado para desplegar/verificar código hostil, y actualmente no acepta contribuciones. No contactar al equipo ni enviar propuestas sin autorización.

Los autores reportan ejemplos verificados de un compilador de expresiones, descompresión zlib (aprox. 1,5× libdeflate en sus pruebas preliminares) y ray tracing competitivo; no son resultados reproducidos por AXIOM. No establecer una clasificación de rendimiento ni atribuir a Rattle las mediciones de otras plataformas.

## 2. MIR y contratos

MIR separa sintaxis/tipos y semántica; funciones denotan árboles de operaciones, elecciones y llamadas. La máquina interleva árboles de hilos, con mundo y trazas de solicitudes/respuestas. Los locales son valores, la memoria son bytes con procedencia de punteros; el layout y target son parámetros. El tipado rechaza operaciones ausentes en el target. Fallo (comportamiento indefinido) y aborto definido son distintos. La lógica y los contratos de biblioteca son necesarios para propiedades como seguridad de heap. Modos de aritmética incluyen strict (overflow puede fallar), wrapping, saturating y modos de NaN.

`IsVerified` combina tipado, carga del programa y corrección respecto de una claim sobre inputs admisibles. `always` restringe trazas, `ensures` expresa resultado al terminar, total requiere hipótesis de fairness y respuestas; agotamiento de recursos puede abortar aun con contrato. `requires` y `ensures` se elevan a obligaciones sobre MIR. Sin prueba y sin las hipótesis correctas no hay garantía.

Fuentes exactas:
- [Semántica MIR](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/logic/semantics/README.md).
- [Syntax.antt](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/logic/semantics/language/src/Syntax.antt).
- [Denotation.antt](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/logic/semantics/denotation/src/Denotation.antt).
- [Machine.antt](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/logic/semantics/machine/src/Machine.antt).
- [Verified.antt](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/logic/guarantees/src/Verified.antt) y [garantías](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/logic/guarantees/README.md).

## 3. AnTT y backend

AnTT aplica teoría de tipos cúbica cartesiana predicativa con tipos inductivos superiores. Elaboración y tácticas producen términos; el kernel los comprueba. Judge es el kernel principal, proved es otro kernel usado por antt-core. Según la documentación ambos eran muy recientes; el teorema Lean de consistencia citado para el segundo no estaba publicado y las garantías no cubren todos los mecanismos (p. ej. sealing). macOS compila pero no tiene la misma validación, caché, vigilancia de memoria ni segundo kernel según la descripción de ese SHA. No adoptar AnTT obligatoriamente; estudiar la separación de generador y verificador.

- [AnTT overview](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt/docs/overview.md), [kernel judge](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt/kernels/judge/src/lib.rs), [interfaz elaborador/kernel](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt/crates/antt-elab/src/session/kernel.rs), [rechecker direct.rs](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt/crates/antt-core/src/direct.rs).

`IsCompiledFrom` vincula el ejecutable a un comportamiento permitido por MIR seguro; `IsBuiltFrom` combina esto con las claims de `IsVerified`. El refinamiento cubre trazas observables y ejecuciones bajo hipótesis de ambiente, fairness, no FFI, límites y excepciones; no tiempo de ejecución ni toda la realidad del sistema. Modela abortos por recursos (incluye stack overflow en operaciones permitidas). Un programa que aborta inmediatamente puede satisfacer algunas postcondiciones de manera vacía. Verificar también progreso y resultados, no únicamente ausencia de respuestas incorrectas.

- [Executable.antt](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/backend/refinement/linux/specs/Executable.antt), [Behavior.antt](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/backend/refinement/behavior/src/Behavior.antt), [Program.antt](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/backend/codegen/specs/Program.antt), [Guarantee.antt](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/cli/verified/proofs/Guarantee.antt).
- [Teorema backend](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/backend/refinement/README.md) y [detalles](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/backend/refinement/DETAILS.md).

Optimizador: analiza llamadas, decide instancias, reescribe con presupuesto; especialización, inlining, propagación, sweep, poda, entre otros. `make_plain` convierte atómicos en operaciones ordinarias bajo condiciones de programa de un hilo, con contrato y teorema. Lección: cada transformación debe declarar condiciones de aplicación y propiedad preservada.
- [MIR optimizer](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/backend/passes/optimize/README.md).
- [Pass atomics](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/backend/passes/atomics/pass/src/program.rt).

## 4. Modelo de máquina

El modelo Lean (fuente de verdad reportada) y su gemelo AnTT describen decodificación/encoding, registros, memoria, x86-TSO, páginas, interrupciones, hilos y procesos Linux 6.18. Instrucciones denotan árboles de solicitudes y cada paso interleva procesadores; fuera de cobertura puede estar stuck. `EncodeDecodes` comprueba roundtrip codificador/decodificador en el modelo. `InterpreterExact` y teoremas de memoria tienen hipótesis específicas. Concordancia con hardware real probada experimentalmente, no demostrada universalmente; equivalencia Lean/AnTT asumida. Nada de esto autoriza afirmar soporte de AArch64/macOS.

- [x86-model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/x86-model/README.md), [x86](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/x86-model/x86/README.md), [x86 claim](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/x86-model/x86/docs/CLAIM.md), [Linux claim](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/x86-model/x86-user/docs/CLAIM.md).
- [RoundTrip.lean](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/x86-model/x86/lean/X86/Proofs/Encode/RoundTrip.lean), [UserMachine Step.lean](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/x86-model/x86-user/lean/X86User/Machine/Step.lean).

AXIOM recomienda una primera máquina abstracta y luego un subconjunto AArch64 mínimo. No construir el modelo completo del Mac como requisito para el primer prototipo ni extrapolar pruebas x86 a ARM64.

## 5. Ejemplo relevante: exprc

Un compilador pequeño genera instrucciones de evaluación, luego un ELF que imprime el valor. El contrato relaciona el resultado del intérprete con la traza de salida del ejecutable, bajo requisitos de arranque y escrituras exitosas. Twinning AnTT vincula las funciones con especificaciones. Código: 
- [expr.rt](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/examples/exprc/src/expr.rt) (aritmética modular de palabras de 64 bits, no checked I64 de AXIOM; no división en ese lenguaje).
- [evaluate.rt](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/examples/exprc/src/evaluate.rt) (emisión de código con valor en rax), [lib.rt](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/examples/exprc/src/lib.rt) (contrato).
- [Process.antt](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/examples/exprc/specs/Process.antt) y [Compile.antt](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/examples/exprc/proofs/Compile.antt).

No importar las pruebas directamente: max I64 + 1 envuelve en exprc, AXIOM devuelve Overflow. Adaptar estructura de demostración, no el significado. Primero demostrar evalAXIR = specI64; después evalAXBC(lower(p)) = evalAXIR(p); finalmente execAXN(compile(p)) = evalAXIR(p) dentro del modelo, con resultados/errores y supuestos explícitos.

## 6. Amenazas y pruebas

Base de confianza: AnTT/kernel/elaborador/caché, frontend/lectura de contratos, definiciones y bibliotecas, modelo de máquina/OS, driver, bootstrap binario y dependencias, build y SHA-256. Los autores señalan fallos de frontend, cachés obsoletas, contratos engañosos, FFI tratada como axiomas, falta de garantía de progreso ante recursos, modelos con omisiones, ausencia de garantías de tiempo constante/canales laterales. La verificación no defiende por sí sola frente a fuente/build hostil o atacante en el equipo. No convertir recheck en garantía absoluta.

Fuentes: [Threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md), [detalles](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL_DETAILS.md), [soundness record](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt/docs/soundness-record.md).

Pruebas especialmente útiles para adaptar:
| Archivo | Técnica | Adaptación AXIOM |
|---|---|---|
| [variants.sh](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/programs/variants.sh) | Variante rota rechazada por motivo esperado y cambio inocuo aceptado | Mutación, parches, controles positivos/negativos |
| [backend fuzz main.rt](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/backend/codegen/baseline/tests/fuzz/src/main.rt) | Generación por seed, comparación de salida y estado intérprete/binario | Entradas y programas AXIR, AXBC/AXN; mantener seed, timeout y errores |
| [forged.rs](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt/crates/antt-core/tests/core/forged.rs) | Rechazo de términos falsos y archivos manipulados en múltiples kernels | Evidencia y certificados falsificados; prueba de verificador |
| [recheck](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/bootstrap/recheck/README.md) | Verificador distinto y backend pequeño bajo supuestos | Separar producción y comprobación; no confundir independencia con prueba |
| [bootstrap](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/bootstrap/README.md) | Etapas y comparación de dos últimas builds O3 | Reproducibilidad futura, no prueba de procedencia |

La documentación de amenaza detalla ~26000 programas generados para frontend, ~14000 pruebas de inferencia y fuzzing backend, con defectos encontrados. Parte de las campañas corresponden a versiones anteriores; no asumir un PASS propio de la revisión pública. 

Recursos documentados para Rattle: x86-64/Linux/AVX2, bootstrap 4–6h en 12 núcleos/32 GiB, pruebas generales ~90 min y pruebas del compilador ~45 min, 100 GB de disco recomendado, recheck ambos kernels ~41 GB. Son costes de construir/verificar una infraestructura más extensa, no memoria de las aplicaciones finales y no infraestructura total del equipo. Fuente: [Rattle README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md). No ejecutar su suite en el M4 nativo; una VM emulada no es comparación de rendimiento nativo. No lanzar código no confiable sin aislamiento y permiso.

## 7. Comparación y oportunidad

| Rattle | AXIOM candidato |
|---|---|
| MIR semántica formal, contratos, backend verificado con supuestos | AXS preview, I64 checked, AXC1 e integridad experimental |
| Teoremas y AnTT | Replay/cross-check independiente; formalización pendiente |
| x86-64 Linux y ejemplos avanzados | Apple Silicon; AXIR/AXBC/AXN pendientes |
| Superficie Rust-like | Representación semántica diseñada para agentes como objetivo |
| Verificación formal como foco | Eficiencia de IA, identidad/linaje, evidencia, rendimiento y evolución futura como dirección |

No afirmar superioridad actual. AXIOM puede aportar una pregunta distinta: si los agentes trabajan directamente con grafos semánticos compactos, ¿reducen tokens, coste y errores manteniendo comportamiento y rendimiento? ¿Es posible transferir ese beneficio a otros toolchains como Rattle mediante una frontera semántica comprobada? Esto es hipótesis y no interoperabilidad implementada.

La metodología propuesta está en [Research 002 / Demonstrator 001](002-demonstrator.md). Mantener lectura crítica, fijar commits, documentar hipótesis, medir recursos propios y no contactar externos ni alterar el candidato.
