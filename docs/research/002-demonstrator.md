# AXIOM Research 002 / Demonstrator 001 — Protocolo experimental

**Estado:** propuesta de investigación, no resultados ni requisitos normativos aprobados. 2026-12-18, Nexo. Ver [contexto](../../PROJECT-CONTEXT.md), [visión](../strategy/vision-roadmap.md) y [Rattle Research 001](001-rattle.md).

## 1. Objetivo y contribución

Demostrar software de propósito general AI-first con fundamento matemático y coste de recursos controlado, construyendo primero el mínimo viable. La referencia principal para verificación es Rattle, y C/C++/Rust optimizados para ejecución. Aspiramos a una contribución reproducible de interés para Rattle, no a imitar ni superar toda su infraestructura. Un resultado útil puede ser igualdad de código nativo y mejora de coste de creación, modificaciones o verificación. No prometer superioridad universal.

Demonstrator 001: *Semantic-First Programming: From Artificial Intelligence to Verified Silicon*. Pregunta: ¿puede un agente generar y modificar programas correctos con menor coste trabajando directamente sobre una representación semántica, manteniendo rendimiento, tamaño y memoria comparables, y producir evidencia comprobable por herramientas independientes?

## 2. Presupuesto y contabilización

Plataforma referencia: Apple M4, 32 GB unificada, CPU aarch64-apple-darwin. Presupuesto provisional (Nexo, no dato medido): <=8 GB de RAM pico para pruebas ordinarias del núcleo; <=10 GB de almacenamiento de trabajo; compilación incremental en segundos; sin entrenamiento obligatorio. No planear bootstrap de Rattle en M4 como dependencia ni asignar 41 GB de RAM a un Mac de 32 GB. Esas cifras no son comparación del mismo alcance.

Registrar, desde ahora y para cada campaña:
- SHA de fuentes y specs, versión de herramientas, flags, target, OS, entorno (nativo, virtualizado, emulado, CI) y hashes de entradas/resultados.
- Tiempo de desarrollo humano (horas, tareas), IA (proveedor/modelo/version, tokens de input/output/caché/razonamiento si reportados, latencia, coste monetario si disponible), ejecución remota y CI (duración/recursos disponibles).
- Compilación, chequeo y ejecución: wall time, CPU time, peak RSS, memoria estable y crecimiento, tamaño de código y binario (bytes), artefactos de evidencia, disco y dependencias, energía solo si medible.
- Diferenciar trabajo frío/caliente, caché y reusos, contabilizar intentos fallidos y coste de validación. Registrar desconocido cuando una métrica no esté disponible; no estimar tokens reales sin datos.
- No decir “hecho exclusivamente con un M4”: incluir IA remota, GitHub Actions y Tesela en las dimensiones que procedan. No estimar consumo interno ni infraestructura no publicada de Anthropic.

## 3. ARBS — AXIOM Reference Benchmark Suite (nombre provisional)

Progresión de tareas, no implementación actual:
| Familia | Ejemplo mínimo | Qué mide |
|---|---|---|
| Core | add/sub/mul/div checked I64, errores y bordes | Correctitud y coste elemental |
| Escala | 1k, 100k, 1M, 10M, opcional 100M operaciones | Tiempo, memoria, estabilidad |
| Control | Condicional, Fibonacci iterativo acotado, máquinas de estados | Tipos, flujo, errores |
| Datos | Ordenamiento, arrays, texto/JSON | Memoria, asignaciones y aplicaciones generales |
| Cálculo | Matrices, expresiones con dependencias | Localidad, paralelismo si permitido |
| Optimización | Suma de serie, eliminación de trabajo redundante bajo prueba | Preservación semántica y beneficio neto |
| General | zlib en etapa futura | Referencia Rattle a igualdad de semántica/configuración |
| Cripto | Keccak/SHAKE, NTT, posteriormente ML-KEM-768 | Exactitud y seguridad: vectores estándar, no secretos reales |

C/C++ y Rust como referencias nativas; Go/Tesela para contraste independiente de semántica si existe autorización; Python como referencia de especificación o comparación de desarrollo, no straw man de velocidad. Rattle solo en máquina compatible x86-64 Linux para comparaciones nativas en hardware equivalente y después de acordar alcance.

### D1 — Eficiencia semántica de IA
Mismas tareas y especificaciones, igual modelo/versión/herramientas disponibles, prompts comparables, varios modelos y réplicas, orden contrabalanceado. Incluir aprender AXS/prompt de instrucciones y esquema de herramientas, generación, correcciones, llamadas, pruebas y coste de verificación; marcar casos fallidos y límites. Comparar bytes además de tokens, tiempos y proporción de soluciones correctas. Tokenizadores distintos no son directamente comparables. Separar coste de creación de ejecución. No usar únicamente una suma trivial ni excluir respuestas fallidas.

### D2 — Performance Challenge 001
Una suma y escalas hasta 10 millones de operaciones en M4. Primera acción viable: diseñar protocolo y baseline C++/Rust en laboratorio independiente, sin tocar candidato; medir con un binario host-impl solo etiquetado como tal. AXN podrá participar cuando exista. 
- Misma semántica checked I64, errores, prioridad y contratos; valores dinámicos reproducibles de semilla fijada, entradas de borde y workloads con/sin errores. Un kernel de tiempo no es equivalente a lanzar el CLI por cada operación. Separar microbenchmark de coste end-to-end.
- Calcular resultados observables (checksum con semántica explícita o comparación de cada resultado fuera de región cronometrada), comprobar ensamblado que el trabajo no fue eliminado o doblado en constante; no impedir una optimización válida de un solo competidor. Diseñar workloads de latencia (cadena dependiente) y throughput (sumas independientes) por separado.
- Comparar mismos flags de optimización apropiados, misma arquitectura/ABI, misma seguridad, enlace comparable y misma carga; verificar exactitud antes de medir tiempos. Entradas runtime y overhead de generación, I/O y comprobación medidos aparte e igualados.
- Ejecutar series en orden alternado, warmup documentado y suficientes repeticiones; registrar mediana/p95 o dispersión, temperatura/carga observable y versiones. Efectos de compilador/OS no se confunden con lenguaje.
- Documentar tiempo total, throughput, pico RSS, memoria incremental/estabilidad por lote, asignaciones/bytes, latencia de inicio, tamaño de binario sin/con símbolos y dependencias. No basarse únicamente en RSS ni afirmar cero crecimiento en todo caso. O(1) memoria auxiliar en este workload no significa 0 bytes de memoria total.
- No obligar al ejecutable a conservar un grafo, pruebas o log de diez millones de operaciones. Aritmética checked en ARM64 puede beneficiarse de flags de overflow nativos, pero el código generado y la propagación de errores deben comprobarse.

### D3 — Parches semánticos
Sobre programa con dependencias reales, medir modificar un subgrafo objetivo vs editar texto con herramientas igualmente potentes. Registrar nodos/contratos afectados, dependencias transitivas, revalidación, tokens, bytes del parche y tiempo. Aceptar cambio correcto, rechazar uno falso por el motivo esperado. Demostrar invalidación cuando cambia spec, herramienta, semántica o supuesto; no confiar solo en cache. AXS Preview 2 no tiene linaje general ni parches arbitrarios; diseñar cuando sea viable.

### D4 — Optimización matemática verificable
Comparar grafo interpretado, grafo compilado AOT y baseline nativo con mismos algoritmos. Eliminar una operación o comprobación solo con condición demostrada. Ejemplo de búsqueda limitada: suma 1..n por bucle vs fórmula n(n+1)/2. En I64 checked, deben preservarse overflow, error, orden observable, recursos y dominios; usar intermediarios seguros o condición suficiente. La identidad en enteros matemáticos no basta. O(1) refiere al número de operaciones aritméticas, no coste en bits. No contabilizar reducción de iteraciones como aceleración universal; ambos baselines pueden utilizar la fórmula. Probar una transformación permitida y una rechazada, con contraejemplo, antes de adoptar autooptimización. AXAE avanzada queda después del núcleo.

### D5 — Verificación independiente
Inspiración Rattle: prueba positiva, variante incorrecta rechazada por causa esperada, programa aleatorio seed fijo y diferencial entre niveles, prueba falsa regenerando hashes, recheck fuera del productor, inventario exacto, replay sin efectos externos. Registrar exit status no solo mensajes PASS, timeouts y fallos de infraestructura, controles válidos antes/después. Mantener implementación independiente ciega cuando se requiera. No contactar Tesela sin autorización. 
La referencia previa External Challenge 001 (fixture sintético) muestra que un resultado falso con identidad recalculada puede ser coherente criptográficamente pero fallar en replay aritmético. Ver [candidato y comentario M4](https://github.com/LuigimonSoft/axiom/pull/1#issuecomment-7797025955) y [fixture](https://github.com/LuigimonSoft/axiom/tree/49c59209dd999eb9e21fd2138460c98476d6e593/external-challenge-001). Integridad de contenido ≠ verdad ≠ procedencia/ejecución.

## 4. Criterios de decisión propuestos

Fijar criterios concretos antes de medir, no ajustar la vara a los resultados. Todos son candidatos a aprobación, no obligaciones de release:
- Cero divergencias de resultado/error en corpus pactado (un solo contraejemplo refuta esa afirmación); sin asignaciones innecesarias en núcleo puro, estabilidad de memoria cuando el algoritmo permite.
- Red compilada aspiracionalmente <=5% de sobrecoste en tiempo y memoria respecto de baseline equivalente; tamaño <=10% mayor; build <=2×; objetivo de ahorro de tokens >=30%. Umbrales son hipótesis de selección inicial, no promesa ni métrica de éxito universal; informar ruido y entornos. Objetivo a largo plazo igualar o superar baselines optimizados cuando sea posible.
- No considerar ventaja si una ganancia se obtiene debilitando seguridad. Justificar tradeoffs; si la red no compensa, simplificar o descartar. La exactitud y la integridad son condiciones previas.
- Autooptimización solo si beneficio estimado y después medido > coste de observar, buscar, verificar, compilar, instalar, migrar estado y revertir. Medir beneficio neto a lo largo de la vida útil. La evidencia/prueba de equivalencia no garantiza esa ganancia; liveness, recursos y seguridad son propiedades separadas.
- No exigir demostrar todo para ejecutar; distinguir explícitamente checked, proved, assumed, unknown y refuted, y vigencia.

## 5. Entregables para una futura comunicación científica

- Programa demostrador, fuentes, comandos de reproducción, especificación matemática, tests y seeds congelados.
- Baselines justos y tablas con resultados crudos/desviaciones, huella completa de recursos y condiciones del hardware, tiempos de IA y verificación.
- Identidad de artefactos/especificaciones/evidencias y verificador independiente; limitaciones y contraejemplos.
- Informe en español e inglés si se autoriza, propuesta de interoperabilidad con Rattle únicamente si compatible semánticamente. Posible título: *Beyond Human-Oriented Programming Languages: Semantic-First Software Engineering for Artificial Intelligence*.

No presentar resultados hipotéticos como mediciones, no atribuir novedad absoluta (SSA, LLVM/MLIR, dataflow, e-graphs, JIT, superoptimización y autotuning son antecedentes), no publicar o contactar equipo externo sin autorización del fundador. El primer demostrador no requiere AXEN/AXAE avanzado, ni demostrar que AXIOM supera todos los lenguajes. 

## 6. Handoff

Siguiente puerta: dictamen sobre 49c5920 y decisión del fundador. En paralelo se pueden diseñar protocolos documentales y el baseline de laboratorio en una rama aparte si autorizado. No se han ejecutado aún los experimentos D1–D5 ni creado ARBS, no existe AXN y no hay datos comparativos medidos para atribuir mejoras a AXIOM. Conservar los resultados negativos.
