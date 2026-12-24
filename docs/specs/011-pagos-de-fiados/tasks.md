# 011 · Tareas

Empieza cuando la 010 esté cerrada. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(011): …`. Pruebas de la app con `--maxWorkers=2`, y un proceso pesado a la vez.

**El esqueleto está hecho sobre `1dee9c9`**, la 010 ya programada. Lo que se corrigió después en ella es de la app y no lo toca. **No compila hasta K2.** Lo que manda es `contrato/openapi.json`.

**Con la 012 o la 013 a la vez**: P1 puede ir ya. La 012 no: cambia «Cuenta» y «Venta». K1, K2, T1, T2, T5, B1 y D1 pueden ir junto a tareas de app de otra spec que no toquen `clientes/` ni `ventas/`.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F2 y F3 | hecha |
| K1 | orquestador | — | 010 cerrada | — | — | ∥ P1 | pendiente |
| K2 | backend | Sonnet · low | K1 | — | — | ∥ P1 | pendiente |
| K3 | frontend | Sonnet · low | K2 | — | — | ∥ T1, T2, T5, P1 | pendiente |
| T1 | tester | Opus · high | K2 | rojo | — | ∥ T2, T3, T5 | pendiente |
| T2 | tester | Opus · high | K2 | rojo | — | ∥ T1, T3, T5 | pendiente |
| T3 | tester | Opus · high | K3 | rojo | — | ∥ T1, T2, T5, B1 | pendiente |
| T4 | tester | Opus · medium | T3, P1 | rojo | — | ∥ B1, F1 | pendiente |
| T5 | tester | Opus · high | K2 | ocultos | — | ∥ T1, T2, T3 | pendiente |
| B1 | backend | Opus · high | T1, T2 | verde | — | ∥ T3, T4, F1 a F3 | pendiente |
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
Contexto: `plan.md` («Pantallas»), `valores.md` (los textos), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 15, 06b, 07b, 08e, 08f, 14b, 15b, 26, 26b y 26c
Escribe en: `docs/diseno/`
Hacer: los estados que lista cada pantalla. «Registrar pago» con teclado y «Venta lista» también a 360×640. «No» y «Anular pago» ocupan el mismo lugar. Nombres y montos inventados, los de `valores.md`.
Hecho cuando: están la fuente, la imagen y su fila en el README, y «Pantallas que faltan» ya no nombra el pago de un fiado.

### K1 · Aplicar el contrato
Contexto: `contrato/`
Escribe en: lo que hace este comando; `infra/ci/base-mutantes`
Hacer: anotar en `base-mutantes` el commit anterior y `git apply --3way docs/specs/011-pagos-de-fiados/contrato/esqueleto.patch`. Si otra spec ya usó el 0010 de migración, esta toma el siguiente.
Hecho cuando: calza entero. Todavía no compila.

### K2 · Que compile con la 010
Contexto: `api/crates/{datos,servidor}/src/{clientes,hechas}.rs`
Escribe en: `api/crates/{datos,servidor}/src/{clientes,hechas}.rs`, `api/.sqlx/`
Hacer: quitar lo de `Fiada` y `fiado_no_se_anula`; al anular un fiado, `todo!("spec 011")`, no la anulación a medias. Llenar los datos nuevos de un movimiento, por ahora vacíos, y traducir `TipoDeCuenta::Pago` y su medio, también en `TipoDeCuenta::leer`. Sin `_ =>`.
Hecho cuando: `cargo clippy -p servidor -- -D warnings` limpio.

### K3 · El cliente generado
Contexto: `cliente/src/acceso.ts`, `contrato/openapi.json`
Escribe en: `cliente/`
Hacer: en `api/`, `cargo run -p servidor -- openapi`, y luego `npm run generar`. En `CODIGOS`, 4 códigos más y uno menos; exportar los tipos nuevos. Nada más.
Hecho cuando: `cliente/openapi.json` es idéntico a `contrato/openapi.json` y `npm run tipos -w cliente` en verde. Informa qué archivos de la app dejan de compilar.

## Pruebas en rojo

### T1 · Dominio y datos
Contexto: `plan.md` (la tabla de pruebas y «sonda»), `api/crates/{dominio,datos}/src/`, `api/crates/datos/{migrations,tests}/`
Escribe en: `api/crates/{dominio,datos}/tests/`
Hacer: la regla `pago` en el generador, con el archivo idéntico; CA-2 a CA-15 contra las firmas. «Siempre cuadra» con sus descuadres nuevos. CA-15 lleva su propia cuenta en memoria, escrita desde `valores.md`. Carreras: pagar mientras fían, anular a la vez un pago y su venta. Lo suyo de la tabla.
Hecho cuando: todo compila, cada prueba nueva falla por su `todo!()` (las de permisos ya pasan) e informas cuáles viejas cambiaron y por qué.

### T2 · Servidor
Contexto: `contrato/openapi.json`, `api/crates/servidor/{src,tests}/`, ataques de `spec.md`
Escribe en: `api/crates/servidor/tests/`
Hacer: CA-2 a CA-12, CA-14 y CA-16 a CA-18 por la ruta; sus dos casos en aislamiento. CA-16 compara letra por letra con lo que respondía la 009. CA-17 lee todo lo que escribe el proceso. CA-18 se llama `pesada_…`, usa el rol de tienda y siembra con el disparador apagado. Lo suyo de la tabla.
Hecho cuando: todo compila, cada prueba nueva falla por lo que falta e informas cuáles viejas cambiaron y por qué.

### T3 · Cliente y pagos del celular
Contexto: `plan.md` («Contratos»), `valores.md` («En el celular»), `app/src/clientes/`, `app/src/ventas/hechas.ts`, `app/src/**/tests/`
Escribe en: `app/src/{calculo,acceso,clientes,ventas}/*.test.ts`, `app/src/**/tests/`, `app/src/tests/`
Hacer: las dos funciones del cliente, con respuestas rotas y de otro pago o cliente; sin pantallas, CA-1, CA-20 a CA-22, CA-24, CA-27, CA-28 y CA-31. El servidor simulado paga y anula con `valores.md`, y pierde la respuesta después de guardar. CA-24, también con un fiado suyo trabado. CA-25, anulando algo de la tercera página, desde aquí y desde otro celular. CA-31 parte de los archivos que deja la app de la 010.
Hecho cuando: cada prueba nueva falla porque falta su función.

### T4 · Pantallas
Contexto: `docs/diseno/` de P1, `plan.md` («Pantallas»), lo que dejó T3
Escribe en: `app/src/{clientes,ventas,tiquetera}/*.test.tsx`, `app/src/tiquetera/*.test.ts`
Hacer: CA-19 a CA-30 con textos, medidas y lector de pantalla. CA-19 cuenta los toques. CA-26 toca dos veces en el mismo punto. CA-28 busca «Devuelve» y «Devolver» en cada estado de un fiado. CA-30 con parámetros inventados. Lo suyo de la tabla.
Hecho cuando: cada prueba nueva falla porque falta su pantalla o su texto.

### T5 · Escenarios reservados
Contexto: `docs/02-requerimientos.md` (casos de oro), `contrato/`
Escribe en: la rama de la metodología para los escenarios reservados
Hacer: de 3 a 6 por la ruta, empezando por CO-06 y CO-07 mezclados con redondeos, ventas atrasadas y anulaciones en otro orden, desde dos celulares. Que ninguno repita los números de `spec.md` ni de `valores.md`.
Hecho cuando: compilan y nadie más conoce su contenido.

## Implementación

### B1 · Dominio, datos y servidor
Contexto: `plan.md` (la consulta de «sonda»), `api/crates/{dominio,datos,servidor}/`, ADR 0007
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()`. Lo que devuelve la cuenta, en una sola orden y en una sola función, para un pago y para un fiado. `cliente` en la respuesta, leído en la misma transacción. La página de la cuenta con su redondeo y su anulación. Sin tocar firmas, migración ni anotaciones de OpenAPI.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### F1 · Cliente y pagos del celular
Contexto: `plan.md` («Contratos»), `valores.md`, `app/src/clientes/`, `app/src/productos/{catalogo,recados}.ts`, `app/src/ventas/{hechas,ventas,textos}.ts`
Escribe en: `cliente/src/acceso.ts`, `app/src/{calculo,clientes}/*.ts`, `app/src/ventas/{hechas,textos}.ts`, `app/src/ventas/PreguntaAnular.tsx` y un gancho a su lado
Hacer: todo lo que no es pantalla, y los textos que comparten F2 y F3. Sacar de `PreguntaAnular` la espera de 600 milisegundos, para que la usen las dos preguntas.
Hecho cuando: pasan las pruebas de T3, y lint.

### F2 · Registrar y anular un pago
Contexto: `docs/diseno/` de P1 (fuente e imagen), `plan.md` («Pantallas»), `app/src/app/{cobrar,cuenta/[id]}.tsx`, `app/src/ventas/{Pregunta,PreguntaAnular}.tsx`
Escribe en: `app/src/app/{pagar,cuenta}/`, `app/src/clientes/HojaPago.tsx`
Hacer: «Registrar pago», la hoja con su pregunta, y «Cuenta» con sus pagos y su saldo a favor. La espera de 600 milisegundos es la que dejó F1.
Hecho cuando: sus pruebas de T4 en verde y ningún archivo suyo falla en `npm run tipos`.

### F3 · Anular un fiado, y el saldo a favor
Contexto: `docs/diseno/` de P1 (fuente e imagen), `plan.md` («Pantallas»), `valores.md` (los textos)
Escribe en: `app/src/app/{cobrar,fiados,venta-lista}.tsx`, `app/src/app/ventas/`, `app/src/ventas/{PreguntaAnular,FilaDeCliente}.tsx`, `app/src/tiquetera/`
Hacer: la pregunta y sus cierres para un fiado, el saldo a favor donde toca y el renglón del papel.
Hecho cuando: con F2, `npm run lint && npm run tipos && npm test` en verde y `npx expo export --platform android` termina.

### D1 · Entorno
Contexto: `.github/workflows/nivel-2.yml`, `README.md`
Escribe en: `.github/`, `README.md`
Hacer: en nivel-2, sobre el cliente que ya debe 2.37: pagar 2.30 en efectivo, 201 y `deuda` 0; repetir, 200 y 0; anular la venta, 201 y −230. El paso que esperaba 409 al anularla se va. En README, cómo registrar un pago, anularlo y anular un fiado.
Hecho cuando: los pasos nuevos pasan con `docker compose` desde cero.

## Control

### A1 · Ataque
Contexto: el de su ficha; módulos «Fiados y pagos», «Vendedores y permisos» y «Acceso y sesiones»
Escribe en: `api/crates/*/tests/adversarial_*.rs`, `app/src/{clientes,ventas}/adversarial*.test.ts`
Hacer: unas 15 pruebas, primero sin leer el código, empezando por lo que «Agrega» `spec.md`. Tres metas: que un pago reste dos veces o ninguna, que un saldo a favor pase de lo que entró, y que la app pida devolver dinero de un fiado.
Hecho cuando: cada hallazgo se repite y tiene su fila para `HALLAZGOS.md`.

### C1 · Corregir hallazgos
Contexto: las filas de A1 y sus pruebas
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, o `app/` si el hallazgo es de ahí
Hacer: el cambio mínimo. Sin hallazgos, se omite. Lo corregido lo revisa otro agente. Segunda ronda de A1 solo si hubo medios o altos.
Hecho cuando: toda la suite en verde.

### V1 · Verificar
Contexto: `spec.md`, los escenarios de T5
Escribe en: `resultados.md`; al final, los reservados pasan a `api/crates/*/tests/`
Hacer: evidencia de cada criterio, reservados, cobertura por archivo (90 % o más), mutantes (80 % o más) y capturas comparadas con el diseño, también a 360×640. Una base y una app de la 010, actualizadas. En la versión web, contra el servidor real: CO-06 y CO-07, cortar la red al pagar y al anular, salir con un pago sin respuesta, y dos navegadores que cobran a la misma persona.
Hecho cuando: ningún criterio queda sin comando y salida, o sin su fila de R1.

### R1 · Revisión final
Contexto: el diff completo desde `infra/ci/base-mutantes`, `spec.md`, `resultados.md`
Escribe en: `docs/`
Hacer: revisar deuda, redondeos, permisos y nombres. En `03-arquitectura.md`, `movimientos_cuenta` y sus cuatro tipos; en `01`, que el redondeo cuenta solo mientras valga su pago y lo que pagó (RF-097); en el ADR 0007, lo que `mover_deuda` rechaza; en `04-backlog.md`, «Listo para lo que sigue»; ataques nuevos; en `POR-PROBAR.md`, lo de abajo.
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
| Cobrar una deuda | Con la persona delante, desde «Fiados» hasta «Pago anotado»: ¿cuántos toques? ¿Se encuentra «Todo»? |
| Paga una parte | Debe 22.50 y entrega 10.00: ¿se entiende cuánto queda antes de confirmar? |
| Los céntimos | Debe 8.57 y paga en efectivo: ¿se entiende por qué se cobra 8.50 y queda en cero? |
| Da un billete grande | Escribir 50 cuando debe 22.50: ¿ayuda lo del vuelto? |
| Mala señal | Anotar un pago y poner modo avión; volver a «Cuenta» y terminarlo: se resta una sola vez |
| Pago mal anotado | Anularlo desde «Cuenta»: ¿se encuentra? ¿Se entiende que la deuda vuelve? |
| Fiado a la persona equivocada | Anularlo y fiarle a la correcta: ¿queda claro que no se devuelve dinero? |
| Saldo a favor | Anular un fiado que ya tenía un pago y volver a fiarle: ¿se entiende «a favor»? |
| Dos celulares | Cobrarle todo a la misma persona desde los dos: el segundo avisa y no anota |
| Letra grande y lector de pantalla | «Registrar pago» y la pregunta de anular se leen completas |
