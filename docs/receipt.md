# Recibo de requisitos

> Etapa 7. Va en la descripción del PR y en la sección 5.1 del informe.
> Etiquetas: **Verificado formalmente** · **Comprobado empíricamente** · **Supuesto confiable**.

| Requisito | Decisión | Cláusula o prueba | Evidencia |
| --- | --- | --- | --- |
| La regla de no solapamiento usa intervalos semiabiertos (10:00 no choca con 10:00) | D1 | C1, C3, C7; mutantes 01, 11 | **Verificado formalmente** |
| Duración > 0 y ≤ 240 min | D2, D6 | C1, C6; mutantes 05, 06, 16, 17 | **Verificado formalmente** |
| Solo choca dentro del mismo recurso | D3 | C1, C3; mutante 02 | **Verificado formalmente** |
| Se acepta **si y solo si** es válida y sin conflicto | D4 | C1, C3 (`<==>`), C8; mutantes 04, 11, 12, 19 | **Verificado formalmente** |
| Solo el dueño o un admin cancelan | D5 | C2, C10, C14; mutantes 09, 10, 22, 23, 28 | **Verificado formalmente** |
| No se reserva en el pasado | D9 | C1, C6 respecto de `ahora`; mutante 07 · el reloj real: T6 (`t6_*`) | **Verificado formalmente** + **Supuesto confiable** (T6) |
| El admin no tiene excepción al solapamiento | D10 | C1 sin parámetro de rol; `reglas_horario_invalido_400_y_solapamiento_409` | **Verificado formalmente** |
| Cancelar marca (no borra) y persiste | D11 | C5, C12; mutantes 14, 24, 25 · T2, T8, T10 | **Verificado formalmente** (sobre el modelo) |
| Una cancelada no bloquea | D12 | C1; mutante 03 | **Verificado formalmente** |
| No se cancela dos veces (409) | D13 | C2, C15; mutantes 08, 31 | **Verificado formalmente** |
| El dueño sale del token, no del JSON | D14 | C5, mutante 13 · T4, T5: `d14_el_usuario_del_cuerpo_se_ignora` | **Verificado formalmente** (flujo) + **Supuesto confiable** (T4, T5) |
| Cancelar no depende del reloj | D15 | C2 sin `ahora` | **Verificado formalmente** |
| Recurso inexistente → 404, antes que el horario | D16, D19 | T9: `t9_recurso_inexistente_404_incluso_con_horario_invalido` | **Comprobado empíricamente** |
| Id inexistente → 404 sin cambios | D17 | C13, C16; mutantes 26, 27, 30 · T0, T7 | **Verificado formalmente** |
| Un tercero recibe 403 aunque esté cancelada | D18 | C14, C15; mutante 29 | **Verificado formalmente** |
| Valores > `i64::MAX` → 400 | D20 | T5: `d20_valores_mayores_que_i64_max_dan_400_sin_filas` | **Comprobado empíricamente** |
| Un fallo de BD → 500 y nada guardado | C9, C17 | Mutantes 18, 20, 21, 32 · T3, T10, T11: `t3_un_fallo_forzado_no_deja_filas`, `t10_commit_fallido_500_sin_fila` | **Verificado formalmente** (modelo) + **Comprobado empíricamente** |
| Dos peticiones concurrentes que se solapan: solo una entra | T3 | `t3_dos_reservas_concurrentes_*`, `t3_dos_peticiones_concurrentes_*` | **Supuesto confiable** + **Comprobado empíricamente** |
| Autenticación bcrypt + JWT | T4 | `t4_*` (3 pruebas) | **Supuesto confiable** + **Comprobado empíricamente** |
| Datos de demostración | D7 | `d7_seed_crea_los_datos_de_demostracion` | **Comprobado empíricamente** |
| Sin registro de usuarios | D8 | No existe ruta de registro | Fuera de alcance |
| Interfaz web | K11 | Demostración manual (video) | Sin garantía formal |

## Métricas (para la sección 5.2 del informe)

| Métrica | Valor |
| --- | --- |
| Líneas de código ejecutable verificado | ≈ 70 (cuerpos de `reglas.rs` y `flujos.rs`, sin bloques `proof`, invariantes ni contratos) |
| Líneas de especificación y prueba | ≈ 237 (`spec.rs` 79 + contratos, invariantes, lemas y aserciones de `reglas.rs`/`flujos.rs`); `tcb.rs`: 210 (13 supuestos) |
| Cláusulas `ensures` | 19 en código verificado: C1–C17 (C4 y C11 documentales) + 2 auxiliares; además, contratos asumidos de 8 operaciones en `tcb.rs` |
| Piezas en el TCB | 13 supuestos en `tcb.rs` (filas T0–T2, T6–T11, TG) + T3–T5 en `server/` |
| Tiempo de verificación de Verus (s) | 23 |
| Mutantes rechazados / generados | 32 / 32 |
| Iteraciones del agente hasta verificar | 4 corridas de Verus en el núcleo (3 fallos de sintaxis/auditoría, 0 de prueba) + 1 tras K2 |
| Errores encontrados por Verus que las pruebas no detectaron | 0 en código (los 2 bugs de contrato se encontraron en la revisión de especificación, etapa 4) |
| Pruebas de ejemplo eliminadas por redundantes | 0 (se evalúa en `/pdd-ship`) |

Pruebas empíricas: 52 (`cargo test --workspace`): 22 reglas, 14 TCB, 15 endpoints, 1 seed. Líneas sin blancos ni comentarios (`grep -cv`; `tokei` no instalado).

## Poda de pruebas redundantes (etapa 8) — Decisión: conservar (MaxsForocca, 2026-12-04)

| Pruebas | Implicadas por | Por qué serían redundantes | Qué se perdería |
| --- | --- | --- | --- |
| `verified/tests/reglas.rs` (22: D1, D2, D3, D6, D9, D10, D12) sobre `puede_reservar` | `ok <==> aceptable(*n, xs@, ahora)` (demostrada) | Para toda entrada, el resultado es exactamente el de la spec; un ejemplo no puede fallar sin que Verus falle antes | Un chequeo ejecutable de que `spec.rs` dice lo que dice `intent.md` (validación de la spec, no del código) |
| `verified/tests/reglas.rs` (D5, D13, D15, D18) sobre `puede_cancelar` | `ok <==> cancelable(*rol, usuario, *r)` (demostrada) | Ídem | Ídem |

No se tocan: `verified/tests/tcb.rs` (evidencia de supuestos del TCB) ni `server/tests/*` (capa HTTP, no verificada).
Recomendación del agente: **conservarlas**; son baratas (0,00 s) y documentan la intención con ejemplos.
