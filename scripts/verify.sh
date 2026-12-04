#!/usr/bin/env bash
# Auditoría de confianza + verificación con Verus del crate verified/.
# Uso: ./scripts/verify.sh [argumentos extra para verus después de --]
set -euo pipefail
cd "$(dirname "$0")/.."

SRC="verified/src"
TCB="$SRC/tcb.rs"
fallo=0

echo "== Auditoría de confianza"

# 1. Atajos de prueba prohibidos en todo verified/
if grep -rnE '\badmit\s*\(|\bassume\s*\(|exec_allows_no_decreases_clause|verifier::truncate' "$SRC"; then
  echo "ERROR: atajos de prueba prohibidos (ver CLAUDE.md, regla 2)."
  fallo=1
fi

# 2. Confianza explícita solo en tcb.rs
patron='verifier::external_body|verifier::external\b|assume_specification|external_fn_specification|\buninterp\b'
fuera=$(grep -rnE "$patron" "$SRC" --exclude=tcb.rs || true)
if [ -n "$fuera" ]; then
  echo "$fuera"
  echo "ERROR: supuestos de confianza fuera de $TCB (ver CLAUDE.md, regla 3)."
  fallo=1
fi

n_tcb=0
if [ -f "$TCB" ]; then
  n_tcb=$(grep -cE "$patron" "$TCB" || true)
fi
echo "Supuestos de confianza en tcb.rs: ${n_tcb:-0} (cada uno debe tener fila en docs/tcb.md)"

[ "$fallo" -eq 0 ] || exit 1

echo "== Verus"
inicio=$(date +%s)
cargo verus verify -p reservalab-verified -- "$@"
fin=$(date +%s)
echo "Verus OK en $((fin - inicio)) s"
