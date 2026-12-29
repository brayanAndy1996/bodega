# 022 · Tareas

Empieza cuando la 020 y la 021 estén cerradas; P1 no espera. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(022): …`. Pruebas de la app con `--maxWorkers=2`, y un proceso pesado a la vez. Nivel B: sin escenarios reservados, y un ataque corto.

**El esqueleto está hecho sobre `790fb09`** y no trae pruebas, `cliente/`, `.sqlx/` ni dependencias. Trae ya hechos la migración, los códigos y sus mensajes, los 403 y el 429 del contrato, y que vender y «Ya revisé» usen `confirmar_aunque_solo_ver`. `GET /v1/dueno/suscripcion` da 401 y 403, y al dueño le llega a un `todo!()`. Lo que calla, en `plan.md`, «Ojo».

**Tras K1 no compila ninguna prueba de `datos/`** hasta que T1 ponga `ahora: pedida.llega` en `comun/ventas.rs`: es lo primero. `servidor/` compila.

**Ninguna imagen, texto ni prueba lleva un precio o un número de WhatsApp de verdad.** El contacto de ejemplo es `900 000 009`.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta T3 | hecha |
| K0 | arquitecto | Opus · medium | 021 programada | — | — | ∥ P1 | hecha |
| K1 | orquestador | — | K0, 021 cerrada | — | — | no | hecha |
| K2 | frontend | Sonnet · low | K1 | — | — | ∥ T1, T2 | hecha |
| T1 | tester | Opus · high | K1 | rojo | — | ∥ T2, T3 | hecha |
| T2 | tester | Sonnet · high | K1 | rojo | — | ∥ T1, T3 | hecha |
| T3 | tester | Opus · medium | K2, P1 | rojo | — | ∥ T1, T2, B1 | hecha |
| B1 | backend | Opus · medium | T1, T2 | verde | — | ∥ T3, F1, F2 | hecha |
| F1 | frontend | Opus · medium | T3 | verde | — | ∥ B1, I1, A1 | en curso |
| F2 | frontend | Sonnet · high | F1 | verde | — | ∥ I1, A1 | pendiente |
| I1 | devops | Haiku · medium | B1 | — | — | ∥ F1, F2, A1 | hecha; falta verla con Docker en GitHub |
| A1 | adversario | Opus · high | B1, F1 | — | sí | ∥ F2, I1 | pendiente |
| C1 | backend o frontend | Sonnet · high | A1, F2 | verde | — | no | pendiente |
| V1 | tester | Sonnet · high | C1, I1 | — | — | no | pendiente |
| E1 | arquitecto | Sonnet · medium | V1 | — | — | no | pendiente |
| D1 | devops | Haiku · medium | E1 | — | — | no | pendiente |

## Preparación

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `valores.md` («Avisos», «La app en «Solo ver»» y «Textos»), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 02i, 02l, 03e, 09h, 10g, 11g, 15d, 18f, 26e, 34 y 43
Escribe en: `docs/diseno/`
Hacer: las 24 imágenes, con las piezas que ya hay. El aviso, en el gris de las notas y nunca en rojo; la tarjeta, como la de los 3 días. Si a 360 × 640 algo no cabe, avisar antes de cambiar un texto.
Hecho cuando: están la fuente, la imagen y su fila en el README, y «Pantallas que faltan» ya no nombra la suscripción.

### K0 · El esqueleto
Contexto: `plan.md` («Contratos», «Ojo» y «Qué usa»), `contrato/openapi.json`, `api/crates/` con la 021 dentro
Escribe en: `docs/specs/022-suscripcion/contrato/`, desde un clon temporal
Hacer: `esqueleto.patch`: tipos, dos códigos con su mensaje, migración, ruta y firmas con `todo!()`. `confirmar` se queda como está hasta B1, para que las suites corran. Correrlas y completar la tabla del final. Si lo programado difiere de lo que usa esta spec, corregirla antes.
Hecho cuando: calza con `git apply --3way`, compila y su OpenAPI trae lo de `openapi.json`.

### K1 · Aplicar el contrato
Contexto: `contrato/`
Escribe en: lo que hacen estos comandos; `infra/ci/base-mutantes`
Hacer: anotar en `base-mutantes` el commit anterior; `git apply --3way docs/specs/022-suscripcion/contrato/esqueleto.patch`; en `api/`, `cargo run -p servidor -- openapi`; luego `npm run generar`. Si la 0019 ya está usada, la migración toma el siguiente.
Hecho cuando: `cliente/openapi.json` tiene la operación nueva y no falta nada de antes. `npm run tipos` queda en rojo hasta K2.

### K2 · El cliente
Contexto: `cliente/src/acceso.ts`, `cliente/openapi.json`
Escribe en: `cliente/src/acceso.ts`
Hacer: los dos códigos en `CODIGOS`, los tipos, `solo_ver: false` por ahora en lo que da `leerLista`, y la firma de `verSuscripcion`, que lanza «falta».
Hecho cuando: `npm run tipos` en verde.

## Pruebas en rojo

### T1 · Dominio y datos
Contexto: la tabla del final, `plan.md` («Contratos» y «Ojo»), `valores.md` («Desde cuándo» a «`MiSuscripcion`»), `api/crates/{dominio,datos}/{src,tests}/`
Escribe en: `api/crates/{dominio,datos}/tests/`
Hacer: CA-1, CA-5 y CA-7 a CA-13. La columna y `Plazo::situacion`, comparadas en 400 fechas al azar. La carrera de CA-9, cien rondas. «Siempre cuadra» suma la marca nueva, y sus ventas se guardan con `confirmar_aunque_solo_ver`. A las bases viejas se les prestan las dos columnas, como hace `prestar_las_columnas_de_la_017`. Con 200 000 ventas, el tope no hace lenta la siguiente.
Hecho cuando: todo compila, cada prueba nueva falla por su `todo!()` o por lo que falta, e informas cuáles viejas cambiaron y por qué.

### T2 · Servidor
Contexto: `contrato/openapi.json`, `valores.md` («Errores» a «`MiSuscripcion`»), `api/crates/servidor/{src,tests}/`
Escribe en: `api/crates/servidor/tests/`
Hacer: CA-1 a CA-8 por la ruta. CA-2 y CA-3 recorren `openapi.json`: cada operación con un pedido que hoy entra, y la base, menos `sesiones`, y la carpeta de fotos comparadas antes y después. Aislamiento de la ruta nueva.
Hecho cuando: todo compila, cada prueba nueva falla por lo que falta, e informas cuáles viejas cambiaron y por qué.

### T3 · App
Contexto: `docs/diseno/` de P1, `valores.md` («Avisos» al final), `plan.md` («Contratos»), `app/src/{productos/catalogo,ventas/permiso,ventas/useMarcadas}.ts`, sus pruebas
Escribe en: `app/src/**/*.test.{ts,tsx}`, `app/src/**/tests/`
Hacer: CA-14 a CA-22, con un servidor simulado que cambia de estado, pierde respuestas, da 403 y 429, y uno viejo sin `solo_ver`. CA-14, una fila por pantalla, también con el formulario ya abierto. CA-19 lee todos los textos de `plan/`. CA-15 mueve el reloj del celular.
Hecho cuando: cada prueba nueva falla porque falta su función, su pantalla o su texto.

## Implementación

### B1 · Servidor
Contexto: `valores.md`, `plan.md`, ADR 0006, 0007 y 0016, `api/crates/datos/src/{lib,ventas,marcadas}.rs`, `api/crates/servidor/src/{fallo,ventas,marcadas,fotos,productos}.rs`
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()`; que `confirmar` frene; y vender, con su regla, su marca y su tope, mirados con el candado. Las rutas que guardan no se tocan, menos `fotos.rs`: el esqueleto ya trae sus respuestas. `hoy` y `leer_dia` de `datos`, y `escrito`, `plan_escrito` y `estado_de` de `panel.rs`, se comparten y no se copian.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### F1 · Lo que no es pantalla
Contexto: `valores.md` («La app en «Solo ver»» y «En el celular»), `app/src/productos/catalogo.ts`, `app/src/ventas/{permiso,ventas,useMarcadas}.ts`, `cliente/src/acceso.ts`
Escribe en: `cliente/src/acceso.ts`, `app/src/plan/*.ts`, `app/src/productos/catalogo.ts`, `app/src/ventas/*.ts`
Hacer: guardar y leer `solo_ver`, el permiso, cuándo se pide el plan y cuándo se olvida, y los textos. Un 403 `solo_ver` baja la lista enseguida.
Hecho cuando: pasan sus pruebas de T3, y lint.

### F2 · Pantallas
Contexto: `docs/diseno/` de P1 (fuente e imagen), `valores.md` («Lo que se apaga» y «Textos»), `app/src/app/`, `app/src/ventas/SinSenal.tsx`
Escribe en: `app/src/app/`, `app/src/{plan,productos,ventas,clientes,gastos,fotos}/*.tsx`
Hacer: «Mi plan», su fila en «Ajustes», el aviso y la tarjeta; y apagar lo de su tabla con una sola pieza, `NoSeAnota`, donde hoy se apaga por falta de internet.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde y `npx expo export --platform android` termina.

### I1 · Entorno
Contexto: `.github/workflows/nivel-2.yml`, `README.md`, los pasos de la 020 y la 021
Escribe en: `.github/`, `README.md`
Hacer: en nivel-2, vencer la bodega inventada en la base (`prueba_hasta` y `suscripcion_en`, con `mb_migra`), comprobar un 403 al anotar un gasto y un 201 al vender, activarla con el panel y anotar el gasto. En README, cómo vencer y activar una bodega para probar.
Hecho cuando: los pasos nuevos pasan con `docker compose` desde cero.

## Control

### A1 · Ataque corto
Contexto: el de su ficha; `spec.md` («Ataques que cubre»); `ATAQUES.md`, «Cola sin internet»
Escribe en: `api/crates/*/tests/adversarial_solo_ver.rs`, `app/src/plan/adversarial*.test.tsx`
Hacer: unas 10 pruebas, primero sin leer el código. Tres metas: anotar algo sin plan; perder, repetir o rechazar de más una venta que ocurrió; y bloquear a quien sí pagó.
Hecho cuando: cada hallazgo se repite y tiene su fila para `HALLAZGOS.md`.

### C1 · Corregir hallazgos
Contexto: las filas de A1 y sus pruebas
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, o `app/` y `cliente/src/` si el hallazgo es de ahí
Hacer: el cambio mínimo. Sin hallazgos, se omite. No hay segunda ronda, salvo hallazgo alto.
Hecho cuando: toda la suite en verde.

### V1 · Verificar
Contexto: `spec.md`, `docs/diseno/` de P1
Escribe en: `resultados.md`, `docs/specs/POR-PROBAR.md` (lo de abajo)
Hacer: evidencia de cada criterio, cobertura por archivo (90 % o más), mutantes (80 % o más) y errores a mano en la migración y el tope: los mutantes no tocan SQL. En la versión web, contra el servidor real: vencer con ventas en la cola, activar y deshacer. Capturas de las 24 contra el diseño. Una base de la 021, actualizada.
Hecho cuando: ningún criterio queda sin comando y salida.

### E1 · Documentos
Contexto: `resultados.md`, `spec.md`, ADR 0016
Escribe en: `docs/`
Hacer: en `03-arquitectura.md`, `bodegas`, `ventas`, «Una venta, paso a paso» y la convención nueva: nada se guarda en «Solo ver»; en `01`, qué sigue en «Solo ver»; el ADR 0016, aceptado, y una nota en el 0006; en `03b`, los datos de quien no renueva; `04-backlog.md` y los ataques nuevos.
Hecho cuando: ningún documento contradice lo construido.

### D1 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`
Escribe en: `docs/specs/`
Hacer: `cierre.md`, filas en `METRICAS.md` y `ESTADO.md`, y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Pruebas de specs anteriores que cambian

Medido sobre `790fb09`. Rust, sin el esqueleto: 1 681 pasan. Con él, los pasos de K1 y el campo `ahora` puesto en `comun/ventas.rs`: 1 608 pasan y 73 fallan. Con B1 imitado y `confirmar` frenando serían 80: la fila 7 pasa y se suman las 8 de la 3. **Ninguna falla porque `confirmar` frene.**

La app, con K1 y K2 hechos: 9 485 pasan y 5 fallan. El panel: 672 pasan. Las de la app que dependen de F1 y F2 las comprobó T3 con una imitación.

| Qué | Por qué | Tarea |
| --- | --- | --- |
| No compila ninguna de `datos/tests/`: arma la venta `comun/ventas.rs`, y solo ahí | Un campo más, `ahora` | T1 |
| Migran y comparan las filas, 23. En `datos/tests/`, 11: `adversarial_{anular,fiar,por_kilo}.rs` y 8 de `base_migracion.rs`. En `servidor/tests/`, 12: `adversarial_ventas.rs` y `base_{anulacion,cerrar_celular,escenarios_008,escenarios_009,fiados,marcadas,pagos_reglas,por_kilo,productos,stock,ventas}.rs` | Dos columnas más en `bodegas`. Una vale la hora de migrar: se quitan antes de comparar | T1, T2 |
| Escriben en una base vieja con el código nuevo, 19. En `datos/tests/`, 9 de las de arriba y 8 que hoy pasan y **fallan recién con B1**: `base_{avisos,codigos_migracion,fotos,gastos,panel_migracion}.rs` y tres `ca_12_…` de `base_migracion.rs`. En `servidor/tests/`, `base_escenarios_{008,009}.rs` | `escribir` lee `solo_ver_desde`, que esa base no tiene. Se le presta antes y se quita al migrar | T1, T2 |
| Comparan la lista de productos letra por letra, 37 en 14 archivos de `servidor/tests/`: casi todas, por `SIN_PRODUCTOS` de `comun/mod.rs`; además `base_{fotos,productos,stock,aislamiento}.rs` | Un campo más, `solo_ver`, el último | T2 |
| `servidor/tests/base_aislamiento.rs`, sus cuatro `ca_08_…` | Una operación sin caso | T2 |
| `servidor/tests/costos.rs`: `ca_09_las_ventas_hechas_…`, `ca_10_vender_…` y `ca_15_toda_ruta_del_dueno_avisa_su_403`; `clientes.rs`: `ca_14_…` | Un 403 o un 429 más, y «solo_dueno o solo_ver» | T2 |
| `servidor/tests/base_costos.rs`: `ca_15_un_vendedor_recibe_403_…` | Entra como dueño a la ruta nueva: espera a B1, sin cambiarla | — |
| `servidor/tests/base_escenarios_021.rs`, 4 de 5 | Mueven toda columna con hora, y `solo_ver_desde` la calcula la base: se deja fuera, como `prueba_hasta` | T2 |
| `adversarial_permisos.rs`, «Siempre cuadra» y las de la 020 pasan sin cambios | Se les agrega lo nuevo por CA-11 y CA-5 | T1, T2 |
| `app/src/productos/cliente.test.ts`: `bajarProductos`, cinco de CA-13 | Comparan la lista entera: trae `solo_ver`. Quedan en rojo desde K2 | T3 |
| `app/src/acceso/tests/apoyo.ts`: su servidor simulado | Responde la ruta nueva y manda `solo_ver` | T3 |
| `app/src/acceso/{ajustes,sesion}.test.tsx` | Una fila y un pedido más | T3 |
| `app/src/productos/clientes-guardados.test.ts`, `ventas/desde-la-006.test.ts` y `clientes/desde-la-010.test.ts` | Comparan las tablas de `catalogo.db`: hay una más. En rojo hasta F1 | T3 |

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Los avisos | Con una bodega a 5 días, a 1 y en gracia (el README dice cómo): vender como siempre. ¿Estorban? ¿Asustan? |
| Quedar en «Solo ver» | Vencerla con una venta a medias. ¿Se entiende qué pasó y qué hacer? |
| Vencer sin internet | Modo avión, vencerla, vender dos veces y volver a la señal: ¿entran, y las ves en «Ventas por revisar»? |
| Activar | Con el celular en la mano, activarla desde el panel: ¿vuelve solo en medio minuto? |
| Hora mal puesta | Adelantar el celular un año con el plan al día: no debe bloquearse |
| Cambiar de plan | Pasarla a Básico: ¿«Mi plan» y los celulares quedan como esperabas? |
