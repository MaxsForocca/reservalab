# Frontera de confianza (TCB)

> Etapa 2. Lo que la prueba **asume** sin demostrar. Cada fila corresponde a un envoltorio en
> `verified/src/tcb.rs` (o a un supuesto sobre quien llama) y necesita evidencia empírica.
> Estados: `Propuesta` · `Aprobada` (firmada por el equipo en el chat).

| ID | Pieza confiable | Contrato asumido | Dónde vive | Evidencia empírica | Estado |
| --- | --- | --- | --- | --- | --- |
| T1 | Consulta de reservas existentes (SQLite) | Devuelve todas las reservas activas del recurso | `tcb.rs` | Prueba de integración con BD temporal | Propuesta |
| T2 | Inserción de la reserva | Guarda exactamente la reserva aceptada | `tcb.rs` | Prueba de integración | Propuesta |
| T3 | Atomicidad consulta → inserción | No hay inserciones concurrentes entre la consulta y la inserción (transacción) | `server/` | Prueba con dos peticiones concurrentes | Propuesta |
| T4 | Hash de contraseña (bcrypt) y firma de token (JWT) | Identifican correctamente al usuario y su rol | `server/` | Pruebas unitarias con usuarios de ejemplo | Propuesta |
| T5 | Desempaquetado de la petición HTTP | Convierte JSON en `Reserva` sin alterar valores | `server/` | Pruebas de endpoints | Propuesta |
| T6 | Reloj del sistema | Solo si se aprueba D9 | `tcb.rs` | Prueba con reloj simulado | Propuesta |

## Qué NO garantiza la prueba

- Terminación o tiempo de respuesta de consultas a la BD.
- Concurrencia, salvo lo cubierto por T3.
- Corrección de la interfaz web.
