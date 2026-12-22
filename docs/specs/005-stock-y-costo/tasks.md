# 005 · Tareas

Empieza cuando la 004 esté cerrada. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(005): …`.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | orquestador | — | 004 cerrada | — | — | ∥ P1 | hecha |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F2 | hecha |
| K2 | frontend | Sonnet · low | K1 | — | — | ∥ T1, T2, P1 | hecha |
| T1 | tester | Opus · high | K1 | rojo | — | ∥ T2, T3, T5 | hecha |
| T2 | tester | Opus · high | K1 | rojo | — | ∥ T1, T3, T5 | hecha |
| T3 | tester | Sonnet · high | K2 | rojo | — | ∥ T1, T2, T5 | hecha |
| T4 | tester | Sonnet · high | T3 | rojo | — | ∥ B1, B2, F1 | hecha |
| T5 | tester | Opus · high | K1 | ocultos | — | ∥ T1, T2, T3 | hecha |
| D1 | devops | Sonnet · medium | K1 | — | — | ∥ todo hasta A1 | hecha |
| B1 | backend | Opus · medium | T1 | verde | — | ∥ F1, F2, T4 | hecha |
| B2 | backend | Sonnet · high | T2, B1 | verde | — | ∥ F1, F2, F3 | hecha |
| F1 | frontend | Sonnet · high | T3 | verde | — | ∥ B1, B2, T4 | hecha |
| F2 | frontend | Sonnet · high | F1, T4, P1 | verde | — | ∥ B1, B2 | hecha |
| F3 | frontend | Sonnet · high | F2 | verde | — | ∥ B2, D2, A1 | hecha |
| D2 | devops | Haiku · medium | B2 | — | — | ∥ A1, F3 | hecha |
| A1 | adversario | Opus · high | B2 | — | sí | ∥ D2, F3 | hecha |
| C1 | backend o frontend | Sonnet · high | A1 | verde | — | no | hecha |
| V1 | tester | Opus · high | C1, D2, F3 | — | — | no | hecha |
| R1 | arquitecto | Opus · high | V1 | — | — | no | hecha |
| C2 | orquestador | — | R1 | verde | — | no | hecha |
| D3 | devops | Haiku · medium | C2 | — | — | no | hecha |

## Preparación

### K1 · Aplicar el contrato
Contexto: `contrato/`
Escribe en: lo que hacen estos comandos; `infra/ci/base-mutantes`
Hacer: anotar en `base-mutantes` el commit anterior; `git apply --3way docs/specs/005-stock-y-costo/contrato/esqueleto.patch`; en `api/`, `cargo run -p servidor -- openapi`, y luego `npm run generar`. No `generados.sh`: los vectores se generan desde B1. Dos commits: `api/crates/dominio/tests/` es de pruebas.
Hecho cuando: `cliente/openapi.json` es idéntico a `contrato/openapi.json` y `cargo build -p servidor` compila. Clippy, las pruebas de Rust y `npm run tipos` fallan hasta B2, T1, T2 y T3: es lo esperado.

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 03b, 09, 10, 11 y 12
Escribe en: `docs/diseno/`
Hacer: 09c (con agotado, negativo y sin contar), 03c, 10c (con costo, perdiendo, y sin costo ni contar), 11c (nuevo, y al pasar a kilo), 12c (con pago, y sin internet) y 23 (con motivo, con el stock cambiado, y «Contar»), con los textos exactos.
Hecho cuando: están la fuente, la imagen y su fila en el README.

### K2 · Códigos en el cliente
Contexto: `cliente/src/acceso.ts`, `cliente/openapi.json`
Escribe en: `cliente/src/acceso.ts`
Hacer: los 7 códigos en `CODIGOS`, y exportar `Costo`, `ProductoDueno`, `DatosProductoDueno`, `DatosLlegadaDueno`, `DatosCorreccion` y `MotivoCorreccion`. Nada más.
Hecho cuando: `npm run tipos -w cliente` en verde.

### D1 · Mutantes más cortos
Contexto: `plan.md` («El control de mutantes»), `infra/ci/mutantes.sh`
Escribe en: `infra/ci/`
Hacer: `pruebas-lentas.txt` con las 14 pruebas de más de 4.3 s del trabajo `base` en la corrida 51035252975, y saltarlas con `--skip` según la regla del plan. El script dice cuántas saltó y por qué.
Hecho cuando: con un cambio en `datos/src/stock.rs` las salta, con uno en `servidor/src/pines.rs` no, y una prueba lenta que ya no existe hace fallar el script.

## Pruebas en rojo

### T1 · Dominio y datos
Contexto: `plan.md` («sonda»), `api/crates/{dominio,datos}/src/`, `api/crates/datos/{migrations,tests}/`
Escribe en: `api/crates/{dominio,datos}/tests/`
Hacer: CA-1 a CA-14, CA-17 y CA-25 contra las firmas, con celulares a la vez. La comprobación de saldos en `Drop` de `Prueba`, con su prueba sembrada. Las tres tablas en `TIENDA`; `costo` en los 200 casos al azar. Adaptar las anteriores: `stock` y `contado` en cada producto y el permiso de agregar por columnas.
Hecho cuando: todo compila, cada prueba nueva falla por su `todo!()` (las de permisos ya pasan) e informas cuáles viejas cambiaron y por qué.

### T2 · Servidor
Contexto: `contrato/openapi.json`, `api/crates/servidor/{src,tests}/`, ataques de `spec.md`
Escribe en: `api/crates/servidor/tests/`
Hacer: CA-4 a CA-17 y CA-25 por las rutas; el control del contrato en un archivo sin base (`costos.rs`); el 403 recorriendo toda ruta `/v1/dueno/`; los casos de las cinco operaciones en aislamiento, y la misma comprobación de saldos en su `Prueba`, con 5 s de plazo. En `guardar_producto`, los datos de B que sobran van solo en la dirección. CA-16 se llama `pesada_…`.
Hecho cuando: todo compila, cada prueba nueva falla por lo que falta e informas cuáles viejas cambiaron y por qué.

### T3 · Cálculo, cliente y catálogo
Contexto: `plan.md` («Contratos»), `vectores/calculo.json`, `app/src/calculo/`, `app/src/productos/tests/`
Escribe en: `app/src/{calculo,productos}/*.test.ts`, `app/src/**/tests/`
Hacer: CA-1, CA-2 (tabla), CA-18, CA-19 (textos), CA-24, CA-25 (textos) y las cuatro funciones del cliente, con sus 409. El servidor simulado aprende stock, `contado`, costo, llegadas y correcciones con las reglas de `valores.md`.
Hecho cuando: cada prueba nueva falla porque falta su función.

### T4 · Pantallas
Contexto: `plan.md` («Pantallas»), lo que dejó T3
Escribe en: `app/src/productos/*.test.tsx`
Hacer: CA-2 y CA-19 a CA-23, con textos, medidas y lector de pantalla como en la 004. CA-23 revisa todo lo que recibieron los dobles de SQLite y del guardado seguro, no solo una clave.
Hecho cuando: cada prueba nueva falla porque falta su pantalla.

### T5 · Escenarios reservados
Contexto: `docs/02-requerimientos.md` (casos de oro), `contrato/`
Escribe en: la rama de la metodología para los escenarios reservados
Hacer: de 3 a 6 por las rutas, empezando por CO-05 y CO-08 en lo que toca a esta spec. Que ninguno repita los números de `spec.md`.
Hecho cuando: compilan y nadie más conoce su contenido.

## Implementación

### B1 · Dominio y datos
Contexto: `plan.md`, `api/crates/{dominio,datos}/`, ADR 0007
Escribe en: `api/crates/{dominio,datos}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()`, y en `guardar_producto` el stock inicial, el costo y el cambio de forma. Sin tocar firmas ni la migración: `stock` y `contado` no se escriben, se agrega al libro. El generador de vectores no debe cambiar `vectores/calculo.json`.
Hecho cuando: `scripts/con-postgres.sh cargo test -p dominio -p datos` y clippy de ambos en verde.

### B2 · Servidor
Contexto: `plan.md`, `api/crates/servidor/src/`
Escribe en: `api/crates/servidor/src/`
Hacer: `Dueno` y las cinco operaciones. Las dos de recibir comparten código, igual que las dos de guardar. Las anotaciones de OpenAPI no cambian.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### F1 · Cálculo, cliente y catálogo
Contexto: `plan.md` («Contratos»), `valores.md`, `cliente/src/acceso.ts`, `app/src/productos/catalogo.ts`
Escribe en: `cliente/src/`, `app/src/calculo/`, `app/src/productos/`
Hacer: costo, ganancia, cantidades y sus textos; las cuatro funciones; `esProducto` exige `stock` y `contado`; un catálogo guardado sin ellos vale como dañado.
Hecho cuando: pasan las pruebas de T3, y lint y tipos.

### F2 · Lista, escáner, detalle y formulario
Contexto: `docs/diseno/` 03c, 09c, 10c y 11c (fuente e imagen), `plan.md` («Pantallas»)
Escribe en: `app/src/`
Hacer: las cuatro pantallas, con el costo pedido al abrir. «Llegó más» y «Corregir», recién en F3.
Hecho cuando: pasan las pruebas anteriores y las de T4, menos las de las hojas, y lint y tipos.

### F3 · Las dos hojas
Contexto: `docs/diseno/` 12c y 23 (fuente e imagen), `plan.md` («Pantallas»), `app/src/productos/recados.ts`
Escribe en: `app/src/`
Hacer: «Llegó mercadería» y «Corregir el stock», que sin contar es «Contar», con lo común en una sola pieza. Lo que quedó sin respuesta se guarda en memoria por producto, y se olvida al salir.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde y `npx expo export --platform android` termina.

### D2 · Entorno
Contexto: `.github/workflows/nivel-2.yml`, `README.md`
Escribe en: `.github/`, `README.md`
Hacer: en nivel-2, tras crear productos: recibir 3 por 1000 da 201, stock 3, `contado` y costo 1000 y 3; repetirlo, 200 y stock 3; corregir de 3 a 2, 201; otra vez con `habia` 3 y otro identificador, 409 `stock_cambiado`. En README, un paso para probarlo en el celular.
Hecho cuando: los pasos nuevos pasan con `docker compose` desde cero.

## Control

### A1 · Ataque
Contexto: el de su ficha; módulos «Stock y costo» y «Vendedores y permisos» (costos)
Escribe en: `api/crates/*/tests/adversarial_*.rs`
Hacer: unas 15 pruebas, primero sin leer el código. Insiste en repeticiones con un dato cambiado, un mismo identificador como llegada y como corrección, carreras entre recibir, contar, corregir y cambiar de forma, corregir sin motivo, cantidades en el borde, pedidos cortados, y qué delata un costo a un vendedor: cuerpo, estado, tiempo o `edicion`.
Hecho cuando: cada hallazgo se repite y tiene su fila para `HALLAZGOS.md`.

### C1 · Corregir hallazgos
Contexto: las filas de A1 y sus pruebas
Escribe en: `api/crates/{datos,servidor}/src/`, o `app/` y `cliente/` si el hallazgo es de ahí
Hacer: el cambio mínimo. Sin hallazgos, se omite. Segunda ronda de A1 solo si hubo medios o altos.
Hecho cuando: toda la suite en verde.

### V1 · Verificar
Contexto: `spec.md`, los escenarios de T5
Escribe en: `resultados.md`; al final, los reservados pasan a `api/crates/*/tests/`
Hacer: evidencia de cada criterio, reservados, cobertura por archivo (90 % o más), mutantes (80 % o más, y cuánto tardaron) y capturas comparadas con el diseño. Una base y un catálogo hechos con la 004, actualizados. En la versión web, contra el servidor real: crear con costo, recibir, corregir y ver la ganancia.
Hecho cuando: ningún criterio queda sin comando y salida, o sin su fila de R1.

### R1 · Revisión final
Contexto: el diff completo desde `infra/ci/base-mutantes`, `spec.md`, `resultados.md`
Escribe en: `docs/`
Hacer: revisar permisos, transacciones y costos. ADR 0007 (el disparador), filas `productos`, `costos`, `compras` y `movimientos_stock` de `03-arquitectura.md`; en `04-backlog.md`, lo de «Listo para lo que sigue» y los dos controles cerrados; ataques nuevos; en `POR-PROBAR.md`, lo de abajo.
Hecho cuando: aprobada, o devuelta con la lista exacta de cambios.

### C2 · Lo que devolvió R1
Contexto: la fila de R1 en `HALLAZGOS.md`, CA-21
Escribe en: `cliente/src/`, `app/src/`
Hacer: con 200, la hoja dice «Ya estaba guardado de antes». Primero su prueba en rojo.
Hecho cuando: toda la suite en verde.

### D3 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`
Escribe en: `docs/specs/`
Hacer: `cierre.md`, fila en `METRICAS.md` y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Llegó mercadería en un celular chico | Con el teclado abierto se ven la casilla y el botón; la hoja sube y baja |
| Kilos con coma y con punto | El teclado deja escribir los dos; debajo se lee lo mismo en palabras |
| Mala señal | Tocar «Sumar» y poner modo avión; volver y tocar otra vez: suma una sola vez |
| Lista sin contar | Con productos creados sin cantidad: dicen «Sin contar» en gris. ¿Se entiende el botón «Contar»? |
| Dos celulares | Recibir en uno; en el otro el stock cambia en 30 segundos |
| Contar de verdad | Corregir 10 productos en la bodega: ¿se entiende «¿Por qué?» y alcanza con las cinco opciones? |
| Letra grande y lector de pantalla | Los tres cuadros de Detalle y las dos hojas se leen completos |
| Botón atrás de Android | En una hoja a medio llenar cierra la hoja, no la app. Mientras se envía, no hace nada |
| Entrar otra vez sin PIN | Cerrar la app del todo y abrirla: sigue dentro, con su lista |
