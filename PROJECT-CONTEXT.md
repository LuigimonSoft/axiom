# AXIOM — Project continuity / Recuperación de contexto

**Última consolidación:** 2026-12-18 · **Autor del registro:** Nexo · **Autoridad:** fundador y mantenedores autorizados.

Este documento permite reconstruir el estado y la dirección de AXIOM sin depender de una conversación anterior. Es un registro de continuidad y decisiones estratégicas, no un RFC normativo, una certificación, una autorización de merge ni una publicación.

## Leer primero

1. [AGENTS.md](AGENTS.md): reglas de colaboración, evidencia y autoridad.
2. [Visión y roadmap estratégico](docs/strategy/vision-roadmap.md): acuerdos, arquitectura y extensiones diferidas.
3. [AXIOM Research 001 — Rattle](docs/research/001-rattle.md): revisión técnica con referencias a un commit exacto.
4. [AXIOM Demonstrator 001 / Research 002](docs/research/002-demonstrator.md): protocolos experimentales, recursos y criterios de aceptación.
5. Especificaciones y código del **SHA que realmente se está trabajando**. No inferir el estado del candidato a partir de los archivos de esta rama documental.

## 1. Identidad y dirección acordada

AXIOM aspira a ser un lenguaje de propósito general AI-native: diseñado por inteligencias artificiales para inteligencias artificiales, bajo supervisión humana, con semántica matemática explícita, ejecución nativa eficiente y garantías respaldadas por evidencia. La aritmética comprobada es el fundamento inicial, no el límite del lenguaje. ML-KEM-768 es un desafío de madurez, no el único propósito.

**Designed by Intelligence. Verified by Evidence. Executed by Silicon.**

Decisiones estratégicas del fundador:
- Priorizar lo viable y una primera trayectoria vertical que funcione. Las capacidades de dificultad media y alta se incorporarán después de consolidar el lenguaje, dejando preparados los límites de extensión sin sobrecargar el núcleo.
- Diseñar para agentes: densidad semántica, intercambio estructurado, parches y diagnósticos procesables; la vista humana es una proyección de auditoría, no una restricción de la representación primaria.
- Buscar mejoras medibles en exactitud, velocidad, tamaño, memoria y coste de creación por IA respecto de lenguajes existentes, sin afirmar superioridad universal.
- Explorar redes computacionales exactas y autooptimización verificable **sin entrenamiento ni inferencia estadística obligatoria**. Son investigación futura; no un requisito presente.
- Estudiar Rattle como referencia y preparar una contribución experimental reproducible de valor para su equipo, demostrando lo que podemos lograr con recursos limitados.
- Registrar también los recursos remotos de IA y CI; no presentar el desarrollo como exclusivamente local si no lo es.

## 2. Puntos de anclaje Git

| Referencia | Estado al 2026-12-18 |
|---|---|
| Repositorio | https://github.com/LuigimonSoft/axiom |
| Base documental | `master` en `f4b8c14d8acaa430c28ba98d90d00a79869c1b23` |
| PR de integridad | [PR #1](https://github.com/LuigimonSoft/axiom/pull/1), abierto, borrador, sin merge |
| Rama del candidato | `dev/0.2.1-integrity` |
| Candidato exacto | [`49c59209dd999eb9e21fd2138460c98476d6e593`](https://github.com/LuigimonSoft/axiom/commit/49c59209dd999eb9e21fd2138460c98476d6e593) |
| Referencia independiente Tesela | `5c096a057c50f55f3dd9b3db36353860b29a0000` (AXC1 rev1.2) |
| Rattle | [`3237c1496bb7566637d2bacf51c67d8c984d4e56`](https://github.com/anthropics/rattle/commit/3237c1496bb7566637d2bacf51c67d8c984d4e56) |
| Continuidad | `docs/project-continuity`, separada de la rama del candidato |

La rama de continuidad nace de master para que sus cambios documentales puedan revisarse independientemente. **No contiene el candidato 49c5920.** No usarla como baseline de ejecución ni mezclarla con el candidato durante su revisión. Consultar GitHub para verificar si el estado ha cambiado antes de actuar.

## 3. Estado técnico del candidato 0.2.1

Implementado en alcance experimental:
- I64 comprobado: suma, resta, multiplicación y división truncada hacia cero; overflow y división por cero como errores explícitos. Parser y prioridad de errores.
- AXS preview 2: un nodo puro, dos entradas posicionales I64, salida Result<I64,ArithmeticError>; tipos fijos, no tipado general. Identidades estructural y normalizada; normalización restringida a ordenar referencias ya disponibles en suma/multiplicación y omitir el nombre de unidad. No implica equivalencia semántica general.
- AXC1 rev1.2: serialización e identidades, evidencia experimental, replay, inventario de fuentes/dependencias/artefactos, comprobación del paquete y pruebas adversarias.
- El paquete Cargo sigue siendo 0.2.0 durante la candidatura; no se ha publicado 0.2.1.
- No hay AXIR general, AXBC, AXN, compilador nativo propio, demostración formal universal, atestación de procedencia, auditoría completa, ni aplicación criptográfica de producción.

Fuentes primarias:
- [Revisión documental RFC 0005/0006](https://github.com/LuigimonSoft/axiom/pull/1#issuecomment-7762797153). Satisfechos experimentalmente los requisitos recuperables R1–R8; parcial linaje persistente, artefactos AXBC/AXN, tipos generales y procedencia. Los textos íntegros originales no fueron localizados; no afirmar cumplimiento cláusula por cláusula.
- [CI del SHA exacto](https://github.com/LuigimonSoft/axiom/actions/runs/49735610564) (Ubuntu/macOS); [CI PR](https://github.com/LuigimonSoft/axiom/actions/runs/49735616718) sobre merge sintético, no merge real.
- [Validación física M4](https://github.com/LuigimonSoft/axiom/pull/1#issuecomment-7797025955): realizada por el fundador sobre el SHA exacto; registros de terminal revisados, paquete original privado no inspeccionado directamente por Nexo.
- [Identidad AXS](https://github.com/LuigimonSoft/axiom/blob/49c59209dd999eb9e21fd2138460c98476d6e593/specification/axs-identity.md) y [verificador de paquetes](https://github.com/LuigimonSoft/axiom/blob/49c59209dd999eb9e21fd2138460c98476d6e593/scripts/verify_dependency_archives.py).

| Evidencia comunicada | Cada entorno | Tres ejecuciones (Ubuntu, macOS CI y M4 físico) |
|---|---:|---:|
| Comparaciones aritméticas debug/release | 143144, 0 divergencias | 429432 |
| Evaluaciones AXS | 7744, 0 divergencias | 23232 |
| Batería congelada | 33 PASS, 2 INFO, 0 FAIL/SKIP/ERROR | 99 PASS |
| Mutantes detectados | 13/13 | 39/39 detecciones |
| Alteraciones aisladas del paquete rechazadas | 43/43 | 129/129 |

Los acumulados son repeticiones entre entornos, no casos únicos. La campaña usó 163 casos por mutante y detectó 154 divergencias deliberadas por entorno; original intacto. El reporte M4 registra formato, Clippy, tests, conformidad AXC1, desafío Dot, caché e inventarios satisfactorios. El paquete original fue conservado privadamente y reverificado; `integrity=checked replay=checked provenance=unattested`. La observación de hex mayúscula no prueba letras hexadecimales. No confundir evidencia de integridad o replay con una prueba, atestación, hermeticidad o ejecución autenticada.

Entorno M4 reportado: aarch64-apple-darwin, macOS 27.3, Rust/Cargo 1.85.1, Python 3.12.16, Go 1.27.5; CI Go 1.22. No publicar rutas locales, paquetes privados, claves ni otros datos sin permiso.

## 4. Bloqueos y siguiente paso

- La validación física del candidato exacto se reportó completada. No repetirla por confundir este SHA con candidatos anteriores.
- Pendiente: dictamen independiente de Tesela (confirmar estado actual), contraste íntegro de RFC 0005/0006 y aceptación humana. No consta autorización de merge/release. No contactar a Tesela ni a Anthropic por iniciativa propia.
- Mantener PR #1 abierto en borrador, SHA congelado; no merge, release, cambio de código ni nueva intervención en PR sin autoridad. No modificar las especificaciones protegidas.
- En paralelo, investigación/documentación y preparación de protocolos pueden hacerse fuera de la rama del candidato. Una vez autorizado el siguiente paso, diseñar el mínimo AXIR con tipos, semántica y reglas de error; confirmar alcance y RFC antes de escribir código.

## 5. Cómo recuperar el contexto en una sesión nueva

Desde un clon del repositorio, en modo lectura del historial (fetch actualiza referencias locales, no el candidato remoto):

```sh
git fetch origin
git show origin/docs/project-continuity:PROJECT-CONTEXT.md
git show origin/docs/project-continuity:docs/strategy/vision-roadmap.md
git show origin/docs/project-continuity:docs/research/001-rattle.md
git show origin/docs/project-continuity:docs/research/002-demonstrator.md
git ls-remote origin refs/heads/master refs/heads/dev/0.2.1-integrity refs/heads/docs/project-continuity
```

O abrir esta rama en GitHub y seguir los enlaces del índice. Consultar PR #1 y su último comentario autorizado. Si se requiere compilar el candidato, usar un worktree separado en el SHA exacto y árbol limpio. No confundir el SHA de esta documentación con el del software validado.

Prompt de recuperación:
> Actúa como Nexo, colaborador técnico de AXIOM. Lee PROJECT-CONTEXT.md, AGENTS.md y los documentos enlazados en docs/project-continuity. Verifica el estado real de PR #1 y sus SHAs; distingue decisiones, evidencia, hipótesis y pendientes. No modifiques el candidato, no contactes a terceros ni fusiones/publiques sin autorización. Resume qué está validado, qué falta y el siguiente paso viable según la autoridad del fundador.

## 6. Mantenimiento continuo

Al cerrar cada tarea registrar fecha, SHA base/final, alcance, decisión, archivos, pruebas con comandos/exit status, evidencias y enlaces, recursos, limitaciones, bloqueos y siguiente acción. Actualizar el registro documental mediante un cambio independiente y auditable. No copiar una conversación completa ni almacenar secretos. Cambiar los estados únicamente con fuentes verificables. AGENTS.md y especificaciones aprobadas tienen prioridad sobre propuestas; si hay conflicto, solicitar aclaración.


## 7. Actualización posterior — 2026-12-20: auditoría Tesela y AXCV / Astra Ultra

Esta sección es posterior a la consolidación 2026-12-18 de las secciones anteriores y prevalece sobre sus referencias a una auditoría de Tesela todavía pendiente.

- Tesela comunicó **CONDITIONAL PASS** para el candidato inalterado \`49c59209dd999eb9e21fd2138460c98476d6e593\`: C1 tipos AXS externos estructurados, C2 entorno \`declared\` completo y C3 \`verify_cross\` sólo prueba acuerdo aunque todos concuerden en un resultado falso. Diez hallazgos F-01–F-10 siguen pendientes de remediación. El fallo de acuerdo falso no rompe por sí mismo la ruta principal de \`verify\`.
- Astra Ultra comunicó investigación experimental de **verificación contextual incremental**: grafo sintético de 4.099 nodos, revalidación de dos nodos, aproximadamente 305× en sesión preparada favorable; preparación ~845 µs y peor caso presupuestado ~146 µs frente a ~141 µs completo. No se ha demostrado ventaja global frente a Rattle ni reducción de tokens. Prototipo Rust, oráculo Python, datos y ensamblador comunicados por el investigador; rama local declarada \`research/astra-ultra-001\`, commit declarado \`2b4b73790a124d40f46ff7d95b5a73b0b787417a\`, **no publicados ni autenticados por Nexo**.
- **Nexo auditó un paquete \`research.zip\`** de SHA-256 \`4b5582504a768af92ed8b067083e7c467116af380b13142134119fc4cc12471c\`, 81/81 entradas de manifiesto verificadas. Contraste independiente parcial en Python: 5.036 propuestas, 3.643 equivalentes, 781 diferencias con testigos reproducidos y 612 fuera de alcance; 25.701.738 comparaciones nodo/entrada, cero desacuerdos entre los modelos examinados. No se compiló Rust ni se reprodujo ARM64; no existe todavía prueba mecanizada ni revisión ciega. La reproducción dependió del oráculo incluido en el paquete, por lo que no debe llamarse independencia completa.
- **Informe completo preservado en rama documental separada**: [AXCV — auditoría Nexo 001](https://github.com/LuigimonSoft/axiom/blob/docs/axcv-audit-001/docs/research/003-axcv-audit-nexo-001.md). Dictamen **GO para investigación; NO GO para integración**. AXCV es un nombre provisional; no es RFC aprobado.
- Siguiente decisión técnica: solicitar, cuando Luis lo autorice, una evaluación ciega de Tesela basada inicialmente en contrato matemático, no en resultados ni código del prototipo; continuar en paralelo la remediación de 0.2.1 sin usar este estudio como excepción para C1–C3.
- **Restricciones vigentes**: el PR #1 permanece abierto en borrador, la rama del candidato y \`master\` no se modifican, no hay merge/release, ni se deben difundir paquetes originales, binarios o materiales privados de colaboradores sin autorización específica.

Esta actualización registra información recibida y observaciones de alcance limitado, no certifica el software de Astra Ultra ni modifica la autoridad del fundador.
