#!/usr/bin/env bash
# Regenera el contrato OpenAPI, los vectores y el cliente, y exige que no cambie nada.
set -euo pipefail
raiz="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$raiz/api"
cargo run -q -p servidor -- openapi
cargo run -q -p dominio --example vectores
cd "$raiz"
npm run -s generar

if ! git diff --quiet -- cliente vectores; then
  echo "Los archivos generados no coinciden con el código. En tu computadora corre:" >&2
  echo "  infra/ci/generados.sh" >&2
  echo "y sube los archivos que cambie (cliente/ o vectores/)." >&2
  git --no-pager diff --stat -- cliente vectores >&2
  exit 1
fi
if [ -n "$(git status --porcelain --untracked-files=all -- cliente vectores)" ]; then
  echo "Hay archivos nuevos sin registrar en cliente/ o vectores/. Corre infra/ci/generados.sh y súbelos." >&2
  git status --porcelain --untracked-files=all -- cliente vectores >&2
  exit 1
fi
echo "Generados al día."
