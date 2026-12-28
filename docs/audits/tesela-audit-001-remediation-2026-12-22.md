# AXIOM 0.2.1 — remediación de auditoría 001

**Registro de continuidad, 2026-12-22 — Nexo. No es dictamen independiente ni aprobación de publicación.**

**Checkpoint vigente (2026-12-26):** `70512a73f81bad68b1f1e05f326ca1ad0a042f19`, CI [51964695000](https://github.com/LuigimonSoft/axiom/actions/runs/51964695000), success en Ubuntu y macOS. Los checkpoints anteriores son históricos.

- Candidato auditado: `49c59209dd999eb9e21fd2138460c98476d6e593`, dev/0.2.1-integrity; PR #1 abierto en borrador.
- Trabajo: dev/0.2.1-remediation.
- SHA anterior validado: [f3e788b](https://github.com/LuigimonSoft/axiom/commit/f3e788b000d072746078a03b9c590a56a266cf03), [CI #162](https://github.com/LuigimonSoft/axiom/actions/runs/50979566651), Ubuntu y macOS completos.
- Nuevo SHA validado en CI: [72ec0e9](https://github.com/LuigimonSoft/axiom/commit/72ec0e94c842591b671b25daf8d308960f6cd013), [CI #164](https://github.com/LuigimonSoft/axiom/actions/runs/50980337044), completado con éxito en Ubuntu 24.04 y macOS 15.
- Referencia Tesela 5c096a057c50f55f3dd9b3db36353860b29a0000 y batería congelada intactas.

| Requisito/hallazgo | Acción | Estado interno |
|---|---|---|
| C1 | AXS preview-3 con tipos estructurados y vectores; preview-2 histórico | Implementado, CI #162, revisión independiente pendiente |
| C2 | Preview-4 declara procesador, SO, tipo de entorno e identidad de especificación; unknown por defecto, observaciones separadas, sin atestación | Implementado 8461ba7; CI #164 PASS; revisión independiente pendiente; declaración M4 preliminar en f655d1b |
| C3/F-01 | Ambos lados deben coincidir con evaluador aritmético | Implementado, CI #162; semántica más estricta, revisión independiente pendiente |
| F-02/F-04 | Hex no conforme: rechazo limpio y códigos definidos | Implementado, CI #162 |
| F-03 | Vectores AXS, dominios y borde 128/129 | Implementado, CI #162 |
| F-05 | Regresión de revisión de codificación | Implementado, CI #162 |
| F-06 | Cargo.toml/lock 0.2.1, CLI --version, build.package_version | Implementado 8461ba7; no es release |
| F-07 | Vectores locales propios de límites, canonicalización y hashes calculados con Python hashlib | 68 vectores Tesela incluidos en cargo test desde 8f9ff65, CI 51903473652 PASS; 3 mutantes propios de salida canónica detectados; conformidad externa obligatoria |
| F-08 | README en ambos idiomas corregidos | Implementado 8461ba7 |
| F-09 | git_dirty embebido compara inventario fijo de compilación con blobs HEAD; null si indeterminado. No representa todo el árbol | Implementado 72ec0e9, CI #164 PASS, incluida caché |
| F-10 | Regresión unitaria defensiva de confinamiento de inventario con ficheros sintéticos temporales | Añadida 72ec0e9 y CI #164 PASS; no cambia política de rutas |
| lineage_id | Identidad estable independiente del hash semántico | Contrato aprobado por Luis en da9ccf3; implementación y registro persistente diferidos, revisión RFC pendiente |
| Mutación integral | Matriz por módulos y clasificación de supervivientes | Pendiente de ejecución nueva |

Las CI #161 y #163 fallaron exclusivamente en Format; se aplicaron los diffs
de rustfmt sin modificar el gate. El entorno de edición no tenía Rust
disponible; no se afirma compilación local. C2 admite identidad declarada, no
comprobación de verdad respecto de una especificación externa. La prueba física
M4 de 49c5920 no se traslada a otro SHA. El dictamen Tesela v2 CONDITIONAL PASS
es histórico y solo cubre ese SHA. Los tres puntos C1/C2/C3 deben pasar revisión
independiente en el nuevo candidato.

Siguiente paso: matriz de resultados, ampliar cobertura de mutación,
comprobar MSRV si se mantiene afirmación, congelar SHA y validar en M4 físico
con declaración real e identidad de especificación. Entregar evidencias a Luis
para su coordinación con Tesela. Sin contacto directo, merge, release ni
integración AXCV/AXIR mientras no se cierre la puerta de integridad.

## Cierre de CI #164

El workflow completo finalizó success para 72ec0e94c842591b671b25daf8d308960f6cd013: formato, pruebas debug y release, Clippy, conformidad AXC1, regresión aritmética, batería congelada, campaña Rust existente, desafío externo, invalidación de caché y verificación de archivos de dependencias. Ambos trabajos terminaron correctamente. Se verificó PR #1 abierto, draft=true, merged=false, head=49c59209dd999eb9e21fd2138460c98476d6e593, base=f4b8c14d8acaa430c28ba98d90d00a79869c1b23. La campaña expandida de mutación y la validación física siguen pendientes.

## Actualización 2026-12-26

Último checkpoint verde: [c51b4a6](https://github.com/LuigimonSoft/axiom/commit/c51b4a6167c7ba85401c1d800b4631fe4f1ea0c1), [CI 51901521578](https://github.com/LuigimonSoft/axiom/actions/runs/51901521578), success. C2 política compartida productor/verificador: 7902655, documentación 2556500, CI 51900241954 success. F07 gramática 74f5ffc, CI 51897883070 success; codificador 7225b84, formato corregido c51b4a6. Evidencia física preliminar f655d1b, no transferible al HEAD actual.

### Matriz de seguimiento de mutaciones

| Grupo | Regresión disponible | Estado de nueva campaña |
|---|---|---|
| Aritmética | Oráculo i128 independiente, 19044 comparaciones por ejecución; batería existente | 13/13 mutantes aritméticos en CI; no se afirma campaña integral |
| AXC1 | Gramática, límites, Unicode, orden, profundidad, hashes y conformidad externa | 3/3 mutantes propios de salida canónica detectados en CI 51905061857; campaña integral pendiente |
| Wire | F02/F04, hex estricto y rechazo limpio | 3/3 mutantes de representación Wire detectados |
| AXS | F03/C1, hashes de referencia, tipos, límites y normalización | 3/3 mutantes propios de proyección detectados; revisión Tesela pendiente |
| Evidencia | F01/F05/F10, replay, revisión y confinamiento; C2 observaciones | Pendiente revalidación dirigida |
| Build | F06/F09, versión e inventario fijo; caché en CI | 3/3 mutantes de etiquetas descriptivas detectados; revisión independiente pendiente |

Las regresiones verdes no equivalen a mutantes eliminados. Conservar identificadores y denominadores originales de Tesela v2 al comparar; no combinar pruebas repetidas por plataforma como mutantes únicos. No publicar implementaciones de mutantes de auditoría sin revisión de divulgación. La campaña integral permanece abierta.

- 2026-12-26: checkpoint 6eeaa4b, CI 51902663332 success, gate MSRV 1.70.0 success en Ubuntu 24.04 y macOS 15. No implica validación universal ni auditoría independiente. Campaña integral de mutaciones pendiente.

- 2026-12-26: CI 51903473652 success en Ubuntu y macOS, checkpoint 8f9ff65. F07 vectores de referencia integrados y validados, pendiente medición de mutantes y auditoría independiente.
 
- 2026-12-26: checkpoint verde b8d26c590010b9b4222e2b1588a9790f5a705c6b, CI 51905061857 success, ambos pasos de mutación obligatorios success en Ubuntu y macOS. 13 aritméticos + 3 AXC1 = 16 mutantes distintos detectados por plataforma, no 32 únicos. No equivale a campaña Tesela v2 ni cierre independiente F07. Próximo: ampliar cobertura defensiva y resolver alcance lineage_id.

- 2026-12-26: Luis aprobó explícitamente alcance contractual lineage_id para 0.2.1; commit da9ccf3a585a77d78488bcf10b4b05d5421a8b04. Identidad explícita persistente conceptual, separada de hashes; registro persistente, transacciones y revisiones diferidos. No implementación ni cumplimiento RFC automáticamente acreditado; revisar discrepancias antes de release. CI nuevo SHA pendiente, último verde b8d26c5. Campaña integral pendiente.

- 2026-12-26: checkpoint 2fd81464f2a819d7199d0dec551d4e12ca9d10a4, CI 51905953451 success en Ubuntu y macOS. Tres campañas obligatorias confirmadas: 13 aritmética + 3 AXC1 + 3 AXS = 19 distintos por plataforma. No equivale a campaña integral Tesela v2. Pendientes cobertura restante, revisión independiente, freeze y M4 final.

- 2026-12-26: checkpoint 745964ad9d60a358c032e8418fc47d0cf4afebea, CI 51907398941 success Ubuntu/macOS. Wire batch: seis respuestas y tres rechazos de registros, pruebas verdes. Se conservan 19 mutantes detectados; los nueve escenarios no son mutantes adicionales. Pendiente campaña Wire, evidencia, revisión independiente y M4 final.

- 2026-12-26: checkpoint 8fa53270d19331e9ffc9bd79e47c82c18746f346, CI 51908129251 success en Ubuntu y macOS, cuatro campañas obligatorias verdes: 13 aritmética + 3 AXC1 + 3 AXS + 3 Wire = 22 mutantes distintos por plataforma. No equivale a campaña Tesela v2 ni cierre independiente. Pendientes evidencia, procedencia de compilación, revisión independiente, freeze y M4 final.

- 2026-12-26: 31d70d2 falló exclusivamente rustfmt en ambas plataformas; d5809ab56df9b24123fa0e206be6192ce4206058 aplica formato exacto sin cambio lógico. CI 51909674329 success Ubuntu/macOS, build_provenance_scope_contract validado, 22 mutantes previos conservados. Próxima campaña de etiquetas descriptivas de procedencia; no autenticidad acreditada ni cierre independiente.

- 2026-12-26: checkpoint 7922e66d60dcc55fead5672a7b63a000df13c56c CI 51910604276 success Ubuntu/macOS. Cinco campañas obligatorias: 13 aritmética + 3 AXC1 + 3 AXS + 3 Wire + 3 procedencia = 25 distintos por plataforma. No cierre Tesela ni autenticidad acreditada. Pendiente cobertura de evidencia y revisión independiente.

- 2026-12-26: 7aceb8d CI 51917296194 success Ubuntu/macOS. 70512a73f81bad68b1f1e05f326ca1ad0a042f19 añade tres hashes de referencia calculados con Python hashlib independiente de Rust, framing axc/1 NUL dominio NUL longitud u64be bytes. CI pendiente, 25 mutantes confirmados. Sin cambio productivo ni auditoría externa.

## Puerta de revisión integral

CI 51964695000 valida el fixture de tres hashes de binding. 25 mutantes propios distintos confirmados por plataforma. No ampliar el contador con escenarios ordinarios ni equipararlo a los 36 mutantes de Tesela v2. Brechas abiertas: reejecución independiente de los siete supervivientes reales, clasificación de cinco redundantes, revisión C1/C2/C3 y F01–F10, discrepancia RFC de lineage_id diferido, límites de procedencia y replay, y M4 del SHA finalmente congelado. La revisión debe mantener el denominador original y distinguir no ejecutado, detectado, superviviente y redundante justificado. No declarar cierre integral por CI verde. No se requiere añadir mutantes triviales para aumentar el contador.

- 2026-12-27: validación física del candidato congelado 70512a7 completada según evidencias privadas aportadas por Luis. Nexo recalculó SHA-256 de seis archivos (6/6), cuatro hashes AXC1 (4/4), canonicalización y declaración, y replay Python independiente 156/156 sin divergencias; log 70 pruebas aprobadas. Sin ejecutar binario ni verificar bytes de fuentes/artefacto aquí; sin atestación. Evidencias originales privadas, no publicadas. Segunda auditoría Tesela pendiente, no merge/release.
