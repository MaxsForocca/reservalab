---
description: Etapa 8 de PDD — verificación en CI (GitHub Actions) y poda de pruebas redundantes
---

Lleva la verificación a integración continua para que todo cambio futuro mantenga la prueba.

1. Revisa `.github/workflows/verify.yml`: las versiones (`VERUS_VERSION`, `RUST_TOOLCHAIN`) deben coincidir con
   `CLAUDE.md`. El workflow debe ejecutar `./scripts/verify.sh`, `cargo test --workspace` y fallar si alguno falla.
2. Ejecuta localmente los mismos pasos y confirma que pasan.
3. **Poda de pruebas redundantes (opcional, con aprobación):** identifica pruebas de ejemplo de la lógica
   verificada que quedan completamente implicadas por cláusulas demostradas. Lista cuáles y por qué en
   `docs/receipt.md`, pide aprobación al usuario y solo entonces elimínalas. Nunca elimines pruebas del TCB.
4. Agrega a `README.md` la insignia del workflow y una línea sobre qué verifica la CI.
5. Si hay remoto configurado: push de la rama y confirma con `gh run list` / `gh run watch` que la CI queda en verde.
   Registra el resultado como fila `ci` en la bitácora.
6. **Demostración del candado:** en una rama aparte `demo/romper-prueba`, introduce un error que viole una cláusula,
   haz push y comprueba que la CI falla (sirve para el video). No la fusiones.
7. Commit `pdd(etapa 8): verificación en CI`.
