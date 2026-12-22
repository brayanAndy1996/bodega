# 001 · Montaje de la fábrica

Nivel: D · Estado: aprobada (montaje autorizado con la Puerta 2) · Requerimientos: ninguno

## Objetivo

El usuario abre la app en su celular y ve si hay conexión con el servidor. Cada regla crítica falla sola cuando alguien la rompe.

## Alcance

Servidor mínimo, app de una pantalla, panel de una página, cliente generado, cálculo compartido, límites por rol y CI.

## Fuera de alcance

- Pantallas y datos de producto, ingreso, sesiones, despliegue y respaldos.
- Lo que aún no tiene qué revisar: `Costo` fuera de `/dueno/`, saldos iguales a su libro, rutas con identificadores ajenos, mutantes. Entra con la primera spec que lo use.
- `docs/04-metodologia.md`: la skill ya es la copia adaptada.

## Nivel de riesgo

Cuatro veces no: nadie cobra con esto y no hay datos.

## Contrato entre roles

Los archivos exactos están en `contrato/`. Nadie los edita; si algo falla, se avisa al orquestador.

**`GET /v1/salud`** (`contrato/salud.rs`, `contrato/openapi.json`). Contesta en 3 segundos como máximo.

| Situación | HTTP | Cuerpo |
| --- | --- | --- |
| La base responde a los dos roles | 200 | `{"base":"responde","version":"0.1.0"}` |
| La base no responde | 503 | `{"base":"no_responde","version":"0.1.0"}` |

El servidor arranca aunque la base falle.

**`vectores/calculo.json`** (muestra: `contrato/calculo.muestra.json`). Enteros siempre: céntimos y gramos. Un caso por línea.

| `regla` | `entrada` | `esperado` | Regla de `docs/02` |
| --- | --- | --- | --- |
| `por_peso` | `gramos`, `precio_kilo` | `importe` | 2 |
| `por_monto` | `monto`, `precio_kilo` | `gramos` | 3 |
| `redondeo_efectivo` | `monto_exacto` | `total` | 5 |

Contiene los casos de la muestra y 200 al azar por regla, con semilla fija. Rangos: `gramos`, `precio_kilo` y `monto` de 1 a 100 000; `monto_exacto` de 0 a 10 000 000.

**Comandos**

| Comando | Desde | Dueño |
| --- | --- | --- |
| `cargo run -p servidor` (sirve) · `-- migrar` | `api/` | backend |
| `cargo run -p servidor -- openapi [--salida RUTA]`; por defecto `../cliente/openapi.json` | `api/` | backend |
| `cargo run -p dominio --example vectores -- [--salida RUTA]`; por defecto `../vectores/calculo.json` | `api/` | backend |
| `scripts/con-postgres.sh COMANDO…` y `scripts/preparar-sql.sh [--check]` | `api/` | backend |
| `npm run app` · `panel` · `generar` · `lint` · `tipos` · `test` · `build` | raíz | frontend |
| `node --test ".claude/hooks/tests/*.test.mjs"` · `infra/ci/generados.sh` · `node infra/ci/commits-de-pruebas.mjs` | raíz | devops |

**Puertos**: servidor 8080, panel 5173, Metro 8081. PostgreSQL no se publica.

**Variables**

| Variable | Quién la lee | Valor en desarrollo |
| --- | --- | --- |
| `PUERTO` | servidor | `8080` |
| `DATABASE_URL_TIENDA` | servidor | `postgres://mb_tienda@db/mi_bodega` |
| `DATABASE_URL_PLATAFORMA` | servidor | `postgres://mb_plataforma@db/mi_bodega` |
| `DATABASE_URL_MIGRA` | solo `migrar` | `postgres://mb_migra@db/mi_bodega` |
| `DATABASE_URL` | solo pruebas y `preparar-sql.sh` | la pone `con-postgres.sh` |
| `EXPO_PUBLIC_API_URL` | app, opcional | vacía: usa la IP de Metro y el puerto 8080 |

**Pruebas**: una ruta es de prueba si está en `api/`, `app/`, `panel/` o `cliente/` y tiene una carpeta `tests/` o termina en `.test.ts` o `.test.tsx`. En Rust, el archivo que necesita PostgreSQL se llama `base_*.rs`.

## Criterios de aceptación

- CA-1: Dado Docker, cuando se ejecuta `docker compose -f infra/docker-compose.yml up -d --build`, entonces `/v1/salud` da 200 y el cuerpo de la tabla; al detener `db`, da 503 en 3 segundos o menos.
- CA-2: Dados el celular y la computadora en el mismo wifi, cuando se escanea el QR, entonces la app muestra «Conectado»; con el servidor detenido y «Probar de nuevo», muestra «Sin conexión con el servidor».
- CA-3: Dada una bodega fijada, `mb_tienda` solo ve su fila; sin fijar, ninguna. Una tabla sin clasificar o de tienda sin seguridad por fila hace fallar una prueba.
- CA-4: `dominio` con un `f64`, un `unsafe` o un `unwrap()` no pasa clippy; las pruebas sí pueden usar `unwrap`.
- CA-5: Rust y TypeScript pasan todos los casos de `vectores/calculo.json`; cambiar un `esperado` hace fallar las dos suites.
- CA-6: En la app, sumar dos `Centimos` fuera de `calculo/` hace fallar `npm run lint`.
- CA-7: El subagente `backend` no puede cambiar una prueba ni con Edit ni con Bash, y no puede nombrar `holdout`. La conversación principal y los agentes ajenos a la fábrica no se restringen.
- CA-8: Un commit que toca pruebas sin título `test(NNN): …` hace fallar el CI. También un `openapi.json`, un cliente o unos vectores desactualizados, y un secreto.
- CA-9: Los dos niveles del CI están en verde en la rama de trabajo.

## Preguntas abiertas

Ninguna.

## Decisiones

- 2026-12-22 (técnica): PostgreSQL queda en 16, la que hay en la máquina de desarrollo.
- 2026-12-22 (técnica): `openapi.json` vive en `cliente/`, no en `api/` como dice el ADR 0004.
- 2026-12-22 (técnica): TypeScript 6.0, no 7: el lint con tipos no admite 7 y Expo 58 trae 6.0.
- 2026-12-22 (técnica): en desarrollo la base no tiene contraseñas y no se publica fuera de Docker. Se definen con el despliegue.
- 2026-12-22 (técnica): los hooks se activan al final: en esta spec backend y frontend sí escriben pruebas.
- 2026-12-22 (técnica): todo va en la rama `claude/magical-sagan-pzzm2a`, hoy la única. El flujo `spec/NNN` → pull request → `main` empieza cuando el usuario cree `main`; entonces el nivel 2 pasa a correr solo en pull request y `main`.
