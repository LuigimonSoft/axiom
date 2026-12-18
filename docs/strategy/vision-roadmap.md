# AXIOM — Visión, decisiones y roadmap estratégico

Registro de dirección acordada el 2026-12-18. No es una especificación normativa ni asigna versiones o RFC nuevos. El punto de partida técnico está en [PROJECT-CONTEXT.md](../../PROJECT-CONTEXT.md).

## 1. Visión acordada

**AI-native, general-purpose, mathematically grounded, verifiable, native, resource-efficient, evolution-ready.**

AXIOM debe poder crecer hacia aplicaciones de escritorio, web, móviles, sistemas, ciencia, IA, videojuegos y criptografía; las bibliotecas y la interoperabilidad serán necesarias. La aritmética exacta y comprobada constituye la base matemática, no una restricción de dominio. La IA diseña y modifica; la máquina ejecuta según una semántica explícita. Los humanos conservan autoridad sobre especificaciones, capacidades y publicación.

La representación debe optimizar la interacción entre inteligencias, no imitar sintaxis humana por tradición. Nombres, puntuación y formato se conservan cuando aportan significado o auditoría; de otro modo son proyecciones. Menos caracteres no implica menos tokens: el ahorro debe medirse con tokenizadores y tareas equivalentes. Ofrecer vistas humanas fieles e inspeccionables, no sacrificar auditabilidad. No depender de un proveedor o modelo concreto.

Principio de mínima complejidad: máxima riqueza semántica útil en creación y compilación, mínima complejidad necesaria en ejecución. No añadir motor de IA, interpretador, grafo residente, GC, contratos en tiempo de ejecución o metadatos obligatorios salvo que el programa o su seguridad los necesiten. Las comprobaciones solo se eliminan cuando las garantías se preservan bajo hipótesis verificadas; no ganar rendimiento suprimiendo seguridad.

## 2. Arquitectura y preparación

| Capa | Responsabilidad prevista | Estado |
|---|---|---|
| AXS | Representación semántica primaria y operaciones estructuradas de agentes | preview limitado |
| AXC1 | Codificación canónica e identidad/evidencia versionada con separación de dominios | rev1.2 experimental |
| AXIR | IR tipada derivada, semántica normativa y transformaciones | pendiente |
| AXBC | Bytecode/ejecutor determinista para debug y referencia | pendiente |
| AXN | Código nativo optimizado; Apple Silicon Mach-O primero | pendiente |
| Evidencia / release gate | Comprobación independiente y autorización externa | experimental, no publicación |
| AXEN / AXAE | Nombres provisionales para optimización estructural y evolución | investigación diferida, no capas obligatorias |

Preservar la trayectoria AXS → AXIR → AXBC (referencia) / AXN (nativo). Diseñar representaciones compactas: internar tipos, constantes y referencias; nodos con IDs numéricos cuando sea conveniente; separar metadatos y pruebas del ejecutable. Evitar copiar el grafo completo en cada proceso. No fijar formato binario ni API antes de contar con requisitos y pruebas.

Semántica: conservar I64 checked, orden de evaluación estricto izquierda a derecha y prioridad de error; Bool, Unit, refinamientos, Result, bindings inmutables, funciones no recursivas, condicionales y oracle.read controlado son próximos candidatos según AGENTS.md. Efectos describen comportamiento, capacidades conceden autoridad, política regula su uso. Separar retorno/Result de fallo de máquina, IR inválida, agotamiento de recursos y terminación. No convertir semántica indefinida o aproximaciones silenciosas en optimizaciones.

Identidad: distinguir bytes de fuente, estructura, normalización autorizada, identidad persistente de linaje, artefacto, proposición y prueba. Un hash no prueba verdad, equivalencia general, procedencia ni ejecución. Invalidate evidence cuando cambien dependencias, versión de especificación, herramienta o hipótesis. Mantener resultados checked/proved/refuted/unknown/assumed y vigencia separados. Debug/release deben concordar en comportamiento observable; replay no debe repetir efectos externos. Una aproximación, si se necesita, debe declarar precisión, redondeo y límites de error.

Puertas de extensión a preparar mediante contratos, no implementaciones ficticias: dependencias tipadas de datos/control/estado/efectos, versionado de IR, invalidación transitiva, parches semánticos, identidad de linaje, interfaces de métricas opt-in, límites de recursos, estado externo y verificación de transformaciones. Evitar nuevas dependencias sin revisión. Lean o LLVM son candidatos de investigación, no decisiones de incorporación; un backend externo agrega confianza y no equivale a un backend probado.

## 3. Orden de trabajo

Las siguientes son fases estratégicas, no promesas de fechas ni asignaciones definitivas de versión.

| Fase | Alcance | Puerta de salida |
|---|---|---|
| I: fundamentos viables | Cierre experimental 0.2.1; AXIR mínima, funciones/tipos/flujo de control de forma incremental, evaluador de referencia, AXBC, primer AXN ARM64; pruebas de integridad y rendimiento | Trayectoria vertical funcional; semántica normativa y comparaciones independientes sin divergencias en el alcance definido |
| II: propósito general | Memoria, estructuras, módulos, errores, biblioteca estándar, E/S, interoperabilidad y concurrencia según especificaciones; aplicaciones reales; verificación formal progresiva; ML-KEM-768 | Aplicaciones demostrables con recursos controlados; alcance y límites de garantías publicados con evidencia |
| III: dificultad media | Instrumentación opt-in, gestión adaptativa de memoria, elección de implementaciones, reutilización de optimizaciones, recompilación controlada entre ejecuciones | Demostrar beneficio neto y preservación de comportamiento, con rollback |
| IV: dificultad alta | AXEN avanzado, AXAE, reconfiguración segura en puntos autorizados, búsqueda simbólica de algoritmos y optimización matemática avanzada | Admisión expresa tras pruebas de viabilidad, seguridad, recursos y equivalencia |

No esperar a fase III para incorporar mediciones básicas y pruebas de regresión. No esperar a fase IV para probar transformaciones algebraicas elementales fuera del núcleo como demostrador. El objetivo es dejar una arquitectura extensible pero pequeña; no construir infraestructura avanzada antes de una necesidad comprobada.

## 4. AXEN: red exacta, no neuronal (hipótesis)

Inspiración organizativa: unidades tipadas y relaciones explícitas de datos/control/estado/efectos, subgrafos especializados por propósito. No pesos aprendidos, modelo estadístico ni entrenamiento obligatorio. Una unidad pura puede verse como U: X → Result<Y,E>, y las unidades con estado/efectos requieren semántica adicional.

El grafo debe ser una estructura de diseño/compilación. La ejecución final debe poder fusionar, inlining, eliminar u ordenar unidades preservando el resultado y errores. No crear un nodo por cada iteración de un bucle; ejemplo: 10 millones de sumas con memoria auxiliar constante si el algoritmo lo permite. Comparar tres alternativas: funciones nativas convencionales, grafo interpretado y grafo compilado AOT. AXEN podría terminar como una fase de AXIR, no formato ni runtime independiente. Paralelismo únicamente si preserva efectos y prioridad de errores. CPU primero; GPU/Neural Engine futuros solo si el dominio lo justifica y hay una interfaz soportada. No suponer acceso general a dichos aceleradores.

## 5. AXAE: evolución adaptativa (hipótesis, diferida)

El comportamiento especificado permanece; su implementación puede mejorar. No es aprendizaje estadístico ni requiere entrenamiento. Contadores de ejecución y métricas empíricas orientan decisiones, mientras la corrección depende de reglas formales. El programa no debe decidir su propio objetivo o ampliar capacidades.

- Nivel 1: recursos y selección de estrategias existentes (memoria, planificación).
- Nivel 2: reemplazo de secuencias por transformaciones demostrablemente equivalentes.
- Nivel 3: búsqueda matemática de algoritmos; no garantizar que siempre exista o se encuentre una mejora.

Ciclo futuro opt-in: observar → proponer → validar equivalencia bajo hipótesis → medir beneficio neto → adoptar en punto seguro/entre ejecuciones con autorización → rollback si falla. Separar optimizador del ejecutable, presupuestarlo, reutilizar transformaciones verificadas solo cuando condiciones e identidades coincidan. No código auto-modificante arbitrario ni confianza en medidas de una sola muestra. Las ganancias pueden no compensar el coste; rechazar la transformación en ese caso.

Ejemplo hipotético: consumo de memoria 100 → 90 → 72 unidades (10% y 20% sucesivos, 28% acumulado) sin sacrificar rendimiento. Ejemplo de aspiración: reducción de tiempo de un cálculo de 4000 años a 10 años, 2 años y 1 hora; no evidencia, universalidad ni garantía de romper problemas criptográficos difíciles. Un salto radical requeriría cambiar algoritmo o eliminar trabajo, no solo acelerar instrucciones.

En criptografía, preservar funcionalidad y también propiedades de seguridad como tiempo constante, independencia de secretos, límites de observabilidad y autorización. Solamente secretos sintéticos en laboratorio; seguir AGENTS.md y estándares. Pruebas funcionales, pruebas formales y medidas de leakage son distintas; una no sustituye a las otras.

## 6. Admisión de características

Cada característica debe justificar su coste: capacidad útil, exactitud, seguridad, rendimiento, memoria, tamaño, coste de creación y verificación. Comparar alternativas de igual semántica y condiciones. Si C++/Rust optimizados ganan un benchmark, registrarlo; no cambiar el objetivo después ni prometer superioridad universal. Una mejora puede ser multidimensional: igual velocidad nativa con menor coste de IA o mayor garantía explícita. Toda compensación relevante requiere aprobación y evidencia.

Ver [protocolo experimental](../research/002-demonstrator.md). Las prioridades acordadas no convierten los umbrales propuestos por Nexo en contratos aprobados. Mantener independencia técnica, autoridad humana y evidencia honesta.
