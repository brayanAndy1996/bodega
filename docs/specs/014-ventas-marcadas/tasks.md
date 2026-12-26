# 014 · Tareas

Empieza cuando la 013 esté cerrada. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(014): …`. Pruebas de la app con `--maxWorkers=2`, y un proceso pesado a la vez.

**El esqueleto está hecho sobre `c47030a`** (013 cerrada) y calza con todo lo que siga sin cambiar `api/`. Compila; las pruebas de `datos`, no hasta T1.

**Quién escribe qué lo exige el control de carpetas**: `contratos/`, solo el arquitecto, y ya viene en el esqueleto; `cliente/` y `app/`, frontend; `api/` sin `contratos/` ni pruebas, backend; pruebas, tester o adversario. Los generados se cambian con su comando. `git apply` solo lo corre el orquestador.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K0 | arquitecto | Opus · medium | 013 cerrada | — | — | ∥ P1 | hecha |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F2 | hecha |
| K1 | orquestador | — | 013 cerrada | — | — | ∥ P1 | hecha |
| K2 | frontend | Sonnet · low | K1 | — | — | ∥ T1, T2, T5, P1 | hecha |
| T1 | tester | Opus · high | K1 | rojo | — | ∥ T2, T3, T5 | hecha |
| T2 | tester | Opus · high | K1 | rojo | — | ∥ T1, T3, T5 | hecha |
| T3 | tester | Opus · high | K2, P1 | rojo | — | ∥ T1, T2, T5, B1 | hecha |
| T5 | tester | Opus · high | K1 | ocultos | — | ∥ T1, T2, T3 | hecha |
| B1 | backend | Opus · medium | T1, T2 | verde | — | ∥ T3, F1, F2 | hecha |
| F1 | frontend | Opus · high | T3 | verde | — | ∥ B1 | hecha |
| F2 | frontend | Sonnet · high | F1, P1 | verde | — | ∥ B1, D1, A1 | hecha |
| D1 | devops | Haiku · medium | B1 | — | — | ∥ A1, F2 | hecha |
| A1 | adversario | Opus · high | B1, F1 | — | sí | ∥ D1, F2 | hecha |
| P2 | quien dibuja | Opus · high | A1 | — | — | ∥ C1 | en curso |
| C1 | backend o frontend | Sonnet · high | A1, F2 | verde | — | no | en curso |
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
Contexto: `contrato/`
Escribe en: lo que hacen estos comandos; `infra/ci/base-mutantes`
Hacer: anotar en `base-mutantes` el commit anterior; `git apply --3way docs/specs/014-ventas-marcadas/contrato/esqueleto.patch`; en `api/`, `cargo run -p servidor -- openapi`, y luego `npm run generar`. Si el 0012 ya está usado, la migración toma el siguiente.
Hecho cuando: calza entero, `cargo clippy -p servidor -- -D warnings` limpio y `cliente/openapi.json` es idéntico a `contrato/openapi.json`.

### K2 · El cliente
Contexto: `cliente/src/acceso.ts`, `cliente/openapi.json`
Escribe en: `cliente/src/acceso.ts`
Hacer: exportar `VentasMarcadas`, `VentaMarcada`, `Motivo` y `Revisadas`. No hay códigos nuevos.
Hecho cuando: `npm run tipos` en verde.

## Pruebas en rojo

### T1 · Dominio y datos
Contexto: la tabla del final, `plan.md` («sonda»), `api/crates/{dominio,datos}/src/`, `api/crates/datos/{migrations,tests}/`
Escribe en: `api/crates/{dominio,datos}/tests/`
Hacer: `Relojes` y `situar` con las dos tablas y sus bordes al milisegundo, y los números más lejanos del contrato. CA-6, CA-7 (con la tabla de «De qué sesión es una venta»), CA-9 a CA-13 y la migración de CA-15 contra las firmas. Primero el montaje de la tabla del final.
Hecho cuando: todo compila, cada prueba nueva falla por su `todo!()` o por lo que falta, e informas cuáles viejas cambiaron y por qué.

### T2 · Servidor
Contexto: `contrato/openapi.json`, la tabla del final, `api/crates/servidor/{src,tests}/`, ataques de `spec.md`
Escribe en: `api/crates/servidor/tests/`
Hacer: CA-1 a CA-15 por la ruta, menos lo que solo se ve en la base. CA-2 repite cada fila con los cinco motivos; `retirado` se pone a mano. CA-8 cierra por el mismo servidor y por otro. CA-5 recorre `openapi.json`, no una lista a mano, y fía. CA-14 se llama `pesada_…`. Sus casos en aislamiento.
Hecho cuando: todo compila, cada prueba nueva falla por lo que falta, e informas cuáles viejas cambiaron y por qué.

### T3 · App
Contexto: `docs/diseno/` de P1, `plan.md` («Contratos» y «Pantallas»), `app/src/{acceso,ventas}/`, sus `tests/`
Escribe en: `app/src/**/*.test.{ts,tsx}`, `app/src/**/tests/`, `app/src/tests/`
Hacer: CA-16 a CA-26. El servidor simulado acepta el token cerrado sin dar datos, y pierde la respuesta después de guardar. CA-17 corta tras cada operación de `ventas.db`. CA-22, con todos los textos de la tabla. CA-26 parte de un `pases` sin bodega. Que la entrega no borre una venta a medias, y que «Ventas por enviar» abierta con sesión vaya a «Ingreso» al cerrarse.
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
Hacer: la entrega con el envío que ya existe, `pases`, las marcadas, los textos, la frase de `celulares.ts` y el código desconocido.
Hecho cuando: pasan sus pruebas de T3, y lint.

### F2 · Pantallas
Contexto: `docs/diseno/` de P1 (fuente e imagen), `plan.md` («Pantallas»), `app/src/app/ventas/index.tsx`
Escribe en: `app/src/app/{marcadas,ingreso,por-enviar,inicio,ajustes}.tsx`, `app/src/app/ventas/index.tsx`, `app/src/ventas/*.tsx`
Hacer: «Ventas por revisar», las dos entradas, la tarjeta de «Ingreso» y «Ventas por enviar» sin sesión. En las listas, separador en lugar de `gap`.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde y `npx expo export --platform android` termina.

### D1 · Entorno
Contexto: `.github/workflows/nivel-2.yml`, `README.md`, los pasos de la 013
Escribe en: `.github/`, `README.md`
Hacer: en nivel-2, con la bodega inventada: cerrar un celular, enviarle una venta con su token (201 y `productos` vacío), verla en las marcadas, revisar y que quede en 0. En README, cómo probarlo con dos celulares, y en «Cómo ver y cerrar tus celulares», que las ventas que falten se envían solas.
Hecho cuando: los pasos nuevos pasan con `docker compose` desde cero.

## Control

### A1 · Ataque
Contexto: el de su ficha; módulos «Cola sin internet» y «Acceso y sesiones»
Escribe en: `api/crates/*/tests/adversarial_*.rs`, `app/src/ventas/adversarial*.test.ts`
Hacer: unas 15 pruebas, primero sin leer el código, empezando por lo que «Agrega» `spec.md`. Tres metas: que un token cerrado lea algo, que una venta se pierda o entre dos veces, y que una rara no llegue al dueño.
Hecho cuando: cada hallazgo se repite y tiene su fila para `HALLAZGOS.md`.

### P2 · Dibujar la bienvenida con ventas por enviar
Contexto: `plan.md` («Pantallas», Bienvenida), `valores.md` («Ingreso y bienvenida»), `docs/diseno/generar/spec_014.py`, 01b y 20c
Escribe en: `docs/diseno/`
Hacer: 01c en sus dos estados, uno a 360×640, con las piezas de 20c. Lo demás del ataque usa piezas ya dibujadas.
Hecho cuando: están la fuente, las imágenes y su fila en el README, «por revisar por el usuario».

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
Hacer: revisar horas, token cerrado, marcas y nombres. En `03-arquitectura.md`, `ventas`, `bodegas` y «Si algo no cuadra»; en el ADR 0006, quitar «Falta» y sus dos «(014)»; en el 0008, qué puede un token cerrado, `apartada_en` y que cambiar el PIN lo corta; en `valores.md` de la 013, la frase, y que vender ya no da 401 con la sesión cerrada; en `04-backlog.md`, además de lo que sigue, quitar de «Lo que la 013 deja listo» que un código desconocido no cuenta como rechazo en la cola; ataques nuevos y `POR-PROBAR.md`.
Hecho cuando: aprobada, o devuelta con la lista exacta de cambios.

### D2 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`
Escribe en: `docs/specs/`
Hacer: `cierre.md`, fila en `METRICAS.md` y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Pruebas de specs anteriores que cambian

Son **todas** las que fallaron al correr las suites enteras con el prototipo sobre `c47030a`: 44 de 986 en Rust y 55 de 7 481 en la app. Sin el montaje de las dos primeras filas, en Rust fallan 153. Cada una se detuvo en su primer error: al ajustarla puede salir otro por lo mismo.

| Qué | Por qué | Tarea |
| --- | --- | --- |
| **Montaje**, `datos/tests/comun/ventas.rs` | `Venta` lleva `momento`: no compila hasta T1. Y `venta()` vende hace 4 minutos, no 10: si no, lo contado al sembrar la marca | T1 |
| **Montaje**, `servidor/tests/comun/mod.rs` (`sesion`), los 16 archivos que atrasan `bodegas.creada_en` y `base_escenarios_{006,008,009,010}.rs` | La sesión empieza cuando se creó la bodega, y se atrasa con ella | T2 |
| `DESCUADRES` y `VENTAS_QUE_NO_CUADRAN` | Las dos marcas nuevas, contadas desde los conteos (`plan.md`, «sonda») | T1 y T2 |
| `datos` (2): `base_lista.rs`, `ca_05_tres_ventas_de_la_mas_nueva…` y `ca_09_una_venta_se_ve…` | Les cambian la hora a mano y quedan antes de un conteo | T1 |
| `datos` (3): `adversarial_permisos.rs`, `los_permisos_son…`; `base_ventas.rs`, `ca_08_la_hora_sale_de…` y `ca_08_las_horas_imposibles…` | Permisos nuevos. La hora llega hecha y el límite es la sesión: sus casos pasan a `dominio` | T1 |
| `datos` (2): `base_fiar.rs`, `ca_02_ca_05_la_tabla_de_lucia` y `ca_05_la_cuenta_lleva_la_hora…` | Contaron y después llegó un fiado de antes: lo dice su marca | T1 |
| `servidor` (5): `base_ventas.rs`, `ca_08_la_hora_que_vale`; `base_fiados.rs`, `ca_05_una_atrasada…`; las dos de `base_dos_celulares.rs`; `base_escenarios_006.rs`, `la_quincena_del_aceite` | Lo mismo. Horas y montos no cambian | T2 |
| `servidor` (4): las `ca_08_…` de `base_aislamiento.rs` | Dos rutas sin caso | T2 |
| `servidor`, de la 013 (6): `base_cerrar_celular.rs`, `ca_12_el_motivo_solo…`, `ca_13_cerrar_un_celular_que_esta_enviando` y `ca_13_la_venta_ya_estaba…`; `adversarial_celulares.rs`, `lo_que_estaba_en_la_fila…` y `una_venta_que_ya_esperaba…`; `base_escenarios_013.rs`, `el_celular_que_aparecio` | Esperan 401 al vender con el token cerrado. Ahora entrega: 201 o 200, `productos` vacío. **Todo lo demás que comprueban sigue en 401 y no se afloja** | T2 |
| Fotos al migrar, en `datos` (11): 8 de `base_migracion.rs` y `migrar_con_una_venta_…` en `adversarial_{por_kilo,anular,fiar}.rs` | Dos columnas más: `cierre`, vacía, y `revisadas_hasta`, 0 | T1 |
| Lo mismo en `servidor` (11): `…migrar…` en `base_{productos,stock,ventas,por_kilo,anulacion,fiados,pagos_reglas,cerrar_celular}.rs`; `adversarial_ventas.rs`, `vender_con_lo_raro…`; `base_escenarios_008.rs`, `el_dia_que_se_actualiza`; `base_escenarios_009.rs`, `lo_vendido_antes_de_actualizar` | Lo mismo | T2 |
| **App, montaje**: `acceso/tests/apoyo.ts` | Dos operaciones, y vender con el token cerrado entra sin dar datos | T3 |
| App (38): `acceso/pases.test.tsx` (24), `cierre-guardado.test.ts` (12), `pantallas.test.tsx` y `cambiar-pin.test.tsx` | `pases` lleva la bodega. En `cierre-guardado`, además, la cola sale desde «Ingreso» y el cierre se sabe por la lista, no por la venta | T3 |
| App (9): `acceso/medidas-celulares.test.tsx` (8) y `celulares-pantalla.test.tsx`; el texto está en `tests/pantallas-celulares.ts` | La frase de la pregunta | T3 |
| App (3): `acceso/adversarial-celulares.test.tsx`, dos de «la venta que se hace mientras lo cierran» y «Salir» con una por enviar | La venta sale sin volver a entrar, una vez | T3 |
| App (3): `clientes/cliente.test.ts` y `ventas/fiado.test.ts`, el fiado sin `cliente`; `ventas/cliente.test.ts`, `CA-32`, el código que no está en el contrato | Sin `cliente` también entró; y vale como `venta_invalida` | T3 |
| App (2): `acceso/sesion.test.tsx`, `CA-13`; `ventas/inicio.test.tsx`, `CA-28` | «Inicio» pide también las marcadas; y la que ya estaba en las cuentas no suma en «no entraron» | T3 |

No falló porque el prototipo no abría esa pantalla sin sesión, y cambia igual: `ventas/por-enviar.test.tsx`, «un enlace sin sesión va a la bienvenida…» (T3).

`adversarial_celulares.rs`, `el_409_no_regala_intentos…`, **falla a veces ya en `c47030a`** (1 de 12): su limpieza se cruza con el servidor y PostgreSQL corta una de las dos. No es de esta spec.

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Celular cerrado | Vender en modo avión, cerrarlo desde el otro, quitar el modo avión: ¿dice que está enviando? ¿Llegan al otro celular? |
| Plan Básico | Alternar dos celulares, vendiendo sin señal en los dos |
| Hora mal puesta | Adelantar la hora un día, vender y mirar «Ventas por revisar»: ¿se entiende? |
| Contar y que llegue tarde | Vender sin señal en uno, contar en el otro, dar señal: ¿se entiende qué hacer? |
| Revisar | ¿Se nota el aviso en «Inicio»? ¿Está claro qué hace «Ya revisé las 3»? |
| Letra grande y lector de pantalla | Las tarjetas y el botón se leen completos |
