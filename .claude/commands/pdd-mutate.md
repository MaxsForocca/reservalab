---
description: Pruebas de mutación por cláusula — un error plantado por cláusula ensures; Verus debe rechazar cada mutante
---

Evalúa la fuerza de la especificación de ReservaLab (antídoto contra la "vibe verification").

1. Lista todas las cláusulas `ensures` de `verified/src/` (y cada sentido de un `<==>` por separado).
2. Por cada una, crea `mutants/NN-<clausula>.patch`: un diff unificado (rutas `a/...` `b/...` relativas a la raíz)
   que cambie **solo código ejecutable** de forma que viole **solo esa cláusula**. La primera línea del archivo
   debe ser `Clausula: <ID de docs/spec.md>`. Ejemplos de cambios: `<` por `<=` en el intervalo, ignorar el
   recurso, devolver `true` cuando el usuario no es dueño, saltarse el último elemento del bucle.
   - Prohibido mutar `spec.rs`, `ensures` o `requires`: se muta la implementación, no el contrato.
   - El mutante debe compilar; si no, no cuenta.
   - Genera cada parche con `diff -u` como indica `mutants/README.md` (necesita líneas de contexto).
3. Ejecuta `./scripts/mutate.sh`. Genera `docs/mutation-results.md`.
4. Para cada mutante que **sobrevive**, decide:
   - ¿Es equivalente (no cambia el comportamiento)? → reemplázalo por uno que sí viole la cláusula.
   - ¿La cláusula es débil? → **no la cambies**; repórtalo al usuario con una propuesta de cláusula más fuerte.
5. Completa `docs/mutation.md` con tabla y resumen (`X rechazados / Y generados`), agrega fila `mutacion` a la
   bitácora y haz commit `pdd(etapa 6): pruebas de mutación`.

Meta: 100 % de mutantes rechazados.
