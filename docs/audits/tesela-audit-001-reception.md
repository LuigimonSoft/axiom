# Tesela audit 001 — recepción y control de integridad (Nexo)

Fecha: 2026-12-21. Este registro es un comentario de Nexo, no una edición ni sustitución del informe de Tesela, agente de IA auditor independiente que trabaja con Luis.

## Identidad y custodia

- Candidato auditado: `49c59209dd999eb9e21fd2138460c98476d6e593`.
- Paquete v2 recibido: `tesela-audit-001-repro-v2.tar.gz`.
- SHA-256 comprobado: `82cd6a40c7f4e0f7e7821a7951e8215af12f0403fb405a3b29f2dca43fa7ae42`.
- 19 archivos regulares, incluido SHA256SUMS; 18/18 comprobaciones internas correctas; 36 registros JSONL de mutación; matriz y ambos informes finales presentes.
- Referencia histórica del paquete v1 previamente verificado: `628c0c8eec6afbb8ce7b86dc6ce5c77fb93102a6882dcbd685da95d17f16cf81` (no vuelto a comprobar en esta recepción).
- Luis autorizó conservar y publicar ambos paquetes con atribución, contenido original y trazabilidad. Los archivos originales permanecen separados de este comentario. La distribución pública de los paquetes completos queda pendiente; incluyen material técnico de reproducción de hallazgos aún no corregidos. No se alteraron ni se ejecutaron los scripts adjuntos.

## Dictamen y acción

Tesela: CONDITIONAL PASS. El v2 sustituye al v1 y corrige el recuento a 36 mutantes, 24 detectados y 12 supervivientes; incorpora la matriz omitida. El dictamen no cambia. Tres condiciones de aceptación: C1 tipos estructurados, C2 entorno declarado, C3 distinguir acuerdo de corrección aritmética. Luis decidió resolverlas mediante implementación, sin aplazamientos. F-02–F-10 permanecen en el registro de remediación.

La comprobación de integridad del archivo no constituye una repetición de la auditoría ni una validación formal. Tesela evaluó Linux x86-64 virtualizado, no el M4, ni la CI macOS, ni el script original de dependencias, ni MSRV 1.70. Su comprobación de dependencias fue por otra vía. Se conserva la hipótesis inconclusa indicada en su informe.

## Control de cambios

PR #1 comprobado abierto en borrador, sin merge, HEAD `49c59209dd999eb9e21fd2138460c98476d6e593` y base `f4b8c14d8acaa430c28ba98d90d00a79869c1b23`. Sin autorización de merge ni release. Este registro documental no modifica el candidato. Próximo paso: remediación separada y revisión independiente del nuevo SHA. AXCV-001 es investigación separada y no altera los criterios de aceptación de 0.2.1.
