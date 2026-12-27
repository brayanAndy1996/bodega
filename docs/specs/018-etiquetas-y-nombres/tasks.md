# 018 · Tareas

Empieza cuando la 017 esté cerrada; P1 no espera. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(018): …`. Pruebas de la app con `--maxWorkers=2`, y un proceso pesado a la vez.

**El esqueleto está hecho sobre `d565858`** y no trae pruebas, `cliente/` ni la letra. `/v1/nombres` ya responde como con los nombres apagados: 401, 422 o `null`. `/v1/etiquetas` da 400 y 401, y con una sesión llega a un `todo!()`. Tras K1 no compilan las pruebas de `servidor`, hasta T0.

**Ninguna prueba sale a internet.** Open Food Facts es siempre un simulador en `127.0.0.1`. Nadie escribe un contacto de verdad en el repositorio.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F2 | hecha |
| K0 | arquitecto | Opus · medium | 017 programada | — | — | ∥ P1 | hecha |
| K1 | orquestador | — | K0, 017 cerrada | — | — | no | hecha |
| T0 | tester | Sonnet · high | K1 | — | — | no | hecha |
| B1 | backend | Sonnet · high | T0 | — | — | ∥ F1, I1 | en curso |
| B2 | backend | Sonnet · high | B1 | — | — | ∥ F1, F2, I1 | pendiente |
| I1 | devops | Haiku · medium | K1 | — | — | ∥ B1, F1 | hecha; la imagen la confirma GitHub |
| F1 | frontend | Sonnet · medium | T0 | — | — | ∥ B1, B2 | en curso |
| F2 | frontend | Sonnet · high | F1, P1 | — | — | ∥ B2, T1 | pendiente |
| T1 | tester | Sonnet · high | B2 | después | — | ∥ F2, T2 | pendiente |
| T2 | tester | Sonnet · high | F2 | después | — | ∥ T1 | pendiente |
| V1 | tester | Sonnet · high | T1, T2, I1 | — | — | no | pendiente |
| D1 | devops | Haiku · medium | V1 | — | — | no | pendiente |

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `valores.md` («Medidas» y «Textos en la app»), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 13, 09, 09f, 10, 10e, 11e, 18 y 18e
Escribe en: `docs/diseno/`
Hacer: los 13 estados. La llave es la de 27. Los precios por kilo dicen «el kilo» y no «/kg». Si algo no cabe, avisar antes de cambiar un texto.
Hecho cuando: están la fuente, la imagen y su fila en el README.

### K0 · El esqueleto
Contexto: `plan.md` («Contratos» y «Dependencias»), `contrato/openapi.json`, `api/crates/` y `app/package.json` de ese momento
Escribe en: `docs/specs/018-etiquetas-y-nombres/contrato/`, desde un clon temporal
Hacer: `esqueleto.patch`: tipos, `etiquetas_invalidas`, rutas, firmas con `todo!()`, `Ajustes` con `nombres: None`, dependencias con sus archivos de versiones, y las dos licencias en `deny.toml`. Mientras, `/v1/nombres` responde `null`. Si lo programado difiere de esta spec, corregirla antes.
Hecho cuando: calza con `git apply --3way`, y clippy de `servidor` y `cargo deny check` están limpios.

### K1 · Aplicar el contrato
Contexto: `contrato/`
Escribe en: lo que hacen estos comandos
Hacer: `git apply --3way docs/specs/018-etiquetas-y-nombres/contrato/esqueleto.patch`; en `api/`, `cargo run -p servidor -- openapi`; luego `npm install` y `npm run generar`.
Hecho cuando: `cliente/openapi.json` tiene las dos rutas y no falta nada de antes. `npm run tipos` queda en rojo hasta F1: falta un código en `acceso.ts`.

### T0 · Las pruebas de antes
Contexto: la tabla del final y los archivos que nombra
Escribe en: `api/crates/**/tests/`, `app/src/**/*.test.{ts,tsx}`, `app/src/**/tests/`
Hacer: lo de la tabla. Correr las dos suites y agregar a la tabla lo que falle por esta spec y no esté.
Hecho cuando: no compila ni falla nada más que lo que espera a B1, B2, F1 o F2, y cada una dice a quién.

### B1 · Etiquetas
Contexto: `valores.md` («Topes de etiquetas», «Medidas» y «Nombre en la etiqueta»), `plan.md` («Ojo»), `api/crates/servidor/src/{pines,filas,resumen}.rs`, `node_modules/@expo-google-fonts/poppins/`
Escribe en: `api/crates/{dominio,datos,servidor}/src/`, `api/crates/servidor/fuentes/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: `barras`, `productos_por_id`, el PDF y su ruta. Las dos letras se copian con su licencia. Las medidas, en constantes con nombre. El dibujo sale de `dominio` si no necesita la letra.
Hecho cuando: clippy en verde, y un PDF de cada tamaño mide lo de «Medidas» con `pdfinfo`.

### B2 · Nombres
Contexto: `valores.md` (de «Lo que se envía» a «Nombre que llega»), `docs/adr/0012-nombres-de-open-food-facts.md`, `plan.md` («Ojo»), `api/crates/servidor/src/{main,lib,productos}.rs`
Escribe en: `api/crates/{dominio,servidor}/src/`
Hacer: `nombre_de_fuera`, `tomar`, la memoria, la ruta y `NOMBRES_CONTACTO`. El cuerpo se lee por trozos hasta el tope. Un fallo de afuera deja una línea en el registro, sin el código ni el contacto.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### I1 · Imagen y desarrollo
Contexto: `infra/servidor.Dockerfile`, `infra/docker-compose.yml`, `valores.md` («Lo que se envía»), `README.md`
Escribe en: `infra/`, `README.md`
Hacer: copiar `/etc/ssl/certs/ca-certificates.crt` de la etapa que compila; pasar `NOMBRES_CONTACTO`, vacío si no está. En el README: cómo ponerlo, qué cambia, y que hay que instalar otra vez la app que imprime.
Hecho cuando: la imagen se construye, arranca sin la variable, y el archivo está en ella y lo puede leer el usuario `servidor`.

### F1 · Lo que no es pantalla
Contexto: `plan.md` («Contratos» y «Ojo»), `valores.md`, `cliente/src/acceso.ts`, `app/src/tiquetera/elegida.ts`, `app/src/productos/{codigo,useEnvio}.ts`
Escribe en: `cliente/src/acceso.ts`, `app/src/etiquetas/*.ts`, `app/src/productos/useNombre.ts`, `app/src/acceso/preferencias.ts`
Hacer: las dos llamadas, cantidades y topes, guardar y compartir, `useNombre` y las preferencias. El PDF se recibe con `parseAs: 'arrayBuffer'`, y uno que no empieza en `%PDF` es una respuesta inesperada.
Hecho cuando: `npm run lint && npm run tipos` en verde.

### F2 · Pantallas
Contexto: `docs/diseno/` de P1, `app/src/productos/{Formulario,Barras,SinTarjetas}.tsx`, `app/src/tiquetera/TiqueteraElegida.tsx` (la llave), `app/src/app/{productos,ajustes,producto/[id]}.tsx`
Escribe en: `app/src/app/`, `app/src/etiquetas/*.tsx`, `app/src/productos/Formulario.tsx`, `app/src/acceso/{Iconos,Encabezado}.tsx`
Hacer: «Etiquetas», sus tres entradas, el nombre que llega y las dos filas de «Ajustes». El producto que viene en la dirección se busca en la lista del celular; si no está, se abre sin él.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde. Si falla una de antes que la tabla no nombra, te detienes y lo informas.

### T1 · Pruebas del servidor
Contexto: `valores.md`, `plan.md` («Ojo»), `api/crates/{dominio,servidor}/tests/`
Escribe en: `api/crates/{dominio,datos,servidor}/tests/`
Hacer: CA-1 a CA-13. CA-2: `hayro` dibuja cada página, se corta por etiqueta y lee `zxing-cpp`, con códigos escritos en un archivo. CA-12: `tomar`, con el segundo como dato; lo recordado, con el simulador. El simulador cuenta y guarda lo que recibe. Cada falla de CA-11, por separado.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` en verde. Si una descubre un defecto, lo corrige backend y lo revisa otro agente.

### T2 · Pruebas de la app
Contexto: `valores.md`, `app/src/{etiquetas,productos}/`, `app/src/tests/`, `app/src/productos/tests/`
Escribe en: `app/src/**/*.test.{ts,tsx}`, `app/src/**/tests/`
Hacer: CA-14 a CA-23, y los tres códigos de CA-3 en `barras.ts`. `expo-sharing` y `expo-file-system`, simulados; en CA-22 el primero lanza al cargarse. Reloj simulado para los 5 segundos. El nombre que llega tarde, con otro código o con la casilla llena.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde.

### V1 · Verificar
Contexto: `spec.md`, `docs/diseno/` de P1
Escribe en: `resultados.md`, `docs/specs/POR-PROBAR.md` (lo de abajo)
Hacer: evidencia de cada criterio, cobertura, y capturas de los 13 estados contra el diseño. Con el servidor real y el simulador: escanear uno nuevo, guardarlo, pedir sus etiquetas y leer el PDF con otro programa. Mirar qué deja el registro del servidor.
Hecho cuando: ningún criterio queda sin comando y salida, `npx expo export --platform android` termina, y «App para instalar» sale en verde en GitHub sin permisos nuevos.

### D1 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`, «Listo para lo que sigue» y «Licencia» de `plan.md`
Escribe en: `docs/`, `README.md`
Hacer: `cierre.md`; filas en `METRICAS.md` y `ESTADO.md`; «Lo que la 018 deja listo» en el backlog, con la tiquetera y lo de publicar; en `03-arquitectura.md`, las versiones comprobadas y las dos filas nuevas; nota en el ADR 0010; cómo probarlo en el README; y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Pruebas de specs anteriores que cambian

Lo de Rust sale de aplicar el esqueleto en `d565858`, agregar `nombres: None` y correr toda la suite: 1 222 pasan y 6 fallan, las de las filas 2 a 4. Lo de la app, de leerla; T0 lo completa. `cuerpos.rs` y `costos.rs` siguen en verde sin tocarlas.

| Qué | Por qué |
| --- | --- |
| `servidor/tests/`: `comun/mod.rs` y `base_escenarios_{003,005,006,008,009,010}.rs`, 7 lugares que arman `Ajustes` | Un campo más: `nombres: None`. Sin eso, de `servidor` solo compila `capas.rs` |
| `servidor/tests/base_aislamiento.rs`, 4: `ca_08_toda_ruta_…`, `ca_08_una_ruta_…`, `ca_08_sin_token_…` y `ca_08_con_la_sesion_de_a_…` | Dos rutas sin caso. Etiquetas: propio 200, y ajeno con el `producto_id` de B. Nombres: propio 200, sin ajenos. La última espera a B1 |
| `servidor/tests/base_token_cerrado.rs`: `ca_05_las_demas_rutas_dan_401` | Hay que decirle un `{codigo}` que exista |
| `servidor/tests/base_costos.rs`: `ca_15_ninguna_ruta_de_todos_…` | Llega al `todo!()` de etiquetas: espera a B1, sin cambiarla |
| `servidor/tests/comun/mod.rs`: `enviar` | Lee toda respuesta como texto, y un PDF no lo es: con B1 fallarían las dos que esperan. `from_utf8_lossy` basta |
| `app/src/acceso/ajustes.test.tsx` y las que cuentan lo que se toca en «Ajustes», «Productos» y «Detalle» | Dos filas y tres enlaces; un botón en cada una de las otras |
| `app/src/productos/`: las que crean un producto con código | «Producto nuevo» hace un pedido más: el servidor simulado contesta `null` |
| `app/src/productos/stock-detalle.test.tsx`: CA-19 «no tiene «Imprimir etiqueta»» | CA-15: ahora la tiene. La prueba pasa a pedirla |

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Imprimir en casa | Crear 24 en A4 y mandarlas a una impresora: ¿el menú ofrece imprimir? ¿Miden 50 × 25 con «Tamaño real»? |
| En una librería | Enviar el PDF por WhatsApp e imprimirlo: ¿las líneas salen parejas? |
| Leer lo impreso | 20 etiquetas, también pegadas en una bolsa: ¿la app las lee a la primera? |
| Una etiquetera real | Rollo de 50 × 25: ¿cada etiqueta sale en su adhesivo, sin correrse? ¿Se leen las barras? |
| Nombres automáticos | Poner `NOMBRES_CONTACTO` como dice el README y escanear 20 productos: ¿cuántos trae? ¿Hay que corregir mucho? |
| Letra grande y lector de pantalla | «Etiquetas» y las dos filas de «Ajustes» se leen completas |
