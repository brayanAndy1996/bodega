# 016 · Tareas

Empieza cuando la 015 esté cerrada. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(016): …`. Pruebas de la app con `--maxWorkers=2`, y un proceso pesado a la vez.

**El esqueleto está hecho sobre `33200bb`** (015 programada) y calza con todo lo que siga sin cambiar `api/`. Compila, y también las pruebas de hoy.

**Tras K1, 313 pruebas de antes quedan en rojo**, casi todas por el mismo motivo: al terminar, cada prueba del servidor pide `/v1/dueno/resumen`, que ahora llama a un `todo!()`. Por eso T0 va antes que B1 y F1, y ellos terminan con todo en verde. La tabla del final dice qué cambia.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F1 | hecha |
| K0 | arquitecto | Opus · medium | 015 programada | — | — | ∥ P1 | hecha; `git apply` lo prueba K1 |
| K1 | orquestador | — | K0, 015 cerrada | — | — | no | pendiente |
| T0 | tester | Sonnet · medium | K1 | rojo | — | no | pendiente |
| B1 | backend | Sonnet · high | T0 | — | — | ∥ F1 | pendiente |
| F1 | frontend | Sonnet · high | T0, P1 | — | — | ∥ B1, T1 | pendiente |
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
Hecho cuando: clippy de `servidor` limpio, y en `cliente/openapi.json` están las cuatro rutas y no falta nada de antes. `npm run tipos` queda en rojo hasta F1: faltan seis códigos en `acceso.ts`, y `gastos` en las pruebas.

### T0 · Las pruebas de antes
Contexto: la tabla del final, `valores.md` («Los gastos de la bodega» y «Siempre cuadra»), los archivos que nombra la tabla
Escribe en: `api/crates/{datos,servidor}/tests/`, `app/src/**/*.test.{ts,tsx}`, `app/src/**/tests/`
Hacer: solo lo de la tabla, sin pruebas nuevas ni cambiar un monto de antes. La segunda cuenta suma los gastos fila por fila, sin copiar la del servidor, y mira también las bodegas que solo tienen gastos.
Hecho cuando: todo Rust compila, las de `datos` están en verde, las de `servidor` fallan solo por un `todo!()`, y `npm run tipos` falla solo en `cliente/src/acceso.ts`.

### B1 · Datos y servidor
Contexto: `plan.md` («Ojo»), `api/crates/datos/src/{hechas,resumen,stock}.rs`, `api/crates/servidor/src/{hechas,resumen,pagos}.rs`
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()`, sin tocar firmas, migración ni anotaciones de OpenAPI. Las listas, en `en_fila_de_resumen`; anotar y quitar, en `en_su_turno`, y solo se confirma lo que cambió algo.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### F1 · La app
Contexto: `plan.md`, `docs/diseno/` de P1 (fuente e imagen), `app/src/app/{resumen,ventas/index}.tsx`, `app/src/ventas/useVentasDelDia.ts`, `app/src/resumen/`
Escribe en: `cliente/src/acceso.ts`, `app/src/gastos/`, `app/src/resumen/Piezas.tsx`, `app/src/app/{gastos,resumen}.tsx`, `app/src/app/ventas/index.tsx`, `app/src/ventas/`
Hacer: las cuatro funciones y los seis códigos, la tarjeta, la pantalla, la hoja y la pregunta. Las flechas y `Periodos` se comparten, no se copian; los gastos de la tarjeta vienen en `cifras.ganancias`. Nada de esto se guarda ni se escribe en registros.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde. Si falla una de antes que la tabla no nombra, te detienes y lo informas.

### T1 · Pruebas del servidor
Contexto: `contrato/`, `plan.md` («Ojo»), `api/crates/{datos,servidor}/tests/`, sobre todo `base_resumen.rs`: `reloj.now()` y `Calendario`
Escribe en: `api/crates/{dominio,datos,servidor}/tests/`
Hacer: CA-1 a CA-10, con los valores escritos en la prueba. La tabla de diciembre, en `datos`, con `hoy` en el 22; la ruta solo sabe de hoy. Un `base_*` por crate; CA-10 se llama `pesada_…`. En `costos.rs`, un gasto sembrado que se denuncia. Quitarle el rol a quien espera en la fila de una lista.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` en verde. Si una descubre un defecto, lo corrige backend y lo revisa otro agente.

### T2 · Pruebas de la app
Contexto: `valores.md` («Textos» y «En el celular»), `app/src/gastos/`, los `tests/` de `app/src/{acceso,resumen,ventas}/`
Escribe en: `app/src/**/*.test.{ts,tsx}`, `app/src/**/tests/`
Hacer: las cuatro rutas en el servidor simulado, y CA-11 a CA-16 con textos y cifras escritos en la prueba, también con 403, sin respuesta y con el reloj simulado. CA-16 busca un concepto reconocible en todos los archivos.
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

## Pruebas de specs anteriores que cambian

Sale de aplicar el esqueleto en `33200bb` y correr toda la suite. Ningún monto de antes cambia. Las cambia T0.

| Qué | Por qué |
| --- | --- |
| `datos/tests/base_catalogo.rs`: `TIENDA` | Tabla nueva: 3 en rojo |
| `datos/tests/adversarial_permisos.rs`: las tres listas de permisos y las tablas que mira la última | `gastos` en `mb_tienda`: leer, agregar 6 columnas y cambiar 2 |
| `datos/tests/base_migracion.rs`: `ca_12_…_de_la_006` y `ca_12_…_de_la_014` | Comparan los permisos de antes. La primera deja fuera `gastos`; la segunda llega hasta la 13, no hasta la última |
| `servidor/tests/base_aislamiento.rs`: `caso` | Cuatro rutas sin caso: 4 en rojo |
| `servidor/tests/comun/mod.rs`: `segunda_cuenta` y las bodegas de `resumenes_distintos` | `gastos` en cada periodo. Sin esto falla toda prueba con ventas |
| `servidor/tests/comun/mod.rs`: `es_de_costos` | «gasto» también sale solo por `/v1/dueno/`. Lo usan `costos.rs`, `base_costos.rs` y `base_resumen.rs` |
| `servidor/tests/base_resumen.rs`: las de CA-1, CA-2, CA-7, CA-8 y CA-10 que escriben una ganancia entera | `"gastos": 0`; en CA-10, un campo más que estropear |
| `app/src/acceso/tests/resumen.ts` y `app/src/resumen/pantalla.test.tsx`, «sin ventas» | La ganancia sin `gastos` no compila y, desde F1, no entra. El martes lleva 1200, 2650 y 46290 |
| `app/src/resumen/cliente.test.ts` | Las respuestas que escribe a mano, y una más: sin `gastos` no entra |

En rojo hasta B1 aunque nadie las toque: 5 que recorren el contrato y llegan a un `todo!()`, en `servidor/tests/{cuerpos,base_costos,base_token_cerrado,base_cerrar_celular}.rs`; y las `pesada_…` del resumen, que no se contaron. «Siempre cuadra» en `datos` no cambia: `gastado` va aparte de `ganancias`.

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Anotar los gastos de verdad de una semana | ¿Los seis para tocar son los que más usas? ¿Falta alguno? |
| Un recibo de otro día | Con las flechas, llegar a hace 10 días: ¿cansa? |
| Leer la tarjeta | En «Resumen», ¿se entiende que la ganancia no resta los gastos? |
| Las compras | ¿Sirve verlas así, una fila por producto, o harían falta juntas por proveedor? |
| Letra grande y lector de pantalla | La tarjeta, las filas y la hoja se leen completas |
