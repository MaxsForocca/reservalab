# ReservaLab — Proyecto demostrativo de Proof-Driven Development (PDD)

Este repositorio demuestra el ciclo completo de **Proof-Driven Development** (Microsoft Research, 2026)
usando Claude Code como agente y **Verus** como verificador formal. La aplicación es deliberadamente
pequeña: lo que se evalúa es el **proceso**, no la cantidad de funcionalidades.

Fuente principal: https://www.microsoft.com/en-us/research/blog/formally-verifying-agent-written-full-stack-web-apps-with-pdd-kit/

## Idea central (no la pierdas de vista)

- El equipo humano revisa **intención**, **especificación** y **frontera de confianza (TCB)**. No revisa tu código línea por línea.
- **Verus decide** si el código es aceptable. Tus pruebas y tu opinión no reemplazan a la prueba formal.
- Todo requisito termina con una de tres etiquetas: **Verificado formalmente**, **Comprobado empíricamente** o **Supuesto confiable**.

## Requisito de partida (dos frases)

> Una reserva se acepta solo si su horario es válido y no se cruza con otra reserva del mismo recurso.
> Una reserva solo la puede cancelar quien la hizo o un administrador.

Las decisiones que precisan este requisito están en `docs/intent.md`.

## Versiones fijadas (no cambiar sin aprobación)

| Herramienta | Versión |
| --- | --- |
| Verus | `0.2026.11.29.f823b28` (binario en `~/verus/verus-x86-linux`, incluye `verus` y `cargo-verus`) |
| Toolchain de Rust para Verus | `1.100.0-x86_64-unknown-linux-gnu` (fijado en `rust-toolchain.toml`) |
| `vstd` (crates.io) | `=0.0.0-2026-11-29-0413` |
| SO de desarrollo | Linux (Manjaro) |

Si una construcción no se puede expresar en esta versión de Verus: **detente y repórtalo**. No cambies de versión
ni debilites el contrato para avanzar.

## Estructura

```
.claude/commands/   /pdd-setup, /pdd-plan, /pdd-prove, /pdd-mutate, /pdd-ship
.claude/agents/     spec-reviewer (desviación), overpromise-reviewer (promesas indemostrables)
docs/               intent.md, tcb.md, spec.md, review.md, tasks.md, mutation.md, receipt.md, bitacora.md
docs/spec-borrador.md   borrador inicial de la especificación (punto de partida, NO aprobado)
verified/           crate `reservalab-verified`: reglas de negocio + especificación + pruebas Verus
  src/spec.rs       SOLO funciones `spec` (qué debe cumplirse). Cambiarlo requiere aprobación.
  src/tcb.rs        ÚNICO lugar permitido para `#[verifier::external_body]` y contratos asumidos
server/             (a crear en /pdd-prove) API Axum + rusqlite + SQLite, seed de datos de demostración
web/                (a crear en /pdd-prove) interfaz HTML + JS mínima
mutants/            parches de mutación (uno por cláusula)
scripts/            verify.sh (auditoría + Verus), mutate.sh (pruebas de mutación)
.github/workflows/  verify.yml (CI: Verus + cargo test)
```

## Comandos

```bash
./scripts/verify.sh                 # auditoría de confianza + Verus sobre verified/
cargo test --workspace              # pruebas empíricas (compila con cargo normal; los specs se borran)
./scripts/mutate.sh                 # aplica cada mutants/*.patch y comprueba que Verus lo rechace
cargo run -p reservalab-server --bin seed    # (cuando exista) base de datos de demostración
cargo run -p reservalab-server               # (cuando exista) servidor en http://localhost:3000
```

## Ciclo PDD y puertas de aprobación

| # | Etapa | Comando | Artefacto | Puerta humana |
| --- | --- | --- | --- | --- |
| 0 | Preparar entorno | `/pdd-setup` | `docs/bitacora.md` | — |
| 1 | Revisión de intención | `/pdd-plan` | `docs/intent.md` | **Puerta A**: decisiones aprobadas |
| 2 | Frontera de confianza | `/pdd-plan` | `docs/tcb.md` | **Puerta B** |
| 3 | Especificación | `/pdd-plan` | `verified/src/spec.rs`, `docs/spec.md` | **Puerta B** |
| 4 | Revisores | `/pdd-plan` | `docs/review.md` | **Puerta B** |
| 5 | Plan de construcción | `/pdd-plan` | `docs/tasks.md` | — |
| 6 | Implementación + prueba | `/pdd-prove`, `/pdd-mutate` | `verified/`, `server/`, `docs/mutation.md` | Verus |
| 7 | PR con recibo | `/pdd-prove` | `docs/receipt.md` | Revisión del PR |
| 8 | CI | `/pdd-ship` | `.github/workflows/verify.yml` | CI en verde |

**Nunca marques algo como `Aprobada` por tu cuenta.** Solo cambia un estado a `Aprobada` cuando el usuario lo diga
explícitamente en el chat, y anota quién y cuándo en `docs/bitacora.md`.

## Reglas de oro (obligatorias)

1. **Nunca debilites una especificación para que la prueba pase.** Prohibido: quitar o relajar cláusulas `ensures`,
   fortalecer `requires` para excluir casos difíciles, cambiar `<==>` por `==>`, o editar `spec.rs` sin aprobación.
   Si crees que la especificación está mal, explícalo al usuario y espera.
2. **Atajos prohibidos en `verified/`:** `admit()`, `assume(...)`, `#[verifier::exec_allows_no_decreases_clause]`,
   `#[verifier::truncate]` sobre valores de la especificación. `scripts/verify.sh` los detecta y falla.
3. **Confianza solo en `verified/src/tcb.rs`:** `#[verifier::external_body]`, `#[verifier::external]`,
   `assume_specification`, `external_fn_specification` y `uninterp` solo pueden aparecer ahí, y cada uno debe tener su fila
   en `docs/tcb.md` y al menos una prueba empírica.
4. **Errores de prueba vuelven a ti; conflictos de especificación vuelven al usuario.** Si tras 8 intentos la misma
   obligación sigue fallando, detente y reporta qué intentaste.
5. **Registra todo en `docs/bitacora.md`:** cada iteración de Verus (resultado, tiempo, error principal), cada
   decisión aprobada y cada bug que Verus encontró y las pruebas no. Esos datos alimentan la sección
   de Resultados del informe técnico; sin bitácora no hay resultados.
6. **Un commit por etapa** con el formato `pdd(etapa N): <qué se hizo>` para que el historial muestre el ciclo.
   No hagas push ni abras PR salvo dentro de `/pdd-prove` o `/pdd-ship`, o si el usuario lo pide.
7. **Separación de pruebas:** las pruebas unitarias nunca se escriben mirando la implementación para que "pasen";
   se derivan de `docs/intent.md`.

## Guía rápida de Verus para este proyecto

- Todo el código verificado va dentro de `verus! { ... }` con `use vstd::prelude::*;`.
- Modos: `spec fn` (propiedades, no se compila), `proof fn` (lemas, código ghost), `fn` (ejecutable, con
  `requires` / `ensures`). Usa `open spec fn` para que la definición sea visible en otros módulos.
- Bucles: siempre `invariant` + `decreases`. La mayoría de fallos de bucle se arreglan con un invariante faltante.
- Para `Vec` en especificaciones usa la vista `xs@` (un `Seq`).
- Equivalencias en ambos sentidos: `ok <==> (condición)`.
- Intervalos de tiempo: `u64` en minutos desde epoch, semiabiertos `[inicio, fin)` (ver decisión D1).
- El crate verificado compila con `cargo` normal porque `vstd` de crates.io borra el código ghost; esto ya se probó.
- Documentación: https://verus-lang.github.io/verus/guide/

## Arquitectura objetivo

| Componente | Tecnología | Estado de verificación |
| --- | --- | --- |
| `verified/` reglas de reserva y cancelación | Rust + Verus | Verificado formalmente |
| `verified/src/tcb.rs` envoltorios confiables | Rust + `external_body` | Supuesto confiable + pruebas |
| `server/` API REST (`/login`, `/reservas`, `/recursos`) | Axum + rusqlite (síncrono, vía `spawn_blocking`) + SQLite | Comprobado con pruebas |
| `server/src/bin/seed.rs` datos de demostración | Rust | — |
| `web/` interfaz | HTML + JavaScript | Demostración manual (video) |

Patrón preferido (como `login_flow` en Pet Store): una función verificada que orquesta el flujo
(`flujo_reservar`, `flujo_cancelar`) y llama a operaciones confiables de `tcb.rs` (consultar reservas, insertar,
reloj) cuyos contratos se asumen. El handler HTTP solo desempaqueta la petición y llama al flujo.

## Idioma y estilo

- Documentación, mensajes de commit y comentarios: **español**.
- Identificadores: español sin tildes (`puede_reservar`, `Reserva`, `recurso`).
- Mantén `docs/*.md` breves y en tablas; se copian al informe técnico.
