---
description: Etapas 6–7 de PDD — implementa, demuestra con Verus, prueba el TCB, mutación, verificación final y PR con recibo
argument-hint: "[opcional: ID de tarea, p. ej. K3]"
---

Ejecuta las etapas 6 y 7 para ReservaLab. Lee `CLAUDE.md`, `docs/intent.md`, `docs/tcb.md`, `docs/spec.md` y
`docs/tasks.md`. Si se indicó una tarea, trabaja solo en ella: $ARGUMENTS

## Precondición

Comprueba que las decisiones, el TCB y la especificación estén en estado `Aprobada`. Si no, detente y pide
ejecutar `/pdd-plan`. Nunca implementes sobre una especificación sin aprobar.

## Etapa 6a — Núcleo verificado

Para cada tarea de `docs/tasks.md` en orden de dependencias:

1. Implementa en `verified/src/` (nunca toques `spec.rs` ni las cláusulas `ensures` aprobadas).
2. Corre `./scripts/verify.sh`. Si falla, lee el error de Verus y corrige **código o prueba**: invariantes de bucle,
   `decreases`, aserciones intermedias, lemas `proof fn`. Atajos de `CLAUDE.md` (regla 2) prohibidos.
3. Registra cada corrida en `docs/bitacora.md` (tipo `verus`: obligación que falló o "OK", tiempo).
4. Si Verus revela un error real de lógica (no de prueba), regístralo como tipo `bug`: es evidencia para el informe.
5. Si la misma obligación falla 8 veces, o la especificación parece contradictoria o inexpresable: **detente y
   reporta** al usuario con lo que intentaste. No debilites nada.
6. Marca la tarea como `Hecha` en `docs/tasks.md` y haz commit `pdd(etapa 6): <tarea>`.

## Etapa 6b — Piezas confiables y aplicación

7. `verified/src/tcb.rs`: envoltorios `#[verifier::external_body]` con los contratos de `docs/tcb.md`, nada más.
8. `server/`: crate `reservalab-server` (Axum + sqlx + SQLite + bcrypt + jsonwebtoken), agrégalo al workspace.
   Los handlers solo desempaquetan la petición y llaman a los flujos verificados. Usa una transacción para T3.
9. `server/src/bin/seed.rs` según la decisión D7. Documenta las credenciales de demostración en `README.md`.
10. Pruebas empíricas en `server/tests/` para **cada** fila del TCB, con BD temporal; ninguna usa el seed.
11. `web/`: una página HTML + JS que permita iniciar sesión, listar recursos, crear una reserva y ver el rechazo
    por solapamiento. Sin frameworks.

## Etapa 6c — Mutación y verificación final

12. Ejecuta el flujo de `/pdd-mutate`.
13. Lanza `spec-reviewer` en modo "verificación final": compara intención, especificación, resultados de Verus,
    mutación y pruebas. Escribe las brechas en `docs/review.md` (sección final). Brechas de código → corrígelas;
    brechas de especificación → al usuario.

## Etapa 7 — PR con recibo

14. Completa `docs/receipt.md`: cada requisito con su etiqueta de evidencia y las métricas (cuenta líneas con
    `wc -l` o `tokei` si está instalado; tiempos y cantidad de iteraciones salen de la bitácora).
15. Crea la rama `pdd/reservalab`, haz commit y, si hay remoto y `gh` autenticado, abre el PR con
    `docs/receipt.md` como descripción. Si no hay remoto, deja todo listo y dile al usuario qué ejecutar.
