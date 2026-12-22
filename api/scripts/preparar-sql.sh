#!/usr/bin/env bash
# Guarda en api/.sqlx/ los datos que sqlx necesita para compilar sin base.
#
#   scripts/preparar-sql.sh           actualiza .sqlx
#   scripts/preparar-sql.sh --check   falla si .sqlx no está al día
#
# Necesita: cargo install sqlx-cli --version 0.9.1 --no-default-features \
#   --features postgres,rustls --locked
set -euo pipefail

if [ "$#" -gt 1 ] || { [ "$#" -eq 1 ] && [ "$1" != --check ]; }; then
  echo "Uso: scripts/preparar-sql.sh [--check]" >&2
  exit 2
fi

cd "$(dirname "$0")/.."

# Los argumentos del script (--check o nada) llegan a `cargo sqlx prepare`.
exec scripts/con-postgres.sh bash -c '
  set -e
  export SQLX_OFFLINE=false
  cargo sqlx migrate run --source crates/datos/migrations
  cargo sqlx prepare --workspace "$@"
' preparar-sql "$@"
