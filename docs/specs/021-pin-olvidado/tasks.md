# 021 · Tareas

Empieza cuando la 020 esté cerrada; P1 no espera. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(021): …`. Un proceso pesado a la vez.

**El esqueleto está hecho sobre `45f65c1`** y no trae pruebas, `cliente/` ni dependencias. `POST /v1/pin/olvidado` da 400 y, si se entiende, llega a un `todo!()`; también `GET /v1/ayuda` e ingresar con `cerrar_los_demas: true`. Las dos del panel dan 400 siempre que no lleven cuerpo (`plan.md`, «Ojo»). Trae ya hechos los mensajes, los motivos, el 409 de `panel_activar` y el paso de `celulares_cerrados` a la respuesta.

**Tras K1 no compila ninguna prueba de `datos/` ni de `servidor/`** hasta que T1 y T2 pongan los campos nuevos en `comun/`: es lo primero de cada una.

**Ningún número de WhatsApp de verdad entra al repositorio ni a una captura.** El contacto de ejemplo es `900 000 009`; los celulares, `900 000 00x`; el código, `1234 5678 9012`.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F1 | hecha |
| K0 | arquitecto | Opus · medium | 020 programada | — | — | ∥ P1 | hecha |
| K1 | orquestador | — | K0, 020 cerrada | — | — | no | hecha |
| K2 | frontend | Sonnet · low | K1 | — | — | ∥ T1, T2, T5 | hecha |
| T1 | tester | Opus · high | K1 | rojo | — | ∥ T2, T3, T5 | hecha |
| T2 | tester | Opus · high | K1 | rojo | — | ∥ T1, T3, T5 | hecha |
| T3 | tester | Opus · high | K2, P1 | rojo | — | ∥ T1, T2, T5, B1 | hecha |
| T5 | tester | Opus · high | K1 | ocultos | — | ∥ T1, T2, T3 | hecha |
| B1 | backend | Opus · medium | T1, T2 | verde | — | ∥ T3, F1, F2 | hecha |
| I1 | devops | Sonnet · medium | B1 | — | — | ∥ F1, F2 | hecha |
| F1 | frontend | Opus · medium | T3 | verde | — | ∥ B1, I1 | hecha |
| F2 | frontend | Sonnet · high | T3, F1 | verde | — | ∥ B1, I1, A1 | hecha |
| A1 | adversario | Opus · high | B1, F1 | — | sí | ∥ F2 | hecha |
| C1 | backend o frontend | Sonnet · high | A1, F2 | verde | — | no | hecha |
| V1 | tester | Opus · high | C1, I1 | — | — | no | hecha |
| C2 | tester, frontend y backend | Opus · medium | V1, R1 | rojo, verde | — | no | hecha |
| R1 | arquitecto | Opus · high | V1; otra vez tras C2 | — | — | no | hecha |
| D1 | devops | Haiku · medium | R1 | — | — | no | en curso |

## Preparación

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `valores.md` («En la app» y «En el panel»), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 02k, 19, 20b, 22, 37, 41 y 42
Escribe en: `docs/diseno/`
Hacer: los 25 estados, 15 de la app y 10 del panel, con las piezas que ya hay. A 360 × 640 el botón principal se ve sin desplazar, menos en «Crear mi PIN nuevo». Si algo no cabe, avisar antes de cambiar un texto.
Hecho cuando: están la fuente, la imagen y su fila en el README, y «Pantallas que faltan» ya no nombra la 021.

### K0 · El esqueleto
Contexto: `plan.md` («Contratos»), `contrato/openapi.json`, `api/crates/` con la 020 dentro
Escribe en: `docs/specs/021-pin-olvidado/contrato/`, desde un clon temporal
Hacer: `esqueleto.patch`: tipos, cuatro códigos con su mensaje, los dos motivos, migración con sus permisos, rutas y firmas con `todo!()`. Correr las dos suites y completar la tabla del final. Si la 020 quedó distinta de lo que supone `plan.md`, corregir esta spec antes.
Hecho cuando: calza con `git apply --3way`, compila y su OpenAPI trae lo de `openapi.json`.

### K1 · Aplicar el contrato
Contexto: `contrato/`
Escribe en: lo que hacen estos comandos; `infra/ci/base-mutantes`
Hacer: anotar en `base-mutantes` el commit anterior; `git apply --3way docs/specs/021-pin-olvidado/contrato/esqueleto.patch`; en `api/`, `cargo run -p servidor -- openapi`; luego `npm run generar`. Si la 0018 ya está usada, la migración toma el siguiente.
Hecho cuando: `cliente/openapi.json` tiene las cuatro operaciones y no falta nada de antes. `npm run tipos` queda en rojo hasta K2.

### K2 · El cliente
Contexto: `cliente/src/{acceso,panel}.ts`, `cliente/openapi.json`
Escribe en: `cliente/src/`
Hacer: los cuatro códigos en `CODIGOS`; las firmas `verAyuda`, `crearPinConCodigo`, `crearCodigoDePin` y `liberarNumero`, que por ahora lanzan «falta».
Hecho cuando: `npm run tipos` en verde.

## Pruebas en rojo

### T1 · Datos
Contexto: la tabla del final, `plan.md` («Contratos» y «Ojo»), `valores.md` («Usar el código» a «Permisos»), `api/crates/datos/{src,tests}/`
Escribe en: `api/crates/datos/tests/`
Hacer: CA-2, CA-3, CA-8, CA-10, CA-11 y CA-16, con sus carreras; los permisos y la tabla nueva en el catálogo. Suma las tres operaciones a `base_celulares_azar`: 200 bodegas iguales a la segunda implementación, y ningún dueño con su PIN o su código afuera. Lo suyo de la tabla.
Hecho cuando: todo compila y cada prueba nueva falla por su `todo!()` o por lo que falta.

### T2 · Servidor
Contexto: `contrato/openapi.json`, `plan.md` («Ojo»), `api/crates/servidor/tests/`, ataques de `spec.md`
Escribe en: `api/crates/servidor/tests/`
Hacer: CA-1 a CA-15 por la ruta. Las 24 horas se mueven en la base, no se esperan. CA-5 con 100 direcciones por el proxy de prueba. Las dos del panel, sin cuerpo. CA-14 lee todo lo que escribe el servidor y busca el código en cada columna de la base. Aislamiento de las cuatro rutas. Lo suyo de la tabla. Además, la foto de la base en que se busca un PIN o un código va sin lo que es al azar (identificadores, huellas, horas): seis cifras coinciden solas (`HALLAZGOS.md`, 002). Vale para `base_cambio_pin`, `base_acceso`, `base_panel_ingreso` y las nuevas, y se comprueba que un PIN guardado de verdad se nota. Y los 2 casos sin prueba de la 020 (`HALLAZGOS.md`): los 32 signos de `contrasena_nueva`, y la espera al fallar la base en `panel.rs`.
Hecho cuando: todo compila, cada prueba nueva falla por lo que falta e informas cuáles viejas cambiaron y por qué.

### T3 · App y panel
Contexto: `docs/diseno/` de P1, `valores.md` («Un dato, dos programas» a «En el panel»), `app/src/acceso/`, `panel/src/tests/`
Escribe en: `app/src/**/*.test.{ts,tsx}`, `panel/src/**/*.test.{ts,tsx}`
Hacer: CA-17 a CA-21, con un servidor simulado que pierde y demora respuestas, y uno viejo que da 404 en `/v1/ayuda` o no dice `celulares_cerrados`. El mensaje del panel, escrito una vez en `app/src/acceso/tests/`, pasa por el lector. Medidas a 360 × 640.
Hecho cuando: cada prueba nueva falla porque falta su función, su pantalla o su texto.

### T5 · Escenarios reservados
Contexto: `docs/02-requerimientos.md` (RF-003, 072, 073, 081, 106 y S9), `contrato/`
Escribe en: la rama de la metodología para los escenarios reservados
Hacer: de 3 a 6 por la ruta: varios días con robos, códigos vencidos, números ajenos, bloqueos y ventas por enviar, con el panel y tres celulares a la vez. Al final, quién entra y qué ventas hay se comparan con una cuenta hecha aparte.
Hecho cuando: compilan y nadie más conoce su contenido.

## Implementación

### B1 · Servidor
Contexto: `valores.md`, `plan.md`, ADR 0008, 0014 y 0015, `api/crates/servidor/src/{lib,acceso,panel,intentos,pines,filas,main}.rs`, `api/crates/datos/src/{acceso,celulares,suscripcion,intentos}.rs`
Escribe en: `api/crates/{datos,servidor}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()`, con el orden de «Usar el código». Además, lo que el esqueleto no trae: el pedido sin cuerpo, que `activar` mire al dueño, `por_que_se_cerro` con `numero_liberado`, el tope de 20 y las tres acciones de bitácora. El intento se cuenta en tarea aparte, como `contar_aparte`. Código y contacto, en tipos sin `Debug`. `CONTACTO_WHATSAPP` en `main.rs`, como `NOMBRES_CONTACTO`.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### I1 · Docker y GitHub
Contexto: `infra/docker-compose.yml`, `.github/workflows/nivel-2.yml`, `README.md`, `valores.md` («El contacto»)
Escribe en: `infra/`, `.github/`, `README.md`
Hacer: `CONTACTO_WHATSAPP: ${CONTACTO_WHATSAPP:-}` en `servidor`. En nivel-2, crear un código para la bodega inventada, usarlo, entrar con el PIN nuevo y liberar otra, sin escribir el código en el registro. README: poner el contacto en `infra/.env`; cómo dar un código, qué comprobar y qué hacer con un celular robado.
Hecho cuando: los pasos nuevos pasan con `docker compose` desde cero y sobre los volúmenes de la 020.

### F1 · App y llamadas
Contexto: `docs/diseno/` de P1, `valores.md` («En la app»), `app/src/app/{ingreso,registro,cambiar-pin,inicio}.tsx`, `app/src/acceso/`
Escribe en: `cliente/src/acceso.ts`, `app/src/`
Hacer: las cuatro llamadas, que revisan cada respuesta como las demás; el lector del código; «Olvidé mi PIN», «Crear mi PIN nuevo», la opción de «Ingreso», los dos avisos de «Inicio» y los enlaces de «Registro» y «Cambiar mi PIN». El WhatsApp se abre con `abrirWhatsapp`.
Hecho cuando: sus pruebas de T3, lint y tipos en verde.

### F2 · Panel
Contexto: `docs/diseno/` de P1, `valores.md` («En el panel»), `panel/src/`, `cliente/src/panel.ts`
Escribe en: `cliente/src/panel.ts`, `panel/src/`
Hacer: «Olvidó su PIN», la pregunta de liberar, los botones de «Bodega» y qué se ve sin dueño. El código vive solo en el estado de su pantalla, y se borra al salir. Los avisos los lee un lector de pantalla.
Hecho cuando: `npm run lint && npm run tipos && npm test && npm run build` en verde.

## Control

### A1 · Ataque
Contexto: el de su ficha; módulos «Acceso y sesiones» y «Panel del administrador», y los ataques que «Agrega» `spec.md`
Escribe en: `api/crates/*/tests/adversarial_pin_olvidado.rs`, `app/` y `panel/src/tests/adversarial*.test.tsx`
Hacer: unas 15 pruebas, primero sin leer el código. Cuatro metas: entrar en una cuenta ajena; dejar fuera al dueño con su PIN o su código en la mano; encontrar un código donde no debe estar; y perder ventas de un celular cerrado.
Hecho cuando: cada hallazgo se repite y tiene su fila para `HALLAZGOS.md`.

### C1 · Corregir hallazgos
Contexto: las filas de A1 y sus pruebas
Escribe en: `api/crates/{datos,servidor}/src/`, o `app/`, `panel/` y `cliente/src/` si el hallazgo es de ahí
Hacer: el cambio mínimo. Sin hallazgos, se omite. Lo corregido lo revisa otro agente. Segunda ronda de A1 solo si hubo medios o altos.
Hecho cuando: toda la suite en verde.

### V1 · Verificar
Contexto: `spec.md`, `docs/diseno/` de P1, los escenarios de T5
Escribe en: `resultados.md`, `docs/specs/POR-PROBAR.md` (lo de abajo); al final, los reservados pasan a `api/crates/*/tests/`
Hacer: evidencia de cada criterio, reservados con toda la suite, cobertura por archivo (90 % o más), mutantes (80 % o más) y errores a mano en el SQL de códigos y cierres. CA-20 con un navegador de verdad. Capturas de los 25 estados contra el diseño, con el código de ejemplo.
Hecho cuando: ningún criterio queda sin comando y salida.

### C2 · Lo que vieron V1 y R1
Contexto: las filas 021 de `HALLAZGOS.md` que dicen C2; `valores.md`, «Topes y bitácoras»
Escribe en: las pruebas primero; luego `api/crates/{datos,servidor}/src/`, `app/src/`, `panel/src/`
Hacer: el tope de 20 números liberados, cuánto esperar en el panel, el aviso «Listo. Tu PIN cambió.» donde se vuelve y las pruebas débiles.
Hecho cuando: toda la suite en verde y R1 aprueba el cambio.

### R1 · Revisión final
Contexto: el diff completo desde `infra/ci/base-mutantes`, `spec.md`, `resultados.md`
Escribe en: `docs/`
Hacer: revisar orden, candado, topes y secretos. En `03-arquitectura.md`: la tabla nueva, «Celular robado» y el riesgo 5; en `02-requerimientos.md`, qué precisan RF-003 y RF-106; en `03b`, el contacto y los datos sin dueño; notas en los ADR 0008 y 0009; cerrar el hallazgo de la 013; ataques nuevos; el backlog.
Hecho cuando: aprobada, o devuelta con la lista exacta de cambios.

### D1 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`
Escribe en: `docs/specs/`
Hacer: `cierre.md`, filas en `METRICAS.md` y `ESTADO.md`, y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Pruebas de specs anteriores que cambian

Sale de aplicar el esqueleto en `45f65c1`, hacer los pasos de K1, poner en las pruebas solo los campos nuevos y correr todo. Sin el esqueleto, Rust: 1 545 pasan. Con él: 1 528 pasan y 17 fallan; con B1 imitado, 12, las de las filas 2 a 5. App: 9 162 pasan; panel: 487; ninguna falla. Las filas 7 y 8 salen de imitar F1 y F2.

| Qué | Por qué | Tarea |
| --- | --- | --- |
| No compilan. En `datos/tests/`: `comun/{celulares,panel}.rs`, `base_celulares{,_azar,_carreras}.rs` y `base_panel_celulares.rs`. En `servidor/tests/`: `comun/mod.rs` y `base_escenarios_{003,005,006,008,009,010}.rs` | `Entrada.cerrar_los_demas`, `Apertura::Abierta { cerrados }`, `Activada::SinDueno` y `Ajustes.contacto`. Con `comun` caen todas las demás | T1, T2 |
| `datos/tests/adversarial_permisos.rs`: `los_permisos_son_exactamente_estos` | `codigos_de_pin`, con el primer `DELETE` de `mb_plataforma`, y `usuarios.activo`. Son tres listas: tablas, columnas que se cambian y columnas que se agregan | T1 |
| `datos/tests/base_catalogo.rs`: `ca_08_el_libro_…`, `ca_09_una_clave_…`, `el_catalogo_cumple_las_reglas` y `una_tabla_suelta_se_denuncia` | `codigos_de_pin` va en `TIENDA`: cumple todas sus reglas | T1 |
| `servidor/tests/base_aislamiento.rs`, sus cuatro `ca_08_…` | Cuatro operaciones sin caso, dos de ellas abiertas: ya son seis. Ahí, un PUT sin cuerpo manda una foto: `panel_liberar_numero` no la lleva | T2 |
| `servidor/tests/panel_contrato.rs`: `ca_06_todo_el_panel_…` y `ca_07_los_campos_…`; `base_panel_ingreso.rs`: `ca_06_en_el_panel_solo_sirve_el_del_panel` | Cuentan las rutas del panel, 8 y 7 ahora, y sus campos: se suma `CodigoDePin` | T2 |
| `servidor/tests/base_token_cerrado.rs`: `ca_05_las_demas_rutas_dan_401`; `base_cerrar_celular.rs`: `ca_12_el_motivo_…`; `base_costos.rs`: `ca_15_ninguna_ruta_de_todos_…`; `cuerpos.rs`: `ca_13_…` y `topes_solo_vender_llega_a_32_kb` | Esperan a B1, sin cambiarlas. Las dos primeras, por el pedido sin cuerpo | — |
| `app/src/acceso/pantallas.test.tsx`: «¿Olvidaste tu PIN?» explica…; `espera.test.tsx`: «reemplaza al formulario…»; `medidas-entrega.test.tsx`: «en 360 × 640…» | Ya no se despliega: abre otra pantalla. Fallan con F1, no con K1 | T3 |
| `app/src/acceso/{cierre-pantallas,sesion,cambiar-pin}.test.tsx`, 36 casos | Reconocían «Ingreso» por «Hola de nuevo», que en 20d deja su lugar al aviso. Ahora, por el título y la casilla del PIN | T3 |
| Ninguna del panel, ni de las que migran, ni de las que activan una bodega sin dueño | Dos botones y «Sin celular» no rompen nada; las que comparan permisos ya migran hasta la suya; ninguna activa sin dueño | — |

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Olvidar el PIN | Con dos celulares, uno como dueño: pedir el código, crearlo en el panel, copiar el mensaje, pegarlo y crear el PIN. ¿Se entiende sin ayuda? ¿Cuánto tomó? |
| Pegar el mensaje | Copiar el mensaje entero desde WhatsApp en Android y pegarlo: ¿quedan los 12 números? |
| Comprobar quién es | En el panel, leer las dos cosas por comprobar: ¿te sirven con un cliente de verdad? |
| Celular perdido | Con dos abiertos, cerrar uno desde el otro y volver a entrar marcando «Cerrar mi cuenta en los otros celulares» |
| Liberar | Registrar una bodega con el número de otra persona, liberarla y registrarla desde el celular bueno |
