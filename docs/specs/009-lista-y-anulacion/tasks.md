# 009 · Tareas

Empieza cuando la 006 esté cerrada y el servidor de la 008 (su B1) esté puesto. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(009): …`.

**El esqueleto está hecho sobre `d99bf35` con el esqueleto de la 008 aplicado.** Al implementar la 008 cambian `contratos/ventas.rs` y `datos/ventas.rs`: si un fragmento no calza, el arquitecto lo rehace antes de K1. Lo que manda es `contrato/openapi.json`.

**Con la 007 y la 008 a la vez**: P1, K1, K2, T1, T2, T5, B1 y D1 van junto a cualquier tarea de la app. T3, F1, T4 y F2 no: cambian `ventas.ts`, `inicio` y el servidor simulado, y van después de las F2 de las dos. Si llega antes que alguna, ver esa sección del plan.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | orquestador | — | 008: B1 | — | — | ∥ P1 | pendiente |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F2 | pendiente |
| K2 | frontend | Sonnet · low | K1 | — | — | ∥ T1, T2, T5, P1 | pendiente |
| T1 | tester | Opus · high | K1 | rojo | — | ∥ T2, T3, T5 | pendiente |
| T2 | tester | Opus · high | K1 | rojo | — | ∥ T1, T3, T5 | pendiente |
| T3 | tester | Opus · high | K2; 007 y 008: F2 | rojo | — | ∥ T1, T2, T5, B1 | pendiente |
| T4 | tester | Sonnet · high | T3 | rojo | — | ∥ B1, F1 | pendiente |
| T5 | tester | Opus · high | K1 | ocultos | — | ∥ T1, T2, T3 | pendiente |
| B1 | backend | Opus · medium | T1, T2 | verde | — | ∥ T3, T4, F1, F2 | pendiente |
| F1 | frontend | Opus · high | T3 | verde | — | ∥ B1, T4 | pendiente |
| F2 | frontend | Sonnet · high | F1, T4, P1 | verde | — | ∥ B1, D1, A1 | pendiente |
| D1 | devops | Haiku · medium | B1 | — | — | ∥ A1, F2 | pendiente |
| A1 | adversario | Opus · high | B1, F1 | — | sí | ∥ D1, F2 | pendiente |
| C1 | backend o frontend | Sonnet · high | A1, F2 | verde | — | no | pendiente |
| V1 | tester | Opus · high | C1, D1 | — | — | no | pendiente |
| R1 | arquitecto | Opus · high | V1 | — | — | no | pendiente |
| D2 | devops | Haiku · medium | R1 | — | — | no | pendiente |

## Preparación

### K1 · Aplicar el contrato
Contexto: `contrato/`
Escribe en: lo que hacen estos comandos; `infra/ci/base-mutantes`
Hacer: anotar en `base-mutantes` el commit anterior; `git apply --3way docs/specs/009-lista-y-anulacion/contrato/esqueleto.patch`; en `api/`, `cargo run -p servidor -- openapi`, y luego `npm run generar`. Si otra spec ya usó el 0008 de migración, esta toma el siguiente.
Hecho cuando: `cliente/openapi.json` es idéntico a `contrato/openapi.json` y `cargo clippy -p servidor` está limpio. Fallan hasta T1 y T2 solo las pruebas de la tabla del plan, y hasta K2 `npm run tipos`: es lo esperado.

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `valores.md` («Mensajes»), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 02b, 08, 08b, 09b y 24
Escribe en: `docs/diseno/`
Hacer: «Ventas» (4 estados) y «Venta» (6), «Venta lista» con «Anular venta», encendido y sin internet, e «Inicio» con «Ver ventas», anulada y sin venta de hoy. Textos exactos y botones de 48 o más. «No» y «Anular venta» ocupan el mismo lugar.
Hecho cuando: están la fuente, la imagen y su fila en el README.

### K2 · Códigos en el cliente
Contexto: `cliente/src/acceso.ts`, `cliente/openapi.json`
Escribe en: `cliente/src/acceso.ts`
Hacer: los 2 códigos en `CODIGOS` y exportar los tipos nuevos. Nada más.
Hecho cuando: `npm run tipos -w cliente` en verde.

## Pruebas en rojo

### T1 · Dominio y datos
Contexto: `plan.md` («sonda» y la tabla de pruebas), `api/crates/{dominio,datos}/src/`, `api/crates/datos/{migrations,tests}/`
Escribe en: `api/crates/{dominio,datos}/tests/`
Hacer: `Dia` con bordes de mes y bisiestos; CA-1 a CA-7, CA-10 a CA-12 y CA-14 contra las firmas. «Qué vuelve» fila por fila. «Siempre cuadra» con sus descuadres nuevos. Carreras: anular mientras se vende, se recibe, se corrige y cambia de forma, en los dos órdenes. Lo suyo de la tabla.
Hecho cuando: todo compila, cada prueba nueva falla por su `todo!()` (las de permisos ya pasan) e informas cuáles viejas cambiaron y por qué.

### T2 · Servidor
Contexto: `contrato/openapi.json`, `api/crates/servidor/{src,tests}/`, ataques de `spec.md`
Escribe en: `api/crates/servidor/tests/`
Hacer: CA-1 a CA-9 y CA-11 a CA-14 por la ruta; sus tres casos en aislamiento, con `despues_de` ajeno. CA-9 compara las respuestas de las dos bodegas letra por letra, salvo identificadores y horas. CA-13 se llama `pesada_…` y usa el rol de tienda. Confirmar que `cuerpos.rs` sigue en verde. Lo suyo de la tabla.
Hecho cuando: todo compila, cada prueba nueva falla por lo que falta e informas cuáles viejas cambiaron y por qué.

### T3 · Cliente y ventas del celular
Contexto: `plan.md` («Contratos»), `cliente/src/acceso.ts`, `app/src/ventas/`, `app/src/acceso/tests/`
Escribe en: `app/src/{acceso,productos,ventas}/*.test.ts`, `app/src/**/tests/`, `app/src/tests/`
Hacer: las tres funciones del cliente, con respuestas rotas y de otra venta; sin pantallas, CA-16 (la tabla del dinero), CA-17, CA-19 a CA-22, CA-24 y CA-25. El servidor simulado lista por páginas y anula con `valores.md`, y pierde la respuesta después de anular. CA-24 parte de un `ventas.db` escrito como lo hace la 008.
Hecho cuando: cada prueba nueva falla porque falta su función.

### T4 · Pantallas
Contexto: `plan.md` («Pantallas»), lo que dejó T3
Escribe en: `app/src/ventas/*.test.tsx`
Hacer: CA-15 a CA-25 con textos, medidas y lector de pantalla. CA-15 cuenta los toques y toca dos veces seguidas en cada pantalla del camino. CA-25 con parámetros inventados en la dirección. Lo suyo de la tabla.
Hecho cuando: cada prueba nueva falla porque falta su pantalla.

### T5 · Escenarios reservados
Contexto: `docs/02-requerimientos.md` (casos de oro), `contrato/`
Escribe en: la rama de la metodología para los escenarios reservados
Hacer: de 3 a 6 por la ruta, empezando por CO-01, CO-02 y CO-05 vendidos en días distintos y anulados en otro orden, con llegadas, conteos y cambio de forma en medio. Que ninguno repita los números de `spec.md`.
Hecho cuando: compilan y nadie más conoce su contenido.

## Implementación

### B1 · Dominio, datos y servidor
Contexto: `plan.md`, `api/crates/{dominio,datos,servidor}/`, ADR 0007
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()`. La anulación y sus filas del libro en una sola orden. «Hoy» se resuelve antes de buscar los días vecinos: ver la sonda. Sin tocar firmas, migración ni anotaciones de OpenAPI.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### F1 · Cliente y ventas del celular
Contexto: `plan.md` («Contratos»), `valores.md`, `app/src/ventas/`, `app/src/productos/catalogo.ts`
Escribe en: `cliente/src/acceso.ts`, `app/src/ventas/`
Hacer: las tres funciones, `hechas.ts`, `useVentasDelDia.ts`, `ultima` y los textos. El dinero por devolver y los días se escriben en un solo lugar.
Hecho cuando: pasan las pruebas de T3, y lint y tipos.

### F2 · Pantallas
Contexto: `docs/diseno/` (lo de P1: fuente e imagen), `plan.md` («Pantallas»), `app/src/app/{inicio,venta-lista,por-enviar}.tsx`
Escribe en: `app/src/`
Hacer: «Ventas», «Venta» con su pregunta, y los cambios en Venta lista e Inicio. Que la pregunta llegue abierta va por `recados`, nunca por la dirección.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde y `npx expo export --platform android` termina.

### D1 · Entorno
Contexto: `.github/workflows/nivel-2.yml`, `README.md`
Escribe en: `.github/`, `README.md`
Hacer: en nivel-2, vender 3 de 24 en efectivo, anularla: 201 y stock 24; repetir: 200 y 24; la lista suma 0 y dice 1 anulada. En README, cómo ver las ventas y anular una.
Hecho cuando: los pasos nuevos pasan con `docker compose` desde cero.

## Control

### A1 · Ataque
Contexto: el de su ficha; módulos «Vender y cobrar», «Stock y costo» y «Vendedores y permisos»
Escribe en: `api/crates/*/tests/adversarial_*.rs`, `app/src/ventas/adversarial*.test.ts`
Hacer: unas 15 pruebas, primero sin leer el código, empezando por lo que «Agrega» `spec.md`. Insiste en carreras con el cambio de forma, qué delata un costo o quién vendió, bordes de página y de día, y en el celular respuestas perdidas, dos toques, cambiar de cuenta con la pregunta abierta y una lista que llega tarde.
Hecho cuando: cada hallazgo se repite y tiene su fila para `HALLAZGOS.md`.

### C1 · Corregir hallazgos
Contexto: las filas de A1 y sus pruebas
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, o `app/` si el hallazgo es de ahí
Hacer: el cambio mínimo. Sin hallazgos, se omite. Segunda ronda de A1 solo si hubo medios o altos.
Hecho cuando: toda la suite en verde.

### V1 · Verificar
Contexto: `spec.md`, los escenarios de T5
Escribe en: `resultados.md`; al final, los reservados pasan a `api/crates/*/tests/`
Hacer: evidencia de cada criterio, reservados, cobertura por archivo (90 % o más), mutantes (80 % o más) y capturas comparadas con el diseño. Una base y una app de la 008, actualizadas. En la versión web, contra el servidor real: vender, anular desde los dos caminos, la red cortada al anular, y dos navegadores sobre la misma venta.
Hecho cuando: ningún criterio queda sin comando y salida, o sin su fila de R1.

### R1 · Revisión final
Contexto: el diff completo desde `infra/ci/base-mutantes`, `spec.md`, `resultados.md`
Escribe en: `docs/`
Hacer: revisar stock, días, costos y permisos. En `03-arquitectura.md`, la fila `anulaciones`, `anula` en `movimientos_stock` y quitar «anulación» de `ventas`; en `04-backlog.md`, que la etapa 2 cobra en modo avión y anula con internet, y lo de «Listo para lo que sigue»; en «Pantallas que faltan» del README de diseño, quitar la lista de ventas; ataques nuevos; en `POR-PROBAR.md`, lo de abajo.
Hecho cuando: aprobada, o devuelta con la lista exacta de cambios.

### D2 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`
Escribe en: `docs/specs/`
Hacer: `cierre.md`, fila en `METRICAS.md` y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Se equivocó recién | Vender y anular desde «Venta registrada»: ¿se encuentra el botón? ¿Se entiende cuánto devolver? |
| Sin querer | Tocar rápido y con el pulgar donde está «Anular venta»: no se anula |
| Buscar la de hace rato | Con 30 ventas del día, encontrar una por su primer producto y su monto: ¿alcanza? |
| Mala señal | Tocar «Sí, anular» y poner modo avión; volver y tocar otra vez: se anula una sola vez |
| Sin internet | Vender en modo avión e intentar anular: ¿se entiende que hay que esperar? |
| Yape y tarjeta | ¿Queda claro que la app no devuelve el dinero sola? |
| Dos celulares | Anular en uno la venta que el otro tiene abierta: el segundo no devuelve el dinero otra vez |
| Letra grande y lector de pantalla | La pregunta entera, con el monto y los dos botones, se lee y se ve sin cortar |
