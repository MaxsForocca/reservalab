# Especificación formal

> Etapa 3. Contratos de cada función verificada, en lenguaje natural + Verus.
> Cada cláusula se vincula a una decisión de `docs/intent.md`. Estado global: `Aprobada` (2026-12-04, Puerta B).
> Definiciones `spec` en `verified/src/spec.rs`; las funciones ejecutables las crea `/pdd-prove`.

## Definiciones (`verified/src/spec.rs`)

| Definición | En palabras | Decisión |
| --- | --- | --- |
| `se_solapan(a, b)` = `a.recurso == b.recurso && a.inicio < b.fin && b.inicio < a.fin` | Mismo recurso y los intervalos `[inicio, fin)` comparten un minuto | D1, D3 |
| `sin_conflicto(n, xs)` = `∀i. !xs[i].cancelada ⇒ !se_solapan(n, xs[i])` | No choca con ninguna reserva **no cancelada** | D12 |
| `reserva_valida(n, ahora)` = `ahora <= n.inicio && n.inicio < n.fin && n.fin - n.inicio <= 240` | No empieza en el pasado, dura más de 0 y como mucho 240 min | D2, D6, D9 |
| `aceptable(n, xs, ahora)` = `reserva_valida && sin_conflicto` | Regla de aceptación; no recibe rol | D4, D10 |
| `nueva_reserva(id, recurso, usuario, inicio, fin)` | La fila que se inserta: usuario del token, `cancelada = false` | D11, D14 |
| `autorizado_a_cancelar(rol, u, r)` = `es_admin(rol) \|\| r.usuario == u` | Dueño o administrador | D5 |
| `cancelable(rol, u, r)` = `autorizado_a_cancelar && !r.cancelada` | Además, no cancelada antes; no usa el reloj | D13, D15 |
| `cancelar_en(s, id)` | La tabla con `cancelada = true` en la fila de ese id; nada más cambia | D11 |
| `existe_id(s, id)`, `ids_unicos(s)` | Hay una fila con ese id; los ids no se repiten (supuesto T7) | D17 |
| `ErrorReserva {Invalida, Conflicto, FalloBd}`, `ErrorCancelar {NoExiste, NoAutorizado, YaCancelada, FalloBd}` | Enums separados: cada flujo solo puede devolver sus propios rechazos | D2, D5, D13, D17 |

## Contratos

Notación: `v0 = old(bd).vista()`, `v1 = bd.vista()`, `p0 = old(bd).persistida()`, `p1 = bd.persistida()`,
`f1 = bd.fallo()`, `c1 = bd.confirmada()`, `n(id) = nueva_reserva(id, recurso, usuario, inicio, fin)`.
El id no influye en `reserva_valida` ni en `sin_conflicto`, por eso las cláusulas de rechazo usan `n(0)`.

**Precondición de los dos flujos:** `requires !old(bd).fallo() && !old(bd).confirmada() && ids_unicos(old(bd).vista())`.
Exige que el `Bd` sea una transacción recién abierta (T0, T9). No excluye ninguna entrada del usuario.

| ID | Función | Cláusula (Verus) | En palabras | Decisión |
| --- | --- | --- | --- | --- |
| C1 | `puede_reservar(n, xs, ahora) -> ok` | `ok <==> aceptable(*n, xs@, ahora)` | La regla pura, en ambos sentidos; sin parámetro de rol | D1–D4, D6, D9, D10, D12 |
| C2 | `puede_cancelar(rol, usuario, r) -> ok` | `ok <==> cancelable(*rol, usuario, *r)` | La regla pura de cancelación, en ambos sentidos | D5, D13, D15 |
| C3 | `flujo_reservar(bd, usuario, recurso, inicio, fin, ahora) -> res` | `!f1 ==> (res is Ok <==> aceptable(n(0), v0, ahora))` | **Si y solo si**: sin fallo de BD, se acepta exactamente lo válido y sin conflicto con toda la tabla | D4, D10 |
| C4 | `flujo_reservar` | `res matches Ok(id) ==> aceptable(n(id), v0, ahora)` | Lo aceptado cumple la regla. *Documental: implicada por C3 + C9; no se muta aparte* | D4 |
| C5 | `flujo_reservar` | `res matches Ok(id) ==> c1 && v1 == v0.push(n(id)) && p1 == v1` | Se inserta y **se guarda** exactamente esa reserva, a nombre del usuario del token y no cancelada | D11, D14 |
| C6 | `flujo_reservar` | `(res matches Err(ErrorReserva::Invalida)) <==> !reserva_valida(n(0), ahora)` | Horario inválido ⟺ 400; se valida antes de cualquier operación de `Bd` del flujo | D2, D6, D9 |
| C7 | `flujo_reservar` | `res matches Err(ErrorReserva::Conflicto) ==> reserva_valida(n(0), ahora) && !sin_conflicto(n(0), v0)` | 409 solo si de verdad hay conflicto | D1, D3, D12 |
| C8 | `flujo_reservar` | `(res matches Err(ErrorReserva::Invalida) \|\| res matches Err(ErrorReserva::Conflicto)) ==> v1 == v0 && !c1 && p1 == p0` | Un rechazo por reglas no modifica nada ni confirma | D4 |
| C9 | `flujo_reservar` | `(res matches Err(ErrorReserva::FalloBd)) <==> f1` | 500 ⟺ una operación confiable devolvió `Err` (fallo real por T11) | — (cierra el escape de C3) |
| C10 | `flujo_cancelar(bd, rol, usuario, id) -> res` | `!f1 ==> (res is Ok <==> exists i. v0[i].id == id && cancelable(rol, usuario, v0[i]))` | **Si y solo si**: sin fallo de BD, cancela exactamente quien puede | D5, D13, D15 |
| C11 | `flujo_cancelar` | `res is Ok ==> exists i. v0[i].id == id && cancelable(rol, usuario, v0[i])` | Lo cancelado cumplía la regla. *Documental: implicada por C10 + C17; no se muta aparte* | D5, D13 |
| C12 | `flujo_cancelar` | `res is Ok ==> c1 && v1 == cancelar_en(v0, id) && p1 == v1` | Cancelar marca (no borra), no toca otras filas **y se guarda** | D11 |
| C13 | `flujo_cancelar` | `!f1 ==> ((res matches Err(ErrorCancelar::NoExiste)) <==> !existe_id(v0, id))` | 404 ⟺ el id no existe | D17 |
| C14 | `flujo_cancelar` | `res matches Err(ErrorCancelar::NoAutorizado) ==> exists i. v0[i].id == id && !autorizado_a_cancelar(rol, usuario, v0[i])` | 403 solo si no es dueño ni admin (aunque ya esté cancelada) | D5, D18 |
| C15 | `flujo_cancelar` | `res matches Err(ErrorCancelar::YaCancelada) ==> exists i. v0[i].id == id && autorizado_a_cancelar(rol, usuario, v0[i]) && v0[i].cancelada` | 409 solo para quien está autorizado y la reserva ya estaba cancelada | D13, D18 |
| C16 | `flujo_cancelar` | `!(res is Ok \|\| res matches Err(ErrorCancelar::FalloBd)) ==> v1 == v0 && !c1 && p1 == p0` | Un rechazo por reglas no modifica nada ni confirma | D11, D17 |
| C17 | `flujo_cancelar` | `(res matches Err(ErrorCancelar::FalloBd)) <==> f1` | 500 ⟺ una operación confiable devolvió `Err` (fallo real por T11) | — (cierra el escape de C10) |

Sin fallo, C10 y C13–C15, con los enums exhaustivos e `ids_unicos`, determinan el código HTTP de la cancelación (D18).

Sin cláusula formal (no formalizables): D7 (seed), D8 (sin registro), D16 y D19 (recurso existente y su prioridad → T9),
D20 (rango `i64` → T5). Todas se comprueban empíricamente.
