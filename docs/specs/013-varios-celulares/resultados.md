# 013 · Resultados

En curso (V1). Las filas «por completar» se llenan al terminar.

## Escenarios reservados

Por completar.

## Verificación

2026-12-24, sobre `1aea79c`. Verifica un tester que no escribió el código.

| Corrida | Comando | Salida |
| --- | --- | --- |
| Rust, entera | en `api/`: `scripts/con-postgres.sh cargo test --workspace --no-fail-fast`, por el orquestador | por completar |
| App | en `app/`: `npx jest --maxWorkers=2`, por el orquestador en `577f3c3` | 7468 pasan, 0 fallan |
| Mutantes de Rust | `infra/ci/mutantes.sh`, en GitHub | por completar |
| Todo con Docker | nivel 2, en GitHub | por completar |
