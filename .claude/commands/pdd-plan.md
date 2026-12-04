---
description: Etapas 1–5 de PDD — revisión de intención, TCB, especificación, revisores y plan de tareas (con puertas de aprobación)
argument-hint: "[opcional: requisito nuevo o cambio a planificar]"
---

Ejecuta las etapas 1 a 5 del ciclo PDD para ReservaLab. Lee `CLAUDE.md` y `docs/intent.md` antes de empezar.
Si el usuario pasó un requisito nuevo, planifica ese cambio: $ARGUMENTS

## Etapa 1 — Revisión de intención (Puerta A)

1. Lee el requisito de partida, `docs/intent.md`, `docs/spec-borrador.md` y el código existente.
2. Haz las preguntas que haría un revisor cuidadoso: casos límite, ambos sentidos de cada regla
   ("si" vs "si y solo si"), roles, datos inválidos, qué queda fuera de alcance. Usa la herramienta de
   preguntas al usuario en lotes de máximo 4, con opciones concretas y una recomendada.
3. Registra cada respuesta como una fila `D<n>` en `docs/intent.md` (pregunta, decisión, estado, vínculo).
   Las decisiones `Propuesta` existentes (D1–D10) se presentan al usuario para confirmar, no se dan por hechas.
4. Actualiza la sección "Modelo mental" (diagrama mermaid) si el flujo cambió.
5. **PUERTA A — detente.** Muestra la tabla de decisiones y pide aprobación explícita. Solo cuando el usuario
   apruebe, cambia los estados a `Aprobada`, registra la aprobación en `docs/bitacora.md` y haz commit
   `pdd(etapa 1): intención aprobada`.

## Etapa 2 — Frontera de confianza

6. Completa `docs/tcb.md`: qué se demuestra y qué se asume. Cada pieza confiable con su contrato asumido,
   dónde vive y qué prueba empírica la respalda. Mantén el TCB lo más pequeño posible.

## Etapa 3 — Especificación

7. Escribe `verified/src/spec.rs` con las funciones `spec` (por ejemplo `se_solapan`, `sin_conflicto`) y
   documenta en `docs/spec.md` cada contrato: función, cláusula Verus, explicación en palabras y decisión `D<n>`
   de la que proviene. Toda decisión aprobada que sea formalizable debe tener al menos una cláusula;
   toda cláusula debe venir de una decisión.
8. Corre `./scripts/verify.sh` para comprobar que `spec.rs` al menos compila bajo Verus.

## Etapa 4 — Revisores

9. Lanza **en paralelo** los subagentes `spec-reviewer` y `overpromise-reviewer`. Copia sus hallazgos a
   `docs/review.md`. Corrige lo que sea un error tuyo de redacción; lo que cambie el significado, llévalo al usuario.

## PUERTA B — detente

10. Presenta al usuario: TCB, tabla de contratos y hallazgos de los revisores. Pide aprobación explícita.
    Al aprobar: estados `Aprobada`, fila en la bitácora, commit `pdd(etapas 2-4): TCB y especificación aprobados`.

## Etapa 5 — Plan de construcción

11. Divide la especificación aprobada en tareas en `docs/tasks.md` (ID, tarea, dependencias, cláusulas que cubre).
    Incluye tareas para: núcleo verificado, `tcb.rs`, servidor Axum, seed (D7), pruebas del TCB, interfaz web y mutación.
12. Commit `pdd(etapa 5): plan de construcción`. Indica que el siguiente paso es `/pdd-prove`.
