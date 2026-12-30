# 024 · Tareas

Empieza cuando la 023 esté cerrada; P1 no espera. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(024): …`. Pruebas de la app con `--maxWorkers=2`, y un proceso pesado a la vez.

**Ningún nombre ni número de verdad en pruebas o imágenes**: María, Luis, Carmen, `900 000 002`.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta T3 | pendiente |
| K0 | arquitecto | Opus · medium | 023 cerrada | — | — | ∥ P1 | pendiente |
| K1 | orquestador | — | K0 | — | — | no | pendiente |
| K2 | frontend | Sonnet · low | K1 | — | — | ∥ T1, T2, T4 | pendiente |
| T1 | tester | Opus · high | K1 | rojo | — | ∥ T2, T3, T4 | pendiente |
| T2 | tester | Opus · high | K1 | rojo | — | ∥ T1, T3, T4 | pendiente |
| T3 | tester | Opus · high | K2, P1 | rojo | — | ∥ T1, T2, B1 | pendiente |
| T4 | tester | Opus · high | K1 | ocultos | — | ∥ T1, T2, T3 | pendiente |
| B1 | backend | Opus · medium | T1, T2 | verde | — | ∥ T3, F1 | pendiente |
| F1 | frontend | Opus · medium | T3 | verde | — | ∥ B1, A1 | pendiente |
| F2 | frontend | Sonnet · high | F1 | verde | — | ∥ A1, I1 | pendiente |
| I1 | devops | Sonnet · low | B1 | — | — | ∥ F1, F2 | pendiente |
| A1 | adversario | Opus · high | B1, F1 | — | sí | ∥ F2, I1 | pendiente |
| C1 | backend o frontend | Sonnet · high | A1, F2 | verde | — | no | pendiente |
| V1 | tester | Opus · high | C1, I1 | — | — | no | pendiente |
| R1 | arquitecto | Opus · high | V1 | — | — | no | pendiente |
| D1 | devops | Haiku · medium | R1 | — | — | no | pendiente |

## Preparación

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `valores.md` («Qué sale» a «Textos»), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 02h, 02m, 18h, 25b, 26, 26c y 34
Escribe en: `docs/diseno/`
Hacer: las 17 imágenes, con las piezas que ya hay. El ámbar, solo para lo que falta ver. Montos y personas van debajo del nombre, nunca al lado. Si a 360 × 640 las dos notas de «Inicio» esconden lo de vender, avisar antes de cambiar un texto.
Hecho cuando: están la fuente, la imagen y su fila en el README, marcada por revisar por el usuario.

### K0 · El esqueleto
Contexto: `plan.md` («Contratos», «Ojo» y «Qué usa»), `contrato/openapi.json`, ADR 0018, `api/crates/` con la 023 cerrada
Escribe en: `docs/specs/024-quien-hizo-que/`, desde un clon temporal
Hacer: `contrato/esqueleto.patch`: tipos, migración, rutas y firmas con `todo!()`; ningún permiso ni 403 queda para después. Correr las dos suites y completar la tabla del final con lo medido. Si lo programado difiere de «Qué usa», corregir esta spec antes.
Hecho cuando: calza con `git apply --3way`, compila, y su OpenAPI trae lo de `openapi.json`.

### K1 · Aplicar el contrato
Contexto: `contrato/`
Escribe en: lo que hacen estos comandos; `infra/ci/base-mutantes`
Hacer: anotar en `base-mutantes` el commit anterior; `git apply --3way`; en `api/`, `cargo run -p servidor -- openapi`; luego `npm run generar`. Si la 0022 ya está usada, toma la siguiente.
Hecho cuando: `cliente/openapi.json` tiene las cuatro operaciones y no falta nada de antes.

### K2 · El cliente
Contexto: `cliente/src/acceso.ts`, `cliente/openapi.json`
Escribe en: `cliente/src/acceso.ts`
Hacer: los tipos y cuatro firmas que por ahora lanzan «falta»: `verHistorial`, `verPorVer`, `marcarVistos` y `quienVendio`.
Hecho cuando: `npm run tipos` en verde.

## Pruebas en rojo

### T1 · Datos
Contexto: `plan.md` («Contratos» y «Ojo»), `valores.md`, `api/crates/datos/src/bitacora.rs`, `api/crates/datos/tests/base_{bitacora,marcadas}.rs`, `adversarial_permisos.rs`
Escribe en: `api/crates/datos/tests/`
Hacer: CA-1 a CA-7, CA-9, CA-11 y CA-12. CA-1 recorre todas las variantes de `Accion`. CA-4, con el candado tomado a propósito y cien rondas. 200 bodegas al azar comparadas con una segunda implementación que junta los libros en memoria. Las que miden tiempo empiezan con `pesada_`.
Hecho cuando: todo compila, cada prueba nueva falla por su `todo!()` o por lo que falta, e informas cuáles viejas cambiaron y por qué.

### T2 · Servidor
Contexto: `contrato/openapi.json`, `valores.md`, `api/crates/servidor/tests/base_{aislamiento,solo_ver,marcadas}.rs`, ataques de `spec.md`
Escribe en: `api/crates/servidor/tests/`
Hacer: CA-1 a CA-3, CA-5 a CA-8 y CA-10 por la ruta. Las cuatro, en las pruebas que recorren el contrato: roles, aislamiento, costos y `fila_de` («Ya lo vi» sí entra en «Solo ver»). CA-10 lee todo lo que escribe el servidor y busca los nombres.
Hecho cuando: todo compila, cada prueba nueva falla por lo que falta, e informas cuáles viejas cambiaron y por qué.

### T3 · App
Contexto: `docs/diseno/` de P1, `valores.md` («Qué sale» a «Un dato, dos programas»), `app/src/ventas/marcadas*.test.*`, `app/src/acceso/tests/apoyo.ts`
Escribe en: `app/src/**/*.test.{ts,tsx}`, `app/src/**/tests/`
Hacer: CA-13 a CA-19. CA-13, fila por fila de «Qué sale», «Cantidades», «Una venta anulada» y «Textos», y a 360 de ancho con «Mantequilla» y un nombre de 60 letras. CA-16 falla si sale un pedido a `/v1/dueno/`. CA-17 mira todo lo guardado.
Hecho cuando: cada prueba nueva falla porque falta su función, su pantalla o su texto.

### T4 · Escenarios reservados
Contexto: `docs/02-requerimientos.md` (RF-061, 062, 101, 103 y CO-01), `contrato/`
Escribe en: la rama de la metodología para los escenarios reservados
Hacer: de 4 a 6 por la ruta: una semana con el dueño y dos vendedores que venden, anulan, cobran fiados, bajan precios, cuentan y son despedidos, mientras el dueño mira a ratos. Al final, lo que vio y lo que falta ver se compara con una cuenta aparte.
Hecho cuando: compilan y nadie más conoce su contenido.

## Implementación

### B1 · Servidor
Contexto: `valores.md`, `plan.md`, ADR 0018, `api/crates/datos/src/{bitacora,marcadas,hechas,celulares}.rs`, `api/crates/servidor/src/marcadas.rs`
Escribe en: `api/crates/{datos,servidor}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()` y lo que dice «Ojo». Una acción que la base trae y el código no conoce sale como `otra`: nunca tumba la página.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### F1 · Lo que no es pantalla
Contexto: `valores.md` («Por ver» y «Textos»), `app/src/ventas/{marcadas,useMarcadas,hechas}.ts`, `app/src/acceso/rol.ts`
Escribe en: `cliente/src/`, `app/src/historial/*.ts`, `app/src/ventas/*.ts`
Hacer: las cuatro llamadas; sacar de `marcadas.ts` lo común y usarlo para lo que falta ver; las páginas del historial; los textos, en un `Record<AccionAnotada, …>` para que una acción sin texto no compile. A un vendedor no se le pide nada.
Hecho cuando: sus pruebas de T3 y todas las de `marcadas`, sin cambiarlas, más lint y tipos en verde.

### F2 · Pantallas
Contexto: `docs/diseno/` de P1, `valores.md` («Textos»), `app/src/app/{marcadas,inicio,ajustes}.tsx`, `app/src/app/ventas/[id].tsx`, `app/src/ventas/PorRevisar.tsx`
Escribe en: `app/src/app/`, `app/src/historial/`
Hacer: «Historial», «De tus vendedores», la nota de «Inicio» (también en «Solo ver», donde va «Ventas por revisar»), la fila de «Ajustes» y la tarjeta de «Venta».
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde y `npx expo export --platform android` termina.

### I1 · Entorno
Contexto: `.github/workflows/nivel-2.yml`, los pasos de la 023
Escribe en: `.github/`
Hacer: tras el paso del vendedor, que él baje un precio y anule su venta; el dueño ve los dos en `por-ver`, los marca y queda 0; el vendedor recibe 403. Sin nombres en el registro.
Hecho cuando: pasa con `docker compose` desde cero y sobre los volúmenes de la 023.

## Control

### A1 · Atacar
Contexto: el de su ficha; módulo «Vendedores y permisos», y los que «Agrega» `spec.md`
Escribe en: `api/crates/*/tests/adversarial_historial.rs`, `app/src/historial/adversarial*.test.tsx`
Hacer: unas 15 pruebas, primero sin leer el código. Cuatro metas: que un vendedor anule o baje un precio sin que el dueño se entere; que quede a nombre de otro; que un vendedor o una bodega ajena vea algo; y que el historial no abra o no muestre un hecho.
Hecho cuando: cada hallazgo se repite y tiene su fila para `HALLAZGOS.md`.

### C1 · Corregir hallazgos
Contexto: las filas de A1 y sus pruebas
Escribe en: `api/crates/{datos,servidor}/src/`, o `app/` y `cliente/src/` si el hallazgo es de ahí
Hacer: el cambio mínimo. Sin hallazgos, se omite. Lo corregido lo revisa otro agente. Segunda ronda solo si hubo medios o altos.
Hecho cuando: toda la suite en verde.

### V1 · Verificar
Contexto: `spec.md`, `docs/diseno/` de P1, los escenarios de T4
Escribe en: `resultados.md`, `docs/specs/POR-PROBAR.md` (lo de abajo); al final, los reservados pasan a `api/crates/*/tests/`
Hacer: evidencia de cada criterio, reservados con toda la suite, cobertura por archivo (90 % o más), mutantes (80 % o más) y errores a mano en el SQL: quitar el rol, cambiar `version` por `en`, soltar un `bodega_id`. En la versión web, dueño y vendedor en dos navegadores contra el servidor real. Capturas de las 17 contra el diseño.
Hecho cuando: ningún criterio queda sin comando y salida.

### R1 · Revisión final
Contexto: el diff completo desde `infra/ci/base-mutantes`, `spec.md`, `resultados.md`
Escribe en: `docs/`
Hacer: revisar permisos, `version` y secretos. En `03-arquitectura.md`: `bitacora`, `bodegas`, `sesiones` y «`mb_tienda` no lee esta tabla»; en `01`, «Solo ver» deja marcar lo visto; en `03b`, quién ve lo que hace un vendedor; ADR 0018 aceptado; ataques nuevos; y en el backlog, lo de «Listo para lo que sigue».
Hecho cuando: aprobada, o devuelta con la lista exacta de cambios.

### D1 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`
Escribe en: `docs/specs/`
Hacer: `cierre.md`, filas en `METRICAS.md` y `ESTADO.md`, y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Lo que otras specs dejaron para esta

| De | Qué | Dónde queda |
| --- | --- | --- |
| 003 | Los nombres se buscan al mostrar; la bitácora no los lleva | «Qué lleva un hecho»; CA-10 |
| 005 | `costo_cambiado` no lleva montos | «Qué sale»: tampoco se muestran |
| 005 | El historial de un solo producto | **No se hace**: ningún requerimiento lo pide. Se puede agregar sin migrar datos |
| 006 | Vender no anota en la bitácora: quién y desde qué celular están en `ventas` | «Quién vendió» |
| 009 | Quién, cuándo y cuánto se anuló, y cuánto pasó desde la venta | «Una venta anulada» |
| 010, 011 | Quién fió, quién recibió y quién anuló un pago | «Venta» de esa venta fiada; `pago_recibido` y `pago_anulado` |
| 011 | Avisar de un fiado que anuló un vendedor | «Por ver»: avisa como cualquier venta |
| 013 | `celular_cerrado` lleva una sesión: su modelo se busca ahí | «Qué sale»; CA-9 |
| 014 | De qué celular vino una marcada | «Ventas por revisar» abre «Venta», que lo dice |
| 020 | Si el dueño debe ver que le cambiaron el plan | Ya lo dice «Mi plan» (022). No sale en «Historial» |
| 021 | `pin_restablecido` y `celular_cerrado` | «Qué sale» |
| 023 | El nombre de quien ya no tiene acceso; el dueño es «Tú» | CA-3; «Qué sale» |
| 023 | `entrego_id`, vacío en las de antes | «Quién vendió» |
| 023 | Las cinco acciones nuevas de la bitácora | «Qué sale» |

## Pruebas de specs anteriores que cambian

Visto por lectura sobre `31497bc`, sin correr nada: K0 lo mide y completa.

| Qué | Por qué | Tarea |
| --- | --- | --- |
| `datos/tests/adversarial_permisos.rs`: la lista exacta de permisos | Leer cinco columnas de `sesiones`; escribir `bitacora.version` y `bodegas.vistos_hasta` | T1 |
| Las que comparan una base antes y después de migrar | Dos columnas más: se quitan antes de comparar | T1, T2 |
| Las que anotan en una base vieja con el código nuevo | `anotar` escribe `version`: se presta la columna, como con la 023 | T1, T2 |
| Las que recorren el contrato: aislamiento, roles, costos, topes y `fila_de` | Cuatro operaciones sin caso | T2 |
| `app/src/acceso/ajustes.test.tsx`, las de «Inicio» y las de «Venta» | Una fila y dos pedidos más al servidor simulado | T3 |

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| El aviso | Con dos celulares: el vendedor vende, anula y baja un precio. Abrir la app del dueño: ¿avisa en «Inicio»? ¿Se entiende quién, cuánto y cuándo sin explicación? |
| Quitar el aviso | Tocar «Ya vi los 2», cerrar la app y abrirla: no vuelve. Que el vendedor anule otra: vuelve |
| «Historial» | Bajar varios días: ¿se entiende cada línea? ¿Falta o sobra algo? |
| Quién vendió | Abrir una venta del vendedor desde «Ventas»: ¿dice su nombre y su celular? |
| Celular chico y letra grande | «Inicio» con las dos notas ámbar a la vez: ¿todavía se puede vender sin desplazar mucho? |
| Las pantallas nuevas | Mirar los dibujos 53, 54, 02n, 26g y 18i, que nadie aprobó todavía |
