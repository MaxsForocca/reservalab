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
| 2026-12-04 03:52 | 6 | verus | K0+K1+K3+K4: primera corrida. Auditoría falló: un comentario de `lib.rs` mencionaba la palabra clave de confianza (la auditoría es literal) | Auditoría rechazada; comentario reformulado | <1 |
| 2026-12-04 03:52 | 6 | verus | Segunda corrida: error de sintaxis propio en `assert(P) by {}` dentro de `puede_reservar` | Error de compilación (no de prueba) | 22 |
| 2026-12-04 03:52 | 6 | verus | Tercera corrida: Verus 0.2026.11.29 exige `final(x)` para el estado final de un `&mut` en `ensures` (nuevo soporte de referencias mutables). Se reemplazó `bd.vista()` por `final(bd).vista()` solo en postcondiciones; el contrato no cambia (`v1` de docs/spec.md = `final(bd)`) | Error de sintaxis, 7 sitios | 22 |
| 2026-12-04 03:52 | 6 | verus | K0: `struct Bd` opaco + 4 `uninterp spec fn` + 5 operaciones confiables con contratos T1, T2, T7, T8, T10 y TG. **Expresable** en esta versión: riesgo abierto de tcb.md cerrado | OK | — |
| 2026-12-04 03:52 | 6 | verus | Cuarta corrida: `puede_reservar`, `puede_cancelar` (C1, C2), `flujo_reservar` (C3–C9), `flujo_cancelar` (C10–C17), 2 lemas | 9 verified, 0 errors; 10 supuestos en tcb.rs | 23 |
| 2026-12-04 03:52 | 6 | verus | Prueba de no vacuidad (informal, antes de K12): mutante "saltar `puede_reservar`" en `flujo_reservar` | Rechazado (C3, C4) | 22 |
| 2026-12-04 03:52 | 6 | verus | Prueba de no vacuidad: mutante "estudiante siempre autorizado" en `esta_autorizado` | Rechazado (postcondición) | 22 |
| 2026-12-04 03:52 | 6 | verus | K5: función de humo `maximo` retirada; verificación completa sin atajos | 9 verified, 0 errors | 23 |
| 2026-12-04 03:52 | 6 | entorno | K6: `cargo test --workspace` con 22 pruebas unitarias derivadas de intent.md (D1–D3, D5, D6, D9, D10, D12, D13, D15, D18) | 22 passed, 0 failed | <1 |
| 2026-12-04 04:01 | 6 | verus | K2: cuerpos rusqlite en `tcb.rs` + `abrir`, `recurso_existe`, `reloj_ahora` (contratos T0, T6, T9 de tcb.md) | 9 verified, 0 errors; 13 supuestos en tcb.rs | 31 |
| 2026-12-04 04:01 | 6 | entorno | K7: 14 pruebas de integración del TCB con BD temporal (T0–T3, T6–T11), incluida concurrencia ×5 y commit bloqueado | 14 passed, 0 failed | 2 |
| 2026-12-04 04:05 | 6 | entorno | K8: `server/` (Axum 0.8 + rusqlite vía `spawn_blocking`, bcrypt, jsonwebtoken 12 con `rust_crypto`). Handler de `POST /reservas` en el orden T9; ninguna regla de negocio en el servidor | Compila | — |
| 2026-12-04 04:05 | 6 | entorno | K10: 13 pruebas de endpoints con BD temporal (T3–T6, T9, T11, D5, D10–D14, D16–D20) | 13 passed, 0 failed (primera corrida: 12 fallos por falta de backend criptográfico de jsonwebtoken 12, no de lógica) | 6 |
| 2026-12-04 04:05 | 6 | entorno | K9: seed ejecutado sobre BD temporal; servidor real con curl: 3 reservas del seed, solapamiento de demostración → 409 | OK | — |
| 2026-12-04 04:05 | 6 | entorno | K11: `web/` (HTML + JS + CSS, sin frameworks) servido por Axum: login, recursos, reservas, reservar, cancelar y mensaje de rechazo con el código HTTP | 200 en /, /app.js, /estilo.css; `node --check` OK. Verificación visual: demostración manual (video) | — |
| 2026-12-04 04:20 | 6 | mutacion | K12: 32 mutantes (C1–C3, C5–C10, C12–C17 con cada sentido de `<==>`, auxiliares, no confirmar, confirmar antes, `FalloBd` constante) con `./scripts/mutate.sh` | 32 rechazados / 32 (0 sobreviven, 0 inválidos) | 782 |
| 2026-12-04 04:22 | 6 | entorno | spec-reviewer en modo final: sin desviación, APROBABLE; 3 brechas de código corregidas (T10 por HTTP, D7, usuario fuera de i64), 1 de texto de tcb.md (T0) enviada al usuario | 52 passed, 0 failed | 6 |
| 2026-12-04 04:22 | 7 | verus | Verificación final antes del PR | 9 verified, 0 errors; 13 supuestos | 23 |
| 2026-12-04 08:30 | 7 | aprobacion | Usuario (MaxsForocca) aprueba en el chat aclarar T0: la conservación de `ids_unicos` es una nota, no un supuesto (sin cambio de contrato) | tcb.md actualizado | — |
| 2026-12-04 13:50 | 8 | verus | Pasos de la CI en local: `./scripts/verify.sh` + `cargo test --workspace` | 9 verified, 0 errors; 52 passed, 0 failed | 22 |
| 2026-12-04 13:54 | 8 | ci | Run 47348049059 en `pdd/reservalab` (Verus 0.2026.11.29.f823b28, Rust 1.100.0) | success | 96 |
| 2026-12-04 13:58 | 8 | ci | Demostración del candado: rama `demo/romper-prueba` cambia `n.inicio < r.fin` por `<=` (viola D1); run 47348826804 | failure en «Auditoría de confianza + Verus» (assertion failed reglas.rs:35). Rama no fusionada | — |
| 2026-12-04 09:02 | 8 | aprobacion | Usuario (MaxsForocca) decide en el chat conservar las 22 pruebas de `verified/tests/reglas.rs` (no se poda) | receipt.md actualizado | — |
