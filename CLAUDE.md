# Mi Bodega

SaaS que se alquila a bodegas del Perú: ventas con escáner, stock, fiados y etiquetas desde el celular. Servidor en Rust, app Android con Expo y un panel web para el administrador. El repositorio es público.

Para retomar: lee `docs/specs/ESTADO.md` y usa la skill `metodologia-fabrica`.

## Dónde está cada cosa

| Ruta | Contenido |
| --- | --- |
| `api/crates/` | `dominio` (cálculo puro), `datos` (SQLx, migraciones, envoltorio), `contratos` (tipos de la API), `servidor` (Axum) |
| `app/` · `panel/` · `cliente/` | App Expo · panel React · cliente generado que usan los dos |
| `vectores/` | Casos de cálculo que Rust genera y TypeScript también pasa |
| `infra/` · `.github/` | Docker de desarrollo y controles · CI |
| `docs/02-requerimientos.md` | Requerimientos `RF`, reglas de cálculo y casos de oro `CO` |
| `docs/03-arquitectura.md` · `docs/adr/` | Arquitectura, riesgo por módulo y decisiones |
| `docs/diseno/` | Las 18 pantallas aprobadas y `tokens.json` |
| `docs/specs/` | Una carpeta por spec, tableros y plantilla |

## Comandos

| Para | Comando |
| --- | --- |
| Levantar el servidor y la base | `docker compose -f infra/docker-compose.yml up -d --build` |
| Ver la app en el celular · el panel | `npm run app` · `npm run panel` |
| Revisar Rust (en `api/`) | `cargo clippy --workspace --all-targets -- -D warnings` |
| Probar un crate (en `api/`) | `cargo test -p dominio` |
| Probar todo Rust con base temporal, sin Docker | `scripts/con-postgres.sh cargo test --workspace` |
| Tras cambiar una consulta SQL (en `api/`) | `scripts/preparar-sql.sh` |
| Revisar y probar TypeScript | `npm run lint && npm run tipos && npm test` |
| Tras cambiar el contrato o un cálculo | `infra/ci/generados.sh` |
| Subir la rama (nunca `git push` directo) | `infra/ci/subir.sh` |

## Convenciones que ninguna máquina comprueba

- Nombres del dominio, textos, comentarios y commits en español, con las palabras del glosario (`docs/01-definiciones-base.md`): bodega, fiado, vendedor.
- Los textos de pantalla son para alguien que no usa computadora: frases cortas, sin términos técnicos, y dicen qué hacer.
- Las pantallas siguen la imagen aprobada. Si falta una, se diseña con el mismo estilo dentro de la spec y queda marcada para que el usuario la revise.
- Si una acción necesita internet, la pantalla lo dice antes de que falle.
- Redondear es al entero más cercano y la mitad sube; el total en efectivo baja a la decena de céntimos, una vez por venta.
- Una venta que ya ocurrió no se rechaza por un descuadre: se guarda y se marca para el dueño.
- Nunca escribas en registros ni en mensajes de error un PIN, un token, ni el nombre o celular de un cliente.
- Ejemplos y pruebas usan datos inventados.
- Ninguna dependencia nueva sin que la tarea la pida.
- Si algo contradice la spec o una prueba parece mal, detente y repórtalo; no lo rodees.

Un commit que toca pruebas se titula `test(NNN): …` y va separado del código.
