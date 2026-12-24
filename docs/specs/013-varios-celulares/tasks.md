# 013 · Tareas

Empieza cuando la 012 esté cerrada: las dos cambian pantallas, y aquí se prueba con toda la suite. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(013): …`. Pruebas de la app con `--maxWorkers=2`, y un proceso pesado a la vez.

**El esqueleto está hecho sobre `114978d`** (011 cerrada; la 012 no toca el servidor) y calza con todo lo que siga sin cambiar `api/`. Compila; las pruebas de `datos`, no hasta T1.

**Quién escribe qué lo exige el control de carpetas**: `contratos/`, solo el arquitecto, y ya viene en el esqueleto; `cliente/` y `app/`, frontend; `api/` sin `contratos/` ni pruebas, backend; pruebas, tester o adversario. Los generados se cambian con su comando. `git apply` solo lo puede correr el orquestador.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K0 | arquitecto | Opus · medium | 011 cerrada | — | — | ∥ P1 | hecha |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F2 | hecha |
| K1 | orquestador | — | 011 cerrada | — | — | ∥ P1 | hecha |
| K2 | frontend | Sonnet · low | K1 | — | — | ∥ T1, T2, T5, P1 | hecha |
| T1 | tester | Opus · high | K1 | rojo | — | ∥ T2, T3, T5 | hecha |
| T2 | tester | Opus · high | K1 | rojo | — | ∥ T1, T3, T5 | hecha |
| T3 | tester | Opus · high | K2, P1 | rojo | — | ∥ T1, T2, T5, B1 | hecha |
| T5 | tester | Opus · high | K1 | ocultos | — | ∥ T1, T2, T3 | hecha |
| B1 | backend | Opus · medium | T1, T2 | verde | — | ∥ T3, F1, F2 | hecha |
| F1 | frontend | Sonnet · high | T3 | verde | — | ∥ B1 | hecha |
| F2 | frontend | Sonnet · high | F1, P1 | verde | — | ∥ B1, D1, A1 | hecha |
| D1 | devops | Haiku · medium | B1 | — | — | ∥ A1, F2 | hecha |
| A1 | adversario | Opus · high | B1, F1 | — | sí | ∥ D1, F2 | en curso |
| C1 | backend o frontend | Sonnet · high | A1, F2 | verde | — | no | en curso |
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
Contexto: `contrato/`
Escribe en: lo que hacen estos comandos; `infra/ci/base-mutantes`
Hacer: anotar en `base-mutantes` el commit anterior; `git apply --3way docs/specs/013-varios-celulares/contrato/esqueleto.patch`; en `api/`, `cargo run -p servidor -- openapi`, y luego `npm run generar`. Si el 0011 ya está usado, la migración toma el siguiente.
Hecho cuando: calza entero, `cargo clippy -p servidor -- -D warnings` limpio y `cliente/openapi.json` es idéntico a `contrato/openapi.json`.

### K2 · El cliente
Contexto: `cliente/src/acceso.ts`, `cliente/openapi.json`
Escribe en: `cliente/src/acceso.ts`
Hacer: los 2 códigos en `CODIGOS` y exportar los tres tipos nuevos. Nada más.
Hecho cuando: `npm run tipos` en verde; sin los códigos no compila.

## Pruebas en rojo

### T1 · Dominio y datos
Contexto: la tabla de pruebas del final, `plan.md` («sonda»), `api/crates/{dominio,datos}/src/`, `api/crates/datos/{migrations,tests}/`
Escribe en: `api/crates/{dominio,datos}/tests/`
Hacer: `Plan` y `Modelo` con su tabla; CA-1 a CA-10, CA-12, CA-14, CA-26 y la migración de CA-15 contra las firmas. CA-26 lleva su propia cuenta, escrita desde `valores.md`, con personas que dejan de estar activas y vuelven. Las carreras de CA-2, CA-3, CA-5 y CA-8 con sus rondas; en CA-8, también el cambio de PIN y que ningún error sea un interbloqueo. Que el plan cambie en medio de un ingreso, en los dos órdenes; que venza o se cierre la sesión de quien cierra mientras espera. Con seis abiertos, puestos a mano, el dueño entra. Lo suyo de la tabla.
Hecho cuando: todo compila, cada prueba nueva falla por su `todo!()` o por lo que falta (la de permisos ya pasa) e informas cuáles viejas cambiaron y por qué.

### T2 · Servidor
Contexto: `contrato/openapi.json`, `api/crates/servidor/{src,tests}/`, ataques de `spec.md`
Escribe en: `api/crates/servidor/tests/`
Hacer: CA-1 a CA-16 por la ruta, menos lo que solo se ve en la base; sus casos en aislamiento. CA-7 y CA-12 comparan cuerpos letra por letra. CA-15 se llama `pesada_…`. CA-16 lee todo lo que escribe el proceso. Lo suyo de la tabla: lo que comprueban las dos de la 003 no se afloja.
Hecho cuando: todo compila, cada prueba nueva falla por lo que falta e informas cuáles viejas cambiaron y por qué.

### T3 · App
Contexto: `docs/diseno/` (18e, 32, 33, 20b), `plan.md` («Contratos» y «Pantallas»), `valores.md`, `app/src/acceso/`, `app/src/productos/{catalogo,recados,useCatalogo}.ts`, `app/src/**/tests/`
Escribe en: `app/src/**/*.test.{ts,tsx}`, `app/src/**/tests/`, `app/src/tests/`
Hacer: CA-17 a CA-25 y CA-27. El servidor simulado lleva celulares, tope y motivo, y pierde la respuesta después de cerrar o de entrar. CA-19 toca dos veces en el mismo punto. CA-23 con reloj simulado, desde «Cobrar», «Cuenta», «Ajustes» (también con «Salir») y «Cambiar PIN», con un mensaje que solo el servidor conoce; matando la app en cada paso, como en `clientes/salir-con-pago.test.ts`; con un fiado cuya respuesta se perdió; y con la copia de un cliente que llega tarde por `guardarClientes` y por `recibirCliente`. CA-21 busca el PIN al volver, al entrar y al llegar un enlace. CA-27, estado por estado, como `clientes/medidas-pagos.test.tsx`. Lo suyo de la tabla.
Hecho cuando: cada prueba nueva falla porque falta su función, su pantalla o su texto. Lo ya cierto (qué se borra) puede pasar desde el inicio: se dice cuál.

### T5 · Escenarios reservados
Contexto: `docs/02-requerimientos.md` (RF-085, RF-086, S4 y S10), `contrato/`
Escribe en: la rama de la metodología para los escenarios reservados
Hacer: de 3 a 6 por la ruta: una familia que entra, sale, cambia el PIN, pierde un celular y pasa de Negocio a Básico y de vuelta. Que ninguno repita los casos de `spec.md`.
Hecho cuando: compilan y nadie más conoce su contenido.

## Implementación

### B1 · Dominio, datos y servidor
Contexto: `valores.md`, `plan.md`, `api/crates/{dominio,datos,servidor}/src/`, ADR 0007 y 0008
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()` y lo que falta de `abrir_sesion`. Un solo lugar toma el candado y lee el plan: lo usan entrar, cerrar y `cambiar_pin`, siempre primero. Un solo lugar dice qué es un celular abierto: lo usan contar, listar y comprobar a quien cierra. El mensaje del cierre se busca solo cuando el token no sirve, y también con `Cerrado::SesionCerrada`. Sin tocar firmas, migración ni anotaciones de OpenAPI.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### F1 · Cliente y lo que no es pantalla
Contexto: `plan.md` («Contratos»), `valores.md`, `app/src/acceso/`, quienes llaman a `cerradaPorElServidor`
Escribe en: `cliente/src/acceso.ts`, `app/src/{acceso,productos}/*.ts`, `app/src/productos/{Formulario,Hoja}.tsx`, `app/src/app/{cambiar-pin,cobrar}.tsx`
Hacer: las dos funciones, el modelo, la lista, `irPorCierre` y el mensaje del cierre, con `mensaje` obligatorio: el compilador nombra a los cinco que faltan. En «Cobrar», cuando la sesión ya no está, no volver a «Inicio»: hoy le gana al ingreso y el mensaje del cierre se pierde.
Hecho cuando: pasan sus pruebas de T3, y lint.

### F2 · Pantallas
Contexto: `docs/diseno/` (18e, 32, 33 y 20b: fuente e imagen), `plan.md` («Pantallas»), `app/src/acceso/{Bloqueado,Iconos,Fondo}.tsx`, `app/src/ventas/PreguntaAnular.tsx`
Escribe en: `app/src/app/{celulares,ajustes,ingreso,registro,tiquetera}.tsx`, `app/src/acceso/*.tsx`
Hacer: la lista con su pregunta, el tope en «Ingreso», la fila de Ajustes, el mensaje del cierre también con «Salir», y el modelo al entrar y al registrarse. «Tiquetera» abierta por un enlace también se entera del cierre, como las demás. La espera de 600 milisegundos es `useSinApuro`, de `ventas/`. Mirar cada estado a 360×640 en la versión web antes de terminar.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde y `npx expo export --platform android` termina.

### D1 · Entorno
Contexto: `.github/workflows/nivel-2.yml`, `README.md`, `valores.md` («Qué plan tiene una bodega»)
Escribe en: `.github/`, `README.md`
Hacer: en nivel-2, antes de «Cambiar el PIN…», con la bodega inventada y sin cerrar el celular del registro: entrar desde celulares nuevos hasta tener 5, el siguiente 409 con 5 en la lista, repetirlo con `cerrar` y 201, cerrar otro y quedan 4, y su token da 401. En README, cómo probarlo con dos celulares (la versión web no viene en el proyecto) y cómo pasar una bodega de prueba a Básico.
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
Hacer: evidencia de cada criterio, reservados (con toda la suite, no solo su archivo), cobertura por archivo (90 % o más), mutantes (80 % o más) y capturas comparadas con el diseño, y a 360×640 las de CA-27. Una base de la 011 y una app de la 012, actualizadas. Los errores a mano en las consultas de contar y cerrar: los mutantes no tocan SQL. En la versión web, contra el servidor real y con seis perfiles de navegador: llenar el tope, entrar cerrando uno, y ver cuánto tarda en salir el cerrado.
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

Son **todas** las que fallaron al correr las dos suites enteras con el prototipo: 28 de 883 en Rust y 1 de 7 044 en la app (con lo de la 012 en `9a62361`).

| Qué | Por qué | Tarea |
| --- | --- | --- |
| `datos/tests/comun/mod.rs` (`Alta`) y 16 llamadas a `abrir_sesion`, en `base_{acceso,bitacora,escenarios_002,pin}.rs` | Otra firma: no compilan hasta T1. Conviene un ayudante en `comun` | T1 |
| `datos`: `adversarial_permisos.rs`, `los_permisos_son_exactamente_estos` | `mb_plataforma` cambia `bodegas.version` | T1 |
| `datos/tests/base_acceso.rs`, `ca_06_noventa_dias_sin_uso_y_un_aviso_de_uso_al_dia` | A las 23 horas ahora sí se anota: cada 10 minutos, no una vez al día | T1 |
| `servidor/tests/base_acceso.rs`, `ca_06_noventa_dias_sin_uso_o_persona_inactiva`; `base_escenarios_002.rs`, `el_numero_que_cambio_de_duena` | Lo mismo | T2 |
| `servidor/tests/base_escenarios_003.rs`: `el_wifi_del_barrio` y `un_numero_que_cambia_de_manos` | Abren 31 y 8 celulares: usan más cuentas, o los mismos celulares. Lo que comprueban no cambia | T2 |
| `servidor/tests/base_aislamiento.rs`, sus cuatro `ca_08_…` | Dos rutas y `cerrar` sin caso. Además siembra una sesión por ruta, cada una con otro celular: su `ingresar` chocaría con el tope | T2 |
| Fotos de `sesiones` al migrar, en `datos` (10): las 7 de `base_migracion.rs` y `migrar_con_una_venta_…` en `adversarial_{por_kilo,anular,fiar}.rs` | Una columna más, vacía | T1 |
| Lo mismo en `servidor` (8): `…migrar…` en `base_{productos,stock,ventas,por_kilo,anulacion,fiados,pagos_reglas}.rs`, y `adversarial_ventas.rs`, `vender_con_lo_raro_que_dejo_la_005` | Lo mismo | T2 |
| `app/src/acceso/ajustes.test.tsx`, «solo se tocan…» | Una fila más | T3 |
| `app/src/acceso/tests/apoyo.ts`, el servidor simulado | Dos operaciones, el tope y el motivo. No falla: hay que agregarlo | T3 |

Las que buscan «Vuelve a entrar…» **no cambian**: el servidor simulado ya manda ese mensaje.

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Dos celulares | Entrar en los dos con la misma cuenta: ¿se reconoce cada uno por su nombre en la lista? |
| Celular perdido | Cerrarlo desde el otro, mirando los dos: ¿sale en menos de un minuto? ¿Se entiende el mensaje? |
| Con ventas por enviar | Vender en modo avión, cerrarlo desde el otro, volver a entrar: las ventas se envían |
| Lleno | Con cinco abiertos, entrar en otro: ¿se entiende que hay que elegir uno? |
| Plan Básico | Pasar la bodega a Básico (README) y entrar en el segundo: ¿se entiende por qué salió el primero? |
| Letra grande y lector de pantalla | La lista y la pregunta se leen completas |
