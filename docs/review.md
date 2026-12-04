# Revisión de la especificación

> Etapa 4 (y verificación final de la etapa 6). La completan los subagentes `spec-reviewer` y
> `overpromise-reviewer`. Cada hallazgo indica su resolución.
> Ronda 1 (2026-12-04): ambos dieron el veredicto `REQUIERE CAMBIOS`. Las resoluciones ya están aplicadas en `spec.rs`, `spec.md` y `tcb.md`.

## Revisión de desviación (spec-reviewer)

| Hallazgo | Decisión / cláusula | Severidad | Resolución |
| --- | --- | --- | --- |
| Nada limita cuándo sale `FalloBd`: un flujo que siempre devuelve `FalloBd` cumplía el contrato; el "si" de D4/D5 quedaba vacío | D4, D5, D15 | alta | **Usuario:** exige `<==>`. Marca ghost `bd.fallo()`; C3/C10 son `<==>` bajo `!fallo`; C9/C17 `FalloBd <==> fallo` |
| Tipo de error sin definir; variantes cruzadas entre flujos | C5–C13 | media | Corregido: enums separados `ErrorReserva` y `ErrorCancelar` en `spec.rs` |
| D16: un recurso inexistente daría `FalloBd` (500), no 404 | D16, T9 | media | Corregido: T9 exige `Bd::recurso_existe` en la misma transacción, antes del flujo |
| Cláusula huérfana de 404 por id inexistente; prioridad 403/409 sin decidir | C11, C13 | baja | **Usuario:** nuevas D17 (404) y D18 (403 prevalece); C13–C15 |
| C5 `<==>` obliga a validar antes de la BD; no estaba escrito | C6 (antes C5) | baja | Corregido: anotado en la cláusula |
| Unicidad de ids solo en T7 | C12, T7 | baja | Corregido: `ids_unicos` en `spec.rs`, asumido en T7 con prueba empírica |

## Revisión de promesas indemostrables (overpromise-reviewer)

| Hallazgo | Cláusula | Severidad | Resolución |
| --- | --- | --- | --- |
| H1/H2: `Err(FalloBd)` sin condiciones satisface ambos flujos | C3–C15 | alta | Igual que arriba (marca ghost `fallo`, aprobada por el usuario como `<==>`) |
| H3: `tcb.md` decía "si y solo si" sin excepción | Texto TCB | alta | Corregido: "mientras la BD no falle" |
| H4: enum de error compartido | C5–C15 | media | Corregido: enums separados |
| H5: `ahora` es un parámetro libre; D9 no es "hora real" | C3, C6, T6 | media | Corregido: T6 incluye "el handler pasa `reloj_ahora()`" + prueba de endpoint; D9 se declara verificado respecto de `ahora` |
| H6: el commit no estaba modelado | C5, C12 | media | Corregido: T10 `Bd::confirmar()` dentro del flujo; su `Err` ⇒ `fallo` |
| H7: consultas sin `vista' == vista` | T1, T7 | baja | Corregido: añadido a T1 y T7 |
| H8: D16 frente a `FalloBd` | T9 | baja | Corregido (T9) |
| H9: el orden de las filas en SQLite; unicidad como invariante | T0 | baja | Corregido: la evidencia usa `ORDER BY id`; unicidad en T7 |
| H10: `uninterp` no estaba auditado | `verify.sh` | baja | Corregido: `verify.sh` lo cuenta como supuesto de confianza (solo en `tcb.rs`); CLAUDE.md regla 3 |
| Sin hallazgos en C1, C2 ni en las definiciones `spec` | — | — | — |

## Ronda 2 (2026-12-04): ambos revisores confirman que la ronda 1 quedó cerrada; los dos dicen `REQUIERE CAMBIOS`

| Hallazgo | Revisor | Cláusula | Severidad | Resolución |
| --- | --- | --- | --- | --- |
| Ninguna cláusula obliga a confirmar: un flujo con `Ok` sin `COMMIT` cumplía el contrato y no guardaba nada; tampoco se impedía confirmar antes de escribir | ambos | C5, C12, T10 | alta | Corregido: ghost `persistida()`/`confirmada()`; C5/C12 exigen `c1 && p1 == v1`; TG: toda operación `requires !confirmada` |
| T10 no conservaba la vista | spec | T10 | media | Corregido: `vista' == vista` |
| Un flujo podía provocar un `Err` determinista (id fuera de `i64`, doble commit) y responder siempre 500 | overpromise | C9, C17 | alta | Corregido: T1/T7 devuelven `Ok` vacío fuera de rango; doble commit imposible (`requires !confirmada`); nuevo supuesto T11 con prueba del camino feliz; `tcb.md` dice "respecto del modelo" |
| `requires !fallo` no lo comprueba nadie; `recurso_existe` sin contrato | overpromise | requires, T9 | media | Corregido: T9 fija el orden del handler y el contrato de `recurso_existe`; `abrir` devuelve `Result` (T0) |
| `ids_unicos` asumido por una consulta; T2 sin id fresco | ambos | T7, T2 | baja | Corregido: invariante en T0 + `requires` de los flujos; T2 `!existe_id(vista, id)` |
| "inserta" en `tcb.md` prometía persistencia | overpromise | tcb.md | media | Corregido tras el modelo de commit |
| C4 y C11 redundantes | ambos | C4, C11 | baja | Marcadas como documentales; no se mutan aparte |
| Prioridad 404/400 sin decidir; C6 "antes de la BD" impreciso | ambos | T9, C6 | baja | **Al usuario:** D19 (404 prevalece). C6 precisado |
| T5 `i64::MAX` → 400 huérfano | spec | T5 | baja | **Al usuario:** D20 |
| D17/D18 en `Propuesta`; tabla partida; vínculos viejos; diagrama con el reloj en el flujo | ambos | intent.md | media/baja | Tabla, vínculos y diagrama corregidos; D17–D20 se aprueban en la Puerta B |

## Verificación final (plan ↔ spec ↔ resultados)

| Brecha | Va a | Resolución |
| --- | --- | --- |
| `spec-reviewer` (modo final): `ensures` de C1–C17 y `requires` de los flujos coinciden con spec.md; sin reglas de negocio en `server/`; orden T9 correcto | — | Sin desviación. Veredicto: **APROBABLE** |
| Falta prueba HTTP de "commit fallido → 500" (T10) | Código | Corregido: `t10_commit_fallido_500_sin_fila` (server/tests/api.rs) |
| D7 (seed) sin evidencia automática | Código | Corregido: `d7_seed_crea_los_datos_de_demostracion` (server/tests/seed.rs) |
| T11: `insertar` da `Err` determinista si el `usuario` del token > `i64::MAX`; el handler no lo validaba | Código | Corregido: `autenticar` rechaza ese token con 401; prueba `t11_token_con_usuario_fuera_de_i64_401` |
| T0 dice "`ids_unicos(vista)` se conserva en toda operación", pero ningún contrato de `tcb.rs` lo asume (los flujos solo usan `old(bd)`). El contrato es más débil que el texto, no más fuerte | **Usuario** | Resuelto: aclaración aprobada por el usuario en el chat; T0 en tcb.md marca la conservación como nota, no supuesto |
