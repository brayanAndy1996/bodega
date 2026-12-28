# 020 · Tareas

Empieza cuando la 019 esté cerrada: las dos agregan migración y dependencias. P1 no espera. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(020): …`. Un proceso pesado a la vez.

**El esqueleto está hecho sobre `3d95101`** y no trae pruebas ni `cliente/`. Las cinco rutas que reciben algo dan 400, y las cinco que piden sesión, 401 con el texto del panel; con un token o un ingreso bien escrito llegan a un `todo!()`. Trae ya hechos `Administra`, los mensajes y `Cierre::CambioDePlan`. No trae `Filas::de_panel`, los topes nuevos, `no-store` ni la orden en `main.rs`: son de B1. Tras K1 todas las pruebas compilan.

**Ninguna contraseña, clave ni usuario de verdad entra al repositorio ni a una captura**: es público. El usuario de ejemplo es `ejemplo`; los celulares, `900 000 00x`.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F2 | hecha |
| K0 | arquitecto | Opus · medium | 019 programada | — | — | ∥ P1 | hecha |
| K1 | orquestador | — | K0, 019 cerrada | — | — | no | hecha |
| K2 | frontend | Sonnet · low | K1 | — | — | ∥ T1, T2, T5 | hecha |
| T1 | tester | Opus · high | K1 | rojo | — | ∥ T2, T3, T5 | pendiente |
| T2 | tester | Opus · high | K1 | rojo | — | ∥ T1, T3, T5 | pendiente |
| T3 | tester | Opus · high | K2, P1 | rojo | — | ∥ T1, T2, T5, B1 | en curso |
| T5 | tester | Opus · high | K1 | ocultos | — | ∥ T1, T2, T3 | pendiente |
| B1 | backend | Opus · medium | T1, T2 | verde | — | ∥ T3, F1, F2 | pendiente |
| I1 | devops | Sonnet · medium | B1 | — | — | ∥ F1, F2 | pendiente |
| F1 | frontend | Opus · medium | T3 | verde | — | ∥ B1, I1 | pendiente |
| F2 | frontend | Sonnet · high | F1, P1 | verde | — | ∥ B1, I1, A1 | pendiente |
| A1 | adversario | Opus · high | B1, F1 | — | sí | ∥ F2 | pendiente |
| C1 | backend o frontend | Sonnet · high | A1, F2 | verde | — | no | pendiente |
| V1 | tester | Opus · high | C1, I1 | — | — | no | pendiente |
| R1 | arquitecto | Opus · high | V1 | — | — | no | pendiente |
| D1 | devops | Haiku · medium | R1 | — | — | no | pendiente |

## Preparación

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `valores.md` («Pantallas y textos»), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 20, 25, 32 y 36
Escribe en: `docs/diseno/`
Hacer: los 16 estados, con las piezas de la app. Las de 1280 × 800, con la misma columna de 560 al centro. Si algo no cabe, avisar antes de cambiar un texto.
Hecho cuando: están la fuente, la imagen y su fila en el README.

### K0 · El esqueleto
Contexto: `plan.md` («Contratos» y «Dependencias»), `contrato/openapi.json`, `api/crates/`, `package.json` y `panel/package.json` de ese momento
Escribe en: `docs/specs/020-panel/contrato/`, desde un clon temporal
Hacer: `esqueleto.patch`: tipos, seis códigos con su mensaje, migración con sus permisos, rutas, firmas con `todo!()`, el acceso `panel` en `openapi`, `vitest` en `panel/` y las dependencias con sus archivos de versiones. Correr las dos suites y completar la tabla del final. Si lo programado difiere de esta spec, corregirla antes.
Hecho cuando: calza con `git apply --3way`, y clippy de `servidor` y `cargo deny check` están limpios.

### K1 · Aplicar el contrato
Contexto: `contrato/`
Escribe en: lo que hacen estos comandos; `infra/ci/base-mutantes`
Hacer: anotar en `base-mutantes` el commit anterior; `git apply --3way docs/specs/020-panel/contrato/esqueleto.patch`; en `api/`, `cargo run -p servidor -- openapi`; luego `npm install` y `npm run generar`. Si la 0017 ya está usada, la migración toma el siguiente.
Hecho cuando: `cliente/openapi.json` tiene las seis operaciones y no falta nada de antes. Quedan en rojo `npm run tipos`, hasta K2 (seis códigos en `acceso.ts`), y `npm test` en `panel/`, hasta T3: `vitest` falla si no encuentra ninguna prueba.

### K2 · El cliente
Contexto: `cliente/src/acceso.ts`, `cliente/openapi.json`
Escribe en: `cliente/src/`, `cliente/package.json`
Hacer: los seis códigos en `CODIGOS`; `src/panel.ts` con sus seis firmas, que por ahora lanzan «falta»; y `./panel` en `exports`, para que la app no lo cargue.
Hecho cuando: `npm run tipos` en verde.

## Pruebas en rojo

### T1 · Cálculo y datos
Contexto: la tabla del final, `plan.md` («Contratos» y «Ojo»), `api/crates/{dominio,datos}/{src,tests}/`
Escribe en: `api/crates/{dominio,datos}/tests/`
Hacer: F1 a F12 y «Estado» sobre `Plazo`, y un barrido: activar siempre alarga y nunca deja vencida hoy. En `datos`: CA-8, CA-12 con sus carreras, CA-13, CA-14, CA-17, y el filtro contra `situacion`. Que la suscripción sea la de su libro se comprueba al final de cada prueba, como los saldos. Lo suyo de la tabla.
Hecho cuando: todo compila y cada prueba nueva falla por su `todo!()` o por lo que falta.

### T2 · Servidor
Contexto: `contrato/openapi.json`, `plan.md` («Ojo»), `api/crates/servidor/tests/`, ataques de `spec.md`
Escribe en: `api/crates/servidor/tests/`
Hacer: CA-1 a CA-7, CA-9 a CA-16. La orden, con un terminal simulado y cortada en cada paso. La hora de los códigos se le pasa, no se espera. Dos pruebas que recorren `openapi.json`: todo `/v1/panel/` pide `panel`, y sus campos son los de la lista cerrada. CA-15 se llama `pesada_…`. Lo suyo de la tabla. Además, los 2 casos sin prueba de la 019 (`HALLAZGOS.md`): `Llegada::botar` en `fotos.rs` y `dejar_solo` en `archivos.rs`.
Hecho cuando: todo compila, cada prueba nueva falla por lo que falta e informas cuáles viejas cambiaron y por qué.

### T3 · Panel
Contexto: `docs/diseno/` de P1, `valores.md` («Pantallas y textos» y «La sesión»), `panel/src/`, `cliente/src/panel.ts`
Escribe en: `panel/src/**/*.test.{ts,tsx}`, `panel/src/tests/`
Hacer: CA-18 a CA-21 con un servidor simulado que pierde y demora respuestas, y un reloj que se adelanta. Leer el monto: `30`, `30.5`, `30,50`, `30.555`, `-1`, `1e3`, vacío. Tras cada prueba, `localStorage`, `sessionStorage`, las cookies y la dirección no tienen token, nombre ni celular.
Hecho cuando: cada prueba nueva falla porque falta su función, su pantalla o su texto.

### T5 · Escenarios reservados
Contexto: `docs/02-requerimientos.md` (RF-070, 071, 102, 104, 105, S1 y S10), `contrato/`
Escribe en: la rama de la metodología para los escenarios reservados
Hacer: de 3 a 6 por la ruta: varias bodegas durante un año, con pagos adelantados, atrasados y errados, cambios de plan, dos pestañas y celulares que venden mientras tanto. Al final se compara la base con una cuenta hecha aparte. Que ninguno repita los casos de `spec.md`.
Hecho cuando: compilan y nadie más conoce su contenido.

## Implementación

### B1 · Servidor
Contexto: `valores.md`, `plan.md`, ADR 0007, 0008 y 0014, `api/crates/servidor/src/{lib,filas,pines,intentos,sesion,acceso}.rs`, `api/crates/datos/src/{celulares,acceso,bitacora}.rs`
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()`. El orden de «Entrar»; contar en una tarea aparte, como `contar_aparte`, para que cortar la conexión no ahorre un intento. `servidor administrador USUARIO` en `main.rs`. Contraseña, código y token, en tipos sin `Debug`. Un solo límite de espera para las filas de un pedido.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### I1 · Docker y GitHub
Contexto: `infra/docker-compose.yml`, `.github/workflows/nivel-2.yml`, `README.md`, `valores.md` («La cuenta del administrador»)
Escribe en: `infra/`, `.github/`, `README.md`
Hacer: servicio `administrador` con su perfil, que `up` no levanta: `entrypoint: ["servidor", "administrador"]`, la clave de los PIN y `DATABASE_URL_MIGRA`. En nivel-2, un script de Node sin dependencias: crea una cuenta inventada, calcula el código, entra y activa una bodega, sin escribir ningún secreto en el registro. README: crear la cuenta, abrir el panel, recuperarla, y el reloj de Docker; «Pasar una bodega a Básico» ahora es con el panel, porque el comando de antes no deja fila en el libro.
Hecho cuando: los pasos nuevos pasan con `docker compose` desde cero y sobre los volúmenes de la 019.

### F1 · Lo que no es pantalla
Contexto: `plan.md`, `valores.md` («La sesión» y «Cabeceras del panel»), `cliente/src/{acceso,panel}.ts`, `panel/`
Escribe en: `cliente/src/panel.ts`, `cliente/src/acceso.ts` (solo exportar lo que comparten), `panel/src/*.ts`, `panel/{cabeceras.ts,vite.config.ts,eslint.config.js,package.json}`
Hacer: las seis llamadas, que revisan cada respuesta como las de `acceso.ts`; la sesión en memoria con su reloj; leer y mostrar montos y fechas; el historial; `preview.headers`. En ESLint, prohibir `dangerouslySetInnerHTML`, `innerHTML`, `localStorage`, `sessionStorage` y `document.cookie`.
Hecho cuando: pasan sus pruebas de T3, y lint.

### F2 · Pantallas
Contexto: `docs/diseno/` de P1 (fuente e imagen), `panel/src/{App.tsx,estilos.css,tokens.ts}`
Escribe en: `panel/src/`
Hacer: «Ingreso», «Bodegas», «Bodega» y «Activar», cada una en su archivo. Las casillas de «Ingreso» llevan `username`, `current-password` y `one-time-code`. Todo se usa con teclado, y los avisos los lee un lector de pantalla. La vista de conexión de hoy pasa a ser el aviso de «sin conexión».
Hecho cuando: `npm run lint && npm run tipos && npm test && npm run build` en verde.

## Control

### A1 · Ataque
Contexto: el de su ficha; módulo «Panel del administrador» y los ataques que «Agrega» `spec.md`
Escribe en: `api/crates/*/tests/adversarial_panel.rs`, `panel/src/tests/adversarial*.test.tsx`
Hacer: unas 15 pruebas, primero sin leer el código. Cuatro metas: entrar sin los tres datos, o entrar en una bodega con el token del panel; dejar fuera al administrador; cambiar un plan sin que quede quién; y frenar las ventas o ejecutar algo en el panel.
Hecho cuando: cada hallazgo se repite y tiene su fila para `HALLAZGOS.md`.

### C1 · Corregir hallazgos
Contexto: las filas de A1 y sus pruebas
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, o `panel/` y `cliente/src/` si el hallazgo es de ahí
Hacer: el cambio mínimo. Sin hallazgos, se omite. Lo corregido lo revisa otro agente. Segunda ronda de A1 solo si hubo medios o altos.
Hecho cuando: toda la suite en verde.

### V1 · Verificar
Contexto: `spec.md`, `docs/diseno/` de P1, los escenarios de T5
Escribe en: `resultados.md`, `docs/specs/POR-PROBAR.md` (lo de abajo); al final, los reservados pasan a `api/crates/*/tests/`
Hacer: evidencia de cada criterio, reservados con toda la suite, cobertura por archivo (90 % o más), mutantes (80 % o más), y errores a mano en el disparador y el filtro: los mutantes no tocan SQL. CA-22 con un navegador de verdad y `vite preview`. Leer todo lo que escribió el servidor. Capturas de los 16 estados contra el diseño.
Hecho cuando: ningún criterio queda sin comando y salida.

### R1 · Revisión final
Contexto: el diff completo desde `infra/ci/base-mutantes`, `spec.md`, `resultados.md`
Escribe en: `docs/`
Hacer: revisar orden, topes, candado, permisos y secretos. En `03-arquitectura.md`: las cuatro tablas, «El panel no lee ventas ni clientes», las filas y las versiones; en `03b-datos-personales.md`, qué ve el administrador y sus propios datos; notas en los ADR 0009 y 0014; en `04-backlog.md`, «Lo que la 020 deja listo»; ataques nuevos.
Hecho cuando: aprobada, o devuelta con la lista exacta de cambios.

### D1 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`
Escribe en: `docs/specs/`
Hacer: `cierre.md`, filas en `METRICAS.md` y `ESTADO.md`, y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Pruebas de specs anteriores que cambian

Sale de aplicar el esqueleto en `3d95101`, hacer los pasos de K1 y correr toda la suite. Rust: 1 385 pasan y 16 fallan, las de las filas 1 a 7. Las filas 5 y 7 se corrieron también con el 401 de B1 simulado; el 503 de la 6 sale de leerla. App: 9 162 pasan y ninguna falla. Panel: no tenía pruebas; su lint y su `build` pasan.

| Qué | Por qué | Tarea |
| --- | --- | --- |
| `datos/tests/adversarial_permisos.rs`: `los_permisos_son_exactamente_estos` | Cuatro tablas más, y `mover_suscripcion`. Se suman a `foto` y a las órdenes negadas; las tres que cambian `plan`, `prueba_hasta` y `pago_hasta` **siguen negadas**, y ahora también registrar una bodega que ya las traiga | T1 |
| `datos/tests/base_catalogo.rs`: `ca_09_…`, `el_catalogo_cumple_las_reglas` y `una_tabla_suelta_se_denuncia` | Las cuatro van en `PLATAFORMA`. `pagos_suscripcion` tiene bodega, pero apunta a `administradores`, que no: su seguridad por fila se mira aparte | T1 |
| `datos/tests/base_fotos.rs`: `ca_12_migrar_una_base_de_la_018_…`; `base_avisos.rs`: `ca_06_migrar_…`; `base_migracion.rs`: `ca_12_migrar_una_base_de_la_006_…` | Comparan los permisos de toda la base antes y después: que migren solo hasta la 0016. Probado: así pasan | T1 |
| `servidor/tests/base_aislamiento.rs`, sus cuatro `ca_08_…` | Seis operaciones sin caso: una abierta más, y otro tipo de token | T2 |
| `servidor/tests/base_token_cerrado.rs`: `ca_05_las_demas_rutas_dan_401`; `base_cerrar_celular.rs`: `ca_12_el_motivo_solo_lo_sabe_…` | Esperan los mensajes de la app. En `/v1/panel/` es siempre el del panel, sin motivo. La primera pide además un `{activacion_id}` y el caso `cambio_de_plan`. También esperan a B1 | T2 |
| `servidor/tests/cuerpos.rs`: `ca_13_…` y `topes_solo_vender_llega_a_32_kb` | Corren sin base y piden 401 o 422 para un cuerpo que se entiende. Entrar al panel necesita la base: ahí es 503. También esperan a B1 | T2 |
| `servidor/tests/base_costos.rs`: `ca_15_ninguna_ruta_de_todos_…` | Espera a B1, sin cambiarla: con el token del dueño, 401 | — |
| Las que ponen `plan` con `UPDATE bodegas`, en `datos/` y `servidor/` | Siguen en verde: usan `mb_migra`. Solo chocan con la comprobación nueva del libro si la corren | T1, T2 |

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Crear la cuenta | En la computadora, seguir «Cómo crear tu cuenta del panel» del README: ¿se entiende sin ayuda? ¿Tu app de códigos aceptó la clave? |
| Entrar | Abrir el panel y entrar. Recargar la página: ¿molesta mucho tener que entrar otra vez? |
| Activar | Registrar una bodega en el celular y activarla por 1 mes. ¿La fecha es la que esperabas? |
| Equivocarse | Activarla en Básico y deshacerlo: ¿el celular volvió a entrar sin problema? |
| Perder la app de códigos | Correr la orden otra vez con el mismo usuario: ¿la contraseña vieja ya no sirve? |
