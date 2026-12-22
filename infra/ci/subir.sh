#!/usr/bin/env bash
# Sube la rama actual solo si todo está guardado y pasan las revisiones rápidas: commits, hooks,
# estilo y tipos. Las pruebas largas las corre el CI.
set -euo pipefail
raiz="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$raiz"

if [ -n "$(git status --porcelain --untracked-files=normal)" ]; then
  echo "Hay cambios sin guardar. Guárdalos en commits antes de subir:" >&2
  git status --short >&2
  exit 1
fi

node infra/ci/commits-de-pruebas.mjs
node --test ".claude/hooks/tests/*.test.mjs"
npm run --silent lint
npm run --silent tipos
(cd api && cargo fmt --all --check)

git push -u origin HEAD
