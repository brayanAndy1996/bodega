# 002 · Tareas

Los roles ya funcionan con sus hooks. K1 y `api/.cargo/mutants.toml` los hace el orquestador: un hook impide `git apply` a los roles y a devops escribir en `api/`. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(002): …`.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | orquestador | — | — | — | — | ∥ K2, D1 | pendiente |
| K2 | frontend | Sonnet · medium | — | — | — | ∥ K1, D1 | pendiente |
| D1 | devops | Haiku · medium | — | — | — | ∥ K1, K2 | pendiente |
| T1 | tester | Opus · high | K1 | rojo | — | ∥ T2 | pendiente |
| T2 | tester | Sonnet · high | K1, K2 | rojo | — | ∥ T1 | pendiente |
| T3 | tester | Opus · high | K1 | ocultos | — | ∥ T1, T2 | pendiente |
| B1 | backend | Sonnet · high | T1 | verde | — | ∥ F1, F2 | pendiente |
| B2 | backend | Sonnet · high | B1 | verde | — | ∥ F1, F2 | pendiente |
| F1 | frontend | Sonnet · medium | T2 | verde | — | ∥ B1, B2 | pendiente |
| F2 | frontend | Sonnet · medium | F1 | verde | — | ∥ B1, B2 | pendiente |
| D2 | devops | Haiku · medium | B2, F2 | — | — | ∥ A1 | pendiente |
| A1 | adversario | Opus · high | B2 | — | sí | ∥ D2 | pendiente |
| C1 | backend o frontend | Sonnet · high | A1 | verde | — | no | pendiente |
| V1 | tester | Opus · high | C1, D2 | — | — | no | pendiente |
| R1 | arquitecto | Opus · high | V1 | — | — | no | pendiente |
| D3 | devops | Haiku · medium | R1 | — | — | no | pendiente |

## Preparación

### K1 · Aplicar el contrato
Contexto: `contrato/`
Escribe en: `api/` y `cliente/`, solo lo que hacen estos comandos
Hacer: `git apply docs/specs/002-registro-e-ingreso/contrato/esqueleto.patch`; luego `infra/ci/generados.sh`, que la primera vez avisa que `cliente/` cambió.
Hecho cuando: `cliente/openapi.json` es idéntico a `contrato/openapi.json` y `cargo build -p servidor` compila (en `api/`, con `SQLX_OFFLINE=true`). Las pruebas de `servidor` no compilan hasta T1: es lo esperado.

### K2 · Paquetes y navegación
Contexto: `app/package.json`, `app/App.tsx`, `app/app.json`
Escribe en: `app/` y `package-lock.json`
Hacer: con `npx expo install`, `expo-router`, `expo-secure-store` y `expo-crypto`; en desarrollo, `@testing-library/react-native` 14. `main` pasa a `expo-router/entry`; `scheme`, `mibodega`. `src/app/_layout.tsx` carga la letra y `src/app/index.tsx` muestra por ahora la pantalla de conexión.
Hecho cuando: lint, tipos y pruebas pasan y `npx expo export --platform android` termina. Informa si `npm audit` trae avisos en paquetes que viajan en la app.

### D1 · Mutantes en el CI
Contexto: `plan.md` («Lo que enseñó la sonda»), `.github/workflows/nivel-2.yml`, `api/scripts/con-postgres.sh`
Escribe en: `infra/ci/`, `.github/`, `api/.cargo/mutants.toml`, `.gitignore`
Hacer: `infra/ci/mutantes.sh`: compara con el commit escrito en `infra/ci/base-mutantes` (hoy, el anterior a K1) usando `git diff --relative=api`, solo `crates/*/src`; corre `cargo mutants --in-diff` con `con-postgres.sh` y `TMPDIR` con enlaces. En `mutants.toml`: `test_workspace = true` y excluir `main.rs`. Muertos = (`caught` + `timeout`) ÷ (`caught` + `timeout` + `missed`).
Hecho cuando: con menos de 80 % sale con error, sin mutantes sale bien, y nivel-2 lo corre con cargo-mutants 27.1.0. Los códigos 2 y 3 de cargo-mutants no son falla; cualquier otro, sí.

## Pruebas en rojo

### T1 · Servidor
Contexto: `contrato/openapi.json`, las firmas nuevas de `api/crates/*/src/`, `api/crates/*/tests/`, ataques de «Acceso y sesiones»
Escribe en: `api/crates/*/tests/`
Hacer: CA-1 a CA-12 (parte del servidor). Archivos: `dominio/tests/acceso.rs`, `datos/tests/base_acceso.rs`, `servidor/tests/base_acceso.rs`, `servidor/tests/base_aislamiento.rs`; ampliar `base_catalogo.rs` y adaptar las de salud a `Ajustes`.
Hecho cuando: todo compila y cada prueba nueva falla por su `todo!()` o por lo que falta, no por un error de montaje. Las de permisos y catálogo ya pasan: la migración está en el esqueleto.

### T2 · App y cliente
Contexto: `plan.md` («Contratos» y «Lo que enseñó la sonda»), `docs/diseno/fuente/` 01b, 19 y 20
Escribe en: `app/src/acceso/*.test.ts` y `*.test.tsx`
Hacer: CA-12 a CA-15 con `renderRouter('./src/app')`, buscando por los textos y etiquetas de las pantallas; `fetch` simulado, sin servidor.
Hecho cuando: los tipos se resuelven, salvo `cliente/src/acceso.ts`, y cada prueba falla porque falta su pantalla o función.

### T3 · Escenarios ocultos
Contexto: solo `spec.md`, `contrato/` y `ATAQUES.md`
Escribe en: la carpeta **fuera del repositorio** que indique el orquestador en su mensaje
Hacer: en un clon aparte, también fuera, 3 a 6 escenarios que combinen criterios y no repitan los de T1. No se escribe su ruta ni su tema en el repositorio ni en informes que lean B, F o A.
Hecho cuando: compilan contra el esqueleto y el orquestador anota en `resultados.md` el SHA-256 de la carpeta empaquetada, para probar que no cambiaron.

## Implementación

### B1 · Dominio y datos
Contexto: `plan.md`, `api/crates/{dominio,datos}/`, ADR 0002 y 0007
Escribe en: `api/crates/dominio/src/`, `api/crates/datos/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()` de `dominio` y `datos`, sin cambiar firmas ni la migración.
Hecho cuando: `scripts/con-postgres.sh cargo test -p dominio -p datos` y clippy en verde.

### B2 · Servidor
Contexto: `plan.md`, `api/crates/servidor/`, ADR 0008
Escribe en: `api/crates/servidor/src/`
Hacer: errores, PIN, sesión y las cuatro rutas. Argon2 en `spawn_blocking` con 4 turnos; sin cuenta se compara contra un hash señuelo. Las anotaciones de OpenAPI no cambian.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### F1 · Cliente y sesión guardada
Contexto: `plan.md` («Contratos»), `cliente/src/index.ts`, `app/src/conexion/direccion.ts`
Escribe en: `cliente/src/`, `app/src/acceso/`
Hacer: `cliente/src/acceso.ts`, exportado desde `index.ts`, y leer, guardar y borrar `sesion` y `dispositivo`.
Hecho cuando: pasan las pruebas del cliente y de la sesión guardada.

### F2 · Pantallas
Contexto: `docs/diseno/` 01b, 09, 19 y 20 (fuente e imagen), `app/src/diseno.ts`
Escribe en: `app/`
Hacer: las cuatro pantallas, copiando medidas y textos. La lista resuelve cargando, vacía, error y sin conexión. Borrar la pantalla de conexión.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde y `npx expo export --platform android` termina.

### D2 · Entorno de desarrollo
Contexto: `plan.md` («La clave del servidor»), `infra/docker-compose.yml`, `README.md`
Escribe en: `infra/`, `.github/`, `.env.ejemplo`, `README.md`
Hacer: servicio `clave`, volumen `claves` de solo lectura para el servidor, `CLAVE_PIN_ARCHIVO` y `DATOS_DE_EJEMPLO=si`. En nivel-2, tras la salud: registrar una bodega inventada, listar y comprobar un producto. README: registrarse en vez de «Conectado».
Hecho cuando: `docker compose … up -d --build` arranca de cero y otra vez con la misma clave, y los pasos nuevos pasan.

## Control

### A1 · Ataque
Contexto: el de su ficha; módulo «Acceso y sesiones», salvo bloqueos y PIN temporal (003 y 021)
Escribe en: `api/crates/*/tests/adversarial_*.rs`
Hacer: unas 15 pruebas, primero sin leer el código. Insiste en registros simultáneos, identificadores ajenos, tiempos del ingreso, datos en errores y registros, y permisos de los dos roles.
Hecho cuando: cada hallazgo se repite y tiene su fila para `HALLAZGOS.md`.

### C1 · Corregir hallazgos
Contexto: las filas de A1 y sus pruebas
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, o `app/` y `cliente/` si el hallazgo es de ahí
Hacer: el cambio mínimo. Sin hallazgos, se omite. Segunda ronda de A1 solo si hubo medios o altos.
Hecho cuando: toda la suite en verde.

### V1 · Verificar
Contexto: `spec.md`, la carpeta de T3
Escribe en: `resultados.md`; al final, los ocultos pasan a `api/crates/*/tests/`
Hacer: evidencia de cada criterio, ocultos, cobertura por archivo (90 % o más), mutantes (80 % o más) y capturas de la app comparadas con el diseño. Lo que exige un celular real va a `POR-PROBAR.md`, en lugar de las filas de la 001.
Hecho cuando: ningún criterio queda sin comando y salida, o sin su fila en `POR-PROBAR.md`.

### R1 · Revisión final
Contexto: el diff completo desde `infra/ci/base-mutantes`, `spec.md`, `resultados.md`
Escribe en: `docs/`
Hacer: revisar permisos, transacciones, secretos y que nada adelante la 003. Agregar a `ATAQUES.md` lo nuevo.
Hecho cuando: aprobada, o devuelta con la lista exacta de cambios.

### D3 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`
Escribe en: `docs/specs/`
Hacer: `cierre.md`, fila en `METRICAS.md` y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.
