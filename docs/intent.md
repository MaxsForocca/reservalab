# Intención — ReservaLab

> Artefacto de intención (etapa 1). Vincula lenguaje natural ↔ cláusulas formales ↔ pruebas.
> Estados: `Propuesta` (redactada, sin aprobar) · `Aprobada` (el usuario la confirmó en el chat) · `Descartada`.
> El agente NO cambia estados a `Aprobada` por su cuenta.

## Requisito de partida

> Una reserva se acepta solo si su horario es válido y no se cruza con otra reserva del mismo recurso.
> Una reserva solo la puede cancelar quien la hizo o un administrador.

## Decisiones

| ID | Pregunta | Decisión | Estado | Cláusula / prueba vinculada |
| --- | --- | --- | --- | --- |
| D1 | ¿Una reserva que termina a las 10:00 choca con otra que empieza a las 10:00? | No. Intervalos semiabiertos `[inicio, fin)` | Aprobada | `se_solapan` |
| D2 | ¿Se aceptan reservas de duración cero o con fin antes del inicio? | No. Se exige `inicio < fin` | Aprobada | `ensures` de `puede_reservar` |
| D3 | ¿El solapamiento se evalúa entre recursos distintos? | No. Solo dentro del mismo recurso | Aprobada | `se_solapan` |
| D4 | ¿La regla se demuestra en ambos sentidos? | Sí: se acepta **si y solo si** es válida y no hay conflicto | Aprobada | `<==>` en `puede_reservar` |
| D5 | ¿Quién puede cancelar? | El dueño de la reserva o un administrador | Aprobada | `ensures` de `puede_cancelar` |
| D6 | ¿Hay duración máxima? | Sí: máximo 240 minutos (4 h), inclusive: se exige `fin - inicio <= 240` | Aprobada | `reserva_valida` |
| D7 | ¿Cómo se cargan usuarios y datos de prueba? | Seed ejecutable `cargo run -p reservalab-server --bin seed`: borra y crea una BD de demostración con 1 admin, 2 estudiantes, 3 recursos y 3 reservas (una preparada para demostrar un rechazo por solapamiento). Hash bcrypt calculado al ejecutar el seed, nunca hashes fijos en el repo. Las pruebas automáticas NO usan el seed: cada una crea su BD temporal | Aprobada | Pruebas de integración |
| D8 | ¿Hay registro de usuarios? | No. Solo los usuarios del seed (fuera de alcance) | Aprobada | — |
| D9 | ¿Se permiten reservas en el pasado? | No: se exige `ahora <= inicio` (empezar justo ahora se acepta). El reloj entra al TCB (T6) | Aprobada | `reserva_valida`, T6 |
| D10 | ¿Un administrador también está sujeto a la regla de no solapamiento? | Sí, la regla no tiene excepciones | Aprobada | `puede_reservar` |
| D11 | ¿Cancelar borra la reserva? | No: se marca `cancelada` y se conserva como historial | Aprobada | `flujo_cancelar`, T2 |
| D12 | ¿Una reserva cancelada bloquea nuevas reservas? | No: el solapamiento solo se evalúa contra reservas no canceladas | Aprobada | `sin_conflicto` |
| D13 | ¿Se puede cancelar dos veces? | No: una reserva ya cancelada no se puede cancelar (409) | Aprobada | `puede_cancelar` |
| D14 | ¿De dónde sale el dueño de una reserva nueva? | Siempre del token; el servidor ignora cualquier usuario en el JSON (tampoco el admin reserva a nombre de otro) | Aprobada | `flujo_reservar`, T4, T5 |
| D15 | ¿Se puede cancelar una reserva ya iniciada o terminada? | Sí: cancelar depende solo de quién cancela y de que no esté cancelada; no usa el reloj | Aprobada | `puede_cancelar` |
| D16 | ¿Quién valida que el recurso exista? | El servidor (404, clave foránea en SQLite), fuera de la especificación: Comprobado empíricamente | Aprobada | Prueba de integración |
| D17 | ¿Qué pasa al cancelar un id que no existe? | 404 (`NoExiste`) y la tabla no cambia | Aprobada | C13, C16 |
| D18 | Si quien no es dueño ni admin intenta cancelar una reserva ya cancelada, ¿403 o 409? | 403: la autorización se comprueba antes; un tercero no se entera del estado | Aprobada | C14, C15 |

| D19 | Si el recurso no existe y además el horario es inválido, ¿404 o 400? | 404: el servidor comprueba el recurso (T9) antes de llamar al flujo | Aprobada | T9 |
| D20 | ¿Qué pasa con un `recurso`, `inicio`, `fin` o `id` mayor que `i64::MAX` (SQLite guarda `i64`)? | 400 en el servidor, antes de abrir la transacción | Aprobada | T5 |

<!-- /pdd-plan agrega aquí las nuevas preguntas como D21, D22, ... -->

## Modelo mental (actualizado por /pdd-plan)

```mermaid
flowchart LR
    U[Usuario] -->|POST /reservas| H[Handler HTTP<br/>confiable]
    H -->|ahora| C[(reloj<br/>confiable T6)]
    H -->|recurso existe? T9| DB0[(recursos<br/>confiable)]
    H -->|usuario del token D14, ahora| F[flujo_reservar<br/>verificado]
    F -->|consulta| DB1[(reservas del recurso<br/>confiable T1)]
    F --> R{puede_reservar<br/>verificado}
    R -->|sí| DB2[(insertar + confirmar<br/>confiable T2, T10)]
    R -->|no| E[409 Conflicto]
    U -->|DELETE /reservas/id| H2[Handler HTTP<br/>confiable]
    H2 -->|usuario y rol del token| G[flujo_cancelar<br/>verificado]
    G -->|consulta| DB3[(reserva por id<br/>confiable T7)]
    G --> P{puede_cancelar<br/>verificado}
    P -->|sí| DB4[(marcar cancelada + confirmar<br/>confiable T8, T10)]
    P -->|no| E2[403 / 409]
```

## Fuera de alcance

- Notificaciones, pagos, zonas horarias, reservas recurrentes, registro de usuarios (D8).
- Reservar a nombre de otro usuario (D14). Editar una reserva existente.
