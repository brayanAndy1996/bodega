# 019 · Tareas

Empieza cuando la 018 esté cerrada: las dos cambian «Producto nuevo» y las dependencias. P1 no espera. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(019): …`. Pruebas de la app con `--maxWorkers=2`, y un proceso pesado a la vez.

**El esqueleto está hecho sobre `3d294f4`** y no trae pruebas ni `cliente/`. Las tres rutas dan 400 y 401, y con una sesión llegan a un `todo!()`; el JPEG todavía da 400, porque `recibir_cuerpo` exige `{`. Hasta B1 el servidor arranca sin `FOTOS_CARPETA`; desde B1, no: B1, I1 y lo de T2 se suben juntos. Tras K1 no compilan las pruebas de `datos` ni las de `servidor`, hasta T1 y T2.

**Las fotos de prueba se generan con código.** Ninguna de verdad entra al repositorio: es público, y pueden llevar una ubicación.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F2 | hecha |
| K0 | arquitecto | Opus · medium | 018 programada | — | — | ∥ P1 | hecha |
| K1 | orquestador | — | K0, 018 cerrada | — | — | no | pendiente |
| K2 | frontend | Sonnet · low | K1 | — | — | ∥ T1, T2, T5 | pendiente |
| T1 | tester | Opus · high | K1 | rojo | — | ∥ T2, T3, T5 | pendiente |
| T2 | tester | Opus · high | K1 | rojo | — | ∥ T1, T3, T5 | pendiente |
| T3 | tester | Opus · high | K2, P1 | rojo | — | ∥ T1, T2, T5, B1 | pendiente |
| T5 | tester | Opus · high | K1 | ocultos | — | ∥ T1, T2, T3 | pendiente |
| B1 | backend | Opus · medium | T1, T2 | verde | — | ∥ T3, F1, F2, I1 | pendiente |
| I1 | devops | Sonnet · medium | K1 | — | — | ∥ B1, F1, F2 | pendiente |
| F1 | frontend | Opus · medium | T3 | verde | — | ∥ B1, I1 | pendiente |
| F2 | frontend | Sonnet · high | F1, P1 | verde | — | ∥ B1, I1, A1 | pendiente |
| A1 | adversario | Opus · high | B1, F1 | — | sí | ∥ F2 | pendiente |
| C1 | backend o frontend | Sonnet · high | A1, F2 | verde | — | no | pendiente |
| V1 | tester | Opus · high | C1, I1 | — | — | no | pendiente |
| R1 | arquitecto | Opus · high | V1 | — | — | no | pendiente |
| D1 | devops | Haiku · medium | R1 | — | — | no | pendiente |

## Preparación

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `valores.md` («Textos en la app» y «Dónde se ve»), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 11, 11f, 03b, 09g, 10f, 02j y 03d
Escribe en: `docs/diseno/`
Hacer: los 13 estados. Donde haría falta una foto, una de `iconos/` sobre un fondo liso, para no usar fotos ajenas. Si algo no cabe, avisar antes de cambiar un texto.
Hecho cuando: están la fuente, la imagen y su fila en el README.

### K0 · El esqueleto
Contexto: `plan.md` («Contratos» y «Dependencias»), `contrato/openapi.json`, `api/crates/` y `app/package.json` de ese momento
Escribe en: `docs/specs/019-fotos/contrato/`, desde un clon temporal
Hacer: `esqueleto.patch`: tipos, cinco códigos con su mensaje, migración, rutas, firmas con `todo!()`, `Ajustes.archivos`, las dos filas, las dependencias con sus archivos de versiones y los permisos en `app.json`. Correr las dos suites y completar la tabla del final. Si lo programado difiere de esta spec, corregirla antes.
Hecho cuando: calza con `git apply --3way`, y clippy de `servidor` y `cargo deny check` están limpios.

### K1 · Aplicar el contrato
Contexto: `contrato/`
Escribe en: lo que hacen estos comandos; `infra/ci/base-mutantes`
Hacer: anotar en `base-mutantes` el commit anterior; `git apply --3way docs/specs/019-fotos/contrato/esqueleto.patch`; en `api/`, `cargo run -p servidor -- openapi`; luego `npm install` y `npm run generar`.
Hecho cuando: `cliente/openapi.json` tiene las tres operaciones y no falta nada de antes. `npm run tipos` queda en rojo hasta K2: faltan cinco códigos en `acceso.ts`.

### K2 · El cliente
Contexto: `cliente/src/acceso.ts`, `cliente/openapi.json`
Escribe en: `cliente/src/acceso.ts`
Hacer: los cinco códigos en `CODIGOS` y `foto` en `esProducto`, que puede faltar. Nada más.
Hecho cuando: `npm run tipos` en verde.

## Pruebas en rojo

### T1 · Imagen, disco y datos
Contexto: la tabla del final, `plan.md` («Contratos» y «Ojo»), `api/crates/{datos,servidor}/{src,tests}/`
Escribe en: `api/crates/{dominio,datos,servidor}/tests/`
Hacer: CA-2 y CA-3 sobre `rehacer`; `Carpeta` en una carpeta temporal, con sus permisos; CA-4, CA-5 y CA-12 en `datos`; y que `mb_tienda` no pueda crear un producto con foto. Los JPEG raros se arman byte a byte en la prueba. Lo suyo de la tabla. Además, los 4 casos sin prueba de la 018 (`HALLAZGOS.md`): `sumar` y `trae_marcado` en `nombre_de_fuera.rs`, `tomar` en `cupo.rs` (la bodega que cumple 24 horas con preguntas de hace menos de un minuto) y el `Drop` de `Pregunta` en `servidor/src/nombres.rs`; se comprueba cada uno poniendo el error a mano en una copia.
Hecho cuando: todo compila y cada prueba nueva falla por su `todo!()` o por lo que falta.

### T2 · Servidor
Contexto: `contrato/openapi.json`, `plan.md` («Ojo»), `api/crates/servidor/tests/`, ataques de `spec.md`
Escribe en: `api/crates/servidor/tests/`
Hacer: CA-1 a CA-14 por la ruta. `Archivos` simulado en `comun`: en memoria, y capaz de fallar, llenarse o congelarse en el paso que se le diga; así se corta CA-8. Un envío lento, por una conexión de verdad, recibe su 401 y su 422. CA-9, CA-10 y CA-13 se llaman `pesada_…`. Sus casos de aislamiento. Lo suyo de la tabla.
Hecho cuando: todo compila, cada prueba nueva falla por lo que falta e informas cuáles viejas cambiaron y por qué.

### T3 · App
Contexto: `docs/diseno/` de P1, `plan.md` («Contratos» y «Ojo»), `valores.md`, `app/src/productos/`, `app/src/tests/`, `app/src/**/tests/`
Escribe en: `app/src/**/*.test.{ts,tsx}`, `app/src/**/tests/`, `app/src/tests/`
Hacer: CA-15 a CA-24. Simulados: cámara que toma, selector, achicador y archivos en memoria, y un servidor que guarda fotos y pierde respuestas. CA-20 cuenta pedidos y repintadas con 3 000 filas. CA-21 mata la app en cada paso, como en `clientes/salir-con-pago.test.ts`. CA-23, con el módulo que lanza al cargarse. Lo suyo de la tabla.
Hecho cuando: cada prueba nueva falla porque falta su función, su pantalla o su texto.

### T5 · Escenarios reservados
Contexto: `docs/02-requerimientos.md` (RF-012, RNF-05), `contrato/`
Escribe en: la rama de la metodología para los escenarios reservados
Hacer: de 3 a 6 por la ruta: una bodega que en una semana pone, cambia, repite y quita fotos desde varios celulares, con cortes, un celular cerrado y una bodega vecina. Al final se compara la carpeta con la base. Que ninguno repita los casos de `spec.md`.
Hecho cuando: compilan y nadie más conoce su contenido.

## Implementación

### B1 · Servidor
Contexto: `valores.md`, `plan.md`, ADR 0007 y 0013, `api/crates/servidor/src/{lib,filas,pines,resumen,productos}.rs`, `api/crates/datos/src/productos.rs`
Escribe en: `api/crates/{datos,servidor}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()`. El orden de «Poner, paso a paso», con un solo límite de espera para sus filas. Al tomar el turno se mira otra vez la sesión (`ya_no_puede`). Lo del disco va con `spawn_blocking` y su turno adentro. Un fallo de disco deja una línea en el registro: qué paso y la clase de error, sin rutas.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### I1 · Contenedor y GitHub
Contexto: `infra/`, `.github/workflows/{nivel-2,apk}.yml`, `README.md`, `valores.md` («En el disco»)
Escribe en: `infra/`, `.github/`, `README.md`
Hacer: en la imagen, `/fotos` de `servidor` con `0700`; en `docker-compose.yml`, el volumen `fotos` ahí y `FOTOS_CARPETA`. En nivel-2, con una bodega inventada: poner una foto generada, recrear el contenedor, verla, y que otra bodega reciba 404. En `apk.yml`, sumar `RECORD_AUDIO` y `READ_MEDIA_`; `LOCATION` ya está. `READ_EXTERNAL_STORAGE`, hasta Android 12, viene de la plantilla de Expo desde antes: no se mira. README: cómo probarlo e instalar otra vez la app.
Hecho cuando: los pasos nuevos pasan con `docker compose` desde cero y sobre los volúmenes de la 018.

### F1 · Lo que no es pantalla
Contexto: `plan.md` («Contratos» y «Ojo»), `valores.md` («En el celular»), `cliente/src/acceso.ts`, `app/src/productos/{catalogo,recados}.ts`, `app/src/etiquetas/compartir.ts` (carga con `import()`)
Escribe en: `cliente/src/acceso.ts`, `app/src/fotos/*.ts`, `app/src/productos/{catalogo,recados}.ts`
Hacer: las tres llamadas, `reducir`, las guardadas con su fila de a 2, y borrarlas en `borrarCatalogo`. El JPEG va con `bodySerializer` que no lo toca, y vuelve con `parseAs: 'arrayBuffer'`.
Hecho cuando: pasan sus pruebas de T3, y lint.

### F2 · Pantallas
Contexto: `docs/diseno/` de P1 (fuente e imagen), `app/src/app/escanear.tsx` (cámara y permisos), `app/src/productos/{Formulario,Ilustracion,TarjetaProducto}.tsx`
Escribe en: `app/src/app/`, `app/src/fotos/*.tsx`, `app/src/productos/{Formulario,TarjetaProducto}.tsx`, `app/src/acceso/Iconos.tsx`
Hacer: «Foto», la caja del formulario y `FotoDeProducto` en los lugares de «Dónde se ve». Lo de la cámara que sirva para las dos pantallas se comparte. Si la foto no entró, el formulario ya tiene la `edicion` del producto guardado. Mirar cada estado a 360 × 640. En «Lo más vendido», la foto y el dibujo bajan de 50 a 44, para no tocar el «+» (02k). En «Inicio», «Mantequilla» mide 84 y se parte (hallazgo de la 017): que la columna de la cuadrícula le dé ese ancho a 360 y a 390, quitando hueco entre columnas o margen, sin bajar la letra de 14. En «Productos» y «Escanear», el precio baja de renglón si no entra al lado del nombre: «Acondicionador» con S/ 99999.99 a 360 (hallazgo de la 018).
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde y `npx expo export --platform android` termina.

## Control

### A1 · Ataque
Contexto: el de su ficha; módulo «Acceso y sesiones» y los ataques que «Agrega» `spec.md`
Escribe en: `api/crates/*/tests/adversarial_fotos.rs`, `app/src/fotos/adversarial*.test.ts`
Hacer: unas 15 pruebas, primero sin leer el código. Cuatro metas: ver o cambiar la foto de otra bodega; guardar algo que no sea solo la imagen; llenar el disco o frenar las ventas; y dejar un producto con una foto que no existe, o un archivo que nadie borra.
Hecho cuando: cada hallazgo se repite y tiene su fila para `HALLAZGOS.md`.

### C1 · Corregir hallazgos
Contexto: las filas de A1 y sus pruebas
Escribe en: `api/crates/{datos,servidor}/src/`, o `app/src/` si el hallazgo es de ahí
Hacer: el cambio mínimo. Sin hallazgos, se omite. Lo corregido lo revisa otro agente. Segunda ronda de A1 solo si hubo medios o altos.
Hecho cuando: toda la suite en verde.

### V1 · Verificar
Contexto: `spec.md`, `docs/diseno/` de P1, los escenarios de T5
Escribe en: `resultados.md`, `docs/specs/POR-PROBAR.md` (lo de abajo); al final, los reservados pasan a `api/crates/*/tests/`
Hacer: evidencia de cada criterio, reservados con toda la suite, cobertura por archivo (90 % o más), mutantes (80 % o más), y errores a mano en las cuatro consultas de fotos: los mutantes no tocan SQL. Con el servidor real, matarlo en cada paso de «poner», y leer un archivo guardado con otro programa que muestre datos ocultos. Capturas de los 13 estados contra el diseño.
Hecho cuando: ningún criterio queda sin comando y salida, y «App para instalar» sale en verde en GitHub.

### R1 · Revisión final
Contexto: el diff completo desde `infra/ci/base-mutantes`, `spec.md`, `resultados.md`
Escribe en: `docs/`
Hacer: revisar orden, candado, filas, permisos y lo que queda en el celular. En `03-arquitectura.md`: `productos`, «Archivos», las filas (dos usos más) y las versiones; en `03b-datos-personales.md`, dónde está una foto y cuándo se borra; notas en los ADR 0010 y 0013; en `04-backlog.md`, «Lo que la 019 deja listo»; ataques nuevos.
Hecho cuando: aprobada, o devuelta con la lista exacta de cambios.

### D1 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`
Escribe en: `docs/specs/`
Hacer: `cierre.md`, filas en `METRICAS.md` y `ESTADO.md`, y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Pruebas de specs anteriores que cambian

Lo de Rust sale de aplicar el esqueleto en `3d294f4`, agregar `archivos` y `foto: None`, y correr toda la suite: 1 246 pasan y 34 fallan, las de las filas 3 a 10. Con las filas 3 a 7 hechas y `FOTOS_CARPETA` obligatoria, 1 253 y 27: las 20 de la fila 11 y 7 que esperan su caso o a B1. `cuerpos.rs` sigue en verde, porque se salta lo que no es JSON: T2 le suma el tope de la foto.

La app: 8 842 pasan y ninguna falla; `npm run lint`, en verde. Las dos filas de T3 salen de leerlas: cambian con F1 y F2.

| Qué | Por qué | Tarea |
| --- | --- | --- |
| `servidor/tests/`: `comun/mod.rs` y `base_escenarios_{003,005,006,008,009,010}.rs`, 7 lugares que arman `Ajustes` | Un campo más: `archivos`, el simulado. Sin eso, de `servidor` solo compila `capas.rs` | T2 |
| `datos/tests/`: `comun/productos.rs`, `base_acceso.rs` y `base_migracion.rs`, 3 lugares que arman un `Producto` | Un campo más: `foto: None`. Sin eso no compila ninguna | T1 |
| `datos/tests/`: `migrar_con_una_venta_de_la_{006,008,009}_a_medias`, `base_avisos.rs` `ca_06_…`, `base_gastos.rs` `ca_10_…` y 9 de `base_migracion.rs`; `servidor/tests/`: `el_dia_que_se_actualiza` y `lo_vendido_antes_de_actualizar` | Siembran una base vieja con el código de hoy, que ya lee `foto`. En `comun`, `prestar_…` y `quitar_las_columnas_de_la_017` suman `foto`, al final, con su permiso | T1, T2 |
| `servidor/tests/`, 7 que migran una base vieja: en `adversarial_ventas`, `base_{anulacion,fiados,marcadas,pagos_reglas,por_kilo,ventas}.rs` | Una columna más, vacía: una coma en `con_las_columnas_de_la_017` | T2 |
| `ca_17_migrar_…` de `datos/tests/base_migracion.rs` y de `servidor/tests/base_stock.rs` | Quitan de la comparación las columnas nuevas: también `foto` | T1, T2 |
| `datos/tests/adversarial_permisos.rs`: `los_permisos_son_exactamente_estos`; y `PERMISOS` de `base_avisos.rs` | `mb_tienda` cambia `productos.foto` | T1 |
| `servidor/tests/costos.rs`: `ca_15_un_costo_sembrado_se_denuncia` | Dos rutas más que devuelven un producto | T2 |
| `servidor/tests/base_aislamiento.rs`, sus cuatro `ca_08_…` | Tres operaciones sin caso, y un cuerpo que no es JSON | T2 |
| `servidor/tests/base_token_cerrado.rs`: `ca_05_las_demas_rutas_dan_401` | Un `{foto_id}` que exista. Con él espera a B1: sin leer el cuerpo, 401 | T2 |
| `servidor/tests/base_cerrar_celular.rs`: `ca_12_el_motivo_…`; `base_costos.rs`: `ca_15_ninguna_ruta_de_todos_…` | Esperan a B1, sin cambiarlas | — |
| 20 pruebas de 15 archivos de `servidor/tests/` que arrancan el programa | Pasan hasta B1. Un solo cambio: `Programa::arrancar`, en `comun/mod.rs`, da `FOTOS_CARPETA` | T2 |
| `app/src/tests/expo-camera.tsx` y el servidor simulado de `app/src/acceso/tests/` | La cámara toma fotos, y tres operaciones más | T3 |
| Las del formulario que cuentan lo que se toca | Una caja más arriba | T3 |

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Tomar la foto | 10 productos con «Tomar foto»: ¿sale lo que se veía en el cuadro, derecha y nítida? ¿Cuánto demora? |
| De la galería | Elegir una vertical, una horizontal, una captura y una de más de 50 megapíxeles: ¿salen derechas? ¿La app sigue abierta? |
| Celular con poca memoria | Tomar 10 seguidas: ¿la app se cierra o pierde lo escrito? |
| Lista larga | Con 50 fotos, deslizar «Productos» rápido: ¿se traba? |
| Otro celular | Poner una foto en uno: ¿aparece en el otro en menos de un minuto? |
| Sin internet | Modo avión: ¿siguen las ya vistas, y se vende igual? |
| Salir | Tocar «Salir» y mirar el espacio que usa la app en los ajustes del celular: ¿bajó? |
| Letra grande y lector de pantalla | «Foto» y la caja del formulario se leen completas |
