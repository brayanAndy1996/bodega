# 008 · Tareas

Empieza cuando la 006 esté cerrada. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(008): …`.

**Con la 007 a la vez**: P1, K1, T1, T2, T5, B1 y D1 van junto a cualquiera de sus tareas. T3, F1, T4 y F2 no: las dos specs cambian los mismos archivos de la app. Va primero la que llegue antes, y la segunda parte de ese commit y suma lo de «Con la 007» del plan.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | orquestador | — | 006 cerrada | — | — | ∥ P1 | hecha |
| K2 | orquestador | — | F3 de la 007 | — | — | no | hecha |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F2 | hecha |
| T1 | tester | Opus · high | K1 | rojo | — | ∥ T2, T3, T5 | hecha |
| T2 | tester | Opus · high | K1 | rojo | — | ∥ T1, T3, T5 | hecha |
| T3 | tester | Opus · high | K2 | rojo | — | ∥ T1, T2, T5, B1 | hecha |
| T4 | tester | Sonnet · high | T3 | rojo | — | ∥ B1, F1 | hecha |
| T5 | tester | Opus · high | K1 | ocultos | — | ∥ T1, T2, T3 | hecha |
| B1 | backend | Opus · medium | T1, T2 | verde | — | ∥ T3, T4, F1, F2 | hecha |
| F1 | frontend | Opus · high | T3 | verde | — | ∥ B1, T4 | hecha |
| F2 | frontend | Sonnet · high | F1, T4, P1 | verde | — | ∥ B1, D1, A1 | hecha |
| D1 | devops | Haiku · medium | B1 | — | — | ∥ A1, F2 | hecha |
| A1 | adversario | Opus · high | B1, F1 | — | sí | ∥ D1, F2 | hecha |
| C1 | backend o frontend | Sonnet · high | A1, F2 | verde | — | no | hecha |
| V1 | tester | Opus · high | C1, D1 | — | — | no | hecha |
| C2 | orquestador | — | V1 | — | — | no | hecha |
| R1 | arquitecto | Opus · high | C2 | — | — | no | hecha |
| C3 | orquestador | — | R1 | — | — | no | hecha |
| D2 | devops | Haiku · medium | R1 | — | — | no | hecha |

## Preparación

### K1 · Aplicar el contrato
Contexto: `contrato/`
Escribe en: lo que hacen estos comandos; `infra/ci/base-mutantes`
Hacer: anotar en `base-mutantes` el commit anterior; `git apply --3way docs/specs/008-por-kilo-y-por-monto/contrato/esqueleto.patch`; en `api/`, `cargo run -p servidor -- openapi`, y luego `npm run generar`. No `generados.sh`: los vectores ya vienen y se generan desde T1. Si otra spec ya usó el número 0007 de migración, esta toma el siguiente.
Hecho cuando: `cliente/openapi.json` es idéntico a `contrato/openapi.json`, `cargo build -p servidor` compila y sus pruebas siguen en verde. Fallan hasta T1 las de `datos` y la de vectores, y hasta T3 `npm run tipos` y `calculo.test.ts`: es lo esperado.

### K2 · Los tipos de la app
Escribe en: `cliente/src/esquema.d.ts`
Hacer: `npm run generar`. No se hizo en K1 para que la app siga compilando mientras la 007 trabaja en ella. Hasta F1 fallan 219 casos de `calculo.test.ts`: son los vectores nuevos.

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 02, 02b, 03d, 04, 05b y 12c
Escribe en: `docs/diseno/`
Hacer: la hoja (por monto; por peso con dos atajos; la pregunta de «677»; con un aviso; cambiando una línea), «Otro monto», Inicio con papa, queso y «Otro monto», Escanear tras agregar papa, y Venta actual con leche, dos pesadas, aviso de stock y «Otro monto». Textos exactos y botones de 48 o más: los de P4 miden 44.
Hecho cuando: están la fuente, la imagen y su fila en el README.

## Pruebas en rojo

### T1 · Dominio y datos
Contexto: `plan.md` («sonda» y la tabla de la 006), `api/crates/{dominio,datos}/src/`, `api/crates/datos/{migrations,tests}/`
Escribe en: `api/crates/{dominio,datos}/tests/`
Hacer: CA-1 a CA-10, CA-12 y CA-13 contra las firmas, con el valor justo de cada tope y el siguiente. El generador, como lo describe `valores.md`, sin mover los casos de antes. «Siempre cuadra» con sus descuadres nuevos. Carreras: vender por kilo mientras se recibe, se corrige o cambia de forma, en los dos sentidos.
Hecho cuando: todo compila, `vectores/calculo.json` no cambia al generarlo cuando B1 termina, cada prueba nueva falla por su `todo!()` (CA-10 y CA-12 ya pasan) e informas cuáles viejas cambiaron y por qué.

### T2 · Servidor
Contexto: `contrato/openapi.json`, `api/crates/servidor/{src,tests}/`, ataques de `spec.md`
Escribe en: `api/crates/servidor/tests/`
Hacer: CA-2 a CA-9 y CA-11 a CA-13 por la ruta; producto ajeno por kilo en aislamiento. CA-7 con cada fila de su lista. CA-12: los cuerpos de la app de la 006, tal como están en sus pruebas.
Hecho cuando: todo compila, cada prueba nueva falla por lo que falta e informas cuáles viejas cambiaron y por qué.

### T3 · Cálculo y ventas del celular
Contexto: `plan.md` («Contratos»), `vectores/calculo.json`, `app/src/{calculo,ventas}/`, `app/src/acceso/tests/`
Escribe en: `app/src/{calculo,productos,ventas}/*.test.ts`, `app/src/**/tests/`, `app/src/tests/`
Hacer: CA-1, las tablas de atajos, de lo escrito y de stock, y sin pantallas CA-18 a CA-25 y CA-27. El servidor simulado aprende los cuatro modos calculando por su cuenta. CA-24 parte de un `ventas.db` escrito como lo hace la 006, y comprueba el cuerpo enviado byte por byte salvo `reloj`. Lo suyo de la tabla de la 006.
Hecho cuando: cada prueba nueva falla porque falta su función.

### T4 · Pantallas
Contexto: `plan.md` («Pantallas»), lo que dejó T3
Escribe en: `app/src/ventas/*.test.tsx`
Hacer: CA-14 a CA-23 y CA-26 a CA-28 con textos, medidas y lector de pantalla. CA-14, CA-15 y CA-17 cuentan los toques. CA-26 con la cámara simulada leyendo sin parar. Lo suyo de la tabla de la 006.
Hecho cuando: cada prueba nueva falla porque falta su pantalla.

### T5 · Escenarios reservados
Contexto: `docs/02-requerimientos.md` (casos de oro), `contrato/`
Escribe en: la rama de la metodología para los escenarios reservados
Hacer: de 3 a 6 por la ruta, empezando por CO-01 a CO-04 encadenados con llegadas por kilo, correcciones y cambio de forma. Que ninguno repita los números de `spec.md`.
Hecho cuando: compilan y nadie más conoce su contenido.

## Implementación

### B1 · Dominio, datos y servidor
Contexto: `plan.md`, `api/crates/{dominio,datos,servidor}/`, ADR 0007
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()`. Las líneas de los cuatro modos y sus movimientos siguen en una sola orden, y los costos en una sola consulta por producto y forma. Sin tocar firmas, migración ni anotaciones de OpenAPI.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### F1 · Cálculo y ventas del celular
Contexto: `plan.md` («Contratos»), `valores.md`, `app/src/calculo/`, `app/src/ventas/`, `app/src/productos/useCatalogo.ts`
Escribe en: `app/src/calculo/`, `app/src/ventas/`, `app/src/productos/`
Hacer: `porMonto` con 0, leer un peso, atajos, `lineas.ts`, las pesadas y «Otro monto» en `ventas.ts`, leer lo que dejó la 006, el envío de los cuatro modos y el stock que se ve. Una línea se cuenta y se describe en un solo lugar.
Hecho cuando: pasan las pruebas de T3, y lint y tipos.

### F2 · Las hojas y sus pantallas
Contexto: `docs/diseno/` (lo de P1: fuente e imagen), `plan.md` («Pantallas»), `app/src/productos/Hoja.tsx`, `app/src/app/{inicio,escanear,venta}.tsx`
Escribe en: `app/src/`
Hacer: separar en `Hoja.tsx` lo que se ve de lo que envía, sin cambiar 12c ni 23; las dos hojas; Inicio, Escanear y Venta actual. Con la hoja abierta la cámara no se apaga y el lector sigue anotando lo que ve.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde y `npx expo export --platform android` termina.

### D1 · Entorno
Contexto: `.github/workflows/nivel-2.yml`, `README.md`
Escribe en: `.github/`, `README.md`
Hacer: en nivel-2, con 3 kilos de un producto a S/ 22.00: vender S/ 5.00 en efectivo da 201, total 500 y stock 2773; repetirla, 200 y stock 2773. En README, que al actualizar se reconstruye el servidor antes de abrir la app, y cómo vender por kilo.
Hecho cuando: los pasos nuevos pasan con `docker compose` desde cero.

## Control

### A1 · Ataque
Contexto: el de su ficha; módulos «Vender y cobrar», «Stock y costo» y «Cola sin internet»
Escribe en: `api/crates/*/tests/adversarial_*.rs`, `app/src/ventas/adversarial*.test.ts`
Hacer: unas 15 pruebas, primero sin leer el código, empezando por lo que «Agrega» `spec.md`. Insiste en redondeos que se acumulan, los mismos números con otro modo, cambio de forma en los dos sentidos con ventas en camino, vacíos en la base, qué delata un costo por kilo, y en el celular archivos de la 006 a medio escribir, dos toques y un catálogo que cambia con la hoja abierta.
Hecho cuando: cada hallazgo se repite y tiene su fila para `HALLAZGOS.md`.

### C1 · Corregir hallazgos
Contexto: las filas de A1 y sus pruebas
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, o `app/` si el hallazgo es de ahí
Hacer: el cambio mínimo. Sin hallazgos, se omite. Segunda ronda de A1 solo si hubo medios o altos.
Hecho cuando: toda la suite en verde.

### V1 · Verificar
Contexto: `spec.md`, los escenarios de T5
Escribe en: `resultados.md`; al final, los reservados pasan a `api/crates/*/tests/`
Hacer: evidencia de cada criterio, reservados, cobertura por archivo (90 % o más), mutantes (80 % o más, también los 3 de `por_peso` que dejó la 001) y capturas comparadas con el diseño. Una base y una app de la 006, actualizadas con ventas en cola. En la versión web, contra el servidor real: CO-01 completo, medio kilo, «677» y «Otro monto», con la red cortada a la mitad.
Hecho cuando: ningún criterio queda sin comando y salida, o sin su fila de R1.

### C2 · Lo que halló V1
Los cinco problemas de `resultados.md` y sus pruebas. Los escenarios reservados pasan a `api/crates/servidor/tests/base_escenarios_008.rs`. R1 se hace junto con la de la 007: las dos cambian los mismos archivos de la app.

### R1 · Revisión final
Contexto: el diff completo desde `infra/ci/base-mutantes`, `spec.md`, `resultados.md`
Escribe en: `docs/`
Hacer: revisar redondeos, forma, costos y permisos. Fila `venta_lineas` de `03-arquitectura.md`; en `valores.md` de la 006, una línea que remita a lo que cambió; en `04-backlog.md`, el pendiente de `por_monto` cerrado y lo de «Listo para lo que sigue»; en `HALLAZGOS.md`, las dos filas de la 001 cerradas; ataques nuevos; en `POR-PROBAR.md`, lo de abajo.
Hecho cuando: aprobada, o devuelta con la lista exacta de cambios.

### C3 · Lo que pidió R1
Las filas de `HALLAZGOS.md` que dicen «Corregido tras R1».

### D2 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`
Escribe en: `docs/specs/`
Hacer: `cierre.md`, fila en `METRICAS.md` y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Con un cliente delante | «2 soles de papa», «medio kilo» y «1 kilo y cuarto», con una mano: ¿alcanza el pulgar? ¿Se tarda más que con la calculadora? |
| Balanza | Pesar 5 cosas y escribir lo que marca, con punto y sin él: ¿se entiende la pregunta de gramos o kilos? |
| Por monto primero | Durante un día: ¿la mayoría pide por soles o por peso? Si es por peso, conviene abrir ahí |
| Atajos | ¿Sirven 100 g, ¼, ½, ¾ y 1, 2, 3 y 5 kilos? ¿Cuál falta? |
| Teclado en un celular chico | En la hoja se ven la casilla, el resultado y el botón |
| Etiqueta por kilo | Escanear la papa, agregar y dejar la etiqueta ahí: la hoja no vuelve a salir |
| Otro monto | Cobrar algo que no está en la lista: ¿se encuentra rápido? ¿Se entiende que no baja el stock? |
| Actualizar desde la app anterior | Con una venta a medias y dos sin enviar en modo avión: siguen ahí y llegan |
| Letra grande y lector de pantalla | «¼ kilo» se lee «un cuarto de kilo»; dos pesadas iguales se distinguen por su peso |
