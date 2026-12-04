# Mutantes

Un archivo `NN-<clausula>.patch` por cláusula `ensures` (lo genera `/pdd-mutate`).

Formato:

```
Clausula: C1
--- a/verified/src/reservas.rs
+++ b/verified/src/reservas.rs
@@ ...
-        if e.recurso == n.recurso && n.inicio < e.fin && e.inicio < n.fin {
+        if e.recurso == n.recurso && n.inicio < e.fin && e.inicio <= n.fin {
```

Cómo generarlo (incluye contexto, que `git apply` necesita):

```bash
cp verified/src/reservas.rs /tmp/mutante.rs   # editar /tmp/mutante.rs con UN error
{ echo 'Clausula: C1'; diff -u --label a/verified/src/reservas.rs --label b/verified/src/reservas.rs \
    verified/src/reservas.rs /tmp/mutante.rs; } > mutants/01-c1-limite.patch
```

Reglas: se muta solo código ejecutable (nunca `spec.rs`, `ensures` ni `requires`), un error por mutante,
y el mutante debe compilar. Ejecutar con `./scripts/mutate.sh`.
