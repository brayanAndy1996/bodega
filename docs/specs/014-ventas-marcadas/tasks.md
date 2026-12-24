# 014 · Tareas

Empieza cuando la 013 esté cerrada. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(014): …`. Pruebas de la app con `--maxWorkers=2`, y un proceso pesado a la vez.

**El esqueleto está hecho sobre `01c64a1`** (009 cerrada, 028 en curso). La 010 a la 013 agregan líneas en siete de sus archivos: `plan.md`, «Dónde puede chocar». `openapi.json` no trae lo de esas specs.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K0 | arquitecto | Opus · medium | 013 cerrada | — | — | ∥ P1 | pendiente: rehacer `contrato/esqueleto.patch` contra HEAD antes de K1. Hoy no calza |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F2 | hecha |
| K1 | orquestador | — | 013 cerrada | — | — | ∥ P1 | pendiente |
| K2 | frontend | Sonnet · low | K1 | — | — | ∥ T1, T2, T5, P1 | pendiente |
| T1 | tester | Opus · high | K1 | rojo | — | ∥ T2, T3, T5 | pendiente |
| T2 | tester | Opus · high | K1 | rojo | — | ∥ T1, T3, T5 | pendiente |
| T3 | tester | Opus · high | K2, P1 | rojo | — | ∥ T1, T2, T5, B1 | pendiente |
| T5 | tester | Opus · high | K1 | ocultos | — | ∥ T1, T2, T3 | pendiente |
| B1 | backend | Opus · medium | T1, T2 | verde | — | ∥ T3, F1, F2 | pendiente |
| F1 | frontend | Opus · high | T3 | verde | — | ∥ B1 | pendiente |
| F2 | frontend | Sonnet · high | F1, P1 | verde | — | ∥ B1, D1, A1 | pendiente |
| D1 | devops | Haiku · medium | B1 | — | — | ∥ A1, F2 | pendiente |
| A1 | adversario | Opus · high | B1, F1 | — | sí | ∥ D1, F2 | pendiente |
| C1 | backend o frontend | Sonnet · high | A1, F2 | verde | — | no | pendiente |
| V1 | tester | Opus · high | C1, D1 | — | — | no | pendiente |
| R1 | arquitecto | Opus · high | V1 | — | — | no | pendiente |
| D2 | devops | Haiku · medium | R1 | — | — | no | pendiente |

## Preparación

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `valores.md` («Textos en la app»), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 02e, 20b, 24 y 25
Escribe en: `docs/diseno/`
Hacer: los estados que lista cada pantalla, con los textos de `valores.md`. «Ventas por revisar» e «Ingreso» también a 360×640, con el botón a la vista. Botones de 48 o más. En 32, la frase nueva de la pregunta.
Hecho cuando: están la fuente, la imagen y su fila en el README, y «Pantallas que faltan» ya no nombra las ventas marcadas.

### K1 · Aplicar el contrato
Contexto: `contrato/`, `plan.md` («Dónde puede chocar»)
Escribe en: lo que hacen estos comandos; `infra/ci/base-mutantes`
Hacer: anotar en `base-mutantes` el commit anterior; `git apply --3way docs/specs/014-ventas-marcadas/contrato/esqueleto.patch`, conservando las dos partes donde choque; en `api/`, `cargo run -p servidor -- openapi`, y luego `npm run generar`. Si el 0012 ya está usado, la migración toma el siguiente.
Hecho cuando: `cargo clippy -p servidor -- -D warnings` limpio, y en `cliente/openapi.json` está todo lo de `contrato/openapi.json` y no falta nada de la 010 a la 013. Las pruebas de `datos` no compilan hasta T1.

### K2 · El cliente
Contexto: `cliente/src/acceso.ts`, `cliente/openapi.json`
Escribe en: `cliente/src/acceso.ts`
Hacer: exportar `VentasMarcadas`, `VentaMarcada`, `Motivo` y `Revisadas`. No hay códigos nuevos.
Hecho cuando: `npm run tipos` en verde.

## Pruebas en rojo

### T1 · Dominio y datos
Contexto: la tabla del final, `plan.md` («sonda»), `api/crates/{dominio,datos}/src/`, `api/crates/datos/{migrations,tests}/`
Escribe en: `api/crates/{dominio,datos}/tests/`
Hacer: `Relojes` y `situar` con las dos tablas y sus bordes al milisegundo, y los números más lejanos del contrato. CA-6, CA-7, CA-9 a CA-13 y la migración de CA-15 contra las firmas. Primero el montaje de la tabla del final.
Hecho cuando: todo compila, cada prueba nueva falla por su `todo!()` o por lo que falta, e informas cuáles viejas cambiaron y por qué.

### T2 · Servidor
Contexto: `contrato/openapi.json`, la tabla del final, `api/crates/servidor/{src,tests}/`, ataques de `spec.md`
Escribe en: `api/crates/servidor/tests/`
Hacer: CA-1 a CA-15 por la ruta, menos lo que solo se ve en la base. CA-2 repite cada fila con los cinco motivos. CA-5 recorre `openapi.json`, no una lista a mano, y fía. CA-14 se llama `pesada_…`. Sus casos en aislamiento.
Hecho cuando: todo compila, cada prueba nueva falla por lo que falta, e informas cuáles viejas cambiaron y por qué.

### T3 · App
Contexto: `docs/diseno/` de P1, `plan.md` («Contratos» y «Pantallas»), `app/src/{acceso,ventas}/`, sus `tests/`
Escribe en: `app/src/**/*.test.{ts,tsx}`, `app/src/**/tests/`, `app/src/tests/`
Hacer: CA-16 a CA-26. El servidor simulado acepta el token cerrado sin dar datos, y pierde la respuesta después de guardar. CA-17 corta tras cada operación de `ventas.db`. CA-22, con todos los textos de la tabla. CA-26 parte de un `pases` sin bodega.
Hecho cuando: cada prueba nueva falla porque falta su función, su pantalla o su texto.

### T5 · Escenarios reservados
Contexto: `docs/02-requerimientos.md` (RF-006, 087, 088 y 091; S2 y S4), `contrato/`
Escribe en: la rama de la metodología para los escenarios reservados
Hacer: de 3 a 6 por la ruta: una semana de una bodega en Básico que alterna dos celulares, uno mal puesto en hora y otro perdido, con ventas de todos los medios. Que ninguno repita los casos de `spec.md`.
Hecho cuando: compilan y nadie más conoce su contenido.

## Implementación

### B1 · Dominio, datos y servidor
Contexto: `valores.md`, `plan.md`, `api/crates/{dominio,datos,servidor}/src/`, ADR 0006 a 0008
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()`, usar `momento` en lugar de la cuenta de la consulta, y que vender pida quién entrega. El uso de una sesión y el mensaje de su cierre siguen en un solo lugar, el de la 013. Sin tocar firmas, migración ni anotaciones de OpenAPI.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### F1 · Cliente y lo que no es pantalla
Contexto: `plan.md` («Contratos»), `valores.md` («En el celular»), `app/src/{acceso,ventas}/`
Escribe en: `cliente/src/acceso.ts`, `app/src/acceso/*.ts`, `app/src/ventas/*.ts`
Hacer: la entrega con el envío que ya existe, `pases`, las marcadas, los textos y el código desconocido.
Hecho cuando: pasan sus pruebas de T3, y lint.

### F2 · Pantallas
Contexto: `docs/diseno/` de P1 (fuente e imagen), `plan.md` («Pantallas»), `app/src/app/ventas/index.tsx`
Escribe en: `app/src/app/{marcadas,ingreso,por-enviar,inicio,celulares}.tsx`, `app/src/app/ventas/index.tsx`, `app/src/ventas/*.tsx`
Hacer: «Ventas por revisar», las dos entradas, la tarjeta de «Ingreso» y «Ventas por enviar» sin sesión. En las listas, separador en lugar de `gap`.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde y `npx expo export --platform android` termina.

### D1 · Entorno
Contexto: `.github/workflows/nivel-2.yml`, `README.md`, los pasos de la 013
Escribe en: `.github/`, `README.md`
Hacer: en nivel-2, con la bodega inventada: cerrar un celular, enviarle una venta con su token (201 y `productos` vacío), verla en las marcadas, revisar y que quede en 0. En README, cómo probarlo con dos navegadores.
Hecho cuando: los pasos nuevos pasan con `docker compose` desde cero.

## Control

### A1 · Ataque
Contexto: el de su ficha; módulos «Cola sin internet» y «Acceso y sesiones»
Escribe en: `api/crates/*/tests/adversarial_*.rs`, `app/src/ventas/adversarial*.test.ts`
Hacer: unas 15 pruebas, primero sin leer el código, empezando por lo que «Agrega» `spec.md`. Tres metas: que un token cerrado lea algo, que una venta se pierda o entre dos veces, y que una rara no llegue al dueño.
Hecho cuando: cada hallazgo se repite y tiene su fila para `HALLAZGOS.md`.

### C1 · Corregir hallazgos
Contexto: las filas de A1 y sus pruebas
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, o `app/` si el hallazgo es de ahí
Hacer: el cambio mínimo. Sin hallazgos, se omite. Lo corregido lo revisa otro agente. Segunda ronda de A1 solo si hubo medios o altos.
Hecho cuando: toda la suite en verde.

### V1 · Verificar
Contexto: `spec.md`, los escenarios de T5
Escribe en: `resultados.md`; al final, los reservados pasan a `api/crates/*/tests/`
Hacer: evidencia de cada criterio, reservados, cobertura por archivo (90 % o más), mutantes (80 % o más) y capturas comparadas con el diseño, también a 360×640. Una base y una app de la 013, actualizadas. En la versión web, contra el servidor real: vender sin señal, cerrar ese celular desde otro, y ver que entrega y que el dueño lo ve.
Hecho cuando: ningún criterio queda sin comando y salida, o sin su fila de R1.

### R1 · Revisión final
Contexto: el diff completo desde `infra/ci/base-mutantes`, `spec.md`, `resultados.md`
Escribe en: `docs/`
Hacer: revisar horas, token cerrado, marcas y nombres. En `03-arquitectura.md`, `ventas`, `bodegas` y «Si algo no cuadra»; en el ADR 0006, quitar «Falta» y sus dos «(014)»; en el 0008, qué puede un token cerrado y que cambiar el PIN lo corta; la frase en `valores.md` de la 013; `04-backlog.md`, ataques nuevos y `POR-PROBAR.md`.
Hecho cuando: aprobada, o devuelta con la lista exacta de cambios.

### D2 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`
Escribe en: `docs/specs/`
Hacer: `cierre.md`, fila en `METRICAS.md` y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Pruebas de specs anteriores que cambian

Salen de correr la suite de la 009 con el prototipo. Las que traigan la 010 a la 013 cambian por lo mismo.

| Qué | Por qué | Tarea |
| --- | --- | --- |
| **Montaje**, `datos/tests/comun/ventas.rs` | `Venta` lleva `momento`. Y `venta()` vende hace 4 minutos, no 10: si no, lo contado al sembrar la marca. Con esto, unas 50 pruebas quedan como estaban | T1 |
| **Montaje**, `servidor/tests/comun/mod.rs` (`sesion`) y los que atrasan `bodegas.creada_en` | La sesión también empezó hace 30 días | T2 |
| `DESCUADRES` y `VENTAS_QUE_NO_CUADRAN` | Las dos marcas nuevas; en `datos/tests/base_lista.rs`, dos ventas a las que les cambian la hora a mano | T1 y T2 |
| `datos/tests/adversarial_permisos.rs` | `bodegas.revisadas_hasta` y `ventas.cierre` | T1 |
| `datos/tests/base_ventas.rs`: `ca_08_la_hora_sale_de…` y `ca_08_las_horas_imposibles…` | El límite ya no es la creación de la bodega, y la hora llega hecha: sus casos pasan a `dominio` | T1 |
| `servidor/tests/base_ventas.rs`: `ca_08_la_hora_que_vale` · `base_dos_celulares.rs` · `base_escenarios_006.rs`, `la_quincena_del_aceite` | Contaron y después llegó una venta de antes: ahora lo dice su marca. Horas y montos no cambian | T2 |
| `servidor/tests/base_aislamiento.rs` y `base_costos.rs` | Dos rutas sin caso, y vender acepta un token cerrado | T2 |
| Las que migran una base vieja y comparan fotos (13, en `datos` y `servidor`) | Dos columnas más: `cierre`, vacía, y `revisadas_hasta`, 0 | T1 y T2 |
| `datos/tests/base_migracion.rs`, `ca_14_…008…`, y `servidor/tests/base_escenarios_009.rs`, `lo_vendido_antes_de_actualizar` | Venden con el código de hoy sobre la base de la 008: se siembra a mano | T1 y T2 |
| En la app: el servidor simulado, y las que esperan que una cola con `sesion_cerrada` no se envíe hasta volver a entrar | Ahora se entrega | T3 |

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Celular cerrado | Vender en modo avión, cerrarlo desde el otro, quitar el modo avión: ¿dice que está enviando? ¿Llegan al otro celular? |
| Plan Básico | Alternar dos celulares, vendiendo sin señal en los dos |
| Hora mal puesta | Adelantar la hora un día, vender y mirar «Ventas por revisar»: ¿se entiende? |
| Contar y que llegue tarde | Vender sin señal en uno, contar en el otro, dar señal: ¿se entiende qué hacer? |
| Revisar | ¿Se nota el aviso en «Inicio»? ¿Está claro qué hace «Ya revisé las 3»? |
| Letra grande y lector de pantalla | Las tarjetas y el botón se leen completos |
