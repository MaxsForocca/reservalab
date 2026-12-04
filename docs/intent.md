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
| D1 | ¿Una reserva que termina a las 10:00 choca con otra que empieza a las 10:00? | No. Intervalos semiabiertos `[inicio, fin)` | Propuesta | `se_solapan` |
| D2 | ¿Se aceptan reservas de duración cero o con fin antes del inicio? | No. Se exige `inicio < fin` | Propuesta | `ensures` de `puede_reservar` |
| D3 | ¿El solapamiento se evalúa entre recursos distintos? | No. Solo dentro del mismo recurso | Propuesta | `se_solapan` |
| D4 | ¿La regla se demuestra en ambos sentidos? | Sí: se acepta **si y solo si** es válida y no hay conflicto | Propuesta | `<==>` en `puede_reservar` |
| D5 | ¿Quién puede cancelar? | El dueño de la reserva o un administrador | Propuesta | `ensures` de `puede_cancelar` |
| D6 | ¿Hay duración máxima? | Pendiente de decidir (si se agrega, es una cláusula nueva) | Propuesta | — |
| D7 | ¿Cómo se cargan usuarios y datos de prueba? | Seed ejecutable `cargo run -p reservalab-server --bin seed`: borra y crea una BD de demostración con 1 admin, 2 estudiantes, 3 recursos y 3 reservas (una preparada para demostrar un rechazo por solapamiento). Hash bcrypt calculado al ejecutar el seed, nunca hashes fijos en el repo. Las pruebas automáticas NO usan el seed: cada una crea su BD temporal | Propuesta | Pruebas de integración |
| D8 | ¿Hay registro de usuarios? | No. Solo los usuarios del seed (fuera de alcance) | Propuesta | — |
| D9 | ¿Se permiten reservas en el pasado? | Pendiente. Si se rechazan, el reloj entra al TCB y aparece una cláusula nueva | Propuesta | — |
| D10 | ¿Un administrador también está sujeto a la regla de no solapamiento? | Sí, la regla no tiene excepciones | Propuesta | `puede_reservar` |

<!-- /pdd-plan agrega aquí las nuevas preguntas como D11, D12, ... -->

## Modelo mental (actualizado por /pdd-plan)

```mermaid
flowchart LR
    U[Usuario] -->|POST /reservas| H[Handler HTTP<br/>confiable]
    H --> F[flujo_reservar<br/>verificado]
    F -->|consulta| DB1[(reservas del recurso<br/>confiable)]
    F --> R{puede_reservar<br/>verificado}
    R -->|sí| DB2[(insertar<br/>confiable)]
    R -->|no| E[409 Conflicto]
```

## Fuera de alcance

- Notificaciones, pagos, zonas horarias, reservas recurrentes, registro de usuarios.
