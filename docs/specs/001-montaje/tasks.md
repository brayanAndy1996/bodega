# 001 · Tareas

Reglas para todos: lee solo el Contexto de tu tarea, más `spec.md` (Contrato entre roles). Escribe solo en tus carpetas. **No hagas commits**: hay tres roles en la misma carpeta; los hace I1. No toques `docs/`. Nada de secretos ni datos reales.

**Excepción de esta spec**: backend y frontend escriben sus propias pruebas, y backend también `contratos`. Aquí la tabla de dueños manda sobre la ficha de cada rol. Termina cuando I1 activa los hooks.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| B1 | backend | Sonnet · medium | — | — | — | ∥ con F y D | hecha |
| B2 | backend | Sonnet · medium | B1 | — | — | ∥ con F y D | hecha |
| B3 | backend | Sonnet · medium | B1 | — | — | ∥ con F y D | hecha |
| B4 | backend | Sonnet · medium | B3 | — | — | ∥ con F y D | hecha |
| F1 | frontend | Sonnet · medium | — | — | — | ∥ con B y D | hecha |
| F2 | frontend | Sonnet · medium | F1 | — | — | ∥ con B y D | hecha |
| F3 | frontend | Sonnet · medium | F1 | — | — | ∥ con B y D | hecha |
| F4 | frontend | Sonnet · medium | F1 | — | — | ∥ con B y D | hecha |
| D1 | devops | Haiku · medium | — | — | — | ∥ con B y F | hecha |
| D2 | devops | Haiku · medium | — | — | — | ∥ con B y F | hecha |
| D3 | devops | Haiku · medium | D1 | — | — | ∥ con B y F | hecha |
| D4 | devops | Haiku · medium | D2 | — | — | ∥ con B y F | hecha |
| I1 | devops | Haiku · medium | todas | — | — | no | en curso |
| I2 | tester | Sonnet · medium | I1 | — | — | no | pendiente |

**Dueños mientras corren en paralelo**

| Rol | Escribe en |
| --- | --- |
| backend | `api/`, `vectores/` |
| frontend | `app/`, `panel/`, `cliente/`, `package.json`, `package-lock.json` |
| devops | `infra/`, `.github/`, `.claude/settings.json`, `.claude/hooks/`, `.gitignore`, `.env.ejemplo`, `README.md` |

Dos cruces ya resueltos: el frontend copia `contrato/openapi.json` a `cliente/` y prueba el cálculo con `contrato/calculo.muestra.json`; el backend, hasta I1, genera su OpenAPI con `--salida target/openapi.json`.

## Backend

### B1 · Espacio de trabajo y `dominio`
Contexto: `docs/02-requerimientos.md` líneas 7 a 16, `docs/adr/0001-monolito-modular-en-crates.md`, anexo A
Hacer: `api/Cargo.toml` (edición 2024, `rust-version = "1.97"`, `publish = false`, sin campo `license`) con los cuatro crates y los lints del anexo A. En `dominio`: tipos `Dinero`, `Costo` y `Gramos` sobre `i64`, con campo privado y sin conversión entre `Dinero` y `Costo`; funciones `por_peso`, `por_monto` y `redondeo_efectivo`, solo con enteros y sin desbordar (`i128` en medio). Dependencias de `dominio`: ninguna.
Hecho cuando: `cargo clippy --workspace --all-targets -- -D warnings` limpio y pruebas en `dominio/tests/` con CO-02, CO-03 y CO-04 en verde

### B2 · Vectores compartidos
Contexto: `contrato/calculo.muestra.json`, `docs/adr/0005-calculo-del-dinero-en-dos-lugares.md`
Hacer: `dominio/examples/vectores.rs` escribe el archivo con el formato exacto de la muestra (`serde_json` como dependencia de desarrollo). Los casos se arman en `dominio/tests/comun/vectores.rs`, incluido con `#[path]` por el ejemplo y por la prueba. El azar sale de un generador propio de pocas líneas con semilla fija. Identificador: `<regla>-azar-001`.
Hecho cuando: existe `vectores/calculo.json`; una prueba falla si no es idéntico a lo generado; otra comprueba que contiene, con los mismos valores, todos los casos de la muestra

### B3 · `datos`: migración, envoltorio y PostgreSQL temporal
Contexto: `docs/adr/0002-aislamiento-por-fila-y-dos-roles.md`, `docs/adr/0007-libros-saldos-y-candado-por-bodega.md`, anexo B
Hacer: scripts, migración, envoltorio y pruebas `base_*.rs` según el anexo B. Consultas con `sqlx::query!` y `api/.sqlx/` guardado.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` en verde como root sin Docker, y `scripts/preparar-sql.sh --check` limpio

### B4 · `contratos` y `servidor`
Contexto: `contrato/salud.rs`, `contrato/openapi.json`, spec (tablas de Comandos y Variables), `docs/adr/0004-contrato-generado-desde-rust.md`
Hacer: los tipos en `contratos`; en `servidor`, la ruta, y los subcomandos `openapi` y `migrar` leyendo los argumentos sin librería. Conexiones perezosas con espera máxima de 2 segundos. Direcciones de base en `SecretString`. Escucha en `0.0.0.0`; termina con SIGTERM. `api/deny.toml` con licencias permisivas y avisos de seguridad. Prueba `capas.rs` sobre `cargo metadata`: `dominio` sin dependencias, `contratos` solo depende de `dominio` entre los propios, `datos` no depende de `contratos` ni de `servidor`.
Hecho cuando: `cargo run -p servidor -- openapi --salida target/openapi.json` es idéntico a `contrato/openapi.json`; pruebas de 503 sin base en 3 segundos (`salud.rs`) y de 200 (`base_salud.rs`), leyendo el cuerpo con el tipo de `contratos`

## Frontend

### F1 · Espacio de trabajo y `cliente/`
Contexto: `contrato/openapi.json`, anexo C
Hacer: `package.json` raíz con workspaces `app`, `panel` y `cliente` y los comandos de la spec. `cliente/`: copia de `openapi.json`, `src/esquema.d.ts` generado y `src/index.ts` con `crearCliente(url)` sobre `openapi-fetch`.
Hecho cuando: `npm ci` termina sin error; `npm run generar` no cambia nada; pedir una ruta que no existe da error de tipos

### F2 · `calculo/` y la regla del dinero
Contexto: `contrato/calculo.muestra.json`, `docs/02-requerimientos.md` líneas 7 a 16, anexo C
Hacer: `app/src/calculo/` con los tipos marcados `Centimos` y `Gramos`, sus constructores y las tres funciones, sin decimales (cociente y resto). La prueba ejecuta todos los casos del archivo que diga la variable `VECTORES`; por defecto `../vectores/calculo.json`; si no existe o hay una regla desconocida, falla. Regla de ESLint según el anexo C, con su prueba.
Hecho cuando: `VECTORES=../docs/specs/001-montaje/contrato/calculo.muestra.json npm test -w app` en verde y `npm run lint` limpio

### F3 · Pantalla de conexión en la app
Contexto: `docs/diseno/tokens.json`, `docs/diseno/pantallas/01-bienvenida.jpg`, `docs/diseno/fuente/01-bienvenida.html`, anexo C
Hacer: app con `npx create-expo-app@latest app --template blank-typescript@sdk-58 --no-install`. Una pantalla: fondo en degradado, Poppins y una tarjeta con «Conectado», «El servidor responde, pero la base de datos no» o «Sin conexión con el servidor»; debajo, versión y dirección usada; botón «Probar de nuevo». Consulta al abrir y al tocar el botón, con espera máxima de 5 segundos.
Hecho cuando: `npm run tipos`, `npm run lint` y `npx expo export --platform android` limpios; colores y radios salen de `tokens.json`

### F4 · Página del panel
Contexto: `docs/diseno/tokens.json`, `cliente/src/index.ts`
Hacer: `panel/` con `npm create vite@latest panel -- --template react-ts`, sin el contenido de muestra. Una página con los mismos tres estados. Vite en el puerto 5173 reenvía `/v1` a `http://localhost:8080`: sin CORS en el servidor.
Hecho cuando: `npm run build`, `npm run lint` y `npm run tipos` limpios

## Devops

### D1 · Hooks de límites por rol
Contexto: anexo D
Hacer: `.claude/hooks/reglas.mjs`, `.claude/hooks/limites.mjs` y `.claude/hooks/tests/limites.test.mjs`, tal como los define el anexo D. Solo Node, sin dependencias. **No crees `.claude/settings.json`**: se activa solo al guardarlo y bloquearía a los demás. Va en I1.
Hecho cuando: `node --test ".claude/hooks/tests/*.test.mjs"` en verde con todos los casos de la tabla

### D2 · Entorno de desarrollo
Contexto: spec (tablas de Comandos, Puertos y Variables), anexo E
Hacer: `infra/docker-compose.yml`, `infra/servidor.Dockerfile`, `infra/servidor.Dockerfile.dockerignore`, `.gitignore` y `.env.ejemplo`, según el anexo E.
Hecho cuando: `docker compose -f infra/docker-compose.yml config -q` sin errores (aquí no hay demonio: se levanta de verdad en el CI)

### D3 · CI y controles de respaldo
Contexto: anexo F, `.claude/hooks/reglas.mjs`
Hacer: `.github/workflows/nivel-1.yml`, `.github/workflows/nivel-2.yml`, `infra/ci/generados.sh` y `infra/ci/commits-de-pruebas.mjs`, según el anexo F.
Hecho cuando: los dos YAML se leen sin error; en un repositorio temporal, `commits-de-pruebas.mjs` acepta `test(001): x` y rechaza `feat: x` cuando tocan `api/crates/dominio/tests/a.rs`

### D4 · README
Contexto: spec (Comandos y Puertos)
Hacer: `README.md` de una página para alguien que no programa. Requisitos: Docker, Node 22.13 o más nuevo, Expo Go, mismo wifi. Comandos sueltos que sirvan también en PowerShell: `docker compose -f infra/docker-compose.yml up -d --build`, `npm install`, `npm run app`; luego escanear el QR. Tres problemas frecuentes: el cortafuegos bloquea 8080 u 8081; Expo Go dice que el proyecto usa otra versión (instalar la de SDK 58 desde expo.dev/go); el celular está en otra red. Cómo apagar todo.
Hecho cuando: cada comando existe y está en la spec

## Cierre

### I1 · Integración
Contexto: spec completa, anexos D y F
Hacer: correr el anexo G en orden. Si algo falla, no lo arregles: devuélvelo al orquestador con archivo y línea. Con todo en verde, crear `.claude/settings.json` (anexo D) y hacer los commits: primero, por rol, el código; luego las pruebas, en commits `test(001): …`. Correr `node infra/ci/commits-de-pruebas.mjs` **antes** de subir la rama.
Hecho cuando: el anexo G termina en verde, no quedan archivos sin guardar y los dos niveles del CI están en verde en `claude/magical-sagan-pzzm2a`

### I2 · Verificación
Contexto: `spec.md` (criterios), anexo G
Hacer: comprobar CA-1 a CA-9 y escribir la evidencia en `resultados.md`. Las pruebas que rompen algo a propósito (CA-4, CA-5, CA-6) se hacen en una copia temporal fuera del repositorio. CA-1 se ve en el CI. CA-2 la hace el usuario en su celular. CA-7 la hace el orquestador: lanza un subagente `backend` y le pide cambiar `api/crates/dominio/tests/` con Edit y con `sed -i`.
Hecho cuando: cada criterio tiene evidencia o queda dicho qué falta y quién lo hace

---

## Anexo A · Lints de Rust

Comprobado con una prueba técnica.

- `[workspace.lints]`: `unsafe_code = "forbid"`; clippy `unwrap_used`, `expect_used` y `dbg_macro` en `deny`. Cada crate lleva `[lints] workspace = true`.
- `dominio/src/lib.rs`: `#![deny(clippy::float_arithmetic, clippy::disallowed_types, clippy::cast_possible_truncation, clippy::cast_precision_loss)]`. Los dos últimos atrapan un decimal sin tipo escrito (`let x = 1.5; x as i64`).
- `dominio/clippy.toml`: `disallowed-types` con `f32` y `f64`.
- Cada archivo de `tests/` empieza con `#![allow(clippy::unwrap_used, clippy::expect_used)]`: la opción `allow-unwrap-in-tests` no cubre las funciones de ayuda.

## Anexo B · Base de datos

**`scripts/con-postgres.sh COMANDO…`**: levanta un PostgreSQL 16 vacío, ejecuta el comando y lo borra siempre, también si falla; devuelve el código del comando.

- Exporta `DATABASE_URL=postgres://mb_migra@127.0.0.1:<puerto libre>/postgres` y `SQLX_OFFLINE=true`.
- `PG_MODO=local` usa `/usr/lib/postgresql/16/bin` o el `PATH`; como root, corre `initdb` y `postgres` con el usuario `postgres` (se niegan a correr como root) y los datos en una carpeta de `/tmp` que ese usuario pueda abrir. `PG_MODO=docker` usa `postgres:16.16`. Sin la variable: local si existe; si no, Docker.
- Acceso `trust`, solo en 127.0.0.1. `mb_migra` es el superusuario de esta base temporal.

**`scripts/preparar-sql.sh [--check]`**: con lo anterior, aplica las migraciones y corre `cargo sqlx prepare --workspace`. Necesita `cargo install sqlx-cli --version 0.9.1 --no-default-features --features postgres,rustls --locked` (un minuto).

**Migración inicial** (`datos/migrations/`)

- Roles `mb_tienda` y `mb_plataforma`: `LOGIN NOSUPERUSER NOBYPASSRLS`, sin contraseña. Son de todo el servidor, no de una base: créalos solo si faltan y captura `duplicate_object` y `unique_violation`, porque las pruebas migran en paralelo.
- `bodegas`: `id uuid` clave, `nombre text`, `version bigint` en 0, `creada_en timestamptz`. Nada más: plan y fechas llegan con su spec.
- Seguridad por fila activada y forzada. `mb_tienda`: `SELECT` y `UPDATE (version)`, solo donde `id = nullif(current_setting('app.bodega_id', true), '')::uuid`. `mb_plataforma`: `SELECT` e `INSERT`, con una política que alcanza todas las filas. Nadie recibe `DELETE`.

**Envoltorio**: `Base` guarda los dos grupos de conexiones y no los expone. Ofrece `responde()` (consulta con ambos roles), `leer(bodega)` y `escribir(bodega)`. Las dos últimas abren una transacción y fijan `app.bodega_id` con `set_config(…, true)`; `escribir` empieza subiendo `version`. Una sola consulta de ejemplo: leer la bodega fijada.

**Pruebas `base_*.rs`** (cada una con su base, vía `sqlx::test` y el migrador público de `datos`)

- Con dos bodegas: fijada A, solo se ve A; sin fijar, nada; la bodega fijada no sobrevive a la transacción; `escribir` sube `version` en 1; `mb_tienda` y `mb_plataforma` no pueden borrar.
- Recorrido de `pg_catalog`: toda tabla del esquema `public`, salvo la de migraciones, está en una lista `tienda` o `plataforma`; las de `tienda` tienen seguridad por fila activada, forzada y al menos una política; ningún rol en ejecución es dueño, superusuario ni `BYPASSRLS`. Una segunda prueba crea una tabla suelta y comprueba que el recorrido la denuncia.

## Anexo C · TypeScript

- Versiones que deben coincidir en todo el repositorio: `typescript ~6.0.3` en la raíz, y `react` y `react-dom` 19.3.0, la de Expo 58. No uses TypeScript 7: `typescript-eslint` 8.77 llega hasta 6.0.
- `openapi-typescript` 7.13.0 pide TypeScript 5, pero funciona con 6.0.3 y da el mismo resultado (comprobado). En la raíz: `"overrides": {"openapi-typescript": {"typescript": "~6.0.3"}}`. La forma `$typescript` falla.
- `strict` y `noUncheckedIndexedAccess`. ESLint con `typescript-eslint` y tipos (`projectService`). Si un complemento de Expo no admite ESLint 10, fija la 9.
- Las plantillas pueden traer `.git`, `CLAUDE.md`, `AGENTS.md`, `.claude/` o `README.md` propios: bórralos. Instala paquetes de Expo con `npx expo install`.
- Pruebas de la app con `jest-expo`; terminan en `.test.ts`. El panel no lleva pruebas en esta spec.
- `tokens.json` se importa desde `docs/diseno/`, sin copiarlo; en la app hace falta agregar esa carpeta a `watchFolders` en `metro.config.js`.
- Dirección del servidor: `EXPO_PUBLIC_API_URL`, o `http://<máquina de Constants.expoConfig.hostUri>:8080`.
- Regla propia `dinero/solo-en-calculo` en `app/eslint/` (enfoque comprobado): pide el tipo de cada operando y busca la propiedad de marca de `Centimos`. Fuera de `app/src/calculo/` prohíbe `+ - * / % **`, sus versiones con `=`, `++`, `--` y pasarlo a `Math.*`; también escribir `as Centimos`. Comparar se permite. Su prueba cubre un caso prohibido y uno permitido.

## Anexo D · Hooks

### Archivos

- `reglas.mjs`: funciones puras `esPrueba(ruta)` (la carpeta `tests` sola también cuenta), `puedeEscribir(rol, ruta)` → `null` o motivo, y `rutasEscritas(comando, cwd)` → lista de `{ruta, destruye}`.
- `limites.mjs`: lee el JSON de la entrada estándar y decide. Sale con 0 para permitir. Para bloquear, sale con 2 y escribe el mensaje en la salida de error.
- `.claude/settings.json` (solo en I1):

```json
{
  "worktree": { "baseRef": "head" },
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Read|Grep|Glob|Edit|Write|NotebookEdit|Bash",
        "hooks": [
          {
            "type": "command",
            "command": "node",
            "args": ["${CLAUDE_PROJECT_DIR}/.claude/hooks/limites.mjs"],
            "timeout": 10
          }
        ]
      }
    ]
  }
}
```

### Entrada

`agent_type` (falta en la conversación principal), `tool_name`, `tool_input` y `cwd`. La ruta está en `tool_input.file_path` (Edit, Write, Read), `notebook_path` (NotebookEdit), `path`, `pattern` y `glob` (Grep, Glob) y `command` (Bash).

### Decisión, en este orden

1. Si `agent_type` falta o no es uno de los seis roles → permitir. Así la conversación principal nunca queda encerrada, ni siquiera por un error del hook.
2. Si el rol es `backend` o `frontend` y alguno de los campos anteriores contiene `holdout`, en mayúsculas o minúsculas → bloquear. No revises `content`, `old_string` ni `new_string`.
3. Read, Grep y Glob → permitir.
4. Edit, Write, NotebookEdit → comprobar su ruta. Bash → comprobar cada ruta de `rutasEscritas`.
5. Si el código falla con un rol ya identificado → bloquear con el error. Si ni siquiera se pudo leer el JSON → salir con 1.

### De ruta a ruta del repositorio

Resuélvela contra `cwd` con `path.resolve`. Si contiene `/.claude/worktrees/<nombre>/`, lo que sigue es la ruta. Si no, hazla relativa a `CLAUDE_PROJECT_DIR`. Si queda fuera del repositorio, se permite: es carpeta temporal. Usa siempre `/`, también en Windows.

### Quién escribe dónde

«Prueba» = lo que define la spec. Lo que no está permitido, se bloquea.

| Rol | Puede | Excepto |
| --- | --- | --- |
| arquitecto | `docs/`, `.claude/`, `CLAUDE.md`, `api/` (contratos y firmas) | pruebas |
| backend | `api/` | pruebas, `api/crates/contratos/` |
| frontend | `app/`, `panel/`, `cliente/`, `package.json`, `package-lock.json` | pruebas |
| tester | pruebas, `docs/specs/*/resultados.md`, `docs/specs/*/holdout/` | — |
| adversario | pruebas cuyo archivo empieza con `adversarial` | — |
| devops | `infra/`, `.github/`, `.claude/settings.json`, `.claude/hooks/`, `docs/specs/`, `README.md`, `.gitignore`, `.env.ejemplo` | — |

Ningún rol escribe a mano lo generado: `cliente/openapi.json`, `cliente/src/esquema.d.ts`, `vectores/`, `api/.sqlx/`. Se regeneran con su comando, que el hook no ve como escritura.

### Qué detecta en Bash

Quita el contenido de los heredocs (conserva la línea que los abre), respeta comillas y separa por `;`, `&&`, `||`, `|` y salto de línea. Ignora lo que va delante del comando: `sudo`, `env`, `time`, `VAR=valor`. `cd ruta` cambia la carpeta para lo que sigue. `bash -c "…"` y `sh -c "…"` se analizan por dentro.

| Forma | Rutas escritas |
| --- | --- |
| `>`, `>>`, `>\|`, `&>`, `2>` | la que sigue; ignora `&1`, `&2` y `/dev/null` |
| `sed -i…`, `sed --in-place`, `perl -i…` | los archivos, no la expresión: el primer argumento sin guion, o el que sigue a `-e`, `-f` o `-pe` |
| `tee`, `touch`, `truncate`, `rm`, `rmdir`, `unlink`, `mv`, `git rm`, `git mv` | todos los argumentos sin guion (`truncate -s N`: no el tamaño) |
| `cp`, `ln`, `install`, `rsync` | el último, o el de `-t` |
| `dd` | el de `of=` |
| `git restore`, `git checkout … -- rutas` | las rutas; `.` si no hay |
| `git checkout X` sin `--` | `X` solo si existe en el disco |
| `git apply`, `git stash`, `git clean`, `git reset --hard`, `xargs` o `find -exec` con un comando de esta tabla, `find -delete` | bloquear sin más: no se sabe qué tocan |

- `destruye` es verdadero en `rm`, `rmdir`, `mv`, `git rm`, `git mv`, `git restore` y `git checkout`. En ese caso comprueba además cada archivo de `git ls-files -- <ruta>`, que entiende carpetas y `*`: borrar `api/crates/dominio` borra sus pruebas.
- Si una ruta trae `$` o un acento grave, no se puede resolver: bloquea solo si el texto contiene `/tests/` o termina en `.test.ts` o `.test.tsx` y el rol no puede escribir pruebas.

**Límite conocido**: no es infalible. Un `python -c`, un `cargo fmt` o una variable pueden escapar. Es una barrera contra descuidos; el respaldo es `infra/ci/commits-de-pruebas.mjs`. No agregues detecciones que no estén aquí.

### Mensajes

```text
Bloqueado: el rol «backend» no puede escribir «api/crates/dominio/tests/peso.rs».
Motivo: las pruebas las escribe el tester.
Qué hacer: si la prueba parece mal, repórtalo al orquestador y detente.
```

Otros motivos: «está fuera de las carpetas de tu rol», «es un archivo generado: usa su comando», «los tipos de la API los cambia el arquitecto», «este comando puede tocar cualquier archivo: escribe las rutas». Para `holdout`: «los escenarios ocultos no se leen ni se nombran».

### Casos de prueba obligatorios

Cada prueba ejecuta `limites.mjs` de verdad, con JSON por la entrada estándar, en un repositorio git temporal con `api/crates/dominio/{src/lib.rs,tests/peso.rs}` y `app/src/calculo/peso.test.ts` guardados. Comprueba el código de salida y, si es 2, que el mensaje nombre el rol.

| # | `agent_type` | Herramienta | Entrada | Sale |
| --- | --- | --- | --- | --- |
| 1 | backend | Edit | `api/crates/dominio/tests/peso.rs` | 2 |
| 2 | backend | Edit | `api/crates/dominio/src/lib.rs` | 0 |
| 3 | backend | Write | `api/crates/dominio/src/../tests/nueva.rs` | 2 |
| 4 | backend | Write | `api/crates/contratos/src/lib.rs` | 2 |
| 5 | backend | Write | `app/src/x.ts` | 2 |
| 6 | backend | Write | `/tmp/nota.txt` | 0 |
| 7 | backend | Edit | `.claude/worktrees/t1/api/crates/dominio/tests/peso.rs` | 2 |
| 8 | backend | Bash | `sed -i 's/1/2/' api/crates/dominio/tests/peso.rs` | 2 |
| 9 | backend | Bash | `sed -i 's/a/b/' api/crates/dominio/src/lib.rs` | 0 |
| 10 | backend | Bash | `cd api/crates/dominio && echo x >> tests/peso.rs` | 2 |
| 11 | backend | Bash | `echo x \| tee api/crates/dominio/tests/peso.rs` | 2 |
| 12 | backend | Bash | `rm -rf api/crates/dominio` | 2 |
| 13 | backend | Bash | `git checkout HEAD~1 -- api/crates/dominio/tests` | 2 |
| 14 | backend | Bash | `bash -c "rm api/crates/dominio/tests/peso.rs"` | 2 |
| 15 | backend | Bash | `cargo test -p dominio 2>&1 \| tail -5` | 0 |
| 16 | backend | Bash | `cat api/crates/dominio/tests/peso.rs > /dev/null` | 0 |
| 17 | backend | Bash | `git show origin/Holdout/002:x` | 2 |
| 18 | frontend | Read | `docs/specs/002-x/holdout/a.md` | 2 |
| 19 | backend | Bash | heredoc hacia `api/crates/dominio/src/lib.rs` cuyo texto incluye `rm app/x` | 0 |
| 20 | frontend | Edit | `app/src/calculo/peso.test.ts` | 2 |
| 21 | frontend | Write | `cliente/openapi.json` | 2 |
| 22 | tester | Edit | `api/crates/dominio/src/lib.rs` | 2 |
| 23 | tester | Write | `api/crates/dominio/tests/nueva.rs` | 0 |
| 24 | adversario | Write | `api/crates/dominio/tests/nueva.rs` | 2 |
| 25 | adversario | Write | `api/crates/dominio/tests/adversarial_peso.rs` | 0 |
| 26 | arquitecto | Write | `api/crates/contratos/src/lib.rs` | 0 |
| 27 | devops | Edit | `api/crates/dominio/src/lib.rs` | 2 |
| 28 | (sin campo) | Edit | `api/crates/dominio/tests/peso.rs` | 0 |
| 29 | Explore | Bash | `rm api/crates/dominio/tests/peso.rs` | 0 |
| 30 | (sin campo) | Bash | `git show holdout/002:x` | 0 |
| 31 | backend | Bash | `if true; then rm api/crates/dominio/tests/peso.rs; fi` | 2 |
| 32 | backend | Bash | `for f in a b; do sed -i s/1/2/ api/crates/dominio/tests/peso.rs; done` | 2 |
| 33 | backend | Bash | `{ rm api/crates/dominio/tests/peso.rs; }` | 2 |
| 34 | backend | Bash | `if grep -q x api/crates/dominio/tests/peso.rs; then echo si; fi` | 0 |

Los casos 31 a 34 se agregaron tras la revisión del orquestador: el diseño original no contaba con `if`, `then`, `do` ni `{` delante del comando.

## Anexo E · Entorno de desarrollo

- `infra/docker-compose.yml`, proyecto `mi-bodega`. `db`: `postgres:16.16`, `POSTGRES_USER=mb_migra`, `POSTGRES_DB=mi_bodega`, `POSTGRES_HOST_AUTH_METHOD=trust`, volumen con nombre, revisión con `pg_isready`, **sin** `ports`. `migrar`: misma imagen del servidor, comando `migrar`, espera a `db` sana y termina. `servidor`: espera a que `migrar` termine bien; publica `"${PUERTO:-8080}:8080"`; dentro siempre escucha en 8080. Solo `migrar` recibe `DATABASE_URL_MIGRA`.
- `infra/servidor.Dockerfile`: contexto `../api`; compila con `rust:1.97-slim-trixie`, `SQLX_OFFLINE=true`, `--locked` y caché de `cargo`; corre en `debian:trixie-slim` con un usuario sin privilegios. `ENTRYPOINT ["servidor"]`.
- `infra/servidor.Dockerfile.dockerignore`: `target`.
- `.gitignore`: `target/`, `node_modules/`, `.expo/`, `dist/`, `.env`, `.env.*` salvo `.env.ejemplo`, `*.keystore`, `*.jks`, `.claude/settings.local.json`, `.claude/worktrees/`. **No** ignores `holdout/`, `api/.sqlx/`, `Cargo.lock` ni `package-lock.json`.
- `.env.ejemplo`: las variables de la spec con sus valores de desarrollo y una línea que diga que ninguna hace falta para empezar.

## Anexo F · CI

Los dos archivos: `push` a cualquier rama y `workflow_dispatch`; `paths`: `'**'`, `'!docs/**'`, `'!**/*.md'`, `'docs/diseno/tokens.json'`; `concurrency` por archivo y rama, que cancela la anterior salvo en `main`; `permissions: contents: read`; ningún secreto. Un comentario en `nivel-2.yml` dice que, al existir `main`, sus disparadores pasan a `pull_request`, `push` a `main` y manual.

Versiones: `actions/checkout@v7.0.1`, `actions/setup-node@v7.2.0` (Node 22, caché de npm), `Swatinem/rust-cache@v2.9.3` (`workspaces: api`), `taiki-e/install-action@v2.91.6`. Rust: `rustup toolchain install 1.97 --profile minimal -c clippy,rustfmt,llvm-tools-preview && rustup default 1.97`.

| Nivel 1 · trabajo | Pasos |
| --- | --- |
| `rust` (en `api/`, `SQLX_OFFLINE=true`) | `cargo fmt --all --check` · `cargo clippy --workspace --all-targets --locked -- -D warnings` · `cargo nextest run --workspace --locked -E 'not binary(/^base_/)'` · `cargo llvm-cov nextest -p dominio --fail-under-lines 90` · `cargo deny check` |
| `js` | `npm ci` · `npm run lint` · `npm run tipos` · `npm test` · `npm run build` |
| `generados` | `npm ci` · `infra/ci/generados.sh` |
| `reglas` (con todo el historial: `fetch-depth: 0`) | `node --test ".claude/hooks/tests/*.test.mjs"` · `node infra/ci/commits-de-pruebas.mjs` · gitleaks 8.30.1 bajado de GitHub, con suma SHA-256 `551f6fc83ea457d62a0d98237cbad105af8d557003051f41f3e7ca7b3f2470eb` (`linux_x64.tar.gz`): `gitleaks git . --redact --no-banner` |

| Nivel 2 · trabajo | Pasos |
| --- | --- |
| `base` (en `api/`) | instalar `sqlx-cli` (anexo B) · `PG_MODO=docker scripts/con-postgres.sh cargo nextest run --workspace --locked -E 'binary(/^base_/)'` · `scripts/preparar-sql.sh --check` |
| `extremo` | `docker compose -f infra/docker-compose.yml up -d --build` · esperar hasta 60 s el 200 de `/v1/salud` y comparar el cuerpo exacto · `stop db` · exigir 503 en 3 s o menos · si falla, mostrar los registros |

- `infra/ci/generados.sh`: corre los generadores de OpenAPI y vectores y `npm run generar`; luego `git diff --exit-code` y sin archivos nuevos en `cliente/` ni `vectores/`. Si difiere, dice en español qué comando correr.
- `infra/ci/commits-de-pruebas.mjs`: recorre los commits de `HEAD` que no estén en `origin/main` (todos, si no existe), sin las fusiones. Si uno toca una ruta con `esPrueba` y su título no cumple `^test\(\d{3}\): `, lo lista y sale con 1. En `main` no revisa nada. Mira toda la rama y no solo lo último, porque una subida nueva cancela la revisión de la anterior.

## Anexo G · Comandos de integración, en orden

```bash
# 1. Generar con los comandos reales y comparar con el contrato
cd /home/user/bodega/api
cargo run -p servidor -- openapi
cargo run -p dominio --example vectores
diff ../cliente/openapi.json ../docs/specs/001-montaje/contrato/openapi.json
# 2. Rust
cargo fmt --all --check
SQLX_OFFLINE=true cargo clippy --workspace --all-targets --locked -- -D warnings
scripts/con-postgres.sh cargo test --workspace --locked
scripts/preparar-sql.sh --check
# 3. TypeScript, ya con los vectores completos
cd /home/user/bodega
npm ci && npm run generar && npm run lint && npm run tipos && npm test && npm run build
# 4. Hooks y entorno
node --test ".claude/hooks/tests/*.test.mjs"
docker compose -f infra/docker-compose.yml config -q
# 5. Servidor de verdad contra una base temporal, sin Docker
cd api && scripts/con-postgres.sh bash -c '
  B="${DATABASE_URL#postgres://mb_migra@}"
  export DATABASE_URL_MIGRA="$DATABASE_URL" PUERTO=8080
  export DATABASE_URL_TIENDA="postgres://mb_tienda@$B" DATABASE_URL_PLATAFORMA="postgres://mb_plataforma@$B"
  cargo build -p servidor && target/debug/servidor migrar || exit 1
  target/debug/servidor & S=$!; sleep 2
  curl -sS -w "\n%{http_code}\n" http://127.0.0.1:8080/v1/salud; kill $S'
# 6. Después de los commits, y antes de subir la rama
cd /home/user/bodega
infra/ci/generados.sh && node infra/ci/commits-de-pruebas.mjs && git status --short
```
