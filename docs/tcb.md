# Frontera de confianza (TCB)

> Etapa 2. Lo que la prueba **asume** sin demostrar. Cada fila corresponde a un envoltorio en
> `verified/src/tcb.rs` (o a un supuesto sobre quien llama) y necesita evidencia empírica.
> Estados: `Propuesta` · `Aprobada` (firmada por el equipo en el chat).

## Modelo abstracto de la BD (ghost, en `tcb.rs`)

| Función `uninterp spec` de `Bd` | Significa |
| --- | --- |
| `vista()` | Contenido de la tabla `reservas` **dentro** de la transacción en curso (filas canceladas incluidas) |
| `persistida()` | Contenido **guardado** de la tabla (lo que otra conexión vería) |
| `fallo()` | Alguna operación confiable devolvió `Err` en esta transacción |
| `confirmada()` | Ya se hizo `COMMIT` de esta transacción |

## Qué se demuestra (Verificado formalmente, respecto de este modelo)

Con los contratos asumidos de abajo, y mientras la BD no falle (`!bd.fallo()`), Verus demuestra que:

- `flujo_reservar` acepta **si y solo si** la reserva es válida respecto de `ahora` y no choca con ninguna reserva
  no cancelada. Si la acepta, la deja **persistida** (`confirmada()` y `persistida() == v0.push(n(id))`).
  Cubre D1–D4, D6, D9, D10, D12 y D14.
- `flujo_cancelar` cancela **si y solo si** la reserva existe, quien cancela está autorizado y no estaba cancelada,
  y deja persistida esa marca. Cubre D5, D11, D13 y D15. D17 y D18 además dependen de la unicidad de ids (T0).
- Un rechazo por reglas no confirma nada ni cambia lo guardado.
- `FalloBd` solo aparece si una operación confiable devolvió `Err` (C9, C17). Que ese `Err` sea un fallo **real**,
  y no uno provocado por el propio flujo, es el supuesto T11.

D9 se demuestra **respecto del parámetro `ahora`**. Que `ahora` sea la hora real es el supuesto T6.

## Qué se asume (Supuesto confiable)

| ID | Pieza confiable | Contrato asumido | Dónde vive | Evidencia empírica | Estado |
| --- | --- | --- | --- | --- | --- |
| T0 | `Bd::abrir()` y el invariante del modelo | `Ok(bd)` ⇒ `!fallo ∧ !confirmada ∧ vista == persistida ∧ ids_unicos(vista)`; `Err` ⇒ 500 en el handler. Nota (no es supuesto): la clave primaria mantiene ids únicos en la BD real, pero ningún contrato lo asume después de `abrir`; los flujos solo usan `ids_unicos(old(bd).vista())`. El orden de la `Seq` es del modelo; la evidencia usa `ORDER BY id` | `tcb.rs` | `abrir` con BD bloqueada → `Err`; comparación de `vista` con `SELECT … ORDER BY id` en las pruebas de T1, T2, T7, T8 | Aprobada |
| TG | Regla general de toda operación de `Bd` (salvo `abrir`) | `requires !confirmada`. `Ok` ⇒ `fallo` y `confirmada` iguales y `persistida` igual (salvo T10). `Err` ⇒ `fallo'` y `persistida' == persistida` | `tcb.rs` | Cubierta por las pruebas de cada operación | Aprobada |
| T1 | `Bd::reservas_del_recurso(recurso)` | `vista' == vista`; `Ok(xs)` ⇒ `r ∈ xs ⟺ r ∈ vista ∧ r.recurso == recurso` (con `cancelada` fiel). Un `recurso` fuera del rango `i64` da `Ok(vec![])`, nunca `Err` | `tcb.rs` | BD temporal: canceladas, otros recursos, BD vacía, `u64::MAX` | Aprobada |
| T2 | `Bd::insertar(recurso, usuario, inicio, fin)` | `Ok(id)` ⇒ `!existe_id(vista, id) ∧ vista' == vista.push(nueva_reserva(id, …))` | `tcb.rs` | La fila leída es igual a la insertada; el id es nuevo | Aprobada |
| T3 | Atomicidad y rollback | Cada flujo corre en **una** transacción `BEGIN IMMEDIATE`: nadie modifica la tabla entre la consulta y la escritura. Sin `COMMIT`, el `Drop` revierte | `tcb.rs` (`abrir`, `Drop`) + `server/` | Dos peticiones concurrentes que se solapan: se acepta exactamente una. Un fallo forzado no deja filas | Aprobada |
| T4 | Autenticación (bcrypt + JWT) | El `usuario` y el `rol` que el handler pasa al flujo son los del usuario autenticado | `server/` | Login correcto/incorrecto; token alterado o expirado → 401 | Aprobada |
| T5 | Desempaquetado HTTP | El JSON se convierte en `recurso, inicio, fin` sin alterar valores; se ignora cualquier `usuario` en el cuerpo (D14); valores > `i64::MAX` → 400 (D20) | `server/` | Pruebas de endpoints | Aprobada |
| T6 | `reloj_ahora()` y su uso | Devuelve los minutos UTC desde epoch (sin `ensures`). El handler pasa **ese** valor como `ahora` a `flujo_reservar` | `tcb.rs` + `server/` | Diferencia con `SystemTime` ≤ 1 min; endpoint: una reserva en el pasado → 400 | Aprobada |
| T7 | `Bd::obtener_reserva(id)` | `vista' == vista`; `Ok(Some(r))` ⇒ `r ∈ vista ∧ r.id == id`; `Ok(None)` ⇒ `¬existe_id(vista, id)`. Un id fuera del rango `i64` da `Ok(None)` | `tcb.rs` | Id existente, inexistente, cancelado y `u64::MAX`; un id duplicado lo rechaza SQLite | Aprobada |
| T8 | `Bd::marcar_cancelada(id)` | `Ok` ⇒ `vista' == cancelar_en(vista, id)` | `tcb.rs` | Solo cambia `cancelada` de esa fila; las demás quedan intactas | Aprobada |
| T9 | Handler de `POST /reservas` (D16, D19) | Orden: `abrir` (Err → 500) → `recurso_existe` sobre el mismo `Bd` (Err → 500, **sin** llamar al flujo; `false` → 404) → `flujo_reservar`. El handler solo llama a un flujo con un `Bd` recién abierto que no ha fallado. `recurso_existe` cumple `vista' == vista` + TG | `tcb.rs` + `server/` | Recurso inexistente → 404, incluso con horario inválido (D19) | Aprobada |
| T10 | `Bd::confirmar()` (commit) | `requires !confirmada`; `vista' == vista`. `Ok` ⇒ `confirmada' ∧ persistida' == vista`. `Err` ⇒ `fallo' ∧ persistida' == persistida` | `tcb.rs` | Un commit normal persiste (otra conexión lo ve); un commit fallido (BD bloqueada) → 500 y sin fila | Aprobada |
| T11 | `Err` = fallo real | Con su `requires` cumplido, ninguna operación de `Bd` devuelve `Err` de forma determinista: solo por fallos del motor (E/S, BUSY, disco) | `tcb.rs` | Camino feliz de cada endpoint → 2xx (nunca 500 con la BD sana), también con valores extremos | Aprobada |

## Qué NO garantiza la prueba

- Que la BD responda. Si falla, el flujo devuelve `FalloBd` (HTTP 500) y lo guardado no cambia (TG, T10), pero eso solo vale bajo el modelo.
- Terminación o tiempo de respuesta de las consultas a la BD.
- Concurrencia, salvo lo cubierto por T3.
- Corrección de la interfaz web.

## Notas

- Driver: `rusqlite` (síncrono). Aprobado por el usuario en el chat el 2026-12-04; `CLAUDE.md` actualizado. `sqlx` es asíncrono y no se puede llamar desde código verificado.
- `scripts/verify.sh` cuenta también `uninterp` como supuesto de confianza (solo permitido en `tcb.rs`).
- Riesgo cerrado (K0, etapa 6): `external_body` sobre `struct Bd` y `uninterp spec fn` funcionan en Verus `0.2026.11.29`.
  Esta versión exige `final(bd)` para el estado final de un `&mut` en `ensures` (`v1` de spec.md = `final(bd).vista()`).
- Implementación (K2): 13 supuestos en `tcb.rs` = `struct Bd` + 4 `uninterp` (modelo) + 8 operaciones (`abrir`, `reloj_ahora`,
  `recurso_existe`, `reservas_del_recurso`, `insertar`, `obtener_reserva`, `marcar_cancelada`, `confirmar`).
  El `Drop` (ROLLBACK, T3) y `crear_esquema` están fuera de `verus!`: código no verificado cubierto por las pruebas de T3.
- `insertar` con un valor > `i64::MAX` devuelve `Err` (SQLite no lo puede guardar). Sería un `Err` determinista, así que T11
  depende de que el handler rechace esos valores antes (T5, D20). Lo comprueban las pruebas de endpoints.
