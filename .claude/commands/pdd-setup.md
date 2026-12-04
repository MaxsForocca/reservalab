---
description: Etapa 0 — comprueba el entorno (Rust, Verus, cargo-verus, vstd) y prueba el borrador de especificación
---

Prepara y comprueba el entorno de trabajo de ReservaLab. Lee primero `CLAUDE.md`.

1. **Versiones.** Ejecuta `verus --version`, `cargo verus --help` y `rustup toolchain list`.
   Confirma que coinciden con la tabla "Versiones fijadas" de `CLAUDE.md`. Si `verus` o `cargo-verus`
   no están en el PATH, indica al usuario que agregue `export PATH="$HOME/verus/verus-x86-linux:$PATH"`
   a su `~/.bashrc` / `~/.zshrc` y detente.

2. **Crate de humo.** Ejecuta `./scripts/verify.sh` y `cargo test --workspace`.
   - Si `cargo verus verify` no reconoce el crate, compara `verified/Cargo.toml` con el que genera
     `cargo verus new --lib humo` en un directorio temporal (`/tmp/humo`) y ajusta
     `[package.metadata.verus]` y la dependencia `vstd`. No cambies la versión de Verus.
   - Si nada funciona, prueba el respaldo `verus verified/src/lib.rs --crate-type=lib` y documenta cuál
     método quedó en `scripts/verify.sh`.

3. **Experimento con el borrador.** Copia el bloque de código de `docs/spec-borrador.md` a
   `/tmp/borrador/src/lib.rs` (crate temporal con la misma configuración que `verified/`) y corre Verus.
   No lo copies a `verified/` todavía: eso ocurre después de la Puerta B. Reporta qué cláusulas verificaron
   y qué errores aparecieron.

4. **Bitácora.** Agrega filas de tipo `entorno` a `docs/bitacora.md` con: versiones confirmadas, método de
   verificación que funciona, tiempo de Verus del crate de humo y resultado del experimento con el borrador.

5. **Commit:** `pdd(etapa 0): entorno verificado`.

Termina con un resumen breve: qué funciona, qué falló y qué debe decidir el usuario, si es que hay algo.
