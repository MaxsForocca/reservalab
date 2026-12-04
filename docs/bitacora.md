# Bitácora del ciclo PDD

> El agente agrega una fila por evento: iteración de Verus, aprobación, bug encontrado, bloqueo.
> Fuente de datos de la sección de Resultados del informe. No borrar filas.
> Tipos: `entorno` · `aprobacion` · `verus` · `bug` · `mutacion` · `bloqueo` · `ci`.

| Fecha y hora | Etapa | Tipo | Detalle | Resultado | Tiempo (s) |
| --- | --- | --- | --- | --- | --- |
| 2026-12-04 | 0 | entorno | Versiones confirmadas: Verus `0.2026.11.29.f823b28`, toolchain `1.100.0-x86_64-unknown-linux-gnu` (activo vía `rust-toolchain.toml`), `vstd =0.0.0-2026-11-29-0413`; `verus` y `cargo-verus` en PATH | Coinciden con CLAUDE.md | — |
| 2026-12-04 | 0 | entorno | Método de verificación: `cargo verus verify -p reservalab-verified` (vía `scripts/verify.sh`, sin cambios; no hizo falta el respaldo `verus lib.rs`) | Funciona | — |
| 2026-12-04 | 0 | entorno | Crate de humo (`maximo`): auditoría de confianza (0 supuestos) + Verus | 1 verified, 0 errors | 21 |
| 2026-12-04 | 0 | entorno | `cargo test --workspace` sobre crate de humo | 1 passed, 0 failed | <1 |
| 2026-12-04 | 0 | entorno | Experimento: `docs/spec-borrador.md` en crate temporal `/tmp/borrador` (misma config que `verified/`) | 3 verified, 0 errors; `puede_reservar` y `puede_cancelar` demostradas; `===` sobre enum `Rol` funciona sin `derive(PartialEq)`; solo avisos de triggers automáticos (líneas de `sin_conflicto` e invariante) | 27 (incluye compilar dependencias) |
| 2026-12-04 02:56 | 1 | aprobacion | Decisiones D1–D16 de `docs/intent.md` aprobadas por el usuario (MaxsForocca) en el chat ("apruebo"). Nuevas: D6 máx. 240 min, D9 rechaza pasado (reloj al TCB), D11–D16 | Puerta A aprobada | — |
| 2026-12-04 03:01 | 3 | verus | `verified/src/spec.rs` (solo funciones spec) bajo `./scripts/verify.sh` | 1 verified, 0 errors; auditoría: 0 supuestos | 22 |
| 2026-12-04 03:01 | 2 | bloqueo | Experimento para probar que el patrón `Bd` opaco + `uninterp spec fn vista` se puede expresar: comando denegado por permisos. Queda como riesgo abierto para /pdd-prove (docs/tcb.md) | No ejecutado | — |
| 2026-12-04 03:09 | 4 | aprobacion | Usuario (MaxsForocca) en el chat: exige `<==>` en D4/D5 (→ marca ghost `fallo`); elige D17 = 404 y D18 = 403 prevalece (quedan Propuesta hasta la Puerta B); aprueba `rusqlite` en lugar de `sqlx` (CLAUDE.md actualizado) | Decisiones de revisión | — |
| 2026-12-04 03:09 | 4 | bug | Revisores: un flujo que siempre devuelve `FalloBd` cumplía el contrato de la ronda 1 (sentido "si" vacío). Encontrado por revisión, antes de escribir código | Corregido en spec (C3, C9, C10, C17) | — |
| 2026-12-04 03:09 | 3 | verus | `spec.rs` con enums de error e `ids_unicos` | 1 verified, 0 errors | 21 |
| 2026-12-04 03:26 | 4 | bug | Ronda 2 de revisores: un flujo podía devolver `Ok` sin COMMIT (nada persistido) o forzar un `Err` determinista (500 siempre) y seguir cumpliendo el contrato. Encontrado por revisión, sin código | Corregido: modelo `persistida`/`confirmada`, TG, T11 | — |
| 2026-12-04 03:33 | 2-4 | aprobacion | Puerta B aprobada por el usuario (MaxsForocca) en el chat: TCB (T0–T11, TG), contratos C1–C17, decisiones D17–D20; hallazgos de revisores resueltos según docs/review.md | Aprobada | — |
| 2026-12-04 03:34 | 5 | aprobacion | Plan de construcción K0–K13 en docs/tasks.md (sin puerta humana) | Generado | — |
