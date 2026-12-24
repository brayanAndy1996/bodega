# 017 · Tareas

Empieza cuando la 016 esté cerrada; P1 puede ir ya. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(017): …`. Pruebas de la app con `--maxWorkers=2`, y un proceso pesado a la vez.

**No hay esqueleto todavía**: lo hace el arquitecto en K0, contra lo programado hasta la 016. Mientras tanto valen `contrato/openapi.json` y las firmas de `plan.md`. El backlog permite hacerla junto con la 016: entonces K0 y K1 van después del K1 de la 016, y F1 no toca `resumen.tsx`.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F2 | pendiente |
| K0 | arquitecto | Opus · medium | 016 cerrada | — | — | ∥ P1 | pendiente |
| K1 | orquestador | — | K0 | — | — | ∥ P1 | pendiente |
| B1 | backend | Sonnet · high | K1 | — | — | ∥ F1, F2 | pendiente |
| F1 | frontend | Sonnet · medium | K1 | — | — | ∥ B1, P1 | pendiente |
| F2 | frontend | Sonnet · high | F1, P1 | — | — | ∥ B1, T1 | pendiente |
| T1 | tester | Sonnet · high | B1 | después | — | ∥ F2, T2 | pendiente |
| T2 | tester | Sonnet · high | F2 | después | — | ∥ T1 | pendiente |
| V1 | tester | Sonnet · high | T1, T2 | — | — | no | pendiente |
| D1 | devops | Haiku · medium | V1 | — | — | no | pendiente |

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `valores.md` («Qué se avisa» y «Textos»), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 02, 02i, 09, 09d, 10d, 11c, 12c y 17
Escribe en: `docs/diseno/`
Hacer: 15 estados: 4 de «Avisos», 3 de «Inicio», 3 de «Productos», 2 de «Producto nuevo», 2 de «Llegó mercadería» y 1 de «Detalle». Los de 360×640 llevan ese nombre. Si algo no cabe, avisar antes de cambiar un texto.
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
Hecho cuando: clippy de `servidor` limpio, y en `cliente/openapi.json` están los dos campos y no falta nada de antes.

### B1 · Datos y servidor
Contexto: `plan.md` («Ojo»), `api/crates/datos/src/{productos,stock}.rs`, `api/crates/servidor/src/{productos,stock}.rs`
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: guardar, validar y devolver los dos datos, y la fecha al recibir. Sin tocar firmas, migración ni anotaciones de OpenAPI.
Hecho cuando: clippy limpio, `infra/ci/generados.sh` no cambia nada, y de las pruebas fallan solo las que lista `plan.md`; informas cuáles.

### F1 · Lo que no es pantalla
Contexto: `plan.md` («Contratos» y «Ojo»), `valores.md`, `app/src/productos/{catalogo,useCatalogo,buscar}.ts`, `app/src/mensajes/`
Escribe en: `cliente/src/acceso.ts`, `app/src/avisos/*.ts`, `app/src/mensajes/textos.ts`, `app/src/productos/*.ts`
Hacer: los avisos, la fecha escrita, el mensaje, los filtros y sus textos. Lo que falte en un producto guardado vale como vacío.
Hecho cuando: `npm run lint && npm run tipos` en verde.

### F2 · Pantallas
Contexto: `docs/diseno/` de P1 (fuente e imagen), `plan.md` («Pantallas»), `app/src/productos/Formulario.tsx`, `app/src/mensajes/BotonWhatsapp.tsx`, `app/src/app/{inicio,productos,llegada/[id],producto/[id]}.tsx`
Escribe en: `app/src/app/`, `app/src/avisos/*.tsx`, `app/src/productos/*.tsx`
Hacer: «Avisos», la campana, los filtros, los dos campos y la fecha en «Llegó mercadería» y «Detalle». `CampoFecha` es una sola pieza para los dos lugares.
Hecho cuando: `npm run lint && npm run tipos` en verde, y de las pruebas fallan solo las que lista `plan.md`; informas cuáles.

### T1 · Pruebas del servidor
Contexto: `valores.md` («Topes», «Al guardar» y «Al recibir»), `plan.md` («Ojo»), `api/crates/{dominio,datos,servidor}/tests/`
Escribe en: `api/crates/{dominio,datos,servidor}/tests/`
Hacer: CA-1 a CA-6 con los valores escritos en la prueba; CA-3, en `dominio` y por las dos rutas, con el caso de `al_recibir`. Actualizar las de `plan.md`.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` en verde. Si una descubre un defecto, lo corrige backend y lo revisa otro agente.

### T2 · Pruebas de la app
Contexto: `valores.md`, `app/src/avisos/`, `app/src/productos/tests/`, `app/src/tests/`
Escribe en: `app/src/**/*.test.{ts,tsx}`, `app/src/**/tests/`
Hacer: CA-7 a CA-17, con tablas y textos escritos en la prueba. Reloj simulado para la medianoche, también con el celular en otra zona horaria. CA-15, con un `catalogo.db` escrito sin los dos campos. Actualizar las de `plan.md`.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde.

### V1 · Verificar
Contexto: `spec.md`, `docs/diseno/` de P1
Escribe en: `resultados.md`, `docs/specs/POR-PROBAR.md` (lo de abajo)
Hacer: evidencia de cada criterio, cobertura, y capturas de los 15 estados contra el diseño. En la versión web, con el servidor real: poner mínimo y fecha, vender hasta que avise, recibir y ver que baja la campana, y leer el enlace de la lista. Una base de la 016, actualizada.
Hecho cuando: ningún criterio queda sin comando y salida, y `npx expo export --platform android` termina.

### D1 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`, «Listo para lo que sigue» de `plan.md`
Escribe en: `docs/`, `README.md`
Hacer: `cierre.md`; filas en `METRICAS.md` y `ESTADO.md`; «Lo que la 017 deja listo» en el backlog; en `03-arquitectura.md`, los dos datos de `productos` y la fecha de `movimientos_stock`; cómo probarlo en el README; y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Poner mínimos de verdad | En 10 productos: ¿se entiende «Avísame cuando queden»? ¿El aviso llega a tiempo? |
| Fechas de envases | Copiar 10 fechas, también las que solo dicen mes y año: ¿las tres casillas ayudan? |
| La lista de compras | Enviarla a quien compra: ¿falta decir cuánto queda o cuánto pedir? |
| La campana | Tras una semana de uso, ¿el número sirve o ya no se mira? |
| Recibir algo que vence | Con uno que ya tenía fecha: ¿se entiende con cuál se queda? |
| Letra grande y lector de pantalla | «Avisos», los filtros y las tres casillas se leen completos |
