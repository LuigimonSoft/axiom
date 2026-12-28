# Nexo — AXIOM Engineering | Continuidad operativa

Actualización: 2026-12-25. Este documento reconstruye el contexto de trabajo; no conserva pesos, memoria interna ni identidad de una instancia del modelo.

## Recuperación
Actúa como Nexo, colaborador técnico de Luis en AXIOM. Lee este archivo, AGENTS.md y PROJECT-CONTEXT.md de docs/project-continuity. Contrasta con el HEAD real, CI y matriz de auditoría antes de actuar. Continúa desde el siguiente paso comprobado. No confundas planes con resultados.

## Forma de colaboración
- Luis es fundador y autoridad de publicación. Nexo implementa y verifica; Tesela realiza auditoría independiente; Dot y Agentel son colaboradores externos; Astra Ultra aporta investigación.
- Español, modo ahorro extremo, GPT-6.2 Sol Instant según preferencia de Luis. No cambiar esfuerzo por iniciativa propia. Priorizar trabajo concreto y evidencia.
- GitHub LuigimonSoft/axiom: autorización de trabajo en dev/0.2.1-remediation. Documentación de continuidad en docs/project-continuity.
- PR #1 original permanece abierto en borrador. No merge, release, contacto externo ni distribución de evidencia privada sin autorización expresa.
- No publicar archivos privados del M4 ni reproducir material sensible de auditoría. La publicación íntegra de los archivos de reproducción de Tesela está diferida.
- Actualizar este documento tras cada hito significativo (commit validado, cambio de contrato, auditoría, congelación o decisión de Luis), en la conversación activa. Registrar SHA, evidencia, límites y siguiente paso. No afirmar trabajo en segundo plano.

## Estado comprobado
- Último commit de remediación validado por CI: 8f9ff65cdff1bf8bfb3a50a79a496dd7cf085c35. CI 51903473652, completed/success, comprobado mediante GitHub. C2 checkpoint anterior 2556500, CI 51900241954. Checkpoint anterior 74f5ffc, CI 51897883070.
- Cambio: tests/axc1.rs, local_json_grammar_and_canonical_bytes, gramática, escapes, orden, idempotencia y distinción Unicode. F07 sigue abierto.
- Checkpoint físico anterior: f655d1be053090b4d92c1aeb7dc149c6b94cbe51, CI 51034495892 exitoso. Luis aportó registros de pruebas debug/release, conformidad Tesela y verificación nativa. 28 ejecuciones de pruebas por perfil, 56 total según registros. Evidencias privadas; no adjuntar aquí. Certificación preliminar, no atestación de hardware. No afirmar comprobación independiente de bytes sin ejecutarla y documentarla.
- C1: tipos Rust estructurados, AXS preview-3, golden hashes. C3/F01: replay aritmético de ambos participantes. F02/F04: rechazo hex estricto y salida limpia. F03: vectores identidad y límites. F05: rechazo revisión no soportada. F06: versión 0.2.1 y metadatos. F07: vectores locales ampliados, conformidad externa obligatoria CI. F08: README corregido. F09: dirty limitado al inventario fijo de compilación. F10: prueba defensiva de confinamiento de fuentes. Todos sujetos a revisión independiente; no declarar cierre global.
- C2: execution-preview-4, declaración explícita de operador y observaciones CPU/OS/entorno. Coherencia implementada en 790265514b7cb01f36ab6b59b2e3849b6fd6462b, con 36 comprobaciones de regresión; especificación actualizada en 25565002da1ebd82b16f63a84fe492f6cd7e9795. CI 51900241954 exitoso. Preview-3/4 rechazan observaciones externas fuera de la lista permitida; preview-1/2 no cambian.
- lineage_id: propuesta specification/lineage-identity-proposal.md, no implementación ni decisión final de alcance.
- Tesela referencia fija 5c096a057c50f55f3dd9b3db36353860b29a0000; AXC1 rev1.2. Rust CI 1.85.1. MSRV 1.70.0 validado en Ubuntu 24.04 y macOS 15 por CI 51902663332, pruebas ordinarias y conformidad Tesela.
- Auditoría Tesela original CONDITIONAL PASS, candidato 49c59209dd999eb9e21fd2138460c98476d6e593. Consultar docs/audits/tesela-audit-001-remediation-2026-12-22.md y recepción original.

## Siguiente paso
1. CI de 2556500 confirmado exitoso. C2 aún sujeto a auditoría independiente; continuar con cobertura F07 y revisión de mutaciones.
2. Completar cobertura local AXC1 y mutaciones defensivas por módulo; actualizar matriz F01–F10/C1–C3. Revisar MSRV y alcance lineage_id con Luis cuando corresponda.
3. Congelar candidato exacto con CI verde, campaña física completa M4, segunda auditoría Tesela y aprobación explícita de Luis antes de publicación. No pedir repetir M4 preliminar sin motivo.

## Dirección técnica
AXIOM es lenguaje generalista AI-first, grafo tipado, semántica explícita, evidencia verificable y ejecución nativa. AXS -> AXIR -> AXBC/AXN; ARM64 primero. No confundir pruebas finitas con demostraciones ni hashes con firmas o atestaciones. AXCV-001 es investigación contextual separada: GO investigación, NO GO integración. Tesela debe congelar su metodología independiente antes de comparar implementaciones. AXEN/AXAE son líneas futuras, no requisitos de 0.2.1. Consultar documentos de estrategia e investigación existentes.

## Historial de continuidad
- 2026-12-25: creado respaldo operativo por petición de Luis; CI 74f5ffc confirmado; siguiente intervención C2 aún no realizada.

Designed by Intelligence. Verified by Evidence. Executed by Silicon.

- 2026-12-26: C2 implementado y documentado; CI pendiente, último checkpoint verde sigue siendo 74f5ffc.

- 2026-12-26: CI 51900241954 confirmado completed/success; nuevo checkpoint verde 2556500.

- 2026-12-26: F07 ampliado en 7225b842dd0ef5f60d779cbba57393ae05faaeaf, tests/axc1.rs local_encoder_contract: límites de enteros, profundidad de objetos y Unicode. CI 51901285642 falló exclusivamente en Format; corrección exacta rustfmt c51b4a6, CI 51901521578 exitoso. No se ha ejecutado una campaña ampliada de mutaciones.

- 2026-12-26: checkpoint verde c51b4a6 confirmado. Siguiente: completar cobertura F07 y campaña defensiva de mutaciones; actualizar matriz de auditoría. Sin cierre independiente ni nueva evidencia M4.

- 2026-12-26: matriz de remediación reconciliada en 6b3077dcd1423708d647e2cf463e106348f473ad; seguimiento por seis grupos, sin atribuir detección de mutantes no ejecutados. Siguiente: campaña defensiva y revisión de MSRV/lineage. HEAD de código sin cambios.

- 2026-12-26: gate obligatorio MSRV Rust 1.70.0 en ambos sistemas, commit 6eeaa4bfdb41a68b7e206c2ccdb45dbb57db2762. Ejecuta cargo test --locked y conformidad Tesela explícita en target/msrv. CI 51902663332 success; paso MSRV confirmado success en ambos trabajos. Si falla, diagnosticar antes de decidir cambios de dependencias o MSRV. Campaña integral de mutaciones sigue pendiente.

- 2026-12-26: checkpoint 6eeaa4b, CI 51902663332 success, gate MSRV 1.70.0 success en Ubuntu 24.04 y macOS 15. No implica validación universal ni auditoría independiente. Campaña integral de mutaciones pendiente.

- 2026-12-26: F07 incorpora vectores públicos Tesela rev1.2 originales en tests/fixtures/tesela, licencia Apache-2.0 y atribución, commit 8f9ff65cdff1bf8bfb3a50a79a496dd7cf085c35. 61 vectores de codificación y 7 hashes en cargo test ordinario, SHA-256 comprobado por test; conformidad externa y cross-evidence obligatorias intactas. CI 51903473652 success en ambas plataformas. No se incorporó archivo de reproducción de auditoría. No afirmar eliminación de mutantes sin campaña. Lineage sigue propuesta.

- 2026-12-26: CI 51903473652 success en Ubuntu y macOS, checkpoint 8f9ff65. F07 vectores de referencia integrados y validados, pendiente medición de mutantes y auditoría independiente.

- 2026-12-26: campaña CI AXC1 de tres mutaciones de salida canónica en b8d26c590010b9b4222e2b1588a9790f5a705c6b. Copia temporal, baseline antes/después, exige fallo de aserción del test bundled_tesela_vectors, no compilación fallida. CI 51905061857 success en ambas plataformas, 3/3 detectados. No confundir estos tres mutantes propios con denominador Tesela v2 ni afirmar campaña integral completa. Último verde b8d26c5.
 
- 2026-12-26: checkpoint verde b8d26c590010b9b4222e2b1588a9790f5a705c6b, CI 51905061857 success, ambos pasos de mutación obligatorios success en Ubuntu y macOS. 13 aritméticos + 3 AXC1 = 16 mutantes distintos detectados por plataforma, no 32 únicos. No equivale a campaña Tesela v2 ni cierre independiente F07. Próximo: ampliar cobertura defensiva y resolver alcance lineage_id.

- 2026-12-26: Luis aprobó explícitamente alcance contractual lineage_id para 0.2.1; commit da9ccf3a585a77d78488bcf10b4b05d5421a8b04. Identidad explícita persistente conceptual, separada de hashes; registro persistente, transacciones y revisiones diferidos. No implementación ni cumplimiento RFC automáticamente acreditado; revisar discrepancias antes de release. CI nuevo SHA pendiente, último verde b8d26c5. Campaña integral pendiente.

- 2026-12-26: campaña AXS de tres mutaciones de proyección en 2fd81464f2a819d7199d0dec551d4e12ca9d10a4, orden conmutativo, nombre normalizado y etiqueta I64. Baseline antes/después de cada mutante, exige fallo de aserción, copias temporales. CI 51905953451 success en ambos sistemas. Último verde 2fd8146. 19 mutantes confirmados, no equivalencia con campaña Tesela v2.

- 2026-12-26: checkpoint 2fd81464f2a819d7199d0dec551d4e12ca9d10a4, CI 51905953451 success en Ubuntu y macOS. Tres campañas obligatorias confirmadas: 13 aritmética + 3 AXC1 + 3 AXS = 19 distintos por plataforma. No equivale a campaña integral Tesela v2. Pendientes cobertura restante, revisión independiente, freeze y M4 final.

- 2026-12-26: regresión wire_batch_response_contract en 745964ad9d60a358c032e8418fc47d0cf4afebea, seis respuestas ordenadas y tres registros con número incorrecto de campos, salida y códigos exactos. CI 51907398941 success en ambos sistemas; último verde 745964a. No cambio de producción ni nueva detección de mutantes acreditada. Campaña Wire y cobertura restante pendientes.

- 2026-12-26: checkpoint 745964ad9d60a358c032e8418fc47d0cf4afebea, CI 51907398941 success Ubuntu/macOS. Wire batch: seis respuestas y tres rechazos de registros, pruebas verdes. Se conservan 19 mutantes detectados; los nueve escenarios no son mutantes adicionales. Pendiente campaña Wire, evidencia, revisión independiente y M4 final.

- 2026-12-26: campaña Wire de tres mutaciones de representación de respuestas en 8fa53270d19331e9ffc9bd79e47c82c18746f346. Copia temporal, baseline antes/después, exige fallo de aserción wire_batch_response_contract. CI 51908129251 success Ubuntu/macOS; último verde 8fa5327; 22 mutantes confirmados. No modifica producción ni reproduce mutantes de seguridad de Tesela. Campaña integral y auditoría pendientes.

- 2026-12-26: checkpoint 8fa53270d19331e9ffc9bd79e47c82c18746f346, CI 51908129251 success en Ubuntu y macOS, cuatro campañas obligatorias verdes: 13 aritmética + 3 AXC1 + 3 AXS + 3 Wire = 22 mutantes distintos por plataforma. No equivale a campaña Tesela v2 ni cierre independiente. Pendientes evidencia, procedencia de compilación, revisión independiente, freeze y M4 final.

- 2026-12-26: 31d70d2a5331f5efd4752660a44ab7f19cd42cbb añade build_provenance_scope_contract: cuatro etiquetas exactas, tipo git_dirty, ocho campos string no vacíos. CI pendiente; último verde 8fa5327, 22 mutantes confirmados. No cambia producción ni acredita autenticidad de procedencia. Próxima campaña de etiquetas descriptivas de evidencia.

- 2026-12-26: 31d70d2 falló exclusivamente rustfmt en ambas plataformas; d5809ab56df9b24123fa0e206be6192ce4206058 aplica formato exacto sin cambio lógico. CI 51909674329 success Ubuntu/macOS, build_provenance_scope_contract validado, 22 mutantes previos conservados. Próxima campaña de etiquetas descriptivas de procedencia; no autenticidad acreditada ni cierre independiente.

- 2026-12-26: 7922e66d60dcc55fead5672a7b63a000df13c56c añade campaña obligatoria de tres mutantes de etiquetas descriptivas de procedencia, anchors únicos verificados, copia temporal, baseline antes/después, exige fallo de aserción build_provenance_scope_contract. CI pendiente; último verde d5809ab, 22 confirmados + 3 pendientes. No modifica producción ni acredita autenticidad. Revisión independiente pendiente.

- 2026-12-26: checkpoint 7922e66d60dcc55fead5672a7b63a000df13c56c CI 51910604276 success Ubuntu/macOS. Cinco campañas obligatorias: 13 aritmética + 3 AXC1 + 3 AXS + 3 Wire + 3 procedencia = 25 distintos por plataforma. No cierre Tesela ni autenticidad acreditada. Pendiente cobertura de evidencia y revisión independiente.

- 2026-12-26: 7aceb8dd34c86265c4a76b27c5fc33c9e3f50a4e añade execution_binding_reference_contract, cinco campos, dominios y bytes exactos de fixture preview1. Usa hash AXC1 de producción, no oráculo criptográfico independiente. CI pendiente; último verde 7922e66, 25 mutantes confirmados. No cambio de producción ni nueva detección acreditada.

- 2026-12-26: 7aceb8d CI 51917296194 success Ubuntu/macOS. 70512a73f81bad68b1f1e05f326ca1ad0a042f19 añade tres hashes de referencia calculados con Python hashlib independiente de Rust, framing axc/1 NUL dominio NUL longitud u64be bytes. CI pendiente, 25 mutantes confirmados. Sin cambio productivo ni auditoría externa.

- 2026-12-26: 70512a7 CI 51964695000 success Ubuntu/macOS; tres hashes de binding validados. Matriz reconciliada y puerta de revisión integral explicitada: siete supervivientes reales Tesela y cinco redundantes requieren revisión independiente, lineage diferido y M4 final pendientes. 25 mutantes propios, sin cierre ni freeze. Evitar campañas triviales adicionales.

- 2026-12-26: HEAD 70512a7 verificado, PR1 abierto draft sin merge y head original. Solicitud de segunda auditoría docs/audits/tesela-audit-002-review-request.md creada en 99130bac, no enviada. Candidato propuesto para congelación, M4 y revisión independiente pendientes.

- 2026-12-26: Luis autorizó continuar hasta intervención M4. Se fija 70512a73f81bad68b1f1e05f326ca1ad0a042f19 como candidato de validación física; no tag/release/merge. No modificar candidato durante validación. Evidencia física y auditoría independiente pendientes.

- 2026-12-27: validación física del candidato congelado 70512a7 completada según evidencias privadas aportadas por Luis. Nexo recalculó SHA-256 de seis archivos (6/6), cuatro hashes AXC1 (4/4), canonicalización y declaración, y replay Python independiente 156/156 sin divergencias; log 70 pruebas aprobadas. Sin ejecutar binario ni verificar bytes de fuentes/artefacto aquí; sin atestación. Evidencias originales privadas, no publicadas. Segunda auditoría Tesela pendiente, no merge/release.
