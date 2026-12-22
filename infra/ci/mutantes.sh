#!/usr/bin/env bash
# Corre cargo-mutants solo sobre las líneas de crates/*/src cambiadas desde el commit
# escrito en infra/ci/base-mutantes, y exige que muera al menos el 80 % de los mutantes.
#
#   infra/ci/mutantes.sh
#
# Muertos = (caught + timeout) / (caught + timeout + missed). Los códigos 2 (hay mutantes
# sin matar) y 3 (hay timeouts) de cargo-mutants no son falla: el porcentaje decide.
# Cualquier otro código de cargo-mutants sí es falla.
#
# Las pruebas de infra/ci/pruebas-lentas.txt se saltan, salvo que el cambio toque un archivo
# acceso.rs, intentos.rs, pines.rs, filas.rs, conexion.rs o main.rs de crates/*/src.
# Si una de la lista ya no existe en api/crates, el script falla.
set -euo pipefail

minimo=80
raiz="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$raiz"

base="$(tr -d '[:space:]' < infra/ci/base-mutantes)"
if [ -z "$base" ]; then
  echo "infra/ci/base-mutantes está vacío." >&2
  exit 1
fi

# La lista se revisa siempre, se salte o no: una lista vieja no pasa callada.
lentas=()
viejas=()
while read -r prueba || [ -n "$prueba" ]; do
  case "$prueba" in '' | '#'*) continue ;; esac
  lentas+=("$prueba")
  grep -rqE --include='*.rs' "^[[:space:]]*(pub )?(async )?fn ${prueba}[[:space:]]*\(" api/crates ||
    viejas+=("$prueba")
done < infra/ci/pruebas-lentas.txt
if [ "${#viejas[@]}" -gt 0 ]; then
  echo "infra/ci/pruebas-lentas.txt nombra pruebas que ya no existen en api/crates:" >&2
  printf '  %s\n' "${viejas[@]}" >&2
  exit 1
fi

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# cargo-mutants copia api/ a una carpeta dentro de TMPDIR. Las pruebas de dominio leen
# ../../../vectores, ../../../docs y ../../../cliente desde esa copia (el servidor lee
# ../cliente/openapi.json): los enlaces hacen que existan ahí.
enlaces="$tmp/enlaces"
mkdir "$enlaces"
ln -s "$raiz/vectores" "$enlaces/vectores"
ln -s "$raiz/docs" "$enlaces/docs"
ln -s "$raiz/cliente" "$enlaces/cliente"

cambios="$tmp/cambios.diff"
git diff --relative=api "$base" -- ':(glob)api/crates/*/src/**/*.rs' > "$cambios"
if [ ! -s "$cambios" ]; then
  echo "Sin cambios en crates/*/src desde $base: no hay mutantes que probar."
  exit 0
fi

# --no-renames: un archivo renombrado cuenta también con su nombre anterior.
sensibles="$(git diff --no-renames --name-only "$base" -- ':(glob)api/crates/*/src/**/*.rs' |
  grep -E '/(acceso|intentos|pines|filas|conexion|main)\.rs$' || true)"
saltar=()
if [ -n "$sensibles" ]; then
  echo "Pruebas lentas saltadas: 0 de ${#lentas[@]}, porque el cambio toca:"
  sed 's/^/  /' <<< "$sensibles"
else
  # --exact: se salta esa prueba y no otra cuyo nombre la contenga.
  saltar=(-- -- --exact)
  for prueba in "${lentas[@]}"; do
    saltar+=(--skip "$prueba")
  done
  echo "Pruebas lentas saltadas: ${#lentas[@]} de ${#lentas[@]} (infra/ci/pruebas-lentas.txt), porque el cambio no toca acceso, intentos, pines, filas, conexion ni main."
fi

cd "$raiz/api"
salida="$tmp/salida"
mkdir "$salida"

codigo=0
TMPDIR="$enlaces" scripts/con-postgres.sh cargo mutants --in-diff "$cambios" -o "$salida" "${saltar[@]}" || codigo=$?

case "$codigo" in
  0 | 2 | 3) ;;
  *)
    echo "cargo mutants terminó con código $codigo: falla." >&2
    exit "$codigo"
    ;;
esac

resultados="$salida/mutants.out/outcomes.json"
# Con código 0 y sin outcomes.json, cargo-mutants no encontró mutantes que probar
# (no llega a escribirlo). Con código 2 o 3 el archivo tiene que existir.
if [ ! -f "$resultados" ]; then
  if [ "$codigo" -eq 0 ]; then
    echo "Sin mutantes que probar en el cambio: bien."
    exit 0
  fi
  echo "cargo mutants terminó con código $codigo y no dejó $resultados." >&2
  exit 1
fi

cazados="$(jq -r '.caught' "$resultados")"
expirados="$(jq -r '.timeout' "$resultados")"
perdidos="$(jq -r '.missed' "$resultados")"
probados=$((cazados + expirados + perdidos))

if [ "$probados" -eq 0 ]; then
  echo "Sin mutantes probados: bien."
  exit 0
fi

muertos=$((cazados + expirados))
porcentaje=$((muertos * 100 / probados))
echo "Mutantes muertos: $porcentaje % ($muertos de $probados; sobrevivieron $perdidos). Mínimo $minimo %."

# Comparación entera: 80 % exacto pasa; 79,99 % no pasa.
if [ $((muertos * 100)) -lt $((minimo * probados)) ]; then
  echo "Faltan pruebas: menos de $minimo % de los mutantes murieron." >&2
  exit 1
fi
