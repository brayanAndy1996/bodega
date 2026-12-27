# 017 · Tareas

Empieza cuando la 016 esté cerrada. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(017): …`. Pruebas de la app con `--maxWorkers=2`, y un proceso pesado a la vez.

**El esqueleto está hecho sobre `ad5c763`** (016 programada) y calza con todo lo que siga sin cambiar `api/`. Trae `.sqlx`, y no trae ninguna prueba. Un pedido con mínimo o fecha llega a un `todo!()`; sin ellos, todo responde igual que antes.

**Tras K1, las pruebas de `datos` no compilan** (491), hasta que T0 agregue los dos campos. Al compilar quedan 15 en rojo, y en `servidor`, 10: las lista la tabla del final. Con T0, todo Rust queda en verde, y así sigue tras B1.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F2 | hecha |
| K0 | arquitecto | Opus · medium | 016 programada | — | — | ∥ P1 | hecha; `git apply` lo prueba K1 |
| K1 | orquestador | — | K0, 016 cerrada | — | — | no | hecha |
| T0 | tester | Sonnet · high | K1 | rojo, en la app | — | no | hecha |
| B1 | backend | Sonnet · high | T0 | — | — | ∥ F1, F2 | hecha |
| F1 | frontend | Sonnet · medium | T0 | — | — | ∥ B1 | hecha |
| F2 | frontend | Sonnet · high | F1, P1 | — | — | ∥ B1, T1 | hecha |
| T1 | tester | Sonnet · high | B1 | después | — | ∥ F2, T2 | hecha |
| T2 | tester | Sonnet · high | F2 | después | — | ∥ T1 | hecha |
| V1 | tester | Sonnet · high | T1, T2 | — | — | no | hecha; un hallazgo medio, corrigiéndose |
| D1 | devops | Haiku · medium | V1 | — | — | no | pendiente |

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `valores.md` («Qué se avisa» y «Textos»), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 02, 02i, 09, 09d, 10d, 11c, 12c y 17
Escribe en: `docs/diseno/`
Hacer: 16 estados: 5 de «Avisos», 3 de «Inicio», 3 de «Productos», 2 de «Producto nuevo», 2 de «Llegó mercadería» y 1 de «Detalle». Los de 360×640 llevan ese nombre. Si algo no cabe, avisar antes de cambiar un texto.
Hecho cuando: están la fuente, la imagen y su fila en el README, y P11 y P12 salen de «Cambios aprobados que aún no están dibujados».

### K0 · El esqueleto
Contexto: `plan.md` («Contratos»), `contrato/openapi.json`, `api/crates/{contratos,datos,dominio,servidor}/src/` de ese momento
Escribe en: `docs/specs/017-avisos-y-compras/contrato/`, desde un clon temporal
Hacer: `esqueleto.patch` contra HEAD: los dos campos en los tipos, la migración con el número que siga libre, `queda` con `todo!()` y las anotaciones. Si lo programado difiere de lo que esta spec supone, corregirla antes.
Hecho cuando: calza con `git apply --3way`, clippy de `servidor` está limpio, y el OpenAPI que sale contiene todo lo de `contrato/openapi.json`.

### K1 · Aplicar el contrato
Contexto: `contrato/`
Escribe en: lo que hacen estos comandos
Hacer: `git apply --3way docs/specs/017-avisos-y-compras/contrato/esqueleto.patch`; en `api/`, `cargo run -p servidor -- openapi`, y luego `npm run generar`.
Hecho cuando: clippy de `servidor` limpio, y en `cliente/openapi.json` están los dos campos y no falta nada de antes. `npm run tipos` queda en rojo hasta F1: faltan dos códigos en `acceso.ts`.

### T0 · Las pruebas de antes
Contexto: la tabla del final, `contrato/esqueleto.patch`, `valores.md` («Textos en la app»), los archivos que nombra la tabla
Escribe en: `api/crates/{datos,servidor}/tests/`, `app/src/**/*.test.{ts,tsx}`, `app/src/**/tests/`
Hacer: solo lo de la tabla, sin pruebas nuevas ni cambiar un monto, un stock ni una `edicion` de antes.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` en verde; en la app fallan solo las que nombra la tabla, y `npm run tipos` falla solo en `cliente/src/acceso.ts`.

### B1 · Datos y servidor
Contexto: `plan.md` («Ojo»), `api/crates/datos/src/{productos,stock}.rs`, `api/crates/servidor/src/{productos,stock}.rs`
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()`; guardar y comparar los dos datos, y la fecha al recibir. La fecha se lee junto a `sin_stock_al_editar`, antes de mirar quién pide. Sin tocar firmas, migración ni anotaciones de OpenAPI.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### F1 · Lo que no es pantalla
Contexto: `plan.md` («Contratos» y «Ojo»), `valores.md`, `app/src/productos/{catalogo,useCatalogo,buscar}.ts`, `app/src/mensajes/`, `app/src/ventas/textos.ts` (fechas), `hoyDelCelular` de `app/src/gastos/textos.ts`
Escribe en: `cliente/src/acceso.ts`, `app/src/avisos/*.ts`, `app/src/mensajes/textos.ts`, `app/src/productos/*.ts`
Hacer: los dos códigos, los avisos, la fecha escrita, el mensaje, los filtros y sus textos. Lo que falte en un producto, guardado o recién bajado, vale como vacío. El orden por nombre es el de `buscar`.
Hecho cuando: `npm run lint && npm run tipos` en verde, y fallan las mismas pruebas que tras T0.

### F2 · Pantallas
Contexto: `docs/diseno/` de P1 (fuente e imagen), `plan.md` («Pantallas»), `app/src/productos/Formulario.tsx`, `app/src/mensajes/BotonWhatsapp.tsx`, `app/src/productos/{Hoja,SinTarjetas}.tsx`, `app/src/app/{inicio,productos,llegada/[id],producto/[id]}.tsx`
Escribe en: `app/src/app/`, `app/src/avisos/*.tsx`, `app/src/productos/*.tsx`, `app/src/acceso/{Iconos,Encabezado}.tsx`, `app/src/mensajes/BotonWhatsapp.tsx`
Hacer: «Avisos», la campana, los filtros, los dos campos y la fecha en «Llegó mercadería» y «Detalle». `CampoFecha` es una sola pieza para los dos lugares. En la hoja, lo escrito de la fecha va en el borrador: sigue tras quedar sin respuesta.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde. Si falla una de antes que la tabla no nombra, te detienes y lo informas.

### T1 · Pruebas del servidor
Contexto: `valores.md` («Topes», «Al guardar» y «Al recibir»), `plan.md` («Ojo»), `api/crates/{dominio,datos,servidor}/tests/`
Escribe en: `api/crates/{dominio,datos,servidor}/tests/`
Hacer: CA-1 a CA-6 con los valores escritos en la prueba; CA-3, en `dominio` y por las dos rutas, con el caso de `al_recibir`. En CA-5, un vendedor en las dos bodegas iguales, también al editar y recibir. Además, dos que faltaron en la 016, en `datos`: el `Debug` de `Gasto` no trae el concepto; y con 50 gastos o 50 compras exactos en el mes (`DEL_MES_POR_PAGINA`) salen todos y no dice que haya más.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` en verde. Si una descubre un defecto, lo corrige backend y lo revisa otro agente.

### T2 · Pruebas de la app
Contexto: `valores.md`, `app/src/avisos/`, `app/src/productos/tests/`, `app/src/tests/`
Escribe en: `app/src/**/*.test.{ts,tsx}`, `app/src/**/tests/`
Hacer: CA-7 a CA-17, con tablas y textos escritos en la prueba. Reloj simulado para la medianoche, también con el celular en otra zona horaria. CA-15, con un `catalogo.db` escrito sin los dos campos. El servidor simulado guarda los dos datos.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde.

### V1 · Verificar
Contexto: `spec.md`, `docs/diseno/` de P1
Escribe en: `resultados.md`, `docs/specs/POR-PROBAR.md` (lo de abajo)
Hacer: evidencia de cada criterio, cobertura, y capturas de los 16 estados contra el diseño. En la versión web, con el servidor real: poner mínimo y fecha, vender hasta que avise, recibir y ver que baja la campana, y leer el enlace de la lista. Una base de la 016, actualizada.
Hecho cuando: ningún criterio queda sin comando y salida, y `npx expo export --platform android` termina.

### D1 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`, «Listo para lo que sigue» de `plan.md`
Escribe en: `docs/`, `README.md`
Hacer: `cierre.md`; filas en `METRICAS.md` y `ESTADO.md`; «Lo que la 017 deja listo» en el backlog; en `03-arquitectura.md`, los dos datos de `productos` y la fecha de `movimientos_stock`; cómo probarlo en el README; y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Pruebas de specs anteriores que cambian

Lo de Rust sale de aplicar el esqueleto en `ef7148a` y correr toda la suite; lo de la app, de leerla: las de `productos/` siguen en verde tras K1. Ningún monto, stock ni `edicion` de antes cambia. Las cambia T0.

| Qué | Por qué |
| --- | --- |
| `datos/tests/comun/{productos,stock}.rs`, y `base_{productos,escenarios_002,bitacora,migracion,acceso}.rs`: 11 lugares que arman un `Producto`, un `DatosProducto` o una `Llegada` | No compilan: van los campos nuevos, vacíos |
| `datos/tests/adversarial_permisos.rs`: `los_permisos_son_exactamente_estos` | `mb_tienda` cambia y agrega 2 columnas en `productos`, y agrega 1 en `movimientos_stock` |
| `datos/tests/`: 9 de `base_migracion.rs`, `migrar_con_una_venta_…` en `adversarial_{anular,fiar,por_kilo}.rs`, y `ca_10_migrar_…` de `base_gastos.rs` | Siembran una base de antes con el código de hoy, que ya lee `minimo`. Se siembra a mano, o se le prestan las columnas, con sus permisos, y se quitan antes de migrar (sin probar) |
| `datos/tests/base_migracion.rs`: `ca_17_…`; y donde comparen filas enteras tras migrar | Dos columnas más en `productos` y una en `movimientos_stock` |
| `servidor/tests/`: `migrar_…` de `base_{stock,ventas,por_kilo,anulacion,fiados,pagos_reglas,marcadas}.rs`, y `vender_con_lo_raro_…` de `adversarial_ventas.rs` | Lo mismo: un paso más en la foto, junto a `con_las_columnas_de_la_014` |
| `servidor/tests/base_escenarios_{008,009}.rs`: `el_dia_que_se_actualiza` y `lo_vendido_antes_de_actualizar` | Las dos cosas: usan el servidor de hoy en una base de antes, y comparan filas |
| `app/src/productos/{pantallas,stock-pantallas}.test.tsx`: lo que se toca en la lista con productos, el formulario y «Llegó mercadería» | Tres filtros; el mínimo y tres casillas; tres casillas |
| `app/src/productos/stock-formulario.test.tsx`, CA-20: las que buscan un solo «unidades» o «kilos» | El mínimo también lo dice |
| `app/src/ventas/{inicio,otro-monto,olvidada,bloqueo}.test.tsx`: lo que se toca en «Inicio» | La campana, «Avisos» |

Lo de la app queda en rojo hasta F2. `cuerpos.rs` prueba todos los órdenes de los campos: con ocho en `DatosProducto` son 40 320, y tarda 2 segundos.

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Poner mínimos de verdad | En 10 productos: ¿se entiende «Avísame cuando queden»? ¿El aviso llega a tiempo? |
| Fechas de envases | Copiar 10 fechas, también las que solo dicen mes y año: ¿las tres casillas ayudan? |
| La lista de compras | Enviarla a quien compra: ¿falta decir cuánto queda o cuánto pedir? |
| La campana | Tras una semana de uso, ¿el número sirve o ya no se mira? |
| Recibir algo que vence | Con uno que ya tenía fecha: ¿se entiende con cuál se queda? |
| Letra grande y lector de pantalla | «Avisos», los filtros y las tres casillas se leen completos |
