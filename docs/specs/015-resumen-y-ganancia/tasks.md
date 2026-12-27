# 015 · Tareas

Empieza cuando la 014 esté cerrada; P1 puede ir ya. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(015): …`. Pruebas de la app con `--maxWorkers=2`, y un proceso pesado a la vez. Nivel B: sin escenarios reservados, y un ataque corto.

**El esqueleto está hecho sobre `586ccd2`** (014 cerrada) y calza con todo lo que siga sin cambiar `api/`. Compila, y las pruebas de hoy también.

**Quién escribe qué lo exige el control de carpetas**: `contratos/`, solo el arquitecto, y ya viene en el esqueleto; `cliente/` y `app/`, frontend; `api/` sin `contratos/` ni pruebas, backend; pruebas, tester o adversario. Los generados se cambian con su comando. `git apply` solo lo corre el orquestador.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta T3 | hecha |
| K0 | arquitecto | Opus · medium | 014 cerrada | — | — | ∥ P1 | hecha |
| K1 | orquestador | — | K0 | — | — | ∥ P1 | pendiente |
| K2 | frontend | Sonnet · low | K1 | — | — | ∥ T1, T2, P1 | pendiente |
| T1 | tester | Opus · high | K1 | rojo | — | ∥ T2, T3 | pendiente |
| T2 | tester | Sonnet · high | K1 | rojo | — | ∥ T1, T3 | pendiente |
| T3 | tester | Sonnet · high | K2, P1 | rojo | — | ∥ T1, T2, B1 | pendiente |
| B1 | backend | Sonnet · high | T1, T2 | verde | — | ∥ T3, F1, F2 | pendiente |
| F1 | frontend | Sonnet · high | T3 | verde | — | ∥ B1, D1, A1 | pendiente |
| F2 | frontend | Sonnet · high | F1, P1 | verde | — | ∥ B1, D1, A1 | pendiente |
| D1 | devops | Haiku · medium | B1 | — | — | ∥ A1, F1, F2 | pendiente |
| A1 | adversario | Opus · medium | B1 | — | sí | ∥ D1, F1, F2 | pendiente |
| C1 | backend o frontend | Sonnet · high | A1, F2 | verde | — | no | pendiente |
| V1 | tester | Sonnet · high | C1, D1 | — | — | no | pendiente |
| E1 | arquitecto | Sonnet · medium | V1 | — | — | no | pendiente |
| D2 | devops | Haiku · medium | E1 | — | — | no | pendiente |

## Preparación

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `valores.md` («El martes» y «Textos en la app»), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 02, 02h, 16 y 25
Escribe en: `docs/diseno/`
Hacer: los 10 estados de «Resumen» y los 3 de «Inicio», con las cifras del martes. Ganancia vacía y pérdida, con los casos sueltos de 3.05 y de la leche a 5.00. Botones de 48 o más, letra de 14 o más; si a 360×640 algo no cabe, avisar antes de cambiar un texto.
Hecho cuando: están la fuente, la imagen y su fila en el README.

### K0 · El esqueleto
Contexto: `plan.md` («Contratos»), `contrato/openapi.json`, `api/crates/{contratos,datos,servidor}/src/` de ese momento
Escribe en: `docs/specs/015-resumen-y-ganancia/contrato/`, desde un clon temporal
Hacer: `esqueleto.patch` contra HEAD: tipos, migración, firmas con `todo!()`, las dos rutas y sus anotaciones. La migración toma el número que siga libre. Si lo programado en 011 a 014 difiere de lo que esta spec supone, corregirla antes.
Hecho cuando: calza con `git apply --3way`, clippy de `servidor` está limpio, y el OpenAPI que sale contiene todo lo de `contrato/openapi.json`.

### K1 · Aplicar el contrato
Contexto: `contrato/`
Escribe en: lo que hacen estos comandos; `infra/ci/base-mutantes`
Hacer: anotar en `base-mutantes` el commit anterior; `git apply --3way docs/specs/015-resumen-y-ganancia/contrato/esqueleto.patch`; en `api/`, `cargo run -p servidor -- openapi`, y luego `npm run generar`. Si el 0013 ya está usado, la migración toma el siguiente.
Hecho cuando: `cargo clippy -p servidor -- -D warnings` limpio, y en `cliente/openapi.json` están las dos rutas y no falta nada de antes.

### K2 · El cliente
Contexto: `cliente/src/acceso.ts`, `cliente/openapi.json`
Escribe en: `cliente/src/acceso.ts`
Hacer: exportar `Resumen`, `Periodo`, `MasVendido`, `ResumenDueno` y `Ganancia`. No hay códigos nuevos.
Hecho cuando: `npm run tipos` en verde.

## Pruebas en rojo

### T1 · Datos
Contexto: la tabla del final, `plan.md` («Ojo» y «sonda»), `valores.md`, `api/crates/datos/{src,migrations,tests}/`
Escribe en: `api/crates/datos/tests/`
Hacer: CA-1 a CA-6 y CA-9, CA-10 y CA-12 contra las firmas. El martes se siembra una vez, en `comun/`, y se mira con `hoy` en el 22 de diciembre de 2026, como cada caso con el suyo: así no depende del día en que corre. Los de enero, con el de 2026: la base no admite ventas del futuro. La hora se pone a mano, también en lo que llega tarde. La segunda cuenta de «Siempre cuadra» va venta por venta, sin copiar la consulta del plan. 100 bodegas al azar contra ella, con pagos, redondeos quitados, ventas atrasadas y anulaciones de otro día.
Hecho cuando: todo compila, cada prueba nueva falla por su `todo!()`, e informas cuáles viejas cambiaron y por qué.

### T2 · Servidor
Contexto: `contrato/openapi.json`, la tabla del final, `api/crates/servidor/{src,tests}/`
Escribe en: `api/crates/servidor/tests/`
Hacer: CA-1, CA-2, CA-5 a CA-8 y CA-11 por la ruta, y sus dos casos en aislamiento. El martes, vendiendo, anulando y pagando por las rutas; lo que exige otro día se corre en la base. La ruta solo sabe de hoy: hoy y 7 días van con sus cifras, y el mes, contra la segunda cuenta. CA-5 entrega con un token cerrado. CA-11 se llama `pesada_…`.
Hecho cuando: todo compila, cada prueba nueva falla por lo que falta, e informas cuáles viejas cambiaron y por qué.

### T3 · App
Contexto: `docs/diseno/` de P1, `plan.md` («Contratos» y «Pantallas»), `app/src/app/inicio.tsx`, `app/src/ventas/{ventas,hechas,marcadas,useMarcadas,useVentasDelDia}.ts`, `app/src/clientes/pagos.ts`, sus `tests/`
Escribe en: `app/src/**/*.test.{ts,tsx}`, `app/src/**/tests/`
Hacer: CA-13 a CA-22, con textos y cifras escritos en la prueba. El servidor simulado contesta las dos rutas y, si se le pide, 403 en la del dueño. «Inicio», también con ventas por revisar, y con ventas de otra bodega, que no se cuentan. CA-21 busca una ganancia reconocible en todos los archivos. Reloj simulado para el minuto, los 3 segundos y la medianoche.
Hecho cuando: cada prueba nueva falla porque falta su función, su pantalla o su texto.

## Implementación

### B1 · Datos y servidor
Contexto: `plan.md` («Ojo» y «sonda»), `valores.md`, `api/crates/datos/src/hechas.rs`, `api/crates/servidor/src/{hechas,filas,sesion,lib}.rs`
Escribe en: `api/crates/{datos,servidor}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()`, y la fila de los resúmenes, que se pide después de saber quién es. Cada ruta abre una `Lectura`, le pide `hoy` y se lo da a lo demás. La de todos nunca llama a `ganancias`. Sin tocar firmas, migración ni anotaciones de OpenAPI.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### F1 · Lo que no es pantalla
Contexto: `plan.md` («Contratos»), `valores.md` («En el celular»), `app/src/ventas/{ventas,hechas,marcadas,useMarcadas,useVentasDelDia}.ts`, `app/src/clientes/pagos.ts`
Escribe en: `cliente/src/acceso.ts`, `app/src/calculo/`, `app/src/{resumen,ventas,clientes}/*.ts`
Hacer: las dos funciones del cliente, `alturas`, cuándo se pide y cuándo se olvida, y los textos.
Hecho cuando: pasan sus pruebas de T3, y lint.

### F2 · Pantallas
Contexto: `docs/diseno/` de P1 (fuente e imagen), `plan.md` («Pantallas»), `app/src/app/inicio.tsx`, `app/src/productos/Barra.tsx`
Escribe en: `app/src/app/{resumen,inicio}.tsx`, `app/src/app/ventas/index.tsx`, `app/src/{resumen,ventas}/*.tsx`, `app/src/productos/Barra.tsx`
Hacer: «Resumen», la barra, y en «Inicio» la tarjeta y «Lo más vendido». La fila de por enviar es `PorEnviar`, hoy dentro de «Ventas»: pasa a `app/src/ventas/` y la usan las dos.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde y `npx expo export --platform android` termina.

### D1 · Entorno
Contexto: `.github/workflows/nivel-2.yml`, `README.md`, los pasos de la 014
Escribe en: `.github/`, `README.md`
Hacer: en nivel-2, al final de lo que ya vende la bodega inventada: pedir las dos rutas, que `vendido` de hoy sea el de `GET /v1/ventas`, con la venta del celular cerrado, y que ese token reciba 401 en las dos. Va antes del cambio de PIN. En README, cómo mirarlo.
Hecho cuando: los pasos nuevos pasan con `docker compose` desde cero.

## Control

### A1 · Ataque corto
Contexto: el de su ficha; `spec.md` («Ataques que cubre»); `ATAQUES.md`, «Vendedores y permisos»
Escribe en: `api/crates/*/tests/adversarial_resumen.rs`, `app/src/resumen/adversarial*.test.ts`
Hacer: unas 8 pruebas, primero sin leer el código. Tres metas: que una ganancia o una señal de costos llegue a quien no es dueño, que un resumen frene a otra bodega, y que una venta cuente dos veces o ninguna.
Hecho cuando: cada hallazgo se repite y tiene su fila para `HALLAZGOS.md`.

### C1 · Corregir hallazgos
Contexto: las filas de A1 y sus pruebas
Escribe en: `api/crates/{datos,servidor}/src/`, o `app/` si el hallazgo es de ahí
Hacer: el cambio mínimo. Sin hallazgos, se omite. No hay segunda ronda, salvo hallazgo alto.
Hecho cuando: toda la suite en verde.

### V1 · Verificar
Contexto: `spec.md`, `docs/diseno/` de P1
Escribe en: `resultados.md`
Hacer: evidencia de cada criterio, cobertura por archivo, mutantes en 80 % o más y capturas comparadas con el diseño, también a 360×640. En la versión web, contra el servidor real: vender en efectivo, fiar, cobrar el fiado y anular, y entregar una de ayer desde un celular cerrado, y ver cambiar «Inicio» y «Resumen» contra una suma hecha a mano. Una base de la 014, actualizada.
Hecho cuando: ningún criterio queda sin comando y salida, o sin su fila de E1.

### E1 · Documentos
Contexto: `resultados.md`, `spec.md` («Decisiones»), `plan.md` («Listo para lo que sigue»)
Escribe en: `docs/`
Hacer: en `03-arquitectura.md`, «Costos fuera del alcance del vendedor» y que los totales no se guardan; en `01-definiciones-base.md`, «Efectivo recibido» y que la ganancia resta los redondeos de pagos; `04-backlog.md`, «Lo que la 015 deja listo»; ataques nuevos en `ATAQUES.md`; en `POR-PROBAR.md`, lo de abajo.
Hecho cuando: ningún documento contradice lo construido.

### D2 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`
Escribe en: `docs/specs/`
Hacer: `cierre.md`, filas en `METRICAS.md` y `ESTADO.md`, y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Pruebas de specs anteriores que cambian

Sale de buscar en `586ccd2`. Ningún monto cambia. Ya recorren `openapi.json` y no piden cambios: `servidor/tests/costos.rs`; `base_token_cerrado.rs`, que ya comprueba el 401 en las dos rutas; y `base_costos.rs`, con dos en rojo hasta B1 por el `todo!()`.

| Qué | Por qué | Tarea |
| --- | --- | --- |
| `datos/tests/comun/{mod,hechas}.rs` y `servidor/tests/comun/mod.rs` | «Siempre cuadra» suma los resúmenes | T1 y T2 |
| `servidor/tests/base_aislamiento.rs` | Dos rutas sin caso | T2 |
| `BARRA`, en `app/src/ventas/tests/pantallas.ts` y en `app/src/productos/{pantallas,stock-pantallas}.test.tsx`; `app/src/clientes/barra.test.tsx`, y las que nombran la barra a mano: `productos/detalle` y `clientes/{fiados,desde-cobrar,hoja-pago}` | «Resumen» en el lugar vacío | T3 |
| `app/src/ventas/{inicio,pantallas,pantallas-009,fiado-pantallas,fiar-medidas,anular-pantalla,anular-fiado,olvidada,otro-monto,escanear-vender}.test.tsx` y `app/src/tiquetera/inicio.test.tsx`: las que miran «Última venta» o «Ver ventas» en «Inicio» | Con cifras, «Hoy vendiste» en lugar de «Última venta». Se conserva un caso sin cifras de cada texto | T3 |
| Las que abren «Inicio» y cuentan pedidos | Un pedido más al servidor simulado | T3 |

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Un día de verdad | Con ventas inventadas de un día entero: ¿«en efectivo» es lo que habría en la caja? ¿Se entiende «Para cuadrar tu caja»? |
| La ganancia | Con unos productos con costo y otros sin él: ¿el aviso dice qué hacer? |
| Las barras | ¿Se entiende cuál es hoy? ¿Hace falta ver el monto de cada día? |
| Inicio | ¿Se extraña «Última venta»? ¿Se usa «Lo más vendido»? |
| Montos grandes | «Este mes» con más de S/ 10000.00: los tres cuadros se leen enteros |
| Letra grande y lector de pantalla | Los cuadros, las barras y los avisos se leen completos |
