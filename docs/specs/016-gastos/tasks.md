# 016 · Tareas

Empieza cuando la 015 esté cerrada; P1 puede ir ya. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(016): …`. Pruebas de la app con `--maxWorkers=2`, y un proceso pesado a la vez.

**No hay esqueleto todavía**: lo hace el arquitecto en K0, contra lo programado hasta la 015. Mientras tanto valen `contrato/openapi.json` y las firmas de `plan.md`.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F1 | pendiente |
| K0 | arquitecto | Opus · medium | 015 cerrada | — | — | ∥ P1 | pendiente |
| K1 | orquestador | — | K0 | — | — | ∥ P1 | pendiente |
| B1 | backend | Sonnet · high | K1 | — | — | ∥ F1 | pendiente |
| F1 | frontend | Sonnet · high | K1, P1 | — | — | ∥ B1, T1 | pendiente |
| T1 | tester | Sonnet · high | B1 | después | — | ∥ F1, T2 | pendiente |
| T2 | tester | Sonnet · high | F1 | después | — | ∥ T1 | pendiente |
| V1 | tester | Sonnet · high | T1, T2 | — | — | no | pendiente |
| D1 | devops | Haiku · medium | V1 | — | — | no | pendiente |

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `valores.md` (cifras y textos), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 12c, 16b-abajo, 25 y 26-venta-pregunta
Escribe en: `docs/diseno/`
Hacer: 11 estados: 2 de «Resumen» (con gastos y sin ellos), 5 de «Gastos y compras», 3 de «Anotar gasto» y la pregunta. Los de 360×640 llevan ese nombre. Si algo no cabe, avisar antes de cambiar un texto.
Hecho cuando: están la fuente, la imagen y su fila en el README, y «gastos» sale de «Pantallas que faltan».

### K0 · El esqueleto
Contexto: `plan.md` («Contratos»), `contrato/openapi.json`, `api/crates/{contratos,datos,dominio,servidor}/src/` de ese momento
Escribe en: `docs/specs/016-gastos/contrato/`, desde un clon temporal
Hacer: `esqueleto.patch` contra HEAD: tipos, migración con el número que siga libre, firmas con `todo!()`, las cuatro rutas y sus anotaciones. Si lo programado difiere de lo que esta spec supone, corregirla antes.
Hecho cuando: calza con `git apply --3way`, clippy de `servidor` está limpio, y el OpenAPI que sale contiene todo lo de `contrato/openapi.json`.

### K1 · Aplicar el contrato
Contexto: `contrato/`
Escribe en: lo que hacen estos comandos
Hacer: `git apply --3way docs/specs/016-gastos/contrato/esqueleto.patch`; en `api/`, `cargo run -p servidor -- openapi`, y luego `npm run generar`.
Hecho cuando: clippy de `servidor` limpio, y en `cliente/openapi.json` están las cuatro rutas y no falta nada de antes.

### B1 · Datos y servidor
Contexto: `plan.md` («Ojo»), `api/crates/datos/src/{hechas,resumen,stock}.rs`, `api/crates/servidor/src/{hechas,resumen,filas}.rs`
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()`, sin tocar firmas, migración ni anotaciones de OpenAPI.
Hecho cuando: clippy limpio, `infra/ci/generados.sh` no cambia nada, y de las pruebas fallan solo las que lista `plan.md`; informas cuáles.

### F1 · La app
Contexto: `plan.md`, `docs/diseno/` de P1 (fuente e imagen), `app/src/app/{resumen,ventas/index}.tsx`, `app/src/ventas/useVentasDelDia.ts`, `app/src/resumen/`
Escribe en: `cliente/src/acceso.ts`, `app/src/gastos/`, `app/src/app/{gastos,resumen}.tsx`, `app/src/app/ventas/index.tsx`, `app/src/ventas/`
Hacer: las cuatro funciones, la tarjeta, la pantalla, la hoja y la pregunta. Las flechas del día se comparten, no se copian. Nada de esto se guarda ni se escribe en registros.
Hecho cuando: `npm run lint && npm run tipos` en verde, y de las pruebas fallan solo las que lista `plan.md`.

### T1 · Pruebas del servidor
Contexto: `contrato/`, `plan.md` («Ojo» y las pruebas que cambian), `api/crates/{datos,servidor}/tests/`
Escribe en: `api/crates/{dominio,datos,servidor}/tests/`
Hacer: CA-1 a CA-10, con los valores escritos en la prueba. Un `base_*` por crate; CA-10 se llama `pesada_…`. Los cuatro casos en aislamiento y los nombres nuevos en `costos.rs`, sembrando uno para ver que falla.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` en verde. Si una descubre un defecto, lo corrige backend y lo revisa otro agente.

### T2 · Pruebas de la app
Contexto: `valores.md` («Textos» y «En el celular»), `app/src/gastos/`, los `tests/` de `app/src/resumen/` y `app/src/ventas/`
Escribe en: `app/src/**/*.test.{ts,tsx}`, `app/src/**/tests/`
Hacer: CA-11 a CA-16 con textos y cifras escritos en la prueba, también con 403, sin respuesta y con el reloj simulado. CA-16 busca un concepto reconocible en todos los archivos.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde.

### V1 · Verificar
Contexto: `spec.md`, `docs/diseno/` de P1
Escribe en: `resultados.md`, `docs/specs/POR-PROBAR.md` (lo de abajo)
Hacer: evidencia de cada criterio, cobertura, y capturas de los 11 estados contra el diseño. En la versión web, con el servidor real: anotar, quitar, comprar con «Llegó más» y ver cambiar «Resumen» contra una suma hecha a mano. Una base de la 015, actualizada.
Hecho cuando: ningún criterio queda sin comando y salida, y `npx expo export --platform android` termina.

### D1 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`, `spec.md` («Fuera de alcance»), «Listo para lo que sigue» de `plan.md`
Escribe en: `docs/`, `README.md`
Hacer: `cierre.md`; filas en `METRICAS.md` y `ESTADO.md`; en el backlog, «Lo que la 016 deja listo», y anular una compra en la fila de la 023; en `03-arquitectura.md`, la fila `gastos`; cómo probarlo en el README; y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Anotar los gastos de verdad de una semana | ¿Los seis para tocar son los que más usas? ¿Falta alguno? |
| Un recibo de otro día | Con las flechas, llegar a hace 10 días: ¿cansa? |
| Leer la tarjeta | En «Resumen», ¿se entiende que la ganancia no resta los gastos? |
| Las compras | ¿Sirve verlas así, una fila por producto, o harían falta juntas por proveedor? |
| Letra grande y lector de pantalla | La tarjeta, las filas y la hoja se leen completas |
