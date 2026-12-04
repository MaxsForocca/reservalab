# Pruebas de mutación por cláusula

> Por cada cláusula `ensures` se planta un error en el código ejecutable que viola solo esa cláusula.
> Verus debe rechazar cada mutante. Un mutante que sobrevive revela una cláusula que verifica pero no restringe nada.
> Resultados automáticos de la última corrida: `docs/mutation-results.md` (generado por `scripts/mutate.sh`).

| Mutante | Cláusula objetivo | Cambio plantado | Resultado | Análisis |
| --- | --- | --- | --- | --- |
| `01-c1-limite-cerrado` | C1 (⇐) | `<` por `<=`: la que empieza a las 10:00 choca con la que termina a las 10:00 (D1) | RECHAZADO | Rechazado; probablemente en la aserción intermedia de la prueba de C1 (la condición ya no implica `se_solapan`) |
| `02-c1-ignora-recurso` | C1 (⇐) | Ignora el recurso: choca con reservas de otro recurso (D3) | RECHAZADO | Igual que 01 |
| `03-c1-canceladas-bloquean` | C1 (⇐) | Las canceladas también bloquean (D12) | RECHAZADO | Rechazado |
| `04-c1-salta-ultimo` | C1 (⇒) | El bucle se salta el último elemento | RECHAZADO | Rechazado |
| `05-c1-sin-validar` | C1 (⇒) | `puede_reservar` no valida el horario | RECHAZADO | Rechazado |
| `06-aux-duracion-241` | C1 aux. `horario_valido` | Máximo 241 min en vez de 240 (D6) | RECHAZADO | Rechazado |
| `07-aux-pasado` | C1 aux. `horario_valido` | Acepta inicio en el pasado si termina después de `ahora` (D9) | RECHAZADO | Rechazado |
| `08-c2-cancelada-dos-veces` | C2 (⇒) | Permite cancelar una ya cancelada (D13) | RECHAZADO | Rechazado |
| `09-c2-admin-sin-permiso` | C2 (⇐) | El admin no puede cancelar la de otro (D5) | RECHAZADO | Rechazado |
| `10-aux-tercero-autorizado` | C2 aux. `esta_autorizado` | Cualquier estudiante está autorizado (D5) | RECHAZADO | Rechazado |
| `11-c3-salta-conflicto` | C3 (⇒) | `flujo_reservar` no consulta conflictos | RECHAZADO | Rechazado |
| `12-c3-rechaza-sin-conflicto` | C3 (⇐) | Rechaza si hay cualquier reserva del recurso | RECHAZADO | También rompe C7 (Conflicto sin conflicto) |
| `13-c5-usuario-cero` | C5 | Inserta a nombre de otro usuario (D14) | RECHAZADO | Rechazado |
| `14-c5-no-confirmar` | C5 | Devuelve `Ok` sin COMMIT (nada persistido) | RECHAZADO | Rechazado |
| `15-c5-confirmar-antes` | C5 (requires T10) | Confirma antes de insertar | RECHAZADO | Rechazado por el `requires !confirmada` de T10 al insertar |
| `16-c6-invalida-por-conflicto` | C6 (⇒) | Un conflicto se informa como horario inválido (400 en vez de 409) | RECHAZADO | Rechazado |
| `17-c6-sin-validar` | C6 (⇐), C7 | El flujo no valida: un horario inválido sale como Conflicto | RECHAZADO | Viola dos cláusulas a la vez: un horario inválido no puede salir como Conflicto sin romper C6 y C7 |
| `18-c7-conflicto-por-fallo` | C7, C9 (⇐) | Un fallo de BD al consultar se informa como Conflicto | RECHAZADO | Viola C7 y C9 a la vez (no hay forma de informar mal un fallo sin tocar C9) |
| `19-c8-rechazo-modifica` | C8 | Inserta y luego rechaza por conflicto | RECHAZADO | Rechazado |
| `20-c9-fallobd-constante` | C9 (⇒) | `FalloBd` sin fallo de BD (500 en vez de 409) | RECHAZADO | Rechazado |
| `21-c9-fallo-oculto` | C9 (⇐) | Un fallo al insertar se informa como Invalida | RECHAZADO | Rechazado |
| `22-c10-salta-regla` | C10 (⇒) | `flujo_cancelar` no comprueba la regla | RECHAZADO | Rechazado |
| `23-c10-solo-dueno` | C10 (⇐), C14 | El admin no puede cancelar reservas ajenas | RECHAZADO | También rompe C14 (403 al admin) |
| `24-c12-no-marca` | C12 | Devuelve `Ok` sin marcar la reserva | RECHAZADO | Rechazado |
| `25-c12-no-confirmar` | C12 | Cancela sin COMMIT | RECHAZADO | Rechazado |
| `26-c13-noexiste-falso` | C13 (⇒) | Un tercero recibe 404 sobre una reserva que existe | RECHAZADO | Rechazado |
| `27-c13-inexistente-403` | C13 (⇐), C14 | Un id inexistente da 403 | RECHAZADO | También rompe C14 (403 sin reserva) |
| `28-c14-admin-403` | C14 | El admin sobre una cancelada ajena recibe 403 en vez de 409 | RECHAZADO | Rechazado |
| `29-c15-orden-d18` | C15 | Estado antes que autorización: un tercero se entera de que está cancelada (D18) | RECHAZADO | Rechazado |
| `30-c16-rechazo-modifica` | C16 | Marca la reserva y luego responde 403 | RECHAZADO | Rechazado |
| `31-c17-fallobd-constante` | C17 (⇒) | `FalloBd` sin fallo de BD (500 en vez de 409) | RECHAZADO | Rechazado |
| `32-c17-fallo-oculto` | C17 (⇐) | Un fallo de BD al obtener se informa como 404 | RECHAZADO | Rechazado |

**Resumen:** 32 rechazados / 32 generados (0 inválidos, 0 sobreviven). Corrida: 13 min (`./scripts/mutate.sh`).

- Cobertura: cada sentido de cada `<==>` de C1, C2, C3, C6, C9, C10, C13 y C17; C5, C7, C8, C12, C14, C15 y C16; los auxiliares
  `horario_valido` y `esta_autorizado`; y los tres mutantes pedidos por K12 ("no confirmar" 14/25, "confirmar antes de insertar" 15,
  "`FalloBd` constante" 20/31). C4 y C11 son documentales (implicadas por C3+C9 y C10+C17) y no se mutan aparte.
- Mutantes que rompen más de una cláusula (12, 17, 18, 23, 27): la segunda cláusula es consecuencia inevitable del cambio; se
  indica en la columna Análisis.
- Limitación: `mutate.sh` registra si Verus rechaza, no qué obligación falló. La correspondencia mutante → cláusula se razona en el
  diseño de cada parche; 2 de ellos se comprobaron a mano en la etapa 6a (bitácora).
- No apareció ninguna cláusula débil: no hay propuestas de cambio a la especificación.
