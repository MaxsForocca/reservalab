#!/usr/bin/env bash
# Pruebas de mutación por cláusula.
# Aplica cada mutants/*.patch sobre una copia del repositorio y corre Verus.
#   RECHAZADO   -> Verus detectó la violación (lo esperado)
#   SOBREVIVE   -> Verus aceptó el código mutado: la cláusula no restringe lo suficiente
#   INVALIDO    -> el parche no aplica o el mutante no compila (no cuenta)
# Resultado: docs/mutation-results.md. Sale con código 1 si algún mutante sobrevive.
set -uo pipefail
raiz="$(cd "$(dirname "$0")/.." && pwd)"
shopt -s nullglob
parches=("$raiz"/mutants/*.patch)
if [ ${#parches[@]} -eq 0 ]; then
  echo "No hay mutantes en mutants/. Ejecuta /pdd-mutate para generarlos."
  exit 1
fi

salida="$raiz/docs/mutation-results.md"
export CARGO_TARGET_DIR="$raiz/target/mutants"   # reutiliza dependencias compiladas
rechazados=0; sobreviven=0; invalidos=0

{
  echo "# Resultados de mutación ($(date '+%Y-%m-%d %H:%M'))"
  echo
  echo "| Mutante | Cláusula | Resultado |"
  echo "| --- | --- | --- |"
} > "$salida"

for p in "${parches[@]}"; do
  nombre="$(basename "$p")"
  clausula="$(head -n1 "$p" | sed -n 's/^Clausula:[[:space:]]*//p')"
  tmp="$(mktemp -d)"
  tar -C "$raiz" --exclude=./target --exclude=./.git -cf - . | tar -C "$tmp" -xf -

  if ! (cd "$tmp" && { git apply "$p" || git apply --unidiff-zero "$p"; } >/dev/null 2>&1); then
    resultado="INVALIDO (no aplica)"; invalidos=$((invalidos + 1))
  else
    (cd "$tmp" && cargo verus verify -p reservalab-verified >"$tmp/verus.log" 2>&1)
    codigo=$?
    if [ $codigo -eq 0 ]; then
      resultado="SOBREVIVE"; sobreviven=$((sobreviven + 1))
    elif grep -qE 'postcondition not satisfied|precondition not satisfied|assertion failed|invariant not satisfied|verification results:: [0-9]+ verified, [1-9]' "$tmp/verus.log"; then
      resultado="RECHAZADO"; rechazados=$((rechazados + 1))
    else
      resultado="INVALIDO (no compila)"; invalidos=$((invalidos + 1))
      cp "$tmp/verus.log" "$raiz/target/mutante-${nombre%.patch}.log" 2>/dev/null || true
    fi
  fi
  echo "| $nombre | ${clausula:-?} | $resultado |" >> "$salida"
  echo "$nombre -> $resultado"
  rm -rf "$tmp"
done

total=$((rechazados + sobreviven))
{
  echo
  echo "**Rechazados: $rechazados / $total válidos** (inválidos: $invalidos)"
} >> "$salida"
echo "Rechazados: $rechazados / $total válidos (inválidos: $invalidos). Detalle en docs/mutation-results.md"
if [ "$total" -eq 0 ]; then
  echo "ERROR: ningún mutante válido; revisa los parches."
  exit 1
fi
[ "$sobreviven" -eq 0 ]
