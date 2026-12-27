# 018 · Tareas

Empieza cuando la 017 esté cerrada; P1 no espera. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(018): …`. Pruebas de la app con `--maxWorkers=2`, y un proceso pesado a la vez.

**Ninguna prueba sale a internet.** Open Food Facts es siempre un simulador en `127.0.0.1`. Nadie escribe un contacto de verdad en el repositorio.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F2 | en curso |
| K0 | arquitecto | Opus · medium | 017 cerrada | — | — | ∥ P1 | pendiente |
| K1 | orquestador | — | K0 | — | — | no | pendiente |
| T0 | tester | Sonnet · high | K1 | — | — | no | pendiente |
| B1 | backend | Sonnet · high | T0 | — | — | ∥ F1, I1 | pendiente |
| B2 | backend | Sonnet · high | B1 | — | — | ∥ F1, F2, I1 | pendiente |
| I1 | devops | Haiku · medium | K1 | — | — | ∥ B1, F1 | pendiente |
| F1 | frontend | Sonnet · medium | T0 | — | — | ∥ B1, B2 | pendiente |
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

Sale de leer el código de `5201125`; T0 la completa corriendo las suites.

| Qué | Por qué |
| --- | --- |
| `servidor/tests/`: donde se arma `Ajustes` | Un campo más: `nombres`, vacío |
| `servidor/tests/base_aislamiento.rs` y `cuerpos.rs` | Recorren `openapi.json`: dos rutas nuevas, y la de etiquetas lleva identificadores en una lista |
| `app/src/acceso/ajustes.test.tsx` y las que cuentan lo que se toca en «Ajustes», «Productos» y «Detalle» | Dos filas y tres enlaces; un botón en cada una de las otras |
| `app/src/productos/`: las que crean un producto con código | «Producto nuevo» hace un pedido más: el servidor simulado contesta `null` |

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Imprimir en casa | Crear 24 en A4 y mandarlas a una impresora: ¿el menú ofrece imprimir? ¿Miden 50 × 25 con «Tamaño real»? |
| En una librería | Enviar el PDF por WhatsApp e imprimirlo: ¿las líneas salen parejas? |
| Leer lo impreso | 20 etiquetas, también pegadas en una bolsa: ¿la app las lee a la primera? |
| Una etiquetera real | Rollo de 50 × 25: ¿cada etiqueta sale en su adhesivo, sin correrse? ¿Se leen las barras? |
| Nombres automáticos | Poner `NOMBRES_CONTACTO` como dice el README y escanear 20 productos: ¿cuántos trae? ¿Hay que corregir mucho? |
| Letra grande y lector de pantalla | «Etiquetas» y las dos filas de «Ajustes» se leen completas |
