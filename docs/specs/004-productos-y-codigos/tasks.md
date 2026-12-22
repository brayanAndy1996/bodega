# 004 · Tareas

Empieza cuando la 003 esté cerrada. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(004): …`. Nivel B: sin escenarios ocultos ni ataque.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | orquestador | — | 003 cerrada | — | — | ∥ P1 | pendiente |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F2 | hecha |
| K2 | frontend | Sonnet · medium | K1 | — | — | ∥ B1, P1 | pendiente |
| B1 | backend | Sonnet · low | K1 | — | — | ∥ K2 | pendiente |
| T1 | tester | Sonnet · high | B1 | rojo | — | ∥ T2, T3 | pendiente |
| T2 | tester | Sonnet · high | B1 | rojo | — | ∥ T1, T3 | pendiente |
| T3 | tester | Sonnet · high | K2 | rojo | — | ∥ T1, T2 | pendiente |
| T4 | tester | Sonnet · high | T3 | rojo | — | ∥ B2, B3, F1 | pendiente |
| B2 | backend | Sonnet · medium | T1 | verde | — | ∥ F1, T4 | pendiente |
| B3 | backend | Sonnet · medium | T2, B2 | verde | — | ∥ F1, F2 | pendiente |
| F1 | frontend | Opus · medium | T3 | verde | — | ∥ B2, B3, T4 | pendiente |
| F2 | frontend | Sonnet · high | F1, T4, P1 | verde | — | ∥ B3 | pendiente |
| F3 | frontend | Sonnet · high | F2 | verde | — | ∥ B3, D1 | pendiente |
| D1 | devops | Haiku · medium | B3 | — | — | ∥ F2, F3 | pendiente |
| V1 | tester | Sonnet · high | D1, F3 | — | — | no | pendiente |
| E1 | arquitecto | Sonnet · medium | V1 | — | — | no | pendiente |
| D2 | devops | Haiku · medium | E1 | — | — | no | pendiente |

## Preparación

### K1 · Aplicar el contrato
Contexto: `contrato/`
Escribe en: lo que hacen estos comandos; `infra/ci/base-mutantes`
Hacer: anotar en `base-mutantes` el commit anterior; `git apply --3way docs/specs/004-productos-y-codigos/contrato/esqueleto.patch`; luego `infra/ci/generados.sh`, que la primera vez avisa que `cliente/` cambió. Dos commits: `app/src/tests/` es de pruebas.
Hecho cuando: `cliente/openapi.json` es idéntico a `contrato/openapi.json` y `cargo build -p servidor` compila. Las pruebas de Rust no compilan hasta T1 y T2, y `npm run tipos` falla hasta K2: es lo esperado.

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 03, 09, 10 y 11
Escribe en: `docs/diseno/`
Hacer: 03b (encontrado, no existe, sin permiso y escribir el número), 09b (con lista, vacía y sin internet), 10b y 11b (nuevo, y con un código repetido), con los textos exactos.
Hecho cuando: están la fuente, la imagen y su fila en el README.

### K2 · Paquetes y códigos
Contexto: `app/package.json`, `app/app.json`, `app/metro.config.js`, `cliente/src/acceso.ts`
Escribe en: `app/`, `cliente/src/acceso.ts`, `package-lock.json`
Hacer: `npx expo install expo-camera expo-sqlite`. En `app.json`, `expo-camera` con `cameraPermission` «Mi Bodega usa la cámara para leer códigos de barras.», `microphonePermission: false` y `recordAudioAndroid: false`. En Metro, `assetExts.push('wasm')`. En Jest, `moduleNameMapper` de los dos paquetes a `src/tests/`. En el cliente, los 7 códigos en `CODIGOS`.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde y `npx expo export --platform android` termina.

### B1 · Retirar el ejemplo
Contexto: `api/crates/servidor/src/{lib,main,acceso}.rs`, `api/crates/datos/src/productos.rs`
Escribe en: `api/crates/{datos,servidor}/src/`, `api/.sqlx/`
Hacer: quitar `datos_de_ejemplo` de `Ajustes` y `Estado`, la lectura de `DATOS_DE_EJEMPLO`, el paso del registro y `poner_producto_de_ejemplo`. Nada más.
Hecho cuando: `cargo build -p servidor` compila y `rg -i ejemplo api/crates/*/src` solo da ejemplos del contrato.

## Pruebas en rojo

### T1 · Dominio y datos
Contexto: `vectores/codigos.json`, `api/crates/dominio/src/productos.rs`, `api/crates/datos/src/`, `api/crates/datos/migrations/`
Escribe en: `api/crates/{dominio,datos}/tests/`
Hacer: CA-1 a CA-9 contra las firmas, con celulares a la vez, y la migración sobre una base con las tres primeras. Adaptar las de la 002 y la 003: productos con código y versión, permisos nuevos, y las marcas invisibles que ahora se quitan.
Hecho cuando: todo compila, cada prueba nueva falla por su `todo!()` e informas cuáles viejas cambiaron y por qué.

### T2 · Servidor
Contexto: `contrato/openapi.json`, `api/crates/servidor/src/`, `api/crates/servidor/tests/`
Escribe en: `api/crates/servidor/tests/`
Hacer: CA-1 a CA-9 por las rutas y el caso de `guardar_producto` en aislamiento: con el identificador de un producto de B y `edicion` da 404; sin ella, A crea el suyo y B no cambia. Quitar las de la leche y `datos_de_ejemplo` del apoyo; adaptar las de marcas invisibles en el nombre de la bodega.
Hecho cuando: todo compila, cada prueba nueva falla por lo que falta e informas cuáles viejas cambiaron y por qué.

### T3 · Cálculo, cliente y catálogo
Contexto: `plan.md` («Contratos»), `vectores/codigos.json`, `app/src/tests/`, `app/src/acceso/tests/apoyo.ts`
Escribe en: `app/src/{calculo,productos}/*.test.ts`, `app/src/**/tests/`
Hacer: CA-3, CA-10, CA-11 (búsqueda), CA-13, CA-14 y CA-15, la tabla «Dibujo» y las dos funciones del cliente. El servidor simulado aprende `desde`, `hay_mas` y `guardar_producto`.
Hecho cuando: cada prueba nueva falla porque falta su función.

### T4 · Pantallas
Contexto: `plan.md` («Pantallas»), lo que dejó T3
Escribe en: `app/src/productos/*.test.tsx`, y las de `app/src/acceso/` que cambien
Hacer: CA-11 (tarjetas), CA-12 y CA-16 a CA-20, con textos, medidas y lector de pantalla como en la 003. Reloj simulado para los 3, 5, 8 y 30 segundos.
Hecho cuando: cada prueba nueva falla porque falta su pantalla.

## Implementación

### B2 · Dominio y datos
Contexto: `plan.md`, `api/crates/{dominio,datos}/`, ADR 0007 y 0010
Escribe en: `api/crates/{dominio,datos}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()`, la limpieza de nombres compartida con `NombreBodega` y las anotaciones, sin cambiar firmas ni la migración.
Hecho cuando: `scripts/con-postgres.sh cargo test -p dominio -p datos` y clippy en verde.

### B3 · Servidor
Contexto: `plan.md`, `api/crates/servidor/src/`
Escribe en: `api/crates/servidor/src/`
Hacer: `listar` y `guardar`. Los 409 responden `ChoqueProducto`. Las anotaciones de OpenAPI no cambian.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### F1 · Cálculo, cliente y catálogo
Contexto: `plan.md` («Contratos» y «sonda»), `valores.md`, `app/src/acceso/sesion.ts` y `navegacion.ts`
Escribe en: `cliente/src/`, `app/src/calculo/`, `app/src/productos/`, `app/src/acceso/`
Hacer: precios, códigos, barras, búsqueda, el dibujo según el nombre y las dos funciones del cliente. El catálogo guardado: bajar, conservar, borrar al salir y rehacerse.
Hecho cuando: pasan las pruebas de T3, y lint y tipos.

### F2 · Lista, detalle y formulario
Contexto: `docs/diseno/` 09b, 10b y 11b (fuente e imagen), `plan.md` («Pantallas»)
Escribe en: `app/src/`
Hacer: las tres pantallas y la barra, con `FlatList`. Sin botón de escanear hasta F3.
Hecho cuando: pasan las de la 002, la 003 y T4, menos las de escanear, y lint y tipos.

### F3 · Escanear
Contexto: `docs/diseno/` 03b (fuente e imagen), `plan.md` («Pantallas»), `valores.md` («Al escanear»)
Escribe en: `app/src/`
Hacer: la pantalla, el permiso, la luz, escribir el número y el modo que devuelve el código al formulario; el botón de la barra y el de la casilla.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde y `npx expo export --platform android` termina.

### D1 · Entorno
Contexto: `.github/workflows/nivel-2.yml`, `infra/docker-compose.yml`, `README.md`
Escribe en: `infra/`, `.github/`, `README.md`
Hacer: quitar `DATOS_DE_EJEMPLO` y la leche. En nivel-2, tras registrar: lista vacía; crear sin código da 201 con 2039370000011; repetirlo, 200; la lista trae uno; 7751271021970 da 422. En README, el paso 5 pasa a crear un producto y escanearlo.
Hecho cuando: los pasos nuevos pasan con `docker compose` desde cero.

## Control

### V1 · Verificar
Contexto: `spec.md`, `plan.md` («sonda»), `docs/specs/002-registro-e-ingreso/resultados.md`
Escribe en: `resultados.md`
Hacer: evidencia de cada criterio; mutantes en 80 % o más, que el CI exige; capturas comparadas con el diseño. En la versión web, con Chromium y un video de códigos (`--use-file-for-fake-video-capture`, Y4M), escanear contra el servidor real: uno guardado, uno que no existe, un UPC-A y uno ajeno que empieza en 2.
Hecho cuando: ningún criterio queda sin comando y salida, o sin su fila de E1.

### E1 · Documentos
Contexto: `resultados.md`, `spec.md` («Decisiones»)
Escribe en: `docs/`
Hacer: ADR 0010 y RF-098 (cifras de la bodega), glosario, filas `bodegas` y `productos` de `03-arquitectura.md`, y en `ATAQUES.md` que las marcas invisibles se quitan. Cerrar en `HALLAZGOS.md` el nombre con emoji y el tamaño de la lista. En `POR-PROBAR.md`, lo de abajo.
Hecho cuando: ningún documento contradice lo construido.

### D2 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`
Escribe en: `docs/specs/`
Hacer: `cierre.md`, fila en `METRICAS.md` y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| La cámara lee rápido (RNF-01) | 20 productos reales, de frente e inclinados: 1 segundo o menos en 19 |
| Códigos difíciles | Lata curva, bolsa arrugada, brillo y poca luz, con el rayo y sin él |
| Permiso de cámara | Negarlo, permitirlo, negarlo dos veces y volver desde los ajustes del celular |
| La cámara se apaga | Salir de «Escanear» o bloquear el celular: la luz y el aviso de cámara desaparecen |
| Sin internet | Con productos ya bajados, modo avión: abrir la app, buscar, escanear y tocar «+» |
| Cerrar de golpe | Apagar el celular mientras baja la lista; al abrir, está completa |
| Precio | El teclado de números deja escribir coma o punto |
| Buscar | Con tildes y sin ellas; la lista sube y baja sin trabarse |
| Dos celulares | Crear en uno: aparece en el otro en 30 segundos |
| Código de la app | Escanear las barras de «Detalle» desde otro celular |
