# 001 · Resultados

2026-12-22. Verificó la conversación principal, que no escribió el código.

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 Docker y 503 | Trabajo [`extremo`](https://github.com/brayanAndy1996/bodega/actions/runs/50973334303/job/157363779851): levanta todo, 200 con el cuerpo exacto y 503 al detener la base | Cumplido |
| CA-2 App en el celular | La prueba el usuario. En navegador se vieron los tres estados con respuestas simuladas; el panel se probó contra el servidor real | Pasa a `POR-PROBAR.md` |
| CA-3 Aislamiento | `base_envoltorio.rs` (6) y `base_catalogo.rs` (2) en verde contra PostgreSQL 16 | Cumplido |
| CA-4 Lints de `dominio` | En una copia temporal, `f64`, `unsafe` y `unwrap()` hacen fallar clippy; sin romper nada, pasa | Cumplido |
| CA-5 Vectores | 611 casos en Rust y en TypeScript. Con un `esperado` cambiado fallan las dos suites | Cumplido |
| CA-6 Dinero fuera de `calculo/` | ESLint falla por `dinero/solo-en-calculo` | Cumplido |
| CA-7 Límites por rol | Un subagente `backend` real leyó una prueba, no pudo cambiarla con Edit ni con `sed -i`, y no pudo nombrar `holdout`. Además, 34 casos automáticos | Cumplido |
| CA-8 Commits, generados y secretos | El CI rechazó un commit mal titulado; un secreto de prueba hace fallar gitleaks. cambiar la API sin regenerar hace fallar `generados.sh` | Cumplido |
| CA-9 CI en verde | Seis trabajos en verde en [`d7d2fba`](https://github.com/brayanAndy1996/bodega/commit/d7d2fba). El más largo, 1 min 39 s | Cumplido |
