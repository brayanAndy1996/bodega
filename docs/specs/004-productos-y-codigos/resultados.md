# 004 · Resultados

Nivel B: sin escenarios reservados ni ataque.

## Verificación

2026-12-22, sobre `2f0a511`. Verificó un tester que no escribió ni el código ni las pruebas, en copias temporales del repositorio. De ahí a `d818083`, lo único que cambió en el código o las pruebas es una línea de tipos en `formulario.test.tsx`.

| Corrida | Comando | Salida |
| --- | --- | --- |
| Rust | en `api/`: `scripts/con-postgres.sh cargo test --workspace --locked --no-fail-fast`, tres veces | 251 pasan, 0 fallan, las tres veces |
| TypeScript | `npm test` | 1438 pasan, 0 fallan |
| Estilo y tipos | `npm run lint && npm run tipos` | En `2f0a511`, **fallan** en `app/src/productos/formulario.test.tsx` (línea 4, `HardwareBackPressEvent` no existe). Corregido en `b4b8189`; en `681c50d`, sin avisos |
| Orden | `cargo clippy … -D warnings`, `cargo fmt --check`, `infra/ci/generados.sh` | Limpio; «Generados al día.» |
| Android | en `app/`: `npx expo export --platform android` | Termina |
| Punta a punta | `con-postgres.sh python3 e2e.py`: programa real y PostgreSQL 16 temporal | 117 comprobaciones, 0 fallas |
| Versión anterior | `con-postgres.sh python3 antes.py`: programa de `d1f2221` y después el de hoy, sobre la misma base | 15 comprobaciones, 0 fallas |
| App | `con-postgres.sh bash app.sh`: app exportada para web contra el programa real, con Playwright a 390×844 y 360×640 (`flujo`, `resto`, `extra`, `propio` y `antesapp`) | 224 comprobaciones, 0 fallas |

Las tres últimas son guiones temporales de esta verificación: no quedan en el repositorio.

**Cómo se probó la app en la web.** Se usan de verdad `expo-sqlite` (guarda en OPFS) y `expo-camera`, que lee un video Y4M de códigos dibujados (`--use-file-for-fake-video-capture`). Solo en la copia: almacén seguro en `localStorage`, el lector `wasm` servido desde `node_modules` y una línea que escribe en la consola lo que lee la cámara. «Sin internet» es el navegador sin red; los archivos de la app se sirven desde el disco, como en el celular.

**Lo que leyó el video:** `ean13 7751271021975` (guardado), `ean13 7750182002837` (no existía; quedó creado con ese código), `ean13 0036000291452` (UPC-A: salió el producto creado como `036000291452`), `ean13 2000000000015` (de otra tienda), `ean8 96385074` y `ean13 2413860000017` (propio). Con `7751271021970`, cifra de control mala, no leyó nada.

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 Crear y repetir | Punta a punta: 201 con `edicion` 1; repetir, 200, el mismo y sin subir la versión; cinco vueltas de 20 a la vez: un 201, diecinueve 200, una fila y una anotación. Pruebas `ca_01_*` | Cumplido |
| CA-2 Editar y chocar | Punta a punta: 200 con `edicion` 2; repetido, 200 sin cambios; diez vueltas de dos ediciones a la vez: un 200 y un 409 `producto_cambiado` con el producto de ahora, y al reenviar, 200. Pruebas `ca_02_*` | Cumplido |
| CA-3 Códigos | Punta a punta: los 24 textos de `vectores/codigos.json` por la ruta; 036000291452 y luego 0036000291452, 409 con el primero; cinco vueltas de dos a la vez, un 201 y un 409. Con `leerCodigo`, los 24 textos. `codigo.test.ts`, `ca_03_*` | Cumplido |
| CA-4 Código propio | Punta a punta: 2413860000017 y 2413860000024; 20 a la vez, del 3 al 22 sin repetir; el reemplazado no vuelve (sale el 23); la bodega `…0b` recibe 2413870000014; agotados, 503 sin guardar. Pruebas `ca_04_*` | Cumplido |
| CA-5 En 2 | Punta a punta: 2000000000015 y un EAN-8 en 2, 422; el propio de otro producto, 409 con ese producto; el de otra bodega, 422; el que ya tiene, 200. Pruebas `ca_05_*` | Cumplido |
| CA-6 Rechazos | Punta a punta: orden código, nombre, precio; siete nombres y cuatro precios malos, 422 con su mensaje; 4.5 y cuatro cuerpos malos, 400; uno que no existe y el de otra bodega, 404. Versión, códigos, bitácora y filas quedan iguales. Pruebas `ca_06_*` | Cumplido |
| CA-7 Bajar | Punta a punta: 3000 en páginas de 200, en orden; `desde` da solo lo posterior; tres vueltas bajando mientras otro crea 60: no falta ninguno; con 18 empatados en el corte, la página trae 215 y `hay_mas`. Pruebas `ca_07_*` | Cumplido |
| CA-8 Bitácora | Punta a punta, con SQL: cada acción de `valores.md` deja su fila con `antes`, `despues`, persona y celular; cuatro cambios a la vez, cuatro filas; repetidos y rechazados, ninguna; ningún nombre. Pruebas `ca_08_*` | Cumplido |
| CA-9 Sin ejemplo | Punta a punta: con `DATOS_DE_EJEMPLO=si`, la lista nace vacía. Versión anterior: abajo. Pruebas `ca_09_*` | Cumplido |
| CA-10 Precio | Las 28 entradas de «Precio escrito» y `4.35` con `leerSoles`; app real: los cuatro avisos sin enviar nada. `soles.test.ts` | Cumplido |
| CA-11 Buscar | App real: los 12 textos de la tabla. Con 3000 productos: 10 tarjetas al abrir y 30 a los 3 s; buscar y pintar, 245 ms o menos en el navegador. En Node, `buscar` sobre 3000 tarda 5.2 ms en el peor de 8 textos. `buscar.test.ts`, `lista.test.tsx` | Cumplido; falta el celular real |
| CA-12 Sin internet | App real, red cortada y recargada: lista con su nota, buscar, abrir y escanear. Sin catálogo ni internet, el aviso y «Probar de nuevo», que baja la lista. `lista.test.tsx`, `catalogo.test.ts` | Cumplido |
| CA-13 Bajada | Dos navegadores: lo creado aparece en el otro a los 27.9 y 30.1 s; al volver a la app, a los 0.2 s; oculta, no pide nada. 3000 cortados tras la primera página: quedan 200, sigue desde la última guardada y termina con 3000. Una respuesta vieja retenida no pisa el precio nuevo, ni tras recargar. `catalogo.test.ts` | Cumplido |
| CA-14 Salir | App real, leyendo los archivos guardados: tras «Salir» y tras `sesion_cerrada` no queda ningún nombre ni código; otra bodega no ve ninguno, tampoco buscando, escaneando ni en `catalogo.db`; una respuesta de la anterior que llega tarde no aparece. «No se pudieron borrar»: solo en `catalogo.test.ts` | Cumplido |
| CA-15 Catálogo dañado | App real, `catalogo.db` pisado con basura: se rehace y baja desde 0; sin internet, lo explica y «Probar de nuevo» lo resuelve. «Sin espacio»: solo en `catalogo.test.ts` | Cumplido |
| CA-16 Escanear | App real con video: nombre y precio, y tocar lo abre; 50 lecturas seguidas, una tarjeta y un pedido por ese código; dañado, nada, y a los 7.8 s cambia la ayuda; escrito, igual que escaneado; dos códigos seguidos reemplazan la tarjeta. `escanear.test.tsx` | Cumplido; falta el celular real |
| CA-17 No existe | App real: «Crear producto» con el código puesto; de otra tienda, vacío y con el motivo; creado por otro celular, se muestra. `escanear.test.tsx` | Cumplido |
| CA-18 Cámara | App real: sin permiso, qué hacer y escribir el número; la cámara no abre, «Probar de nuevo» la abre; al volver con el permiso dado (simulado en el navegador), abre sola. «Abrir ajustes» no se puede provocar en la web: solo en `escanear.test.tsx` | Cumplido; falta el celular real |
| CA-19 Formulario | App real: ningún error borra lo escrito; dos toques, un envío y un producto; respuesta que no llega, aviso a los 10.4 s y el reintento usa el mismo identificador; sin internet avisa y apaga el botón, y se habilita a los 3.2 s de volver; repetido, «Ver ese producto» y volver conserva; cambiado, muestra cómo quedó y el segundo toque guarda. `formulario.test.tsx` | Cumplido |
| CA-20 Pantallas | App real: textos del plan; barras de P10 iguales a las de `vectores/codigos.json` en sus cuatro códigos; el dibujo de 38 nombres según la tabla; botones con efecto; enlaces con códigos o textos no se muestran ni se usan. `pantallas.test.tsx`, `enlaces.test.tsx`, `dibujo.test.ts`, `barras.test.ts` | Cumplido |
| Límites de 002 y 003 | Punta a punta: B no ve ni cambia lo de A; con la base tomada, guardar y bajar dan 503 a los 3 s y no queda nada; tras salir, 401. App: letra de 14 o más, nada se sale de ancho; lo que se toca mide 48, salvo «Volver», «Editar producto» y el rayo (46) y «Por unidad» y «Por kilo» (44 de alto), que ganan el resto con `hitSlop` | Cumplido |

## Mutantes

En GitHub, sobre `681c50d`: 111 mutantes, 28 no compilan, mueren 83 de 83 (100 %). Tardó 35 minutos.

## Quien tenía la versión anterior

Servidor de `d1f2221`, dos bodegas con su leche de ejemplo y cuatro sesiones, una cerrada. Tras migrar, `usuarios`, `sesiones`, `intentos_ingreso` y `bitacora` son idénticas, y `bodegas` en sus columnas de antes; la leche se borró. Las tres sesiones abiertas sirven, la cerrada no, la lista está vacía y se crea con código propio.

Con la app de ese commit, exportada para web: se creó la bodega (se ve la leche), se cambió a la app y el servidor de hoy sobre la misma base, y al recargar entra sin PIN, con «Todavía no tienes productos.», y crea uno.

## Nada secreto

Se buscaron los PIN, tokens y sus huellas, celulares, clave, nombres y códigos de productos en los registros del programa y de PostgreSQL: ninguno aparece. El programa solo escribió «Escuchando en el puerto …», «Fallo: la base no respondió a tiempo» y «Fallo: PostgreSQL 23514 bodegas_codigos_propios_check», estos dos por fallas puestas a propósito; PostgreSQL anota ese error sin la fila. Las respuestas de error no llevan PIN, token ni celular; los 409 llevan el producto, como pide el contrato. La app no escribe en la consola y sus direcciones solo llevan el identificador del producto.

## Errores puestos a propósito

En una copia temporal, de a uno. Los 8 se detectan.

| Qué se rompió | Pruebas que fallan |
| --- | --- |
| Editar con una edición vieja pisa lo de otro | `ca_02_dos_celulares_editan_distinto_a_la_vez` y ocho más |
| Se acepta un código en 2 de otra tienda | `ca_05_un_codigo_en_2_solo_sirve_si_ya_es_de_ese_producto` y seis más |
| La página se corta sin los empatados | `ca_07_van_200_mas_los_que_empaten_con_el_ultimo`, `ca_07_tres_mil_mientras_otro_crea` |
| Repetir un pedido no se reconoce | `ca_01_crear_y_repetir`, `ca_01_veinte_a_la_vez` y trece más |
| App: el catálogo de otra bodega no se vacía | 3 de CA-14 |
| App: una copia vieja reemplaza a una nueva | 2 de CA-13 |
| App: cada envío usa un identificador nuevo | 11 de CA-19 |
| App: el precio se calcula con decimales | 4 de CA-10 y CA-19 |

## Cobertura por archivo

Líneas. Rust con `-C instrument-coverage`; TypeScript con `jest --coverage`.

- Rust, 91 % o más en todos salvo `servidor/src/main.rs`, 79 %. De esta spec, 100 % en `datos/src/productos.rs`, `dominio/src/productos.rs` y `servidor/src/productos.rs`.
- App, 100 % en todos los archivos de `productos/`, en sus pantallas y en `soles.ts`. Debajo de 90 %, de specs anteriores: `CampoPin.tsx` y `Fondo.tsx`, 80 %; `Olvido.tsx`, 75 %; `calculo.ts`, 89 %; `tipos.ts`, 80 %.
- Con el código instrumentado fallan 21 pruebas de ingreso y registro, que envían muchos PIN a la vez y reciben 503. Sin instrumentar pasan todas.

## Diferencias con el diseño

Comparadas a 390×844 con 03b, 09b, 10b y 11b. Ninguna impide usar la app.

- En 09b la casilla de buscar y las tarjetas quedan unos 4 puntos más arriba; la canasta y el botón de la lista vacía, unos 10.
- La tarjeta del código de 10b mide 2 a 4 puntos menos.
- El fondo de la cámara sin permiso es un degradado parejo; en el diseño tiene un brillo arriba. El rojo de los avisos es algo más claro, como en la 003.
- Solo del navegador: la casilla activa lleva un marco negro, y la cámara muestra el video.
- **A 360×640:** en el formulario, los avisos largos (código repetido, sin respuesta, producto cambiado, otra tienda) empujan «Guardar producto» fuera de la vista y hay que desplazarse. El aviso queda a la vista.

## Observaciones

- **Atrás del navegador:** durante un envío, el botón «Volver» está apagado y la tecla atrás de Android no saca, pero el atrás del navegador sí, y no sale «Listo». La app es para celular; no afecta a Android ni a iPhone.
- **Formulario abierto:** pide lo que cambió cada 5 segundos también con internet, no solo sin él (`Formulario.tsx`). Es lo que hace que avise si la red se cae; gasta datos mientras se escribe. Corregido después: ahora solo sin internet, y si la red se cae se nota en 30 segundos o al guardar.
- **«En 30 segundos»:** es el intervalo de bajada; lo creado justo después de una tarda 30 s más lo que demore el pedido (30.1 s medidos).

## Solo en un celular real

Diez comprobaciones, en `docs/specs/POR-PROBAR.md`. En la web no se mide la velocidad de lectura (RNF-01), la luz, el permiso negado para siempre ni cómo entrega un UPC-A cada sistema.
