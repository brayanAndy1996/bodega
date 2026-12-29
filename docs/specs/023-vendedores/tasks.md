# 023 · Tareas

Empieza cuando la 020, la 021 y la 022 estén cerradas; P1 no espera. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(023): …`. Pruebas de la app con `--maxWorkers=2`, y un proceso pesado a la vez.

**El corte.** Las tareas terminadas en «c» son de Compras y no tocan archivos de las otras, salvo lo que dejó B1. La parte 1 puede cerrarse y subirse sin ellas: basta pasarlas a su propia carpeta, con la migración 0021 y sus dos rutas.

**Ningún nombre, número ni código de verdad en pruebas o imágenes**: María, `900 000 002`, `1234 5678 9012`.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta T3 | hecha |
| K0 | arquitecto | Opus · medium | 022 cerrada | — | — | ∥ P1 | pendiente |
| K1 | orquestador | — | K0 | — | — | no | pendiente |
| K2 | frontend | Sonnet · low | K1 | — | — | ∥ T1, T2, T5 | pendiente |
| T1 | tester | Opus · high | K1 | rojo | — | ∥ T2, T3, T5 | pendiente |
| T2 | tester | Opus · high | K1 | rojo | — | ∥ T1, T3, T5 | pendiente |
| T3 | tester | Opus · high | K2, P1 | rojo | — | ∥ T1, T2, B1 | pendiente |
| T5 | tester | Opus · high | K1 | ocultos | — | ∥ T1, T2, T3 | pendiente |
| B1 | backend | Opus · high | T1, T2 | verde | — | ∥ T3, F1, F2 | pendiente |
| F1 | frontend | Opus · medium | T3 | verde | — | ∥ B1, A1 | pendiente |
| F2 | frontend | Sonnet · high | F1 | verde | — | ∥ A1, T4c, B2c | pendiente |
| I1 | devops | Sonnet · medium | B1 | — | — | ∥ F1, F2 | pendiente |
| A1 | adversario | Opus · high | B1, F1 | — | sí | ∥ F2 | pendiente |
| C1 | backend o frontend | Sonnet · high | A1, F2 | verde | — | no | pendiente |
| T4c | tester | Opus · high | B1 | rojo | — | ∥ F2 | pendiente |
| B2c | backend | Opus · medium | T4c, C1 | verde | — | ∥ F3c | pendiente |
| F3c | frontend | Sonnet · high | T4c, C1 | verde | — | ∥ B2c | pendiente |
| A2c | adversario | Opus · high | B2c | — | sí | ∥ F3c | pendiente |
| V1 | tester | Opus · high | C1, A2c, I1 | — | — | no | pendiente |
| R1 | arquitecto | Opus · high | V1 | — | — | no | pendiente |
| D1 | devops | Haiku · medium | R1 | — | — | no | pendiente |

## Preparación

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `valores.md` («Lo que no ve un vendedor» y «Textos»), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 01c, 10h, 11g, 12d, 16c, 18g, 32, 35, 37, 44 y 45
Escribe en: `docs/diseno/`
Hacer: las 27 imágenes con las piezas que ya hay. En «Detalle» del vendedor el cuadro del stock ocupa todo el ancho, sin hueco donde iba el costo. Si a 360 × 640 algo no cabe, avisar antes de cambiar un texto.
Hecho cuando: están la fuente, la imagen y su fila en el README; «Pantallas que faltan» ya no nombra vendedores, ni «aún no dibujados» P2, P10, P11 y P12.

### K0 · El esqueleto
Contexto: `plan.md` («Contratos», «Ojo» y «Qué supone»), `contrato/openapi.json`, `api/crates/` con la 022 dentro
Escribe en: `docs/specs/023-vendedores/contrato/`, desde un clon temporal
Hacer: `esqueleto.patch` y `esqueleto-compras.patch`, por separado: tipos, códigos con su mensaje, migraciones, rutas y firmas con `todo!()`. Correr las dos suites y completar la tabla del final. Si lo programado difiere de «Qué supone», corregir esta spec antes.
Hecho cuando: los dos calzan con `git apply --3way`, en orden y también solo el primero, compilan, y su OpenAPI trae lo de `openapi.json`.

### K1 · Aplicar el contrato
Contexto: `contrato/`
Escribe en: lo que hacen estos comandos; `infra/ci/base-mutantes`
Hacer: anotar en `base-mutantes` el commit anterior; `git apply --3way` a los dos parches; en `api/`, `cargo run -p servidor -- openapi`; luego `npm run generar`. Si la 0020 o la 0021 ya están usadas, toman las siguientes.
Hecho cuando: `cliente/openapi.json` tiene las seis operaciones y no falta nada de antes. `npm run tipos` queda en rojo hasta K2.

### K2 · El cliente
Contexto: `cliente/src/acceso.ts`, `cliente/openapi.json`
Escribe en: `cliente/src/acceso.ts`
Hacer: los ocho códigos en `CODIGOS`, los tipos, `salir` con `todas`, y las seis firmas, que por ahora lanzan «falta».
Hecho cuando: `npm run tipos` en verde.

## Pruebas en rojo

### T1 · Datos
Contexto: la tabla del final, `plan.md` («Contratos» y «Ojo»), `valores.md` («Dar un código» a «Salir» y «Permisos»), `api/crates/datos/{src,tests}/`
Escribe en: `api/crates/datos/tests/`
Hacer: CA-2, CA-3, CA-6 a CA-10, CA-12 y CA-14, con sus carreras. Suma agregar, dar un código, quitar y cambiar de plan a `base_celulares_azar`: 200 bodegas iguales a la segunda implementación, ningún vendedor abierto en Básico y ningún dueño afuera. `entrego_id` y los permisos.
Hecho cuando: todo compila, cada prueba nueva falla por su `todo!()` o por lo que falta, e informas cuáles viejas cambiaron y por qué.

### T2 · Servidor
Contexto: `contrato/openapi.json`, `plan.md` («Ojo»), `api/crates/servidor/{src,tests}/`, ataques de `spec.md`
Escribe en: `api/crates/servidor/tests/`
Hacer: CA-1 a CA-13 por la ruta. CA-4 recorre `openapi.json` con los dos roles y dos bodegas iguales. CA-8, una fila por operación que escribe, con el candado tomado a propósito. CA-13 lee todo lo que escribe el servidor. Aislamiento de las cuatro rutas.
Hecho cuando: todo compila, cada prueba nueva falla por lo que falta, e informas cuáles viejas cambiaron y por qué.

### T3 · App
Contexto: `docs/diseno/` de P1, `valores.md` («Lo que no ve un vendedor» a «Un dato, dos programas»), `app/src/acceso/tests/`, `app/src/app/{ajustes,por-enviar}.tsx`
Escribe en: `app/src/**/*.test.{ts,tsx}`, `app/src/**/tests/`, `panel/src/**/*.test.tsx`
Hacer: CA-5 y CA-15 a CA-18. CA-5 y CA-17 leen todo lo guardado y buscan montos, el código y el token del dueño. CA-16, una fila por pantalla y por enlace, y falla si sale un pedido a `/v1/dueno/`. El mensaje de WhatsApp pasa por el lector de la 021. Una sesión guardada sin `rol`.
Hecho cuando: cada prueba nueva falla porque falta su función, su pantalla o su texto.

### T4c · Compras
Contexto: `valores.md` («Completar» a «Permisos»), `plan.md` («Ojo»), `api/crates/*/tests/base_{stock,costos,gastos}.rs`, `app/src/gastos/`, `docs/diseno/` de P1
Escribe en: `api/crates/{datos,servidor}/tests/`, `app/src/gastos/*.test.tsx`
Hacer: CA-19 a CA-23 en datos, por la ruta y en la app. 200 bodegas al azar de llegadas, ventas, conteos, completar y anular contra una segunda implementación del stock y del costo. «Siempre cuadra» suma que ninguna consulta de `mb_tienda` ve un costo anulado. CO-08.
Hecho cuando: todo compila, cada prueba nueva falla por lo que falta, e informas cuáles viejas cambiaron y por qué.

### T5 · Escenarios reservados
Contexto: `docs/02-requerimientos.md` (RF-060, 061, 087, 099 a 102, S2, S8, CO-06 y CO-08), `contrato/`
Escribe en: la rama de la metodología para los escenarios reservados
Hacer: de 4 a 6 por la ruta: una semana con el dueño y tres vendedores en celulares propios y compartidos, sin señal, con despidos, regresos, cambios de plan y mercadería que se completa y se anula. Al final, quién entra, qué ventas hay, a nombre de quién, stock y ganancia se comparan con una cuenta aparte.
Hecho cuando: compilan y nadie más conoce su contenido. Los de compras van en su propio archivo.

## Implementación

### B1 · Servidor
Contexto: `valores.md`, `plan.md`, ADR 0007, 0008, 0015, 0016 y 0017, `api/crates/datos/src/{lib,acceso,celulares,entregas,permisos,suscripcion,codigos_de_pin}.rs`, `api/crates/servidor/src/{sesion,fallo,acceso,pin_olvidado,intentos}.rs`
Escribe en: `api/crates/{datos,servidor}/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()` de la parte 1. `escribir_como` en toda ruta que guarda, menos vender, y las fotos. `quitar_por_plan` antes de cada `dejar_uno`. Códigos y celulares, en tipos sin `Debug`.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, menos lo de compras, y `infra/ci/generados.sh` no cambia nada.

### B2c · Compras en el servidor
Contexto: `valores.md` («Completar» a «Permisos»), `plan.md`, ADR 0007, `api/crates/datos/src/{stock,gastos,ventas}.rs`
Escribe en: `api/crates/{datos,servidor}/src/`, `api/.sqlx/`
Hacer: completar, anular y la lista; `llegada_id` en cada costo que nace de una llegada; que la ruta de todos no mire si hay compra. `ultimo_costo` y `costos_de` no se tocan: la política los cuida.
Hecho cuando: igual que B1, sin excepción.

### F1 · Lo que no es pantalla
Contexto: `valores.md` («Salir», «Lo que no ve un vendedor» y «Salir y Ventas por enviar»), `app/src/acceso/{sesion,navegacion}.ts`, `app/src/app/{ajustes,ingreso,registro,crear-pin,por-enviar,productos}.tsx`, `app/src/resumen/resumen.ts`
Escribe en: `cliente/src/`, `app/src/acceso/`, `app/src/resumen/`, `app/src/vendedores/*.ts`, `app/src/app/{ajustes,ingreso,registro,crear-pin,por-enviar,productos}.tsx`
Hacer: las llamadas; el rol guardado y `esDueno`; las tres salidas sin `todas`; las cuatro filas de «Salir y Ventas por enviar».
Hecho cuando: sus pruebas de T3, lint y tipos en verde.

### F2 · Pantallas
Contexto: `docs/diseno/` de P1, `valores.md` («Lo que no ve un vendedor» y «Textos»), `app/src/app/`, `panel/src/`
Escribe en: `app/src/app/`, `app/src/{vendedores,productos,clientes,ventas,acceso,mensajes}/`, `panel/src/`
Hacer: «Vendedores», «Agregar», «Código», «María» y la pregunta; y quitar lo del dueño con `esDueno`, no con otra pantalla. El código vive solo en el estado de la suya. La frase del panel.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde, menos lo de compras, y `npx expo export --platform android` termina.

### F3c · Pantallas de compras
Contexto: `docs/diseno/` de P1, `valores.md` («Textos», desde «Compras»), `app/src/gastos/`, `app/src/app/gastos.tsx`
Escribe en: `app/src/gastos/`, `app/src/app/gastos.tsx`
Hacer: la lista con lo que falta, la hoja «Compra» y la pregunta. Al completar o anular, `algoCambio` y el producto que llega al catálogo.
Hecho cuando: todo en verde.

### I1 · Entorno
Contexto: `.github/workflows/nivel-2.yml`, `README.md`, los pasos de la 020 a la 022
Escribe en: `.github/`, `README.md`
Hacer: en nivel-2, agregar un vendedor, usar su código, vender con él, recibir 403 en `/v1/dueno/resumen`, quitarlo y recibir 401, sin escribir el código en el registro. README: probar con dos celulares.
Hecho cuando: los pasos pasan con `docker compose` desde cero y sobre los volúmenes de la 022.

## Control

### A1 · Ataque a los vendedores
Contexto: el de su ficha; módulos «Vendedores y permisos» y «Acceso y sesiones», y los que «Agrega» `spec.md`
Escribe en: `api/crates/*/tests/adversarial_vendedores.rs`, `app/src/vendedores/adversarial*.test.tsx`
Hacer: unas 15 pruebas, primero sin leer el código. Cinco metas: que un vendedor vea un costo; que alguien entre o guarde después de quitarlo; que un vendedor se dé acceso con el celular del dueño; dejar fuera al dueño; y perder o cambiar de nombre una venta.
Hecho cuando: cada hallazgo se repite y tiene su fila para `HALLAZGOS.md`.

### A2c · Ataque a las compras
Contexto: el de su ficha; `ATAQUES.md`, lo de stock y costo; `valores.md` («Completar» y «Anular»)
Escribe en: `api/crates/*/tests/adversarial_compras.rs`
Hacer: unas 8 pruebas. Tres metas: un stock que no es la suma de su libro; un costo que no es el de la última compra que vale; y que un vendedor note qué hizo el dueño.
Hecho cuando: igual que A1.

### C1 · Corregir hallazgos
Contexto: las filas de A1, o de A2c, y sus pruebas
Escribe en: `api/crates/{datos,servidor}/src/`, o `app/` y `cliente/src/` si el hallazgo es de ahí
Hacer: el cambio mínimo. Sin hallazgos, se omite. Se repite tras A2c. Lo corregido lo revisa otro agente. Segunda ronda solo si hubo medios o altos.
Hecho cuando: toda la suite en verde.

### V1 · Verificar
Contexto: `spec.md`, `docs/diseno/` de P1, los escenarios de T5
Escribe en: `resultados.md`, `docs/specs/POR-PROBAR.md` (lo de abajo); al final, los reservados pasan a `api/crates/*/tests/`
Hacer: evidencia de cada criterio, reservados con toda la suite, cobertura por archivo (90 % o más), mutantes (80 % o más) y errores a mano en el SQL de quitar, entregar, anular y las dos políticas. En la versión web, dos navegadores contra el servidor real. Capturas de las 27 contra el diseño.
Hecho cuando: ningún criterio queda sin comando y salida.

### R1 · Revisión final
Contexto: el diff completo desde `infra/ci/base-mutantes`, `spec.md`, `resultados.md`
Escribe en: `docs/`
Hacer: revisar candado, orden, permisos y secretos. En `03-arquitectura.md`: `usuarios`, `compras`, `costos`, `ventas` y la convención nueva; en `01`, el costo tras anular; en `02`, qué precisan RF-100 y RF-102; en `03b`, los datos de un vendedor; notas en los ADR 0007, 0008 y 0015; cerrar los hallazgos de abajo; ataques nuevos; el backlog.
Hecho cuando: aprobada, o devuelta con la lista exacta de cambios.

### D1 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`
Escribe en: `docs/specs/`
Hacer: `cierre.md`, filas en `METRICAS.md` y `ESTADO.md`, y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Lo que otras specs dejaron para esta

| De | Qué | Dónde queda |
| --- | --- | --- |
| 002, 013, 014 | Reactivar revive sesiones; `apartada_en` al retirar | CA-7; «Quitar» |
| 005, 011, 013, 016, 017 | Mirar otra vez el rol al guardar; permiso para leerlo sin `pin_hash` | CA-8; «Al guardar» |
| 005, 015 | La sesión dice el rol | CA-1, CA-16 |
| 005, 016 | Completar lo pagado, anular una compra, y el 409 que delataba al dueño | CA-19 a CA-23 |
| 006, 007 | Cada venta dice quién la hizo | Ya lo hace la 014, por celular y hora |
| 014 | Guardar quién la entregó | `entrego_id`; «Al guardar» |
| 009 | Otro repite una anulación desde el mismo celular y recibe 409 | **Queda igual**: el mensaje pide preguntar antes de devolver el dinero, y es lo que conviene |
| 010, 011, 012 | Sin lápiz, sin «Anular pago», y a quién pedir el celular | «Lo que no ve un vendedor»; «Textos» |
| 013 | La fila de «Ajustes» y su «Probar de nuevo» | CA-16 |
| 013 | De quién es cada celular; en Básico un vendedor no saca al dueño | `persona`; «Al cambiar de plan» |
| 013 | «Salir» deja otra sesión; ingreso no guardado; entrar sin salir | CA-12; «Salir» |
| 007, 014 | Los dos detalles del aviso de «Salir» | CA-18 |
| 007, 014 | El aviso viejo de conexión en «Ventas por enviar» | CA-18. Por lectura: `quedaron` solo existe sin sesión |
| 009 | `gap` en «Ventas por enviar» y «Productos» | CA-18 |
| 017, 018, 019, 028 | Avisos, etiquetas, fotos y tiquetera, igual que el dueño | «Qué hace cada uno» |
| 020 | Desactivar al bajar de plan | CA-9 |
| 021 | PIN de un vendedor; «Olvidé mi PIN»; bodega liberada | CA-2; «Textos»; `numero_liberado` en «Errores nuevos». En una liberada nadie entra a devolver un acceso |
| 022 | Crear en «Solo ver»; «Mi plan» | «Dar un código»; «Textos» |
| 003 | Retirar a alguien impide `abrir_sesion` | Ya lo hace; CA-6 lo prueba |
| 014 | Celular robado que sale e inventa ventas «de antes» | **Aceptado**: si era de un vendedor, quitarlo hace que entren marcadas; cambiar el PIN lo corta |

## Pruebas de specs anteriores que cambian

**Por lectura, no medido**: lo completa K0 corriendo las suites con sus dos esqueletos.

| Qué | Por qué | Tarea |
| --- | --- | --- |
| `datos/tests/adversarial_permisos.rs`, `base_catalogo.rs`, y las que comparan permisos al migrar | Una tabla, columnas y dos políticas más; migran hasta la 0019 | T1, T4c |
| Las que siembran `sembrar_persona(…, "vendedor")` | Un vendedor lleva nombre: se arregla en `datos/tests/comun/` | T1 |
| `base_{celulares,entregas,marcadas}.rs` | Un campo más, y una persona inactiva por el plan no marca | T1 |
| Las que llaman a `escribir` | Ahora `escribir_como`, menos vender: no compilan | T1, T2 |
| `servidor/tests/base_aislamiento.rs`, `costos.rs`, `cuerpos.rs`, `base_token_cerrado.rs` y la que clasifica rutas (022) | Seis operaciones sin caso | T2 |
| Las que comparan `SesionAbierta` entera | `rol` | T2, T3 |
| Las de la 020 que bajan a Básico con un vendedor, si hay | Ahora queda sin acceso | T1 |
| `base_gastos.rs`, en los dos crates | Lo que anotó un vendedor ahora sale en la lista | T4c |
| `base_stock.rs`: repetir por la otra ruta | Por la de todos ya no se mira si hay compra | T4c |
| `app/src/acceso/{ajustes,cierre-*,enlaces-celulares}.test.tsx`, `por-enviar` y `resumen` | «Salir» lleva `todas`; el aviso cambia; sin la fila para un vendedor | T3 |

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Dar acceso | Con dos celulares: agregar un vendedor, enviarle el código por WhatsApp, pegarlo y crear su PIN. ¿Se entiende sin ayuda? ¿WhatsApp se abre directo, en el chat correcto y con el texto? |
| Sin WhatsApp | Lo mismo en un celular que no lo tiene: ¿avisa y se puede dictar? |
| Que no vea | Con el vendedor, recorrer todas las pantallas: ¿hay algún costo, ganancia o gasto? |
| Compartir un celular | Vender como dueño, salir, entrar como vendedor, vender y volver: ¿cada venta por enviar salió? |
| Quitarlo | Con su app abierta y una venta en modo avión: quitarlo, y volver a la señal. ¿Sale en 1 minuto? ¿La venta está en «Ventas por revisar»? |
| Completar y anular | El vendedor anota mercadería y tú completas lo pagado; después anota una de más y anúlala. ¿Cuadran el stock y «te cuesta»? |
