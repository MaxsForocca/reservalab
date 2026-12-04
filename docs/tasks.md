# Plan de construcción

> Etapa 5. Grafo de tareas derivado de la especificación aprobada (Puerta B, 2026-12-04). Lo genera `/pdd-plan`;
> `/pdd-prove` marca cada tarea al terminarla.

| ID | Tarea | Depende de | Cláusulas / supuestos que cubre | Estado |
| --- | --- | --- | --- | --- |
| K0 | Experimento de expresabilidad: `struct Bd` con `external_body` + `uninterp spec fn` (`vista`, `persistida`, `fallo`, `confirmada`) en Verus `0.2026.11.29`. Si no se puede expresar: **detenerse y reportar** | — | Riesgo abierto de `tcb.md` | Hecha |
| K1 | `verified/src/reglas.rs`: `puede_reservar` y `puede_cancelar` con bucle + invariante | — | C1, C2 | Hecha |
| K2 | `verified/src/tcb.rs`: modelo `Bd` (rusqlite), `abrir`, `reservas_del_recurso`, `insertar`, `obtener_reserva`, `marcar_cancelada`, `recurso_existe`, `confirmar`, `reloj_ahora`; esquema SQL con PK y FK. Una fila de `tcb.md` por cada `external_body`/`uninterp` | K0 | T0–T2, T6–T10, TG, T11 | En curso (contratos listos; cuerpos rusqlite, `abrir`, `recurso_existe`, `reloj_ahora`, `Drop` en paso b) |
| K3 | `verified/src/flujos.rs`: `flujo_reservar` (valida → consulta → `puede_reservar` → insertar → confirmar) | K1, K2 | C3–C9 | Hecha |
| K4 | `verified/src/flujos.rs`: `flujo_cancelar` (obtener → autorización → estado → marcar → confirmar) | K1, K2 | C10–C17 | Hecha |
| K5 | Retirar la función de humo `maximo`; `./scripts/verify.sh` en verde, sin atajos | K3, K4 | Regla 2 y 3 | Hecha |
| K6 | Pruebas unitarias de las reglas **derivadas de `intent.md`** (no de la implementación): bordes 10:00/10:00, duración 0 y 240/241, pasado, otro recurso, cancelada, admin, dueño, tercero | K1 | D1–D6, D9, D10, D12, D13, D15, D18 | Hecha |
| K7 | Pruebas de integración del TCB con BD temporal: `ORDER BY id` contra `vista`, canceladas, `u64::MAX`, id nuevo, commit visible desde otra conexión, commit fallido, rollback en `Drop`, dos reservas concurrentes que se solapan (solo una se acepta) | K2 | T0–T3, T7, T8, T10, T11 | Pendiente |
| K8 | `server/` (Axum + rusqlite vía `spawn_blocking`): `/login`, `GET /recursos`, `GET/POST /reservas`, `DELETE /reservas/{id}`; orden del handler de T9; usuario desde el token; mapeo de errores a 400/403/404/409/500; agregar al workspace | K3, K4 | T4, T5, T6, T9, D14, D16, D19, D20 | Pendiente |
| K9 | `server/src/bin/seed.rs`: 1 admin, 2 estudiantes, 3 recursos, 3 reservas (una prepara el rechazo por solapamiento); bcrypt calculado al ejecutar | K8 | D7, D8 | Pendiente |
| K10 | Pruebas de endpoints (`server/tests/`, BD temporal por prueba, sin seed): login (401), usuario del cuerpo ignorado, pasado → 400, recurso inexistente → 404 (también con horario inválido), > `i64::MAX` → 400, códigos 403/404/409 al cancelar, camino feliz 2xx (nunca 500 con la BD sana) | K8 | T4, T5, T6, T9, T11, D14, D16, D17, D19, D20 | Pendiente |
| K11 | `web/`: HTML + JS mínimo (login, lista de recursos y reservas, reservar, cancelar, mostrar errores) servido por Axum | K8 | Demostración manual (video) | Pendiente |
| K12 | Mutación (`/pdd-mutate`): un mutante por cláusula C1–C3, C5–C10, C12–C17 (C4 y C11 son documentales), más los mutantes "no confirmar", "confirmar antes de insertar" y "`FalloBd` constante". Verus debe rechazar todos | K5 | C1–C17 | Pendiente |
| K13 | Verificación final: `spec-reviewer` en modo final, `docs/receipt.md` con la etiqueta de cada requisito, PR | K5–K12 | Todas | Pendiente |
