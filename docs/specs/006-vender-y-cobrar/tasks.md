# 006 · Tareas

Empieza cuando la 005 esté cerrada. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(006): …`.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | orquestador | — | 005 cerrada | — | — | ∥ P1 | hecha |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F2 | hecha |
| K2 | frontend | Sonnet · low | K1 | — | — | ∥ T1, T2, P1 | hecha |
| T1 | tester | Opus · high | K1 | rojo | — | ∥ T2, T3, T5 | hecha |
| T2 | tester | Opus · high | K1 | rojo | — | ∥ T1, T3, T5 | hecha |
| T3 | tester | Opus · high | K2 | rojo | — | ∥ T1, T2, T5 | hecha |
| T4 | tester | Sonnet · high | T3 | rojo | — | ∥ B1, B2, F1 | hecha |
| T5 | tester | Opus · high | K1 | ocultos | — | ∥ T1, T2, T3 | hecha |
| B1 | backend | Opus · medium | T1 | verde | — | ∥ F1, F2, T4 | hecha |
| B2 | backend | Sonnet · high | T2, B1 | verde | — | ∥ F1, F2, F3 | hecha |
| F1 | frontend | Opus · high | T3 | verde | — | ∥ B1, B2, T4 | hecha |
| F2 | frontend | Sonnet · high | F1, T4, P1 | verde | — | ∥ B1, B2 | hecha |
| F3 | frontend | Sonnet · high | F2 | verde | — | ∥ B2, D1, A1 | hecha |
| D1 | devops | Haiku · medium | B2 | — | — | ∥ A1, F3 | hecha |
| A1 | adversario | Opus · high | B2, F1 | — | sí | ∥ D1, F3 | hecha |
| C1 | backend o frontend | Sonnet · high | A1 | verde | — | no | hecha |
| V1 | tester | Opus · high | C1, D1, F3 | — | — | no | hecha |
| C2 | orquestador | — | V1 | — | — | no | hecha |
| R1 | arquitecto | Opus · high | C2 | — | — | no | en curso |
| D2 | devops | Haiku · medium | R1 | — | — | no | pendiente |

## Preparación

### K1 · Aplicar el contrato
Contexto: `contrato/`
Escribe en: lo que hacen estos comandos; `infra/ci/base-mutantes`
Hacer: anotar en `base-mutantes` el commit anterior; `git apply --3way docs/specs/006-vender-y-cobrar/contrato/esqueleto.patch`; en `api/`, `cargo run -p servidor -- openapi`, y luego `npm run generar`. No `generados.sh`: los vectores ya vienen y se generan desde B1.
Hecho cuando: `cliente/openapi.json` es idéntico a `contrato/openapi.json` y `cargo build -p servidor` compila. Clippy, las pruebas de Rust y `npm run tipos` fallan hasta B2, T1, T2 y T3: es lo esperado.

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 02, 03, 03b, 03c, 05, 06, 08, 09c y 18b
Escribe en: `docs/diseno/`
Hacer: 02b (vacía; una venta hecha y otra a medias; buscando; la pregunta), 03d (entró, no existe, por kilo, la pregunta), 05b (con avisos; vaciar), 06b (justo, con redondeo, «Otro» y falta), 08b (con vuelto; sin internet y con redondeo) y la barra nueva en 09c y 10c, con los textos exactos.
Hecho cuando: están la fuente, la imagen y su fila en el README.

### K2 · Códigos en el cliente
Contexto: `cliente/src/acceso.ts`, `cliente/openapi.json`
Escribe en: `cliente/src/acceso.ts`
Hacer: los 2 códigos en `CODIGOS`, y exportar `DatosVenta`, `LineaDeVenta`, `Pago` y `VentaGuardada`. Nada más.
Hecho cuando: `npm run tipos -w cliente` en verde.

## Pruebas en rojo

### T1 · Dominio y datos
Contexto: `plan.md` («sonda»), `api/crates/{dominio,datos}/src/`, `api/crates/datos/{migrations,tests}/`
Escribe en: `api/crates/{dominio,datos}/tests/`
Hacer: CA-1 a CA-10, CA-12, CA-13 y CA-31 (con carreras) contra las firmas. La regla `venta` en el generador, como la describe `valores.md`. «Siempre cuadra» junto a los saldos en `Drop`, con sus descuadres sembrados. Las dos tablas en `TIENDA` y en `foto`. Las pruebas anteriores que ponen un movimiento `venta` suelto pasan a tener su venta; y lo de la tabla «De la 005» del plan.
Hecho cuando: todo compila, cada prueba nueva falla por su `todo!()` (las de permisos ya pasan) e informas cuáles viejas cambiaron y por qué.

### T2 · Servidor
Contexto: `contrato/openapi.json`, `api/crates/servidor/{src,tests}/`, ataques de `spec.md`
Escribe en: `api/crates/servidor/tests/`
Hacer: CA-2 a CA-14 y CA-31 por la ruta, su caso en aislamiento y la misma comprobación en su `Prueba`. Topes con el valor justo y el siguiente; 32 KB justos y uno más, y que las demás rutas sigan en 16 KB. CA-11 se llama `pesada_…`.
Hecho cuando: todo compila, cada prueba nueva falla por lo que falta e informas cuáles viejas cambiaron y por qué.

### T3 · Cálculo, cliente y ventas del celular
Contexto: `plan.md` («Contratos»), `vectores/calculo.json`, `app/src/calculo/`, `app/src/productos/tests/`, `app/src/tests/expo-sqlite.ts`
Escribe en: `app/src/{calculo,productos,ventas}/*.test.ts`, `app/src/**/tests/`
Hacer: CA-1, la tabla de billetes, vuelto, `vender`, el lector de CA-16, y sin pantallas CA-15, CA-18, CA-19, CA-24 a CA-28, CA-32, CA-33 y CA-34 (textos). CA-24 mata la app tras cada operación con `falla.tras`. El servidor simulado aprende a vender y a recibir con `valores.md`, y a dar 503 a una sola venta. Lo suyo de la tabla «De la 005».
Hecho cuando: cada prueba nueva falla porque falta su función.

### T4 · Pantallas
Contexto: `plan.md` («Pantallas»), lo que dejó T3
Escribe en: `app/src/ventas/*.test.tsx`, `app/src/{acceso,productos}/*.test.tsx`
Hacer: CA-16 a CA-23, CA-25 a CA-30, CA-33 y CA-34, con textos, medidas y lector de pantalla como en la 005. CA-23 cuenta los toques. Adaptar las que esperan «Productos» al entrar o «Ajustes» en la barra, y lo suyo de la tabla «De la 005».
Hecho cuando: cada prueba nueva falla porque falta su pantalla.

### T5 · Escenarios reservados
Contexto: `docs/02-requerimientos.md` (casos de oro), `contrato/`
Escribe en: la rama de la metodología para los escenarios reservados
Hacer: de 3 a 6 por la ruta, empezando por CO-05, CO-08 y CO-09 encadenados con llegadas y correcciones. Que ninguno repita los números de `spec.md`.
Hecho cuando: compilan y nadie más conoce su contenido.

## Implementación

### B1 · Dominio y datos
Contexto: `plan.md`, `api/crates/{dominio,datos}/`, ADR 0007
Escribe en: `api/crates/{dominio,datos}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()` y, en `recibir`, la corrección `al_recibir`. Líneas y movimientos en una sola orden, sin una consulta por línea. Sin tocar firmas ni la migración. El generador no debe cambiar `vectores/calculo.json`.
Hecho cuando: `scripts/con-postgres.sh cargo test -p dominio -p datos` y clippy de ambos en verde.

### B2 · Servidor
Contexto: `plan.md`, `api/crates/servidor/src/`
Escribe en: `api/crates/servidor/src/`
Hacer: `vender`, su fila por bodega con lo que ya hace `filas.rs`, y el tope de 32 KB solo para esta ruta. Las anotaciones de OpenAPI no cambian.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### F1 · Cálculo, cliente y ventas del celular
Contexto: `plan.md` («Contratos»), `valores.md`, `cliente/src/acceso.ts`, `app/src/productos/{catalogo,useCatalogo,recados}.ts`, ADR 0006
Escribe en: `cliente/src/`, `app/src/calculo/`, `app/src/ventas/`, `app/src/productos/`, `app/src/acceso/`
Hacer: `cobro.ts`, `vender`, el lector, la venta actual con su regla de 3 horas, `ventas.db`, el envío, el stock que se ve y `textoDeStock`.
Hecho cuando: pasan las pruebas de T3, y lint y tipos.

### F2 · Escanear, venta actual, cobrar y venta lista
Contexto: `docs/diseno/` 03d, 05b, 06b y 08b (fuente e imagen), `plan.md` («Pantallas»), `app/src/app/escanear.tsx`
Escribe en: `app/src/`
Hacer: las cuatro pantallas. Vibrar con `Vibration` de React Native. Al escanear se repinta solo lo que cambia: la cámara no puede trabarse.
Hecho cuando: pasan sus pruebas de T4 y las anteriores, menos las de Detalle y las hojas, y lint y tipos.

### F3 · Inicio, barra y mudanzas
Contexto: `docs/diseno/` 02b (fuente e imagen), `plan.md` («Pantallas»), `app/src/productos/Barra.tsx`
Escribe en: `app/src/`
Hacer: Inicio por secciones, la barra desde una lista, entrar por Inicio, «Ajustes» en su nuevo lugar, «Salir» con ventas por enviar, y Detalle y las dos hojas con lo de «Cambia de la 005».
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde y `npx expo export --platform android` termina.

### D1 · Entorno
Contexto: `.github/workflows/nivel-2.yml`, `README.md`
Escribe en: `.github/`, `README.md`
Hacer: en nivel-2, con un producto de 3 en stock: vender 2 en efectivo da 201, su total y stock 1; repetirla con otro `reloj`, 200 y stock 1; con otro total, 409 `venta_ya_guardada`. En README, un paso para vender desde el celular.
Hecho cuando: los pasos nuevos pasan con `docker compose` desde cero.

## Control

### A1 · Ataque
Contexto: el de su ficha; módulos «Vender y cobrar», «Stock y costo» y «Cola sin internet»
Escribe en: `api/crates/*/tests/adversarial_*.rs`, `app/src/ventas/adversarial*.test.ts`
Hacer: unas 15 pruebas, primero sin leer el código. Insiste en repeticiones con un dato cambiado, carreras entre vender, recibir, corregir y pasar a kilo, pedidos cortados, horas imposibles, una bodega que ahoga a otra, qué delata un costo, y en el celular morir, perder el disco o cambiar de cuenta entre guardar y enviar.
Hecho cuando: cada hallazgo se repite y tiene su fila para `HALLAZGOS.md`.

### C1 · Corregir hallazgos
Contexto: las filas de A1 y sus pruebas
Escribe en: `api/crates/{datos,servidor}/src/`, o `app/` y `cliente/` si el hallazgo es de ahí
Hacer: el cambio mínimo. Sin hallazgos, se omite. Segunda ronda de A1 solo si hubo medios o altos.
Hecho cuando: toda la suite en verde.

### V1 · Verificar
Contexto: `spec.md`, los escenarios de T5
Escribe en: `resultados.md`; al final, los reservados pasan a `api/crates/*/tests/`
Hacer: evidencia de cada criterio, reservados, cobertura por archivo (90 % o más), mutantes (80 % o más, y cuánto tardaron) y capturas comparadas con el diseño. Una base y una app de la 005, actualizadas. En la versión web, contra el servidor real: escanear 3, cobrar, cortar la red, vender otra y verla llegar.
Hecho cuando: ningún criterio queda sin comando y salida, o sin su fila de R1.

### C2 · Lo que halló V1
Problemas 1 y 2 de `resultados.md`, y las dos pruebas que faltaban en la app. Los problemas 3 y 4 se aceptan: están en `HALLAZGOS.md` y en `valores.md`, «Envío».

### R1 · Revisión final
Contexto: el diff completo desde `infra/ci/base-mutantes`, `spec.md`, `resultados.md`
Escribe en: `docs/`
Hacer: revisar transacciones, permisos y costos. ADR 0005 (registro sin versión) y 0006 (qué hace ya el envío); filas `ventas`, `venta_lineas` y `bitacora` de `03-arquitectura.md`; en `valores.md` de la 005, una línea que remita a «Cambia de la 005»; en `04-backlog.md`, lo de «Listo para lo que sigue»; ataques nuevos; en `POR-PROBAR.md`, lo de abajo.
Hecho cuando: aprobada, o devuelta con la lista exacta de cambios.

### D2 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`
Escribe en: `docs/specs/`
Hacer: `cierre.md`, fila en `METRICAS.md` y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Rapidez (RNF-02) | Vender 3 productos con código, desde Inicio hasta «Venta registrada»: 20 segundos o menos |
| Escanear seguido | 5 gaseosas iguales, una tras otra: van 5. Una quieta 10 segundos: va 1. ¿1 segundo es mucho o poco? |
| Se nota que entró | Con ruido y sin mirar la pantalla: ¿basta la vibración? ¿Se distingue la que no entró? |
| Una sola mano | Todo el recorrido con el pulgar, en un celular grande |
| Mala señal | Modo avión, vender 3, cerrar la app del todo, volver a la señal y abrirla: llegan las 3 |
| Cerrar de golpe | Apagar el celular justo al confirmar: al volver, «Última venta» dice si quedó |
| Mirar un precio | Escanear uno, salir y volver al otro día: ¿se entiende la pregunta? ¿3 horas es mucho o poco? |
| Empezar sin contar | Crear 5 productos sin cantidad, vender y luego recibir: la lista no se ve en rojo y lo que llegó es lo que dice |
| Vuelto | «Otro» con el teclado abierto en un celular chico: se ven la casilla, el vuelto y el botón |
| Dos celulares | Vender en uno: el stock cambia en el otro en 30 segundos |
| Letra grande y lector de pantalla | «Van 2», el vuelto y los avisos se leen completos |
