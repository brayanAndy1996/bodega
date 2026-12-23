# 010 · Tareas

Empieza cuando la 009 y la 028 estén cerradas. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(010): …`. Pruebas de la app con `--maxWorkers=2`, y un proceso pesado a la vez.

**El esqueleto está hecho sobre `cfdda7e` con el esqueleto de la 009 aplicado**, que calza con ese HEAD tal cual. El de la 010 calza y compila ahí. Al implementar la 009 cambian `hechas.rs` de `datos` y de `servidor`: sobre su prototipo también calzó, pero **no compila hasta K2**. Si un fragmento no calza, el arquitecto lo rehace antes de K1. Lo que manda es `contrato/openapi.json`.

**Con la 009 y la 028 a la vez**: P1 puede ir ya. K1, K2, T1, T2, T5, B1 y D1 pueden ir junto a cualquier tarea de la 028, que no toca el servidor, si la 009 ya cerró. Lo de la app no: cambia `cobrar`, `venta-lista`, `inicio`, `ventas/[id]` y `papel.ts`.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F2 y F3 | hecha |
| K1 | orquestador | — | 009 cerrada | — | — | ∥ P1 | pendiente |
| K2 | backend | Sonnet · low | K1 | — | — | ∥ P1 | pendiente |
| K3 | frontend | Sonnet · low | K2; 028 cerrada | — | — | ∥ T1, T2, T5 | pendiente |
| T1 | tester | Opus · high | K2 | rojo | — | ∥ T2, T3, T5 | pendiente |
| T2 | tester | Opus · high | K2 | rojo | — | ∥ T1, T3, T5 | pendiente |
| T3 | tester | Opus · high | K3 | rojo | — | ∥ T1, T2, T5, B1 | pendiente |
| T4 | tester | Opus · medium | T3, P1 | rojo | — | ∥ B1, F1 | pendiente |
| T5 | tester | Opus · high | K2 | ocultos | — | ∥ T1, T2, T3 | pendiente |
| B1 | backend | Opus · medium | T1, T2 | verde | — | ∥ T3, T4, F1 a F3 | pendiente |
| F1 | frontend | Opus · high | T3 | verde | — | ∥ B1, T4 | pendiente |
| F2 | frontend | Opus · medium | F1, T4 | verde | — | ∥ F3, B1, D1, A1 | pendiente |
| F3 | frontend | Sonnet · high | F1, T4 | verde | — | ∥ F2, B1, D1, A1 | pendiente |
| D1 | devops | Haiku · medium | B1 | — | — | ∥ A1, F2, F3 | pendiente |
| A1 | adversario | Opus · high | B1, F1 | — | sí | ∥ D1, F2, F3 | pendiente |
| C1 | backend o frontend | Sonnet · high | A1, F2, F3 | verde | — | no | pendiente |
| V1 | tester | Opus · high | C1, D1 | — | — | no | pendiente |
| R1 | arquitecto | Opus · high | V1 | — | — | no | pendiente |
| D2 | devops | Haiku · medium | R1 | — | — | no | pendiente |

## Preparación

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `valores.md` («Textos»), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 07, 14, 15, 02e, 06b, 08e, 11b, 24, 25 y 26b
Escribe en: `docs/diseno/`
Hacer: los estados que lista cada pantalla. «Cobrar», «Cliente nuevo» y «Venta lista» también a 360×640, con todo lo que hace falta para seguir a la vista. Nombres inventados.
Hecho cuando: están la fuente, la imagen y su fila en el README.

### K1 · Aplicar el contrato
Contexto: `contrato/`
Escribe en: lo que hace este comando; `infra/ci/base-mutantes`
Hacer: anotar en `base-mutantes` el commit anterior y `git apply --3way docs/specs/010-fiar/contrato/esqueleto.patch`. Si otra spec ya usó el 0009 de migración, esta toma el siguiente.
Hecho cuando: calza entero. Todavía no compila.

### K2 · Que compile con la 009
Contexto: `api/crates/{datos,servidor}/src/hechas.rs`, `api/crates/datos/src/ventas.rs`
Escribe en: `api/crates/{datos,servidor}/src/hechas.rs`, `api/crates/datos/src/ventas.rs`, `api/.sqlx/`
Hacer: `Pago::leer`, en `datos/src/ventas.rs`, no conoce `fiado` y compila igual: ver un fiado daría 503. La consulta debe traer `cliente_id`. Además, los brazos que faltan. `Pago::Fiado` y `MedioDePago::Fiado` al leer y al responder, con el `cliente_id` de la venta; `Anulada::Fiada` responde `fiado_no_se_anula`. Un medio guardado que no se conoce es un error, nunca «tarjeta»: sin `_ =>`.
Hecho cuando: `cargo clippy -p servidor -- -D warnings` limpio.

### K3 · El cliente generado
Contexto: `cliente/src/acceso.ts`, `contrato/openapi.json`
Escribe en: `cliente/`
Hacer: en `api/`, `cargo run -p servidor -- openapi`, y luego `npm run generar`. Los 5 códigos en `CODIGOS` y exportar los tipos nuevos. Nada más.
Hecho cuando: `cliente/openapi.json` es idéntico a `contrato/openapi.json` y `npm run tipos -w cliente` en verde. En la app fallan los archivos que lista `plan.md`, y el papel: es lo esperado hasta F2.

## Pruebas en rojo

### T1 · Dominio y datos
Contexto: `plan.md` (la tabla de pruebas y «sonda»), `api/crates/{dominio,datos}/src/`, `api/crates/datos/{migrations,tests}/`
Escribe en: `api/crates/{dominio,datos}/tests/`
Hacer: `NombreCliente`; los 5 casos en el generador; CA-2 a CA-12 contra las firmas. «Siempre cuadra» con sus descuadres nuevos. Carreras: fiar mientras se corrige al cliente, dos creaciones con el mismo `id`, y fiar a la vez que se vende. Los permisos, uno por uno. Lo suyo de la tabla.
Hecho cuando: todo compila, cada prueba nueva falla por su `todo!()` o por lo que falta (las de permisos ya pasan) e informas cuáles viejas cambiaron y por qué.

### T2 · Servidor
Contexto: `contrato/openapi.json`, `api/crates/servidor/{src,tests}/`, ataques de `spec.md`
Escribe en: `api/crates/servidor/tests/`
Hacer: CA-2 a CA-9 y CA-11 a CA-15 por la ruta; sus cuatro casos en aislamiento, más `cliente_id` y `despues_de` ajenos. CA-13 lee todo lo que escribe el proceso. CA-15 se llama `pesada_…`, usa el rol de tienda y siembra con el disparador apagado: encendido, 200 000 filas de un cliente tardan minutos. Lo suyo de la tabla.
Hecho cuando: todo compila, cada prueba nueva falla por lo que falta e informas cuáles viejas cambiaron y por qué.

### T3 · Cliente, catálogo y ventas del celular
Contexto: `plan.md` («Contratos»), `valores.md` («En el celular», «La deuda que se ve»), `app/src/{productos/catalogo,ventas/ventas}.ts`, `app/src/**/tests/`
Escribe en: `app/src/{calculo,acceso,productos,ventas,clientes}/*.test.ts`, `app/src/**/tests/`, `app/src/tests/`
Hacer: las cuatro funciones del cliente, con respuestas rotas y de otro cliente; sin pantallas, CA-19 a CA-28 y CA-33. El servidor simulado crea, corrige, fía y pagina con `valores.md`, y pierde la respuesta después de guardar. CA-26 lee los bytes de todos los archivos. CA-33 parte de los que deja la app de la 009.
Hecho cuando: cada prueba nueva falla porque falta su función.

### T4 · Pantallas
Contexto: `docs/diseno/` de P1, `plan.md` («Pantallas»), lo que dejó T3
Escribe en: `app/src/{clientes,ventas,productos,tiquetera}/*.test.tsx`, `app/src/tiquetera/*.test.ts`
Hacer: CA-16 a CA-25 y CA-27 a CA-32 con textos, medidas y lector de pantalla. CA-16 cuenta los toques y toca dos veces «Fiar». CA-17 deja llegar una bajada que cambiaría el orden. CA-30, en cada pantalla que nombra un medio. CA-31 contra el simulador de la 028. Lo suyo de la tabla.
Hecho cuando: cada prueba nueva falla porque falta su pantalla o su texto.

### T5 · Escenarios reservados
Contexto: `docs/02-requerimientos.md` (casos de oro), `contrato/`
Escribe en: la rama de la metodología para los escenarios reservados
Hacer: de 3 a 6 por la ruta, empezando por CO-06 sin su pago y CO-09 fiado, con ventas atrasadas, correcciones y dos celulares en medio. Que ninguno repita los números de `spec.md`.
Hecho cuando: compilan y nadie más conoce su contenido.

## Implementación

### B1 · Dominio, datos y servidor
Contexto: `plan.md`, `api/crates/{dominio,datos,servidor}/`, ADR 0007
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()`; `vender` con su paso nuevo y su fila copiada de la venta en una sola orden; `cliente` en la respuesta, leído en la misma transacción. Quitar el `allow(dead_code)` de `fallo.rs`. Sin tocar firmas, migración ni anotaciones de OpenAPI.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### F1 · Cliente, catálogo y ventas del celular
Contexto: `plan.md` («Contratos»), `valores.md`, `app/src/productos/{catalogo,buscar}.ts`, `app/src/ventas/ventas.ts`
Escribe en: `cliente/src/acceso.ts`, `app/src/{calculo,clientes}/*.ts`, `app/src/productos/{catalogo,recados}.ts`, `app/src/ventas/{ventas,textos}.ts`, `app/app.json`
Hacer: todo lo que no es pantalla. Los textos que comparten F2 y F3 quedan en `clientes/textos.ts`.
Hecho cuando: pasan las pruebas de T3, y lint.

### F2 · Fiar
Contexto: `docs/diseno/` de P1 (fuente e imagen), `plan.md` («Pantallas»), `app/src/ventas/{ConHoja,HojaPorKilo}.tsx`
Escribe en: `app/src/app/{cobrar,venta-lista,inicio,por-enviar}.tsx`, `app/src/app/ventas/`, `app/src/clientes/HojaClientes.tsx`, `app/src/tiquetera/`
Hacer: «Cobrar» con su hoja, y lo fiado en las demás pantallas y en el papel. Quién quedó elegido va por `recados`, nunca por la dirección.
Hecho cuando: sus pruebas de T4 en verde y ningún archivo suyo falla en `npm run tipos`.

### F3 · Fiados, cuenta y cliente
Contexto: `docs/diseno/` de P1 (fuente e imagen), `plan.md` («Pantallas»), `app/src/productos/{Barra,Formulario}.tsx`
Escribe en: `app/src/app/{fiados.tsx,cuenta/,cliente/}`, `app/src/clientes/FormularioCliente.tsx`, `app/src/productos/Barra.tsx`
Hacer: las cuatro pantallas y la barra. Una sola plantilla para crear y corregir.
Hecho cuando: con F2, `npm run lint && npm run tipos && npm test` en verde y `npx expo export --platform android` termina.

### D1 · Entorno
Contexto: `.github/workflows/nivel-2.yml`, `README.md`
Escribe en: `.github/`, `README.md`
Hacer: en nivel-2, crear un cliente, fiarle 2.37: 201 y `deuda` 237; repetir: 200 y 237; anularla: 409 y 237. En README, cómo fiar, y que hasta la etapa 6 solo se usen nombres inventados.
Hecho cuando: los pasos nuevos pasan con `docker compose` desde cero.

## Control

### A1 · Ataque
Contexto: el de su ficha; módulos «Fiados y pagos», «Cola sin internet», «Vendedores y permisos» y «Acceso y sesiones»
Escribe en: `api/crates/*/tests/adversarial_*.rs`, `app/src/{clientes,ventas}/adversarial*.test.ts`
Hacer: unas 15 pruebas, primero sin leer el código, empezando por lo que «Agrega» `spec.md`. Tres metas: que una deuda no sea la suma de su libro, que el nombre de alguien quede donde no debe, y que se le fíe a otra persona.
Hecho cuando: cada hallazgo se repite y tiene su fila para `HALLAZGOS.md`.

### C1 · Corregir hallazgos
Contexto: las filas de A1 y sus pruebas
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, o `app/` si el hallazgo es de ahí
Hacer: el cambio mínimo. Sin hallazgos, se omite. Segunda ronda de A1 solo si hubo medios o altos.
Hecho cuando: toda la suite en verde.

### V1 · Verificar
Contexto: `spec.md`, los escenarios de T5
Escribe en: `resultados.md`; al final, los reservados pasan a `api/crates/*/tests/`
Hacer: evidencia de cada criterio, reservados, cobertura por archivo (90 % o más), mutantes (80 % o más) y capturas comparadas con el diseño, también a 360×640. Una base y una app de la 009, actualizadas. En la versión web, contra el servidor real: fiar, cortar la red al fiar y al crear, salir con un fiado por enviar y volver, y dos navegadores sobre la misma persona.
Hecho cuando: ningún criterio queda sin comando y salida, o sin su fila de R1.

### R1 · Revisión final
Contexto: el diff completo desde `infra/ci/base-mutantes`, `spec.md`, `resultados.md`
Escribe en: `docs/`
Hacer: revisar deuda, permisos y dónde queda cada nombre. En `03-arquitectura.md`, `clientes`, `movimientos_cuenta`, `ventas` y la convención «La deuda solo la mueve su libro»; en `04-backlog.md`, RF-108 pasa de la 026 a la 010, y «Listo para lo que sigue»; en el ADR 0007, `mover_deuda`; en `03b`, dónde se guarda y cuándo se borra; ataques nuevos; en `POR-PROBAR.md`, lo de abajo.
Hecho cuando: aprobada, o devuelta con la lista exacta de cambios.

### D2 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`
Escribe en: `docs/specs/`
Hacer: `cierre.md`, fila en `METRICAS.md` y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Para `POR-PROBAR.md`

Con nombres inventados.

| Qué probar | Pasos |
| --- | --- |
| Fiar rápido | Con 15 clientes, fiarle a uno desde «Cobrar»: ¿estaba entre los tres que se ven? ¿Cuántos toques fueron? |
| La persona correcta | Crear «Carmen» y «Carmen del 302» y fiarle a una: ¿se distinguen sin pensar? |
| Cliente nuevo en plena venta | «+ Cliente nuevo», guardarlo y fiarle: la venta sigue igual y él queda elegido |
| Mala señal | Guardar un cliente y poner modo avión; volver y tocar otra vez: hay uno solo |
| Sin internet | Modo avión, fiarle a alguien dos veces: la deuda sube cada vez y no salta al volver la señal |
| Alguien nuevo sin internet | ¿Se entiende por qué no se puede y qué hacer? |
| Salir con fiados por enviar | Vender en modo avión, volver la señal un momento, salir y entrar: la venta llega y dice a quién se le fió |
| El papel | Imprimir un fiado: ¿el cliente entiende que no pagó? ¿Hace falta el nombre? |
| Letra grande y lector de pantalla | «Cobrar» con alguien elegido y «Fiados» se leen completos |
