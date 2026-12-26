# AXIOM 0.2.1 — solicitud de segunda revisión independiente

Preparada por Nexo para Luis. No enviada a Tesela. Candidato propuesto para congelación: `70512a73f81bad68b1f1e05f326ca1ad0a042f19`, rama dev/0.2.1-remediation. No es release ni aprobación de merge.

## Referencias
- Candidato original auditado: 49c59209dd999eb9e21fd2138460c98476d6e593.
- Referencia AXC1: Tesela 5c096a057c50f55f3dd9b3db36353860b29a0000.
- CI del candidato: https://github.com/LuigimonSoft/axiom/actions/runs/51964695000 (Ubuntu y macOS success).
- Matriz: docs/audits/tesela-audit-001-remediation-2026-12-22.md en docs/project-continuity.

## Solicitud
1. Verificar SHA exacto, árbol limpio, herramientas, plataforma y referencia congelada. Ejecutar pruebas debug/release, conformidad AXC1 y MSRV 1.70.
2. Revisar C1, C2, C3 y F01–F10 contra los informes originales, sin cambiar sus criterios retrospectivamente.
3. Reejecutar privadamente la campaña v2, conservando los 36 identificadores originales y distinguiendo detectado, superviviente, redundante justificado y no ejecutado. Priorizar los siete supervivientes reales y justificar los cinco redundantes. Los 25 mutantes propios de Nexo son una campaña distinta.
4. Revisar el alcance aprobado de lineage_id y la discrepancia respecto de RFC: registro y revisiones persistentes diferidos; no afirmar implementación.
5. Evaluar límites de integridad, replay y procedencia. No confundir observación o declaración con atestación, ni replay con prueba formal.
6. Entregar dictamen independiente por hallazgo, SHA, comandos, resultados, limitaciones y nuevos hallazgos. Mantener reproducción sensible privada hasta autorización.

## Puertas pendientes
- Congelación explícita del candidato y validación física M4 del mismo SHA, no extrapolar evidencia preliminar.
- Revisión independiente y resolución de discrepancias antes de publicación.
- PR #1 permanece abierto, borrador, sin merge, head original 49c5920. No contacto directo ni distribución de evidencia privada por Nexo.
