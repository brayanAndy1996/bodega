# 013 · Tareas

Empieza cuando la 012 esté cerrada. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(013): …`. Pruebas de la app con `--maxWorkers=2`, y un proceso pesado a la vez.

**El esqueleto está hecho sobre `652bbbe`** (009 cerrada). La 010 y la 011 agregan líneas en siete de sus archivos: `plan.md`, «Dónde puede chocar». `openapi.json` no trae lo de esas specs.

**Con la 012 a la vez**: todo puede ir, menos F2, que cambia `ajustes` si la 012 también lo hace. No cambia el servidor.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K0 | arquitecto | Opus · medium | 011 cerrada | — | — | ∥ P1 | pendiente: rehacer `contrato/esqueleto.patch` contra HEAD antes de K1. Hoy no calza |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F2 | hecha |
| K1 | orquestador | — | 011 cerrada | — | — | ∥ P1 | pendiente |
| K2 | frontend | Sonnet · low | K1 | — | — | ∥ T1, T2, T5, P1 | pendiente |
| T1 | tester | Opus · high | K1 | rojo | — | ∥ T2, T3, T5 | pendiente |
| T2 | tester | Opus · high | K1 | rojo | — | ∥ T1, T3, T5 | pendiente |
| T3 | tester | Opus · high | K2, P1 | rojo | — | ∥ T1, T2, T5, B1 | pendiente |
| T5 | tester | Opus · high | K1 | ocultos | — | ∥ T1, T2, T3 | pendiente |
| B1 | backend | Opus · medium | T1, T2 | verde | — | ∥ T3, F1, F2 | pendiente |
| F1 | frontend | Sonnet · high | T3 | verde | — | ∥ B1 | pendiente |
| F2 | frontend | Sonnet · high | F1, P1 | verde | — | ∥ B1, D1, A1 | pendiente |
| D1 | devops | Haiku · medium | B1 | — | — | ∥ A1, F2 | pendiente |
| A1 | adversario | Opus · high | B1, F1 | — | sí | ∥ D1, F2 | pendiente |
| C1 | backend o frontend | Sonnet · high | A1, F2 | verde | — | no | pendiente |
| V1 | tester | Opus · high | C1, D1 | — | — | no | pendiente |
| R1 | arquitecto | Opus · high | V1 | — | — | no | pendiente |
| D2 | devops | Haiku · medium | R1 | — | — | no | pendiente |

## Preparación

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `valores.md` («Textos en la app»), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 18b, 18d, 20, 21, 26
Escribe en: `docs/diseno/`
Hacer: los estados que lista cada pantalla, con modelos y fechas de `valores.md`. La lista llena y «Ya no entran más celulares» también a 360×640, con el botón a la vista. Botones de 48 o más.
Hecho cuando: están la fuente, la imagen y su fila en el README, y «Pantallas que faltan» ya no nombra los celulares con sesión.

### K1 · Aplicar el contrato
Contexto: `contrato/`, `plan.md` («Dónde puede chocar»)
Escribe en: lo que hacen estos comandos; `infra/ci/base-mutantes`
Hacer: anotar en `base-mutantes` el commit anterior; `git apply --3way docs/specs/013-varios-celulares/contrato/esqueleto.patch`, conservando las dos partes donde choque; en `api/`, `cargo run -p servidor -- openapi`, y luego `npm run generar`. Si el 0011 ya está usado, la migración toma el siguiente.
Hecho cuando: `cargo clippy -p servidor -- -D warnings` limpio, y en `cliente/openapi.json` están las rutas, los esquemas y los códigos de `contrato/openapi.json` y no falta nada de la 010 ni de la 011. Las pruebas de `datos` no compilan hasta T1.

### K2 · El cliente
Contexto: `cliente/src/acceso.ts`, `cliente/openapi.json`
Escribe en: `cliente/src/acceso.ts`
Hacer: los 2 códigos en `CODIGOS` y exportar los tres tipos nuevos. Nada más.
Hecho cuando: `npm run tipos` en verde.

## Pruebas en rojo

### T1 · Dominio y datos
Contexto: la tabla de pruebas del final, `plan.md` («sonda»), `api/crates/{dominio,datos}/src/`, `api/crates/datos/{migrations,tests}/`
Escribe en: `api/crates/{dominio,datos}/tests/`
Hacer: `Plan` y `Modelo` con su tabla; CA-1 a CA-10, CA-12, CA-14 y la migración de CA-15 contra las firmas. Las carreras de CA-2, CA-3, CA-5 y CA-8 con sus rondas; en CA-8, también el cambio de PIN y que ningún error sea un interbloqueo. Que el plan cambie en medio de un ingreso, en los dos órdenes. Lo suyo de la tabla.
Hecho cuando: todo compila, cada prueba nueva falla por su `todo!()` o por lo que falta (la de permisos ya pasa) e informas cuáles viejas cambiaron y por qué.

### T2 · Servidor
Contexto: `contrato/openapi.json`, `api/crates/servidor/{src,tests}/`, ataques de `spec.md`
Escribe en: `api/crates/servidor/tests/`
Hacer: CA-1 a CA-16 por la ruta, menos lo que solo se ve en la base; sus casos en aislamiento. CA-7 y CA-12 comparan cuerpos letra por letra. CA-15 se llama `pesada_…`. CA-16 lee todo lo que escribe el proceso. Lo suyo de la tabla: lo que comprueban las dos de la 003 no se afloja.
Hecho cuando: todo compila, cada prueba nueva falla por lo que falta e informas cuáles viejas cambiaron y por qué.

### T3 · App
Contexto: `docs/diseno/` de P1, `plan.md` («Contratos» y «Pantallas»), `app/src/acceso/`, `app/src/**/tests/`
Escribe en: `app/src/**/*.test.{ts,tsx}`, `app/src/**/tests/`, `app/src/tests/`
Hacer: CA-17 a CA-25. El servidor simulado lleva celulares, tope y motivo, y pierde la respuesta después de cerrar o de entrar. CA-19 toca dos veces en el mismo punto. CA-23 con reloj simulado, desde «Cobrar», «Ajustes» y «Cambiar PIN», y con un mensaje que solo el servidor conoce. CA-21 busca el PIN al volver, al entrar y al llegar un enlace.
Hecho cuando: cada prueba nueva falla porque falta su función, su pantalla o su texto.

### T5 · Escenarios reservados
Contexto: `docs/02-requerimientos.md` (RF-085, RF-086, S4 y S10), `contrato/`
Escribe en: la rama de la metodología para los escenarios reservados
Hacer: de 3 a 6 por la ruta: una familia que entra, sale, cambia el PIN, pierde un celular y pasa de Negocio a Básico y de vuelta. Que ninguno repita los casos de `spec.md`.
Hecho cuando: compilan y nadie más conoce su contenido.

## Implementación

### B1 · Dominio, datos y servidor
Contexto: `valores.md`, `plan.md`, `api/crates/{dominio,datos,servidor}/src/`, ADR 0007 y 0008
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()` y lo que falta de `abrir_sesion`. Un solo lugar toma el candado y lee el plan: lo usan entrar, cerrar y `cambiar_pin`, siempre primero. Un solo lugar dice qué es un celular abierto. El mensaje del cierre se busca solo cuando el token no sirve. Sin tocar firmas, migración ni anotaciones de OpenAPI.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### F1 · Cliente y lo que no es pantalla
Contexto: `plan.md` («Contratos»), `valores.md`, `app/src/acceso/`, quienes llaman a `cerradaPorElServidor`
Escribe en: `cliente/src/acceso.ts`, `app/src/{acceso,productos,clientes}/*.ts`, `app/src/productos/{Formulario,Hoja}.tsx`, `app/src/app/cambiar-pin.tsx`
Hacer: las dos funciones, el modelo, la lista y el mensaje del cierre, con `mensaje` obligatorio: el compilador nombra a los que falten, también los de la 010 y la 011.
Hecho cuando: pasan sus pruebas de T3, y lint.

### F2 · Pantallas
Contexto: `docs/diseno/` de P1 (fuente e imagen), `plan.md` («Pantallas»), `app/src/acceso/{Bloqueado,Iconos}.tsx`, `app/src/ventas/PreguntaAnular.tsx`
Escribe en: `app/src/app/{celulares,ajustes,ingreso,registro}.tsx`, `app/src/acceso/*.tsx`
Hacer: la lista con su pregunta, el tope en «Ingreso», la fila de Ajustes y el modelo al entrar y al registrarse. La espera de 600 milisegundos es la que dejó la 011.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde y `npx expo export --platform android` termina.

### D1 · Entorno
Contexto: `.github/workflows/nivel-2.yml`, `README.md`, `valores.md` («Qué plan tiene una bodega»)
Escribe en: `.github/`, `README.md`
Hacer: en nivel-2, con la bodega inventada: entrar desde celulares nuevos hasta tener 5, el siguiente 409 con 5 en la lista, repetirlo con `cerrar` y 201, cerrar otro y quedan 4, y su token da 401. En README, cómo probarlo con dos navegadores y cómo pasar una bodega de prueba a Básico.
Hecho cuando: los pasos nuevos pasan con `docker compose` desde cero.

## Control

### A1 · Ataque
Contexto: el de su ficha; módulos «Acceso y sesiones» y «Vendedores y permisos»
Escribe en: `api/crates/*/tests/adversarial_*.rs`, `app/src/acceso/adversarial*.test.ts`
Hacer: unas 15 pruebas, primero sin leer el código, empezando por lo que «Agrega» `spec.md`. Tres metas: tener seis abiertos en Negocio o dos en Básico, que un celular cerrado reciba o guarde algo, y dejar fuera al dueño que sabe su PIN.
Hecho cuando: cada hallazgo se repite y tiene su fila para `HALLAZGOS.md`.

### C1 · Corregir hallazgos
Contexto: las filas de A1 y sus pruebas
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, o `app/` si el hallazgo es de ahí
Hacer: el cambio mínimo. Sin hallazgos, se omite. Lo corregido lo revisa otro agente. Segunda ronda de A1 solo si hubo medios o altos.
Hecho cuando: toda la suite en verde.

### V1 · Verificar
Contexto: `spec.md`, los escenarios de T5
Escribe en: `resultados.md`; al final, los reservados pasan a `api/crates/*/tests/`
Hacer: evidencia de cada criterio, reservados, cobertura por archivo (90 % o más), mutantes (80 % o más) y capturas comparadas con el diseño, también a 360×640. Una base y una app de la 011, actualizadas. En la versión web, contra el servidor real y con seis perfiles de navegador: llenar el tope, entrar cerrando uno, y ver cuánto tarda en salir el cerrado.
Hecho cuando: ningún criterio queda sin comando y salida, o sin su fila de R1.

### R1 · Revisión final
Contexto: el diff completo desde `infra/ci/base-mutantes`, `spec.md`, `resultados.md`
Escribe en: `docs/`
Hacer: revisar candado, tope, mensajes y nombres. En `03-arquitectura.md`, `sesiones` (modelo, qué es un celular abierto); en el ADR 0008, que cerrar no quita «conocido» y por qué, el tope y `cerrar` al ingresar; en `04-backlog.md`, «Listo para lo que sigue»; ataques nuevos; en `POR-PROBAR.md`, lo de abajo.
Hecho cuando: aprobada, o devuelta con la lista exacta de cambios.

### D2 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`
Escribe en: `docs/specs/`
Hacer: `cierre.md`, fila en `METRICAS.md` y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Pruebas de specs anteriores que cambian

Son todas las que fallaron al correr la suite con el prototipo:

| Qué | Por qué | Tarea |
| --- | --- | --- |
| `datos/tests/comun/mod.rs` (`Alta`) y 16 llamadas a `abrir_sesion` | Otra firma: no compilan hasta T1. Conviene un ayudante en `comun` | T1 |
| `datos`: `adversarial_permisos.rs` | `mb_plataforma` cambia `bodegas.version` | T1 |
| `datos/tests/base_acceso.rs`, CA-6 de la 002 | El uso se anota cada 10 minutos, no una vez al día | T1 |
| `servidor/tests/base_acceso.rs`, CA-6, y `base_escenarios_002.rs`, `el_numero_que_cambio_de_duena` | Lo mismo | T2 |
| `servidor/tests/base_escenarios_003.rs`: `el_wifi_del_barrio` y `un_numero_que_cambia_de_manos` | Abren más de 5 celulares: usan más cuentas, o los mismos celulares. Lo que comprueban no cambia | T2 |
| `servidor/tests/base_aislamiento.rs` | Dos rutas y `cerrar` sin caso. Además siembra una sesión por ruta, cada una con otro celular: su `ingresar` chocaría con el tope | T2 |
| Las que migran una base vieja y comparan fotos de `sesiones` (13, en `datos` y `servidor`) | Una columna más, vacía | T1 y T2 |
| En la app: las que buscan «Vuelve a entrar…» y el servidor simulado | El mensaje llega del servidor | T3 |

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Dos celulares | Entrar en los dos con la misma cuenta: ¿se reconoce cada uno por su nombre en la lista? |
| Celular perdido | Cerrarlo desde el otro, mirando los dos: ¿sale en menos de un minuto? ¿Se entiende el mensaje? |
| Con ventas por enviar | Vender en modo avión, cerrarlo desde el otro, volver a entrar: las ventas se envían |
| Lleno | Con cinco abiertos, entrar en otro: ¿se entiende que hay que elegir uno? |
| Plan Básico | Pasar la bodega a Básico (README) y entrar en el segundo: ¿se entiende por qué salió el primero? |
| Letra grande y lector de pantalla | La lista y la pregunta se leen completas |
