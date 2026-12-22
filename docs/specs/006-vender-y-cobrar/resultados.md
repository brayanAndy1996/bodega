# 006 · Resultados

## Escenarios reservados

6 escenarios escritos antes del código, fuera del repositorio. SHA-256 del paquete: `dbaa36fbd97c3037aee63a81d5f2108daf4e41e1250defd7e817759a75b38657`. Quien los escribió comprobó que fallan sin implementación, que se pueden cumplir y que detectan 35 errores puestos a propósito. No midió si detectan dos: guardar la venta en dos transacciones y buscar la repetida sin el candado.

En la verificación el SHA-256 es el mismo. Tal como se escribieron pasan 5 de 6. El otro se detiene en un solo paso, porque el contrato cambió esa regla después, por el ataque. En una copia temporal se adaptó solo ese paso y se agregó una comprobación más estricta, para no revisar menos que antes: así pasan los 6, tres veces de tres. Los originales no se tocaron.

## Verificación

2026-12-22, sobre `d99bf35`. Verificó un tester que no escribió ni el código ni las pruebas. Durante la verificación entraron dos commits más, solo de `docs/`.

| Corrida | Comando | Salida |
| --- | --- | --- |
| Rust | en `api/`: `scripts/con-postgres.sh cargo test --workspace --locked --no-fail-fast`, tres veces | 482 pasan, 0 fallan, las tres veces |
| TypeScript | `npm run lint && npm run tipos && npm test` | Sin avisos; 3348 pasan, 0 fallan |
| Orden | `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`, `scripts/preparar-sql.sh --check`, `infra/ci/generados.sh` | Limpio; «Generados al día.» |
| Android | en `app/`: `npx expo export --platform android` | Termina |
| Mutantes | `infra/ci/mutantes.sh` | 98 %, 70 de 71; abajo |
| Punta a punta | `con-postgres.sh python3 e2e.py`: programa real y PostgreSQL 16 temporal | 29 comprobaciones, 0 fallas |
| Recorrido de una bodega | `con-postgres.sh bash app.sh recorrido.cjs`: app exportada para web contra el programa real, con Playwright, a 390×844 y a 360×640 | 108 comprobaciones en cada tamaño, 0 fallas |
| Casos difíciles de la app | `… app.sh extra.cjs`, en los dos tamaños | 25 en cada uno, 0 fallas |
| Versión anterior | `… python3 antes.py` y `… app.sh antesapp.cjs`: programa y app de `dac1bf7`, y después los de hoy | 13 y 9 comprobaciones, 0 fallas |

Las cuatro últimas son guiones temporales de esta verificación: no quedan en el repositorio. Alguna comprobación de esos guiones falló al principio por un error del propio guion; se corrigió y se repitió entero.

**Cómo se probó la app en la web.** Igual que en la 004 y la 005: `expo-sqlite` de verdad (guarda en OPFS) y, solo en la copia, el almacén seguro en `localStorage`. La cámara es la del navegador, con un video de códigos de barras dibujados. Un intermediario corta la red, pierde la respuesta después de que el servidor guardó o contesta 503 o 422 a una venta, y anota cada pedido. La vibración se lee de lo que la app le pide al navegador. «Matar la app» es matar el navegador con SIGKILL.

**El dinero y el stock.** En el recorrido, cada venta se anotó a mano con lo que mostró la app: 22 en cada tamaño, 19 de la app y 3 de otro celular. Al final coinciden una por una con la base: exacto, redondeo, total, medio, con cuánto pagó y marcas. Suman S/ 73.20 en efectivo, S/ 6.42 con Yape y S/ 16.11 con tarjeta. El stock de los 9 productos que se vendieron por unidad coincide en la base, en la app y en la cuenta hecha a mano.

En la tabla, «app real» y «punta a punta» son esos guiones; los nombres `ca_…` son pruebas de Rust y los `.test.ts`, de la app.

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 Vectores | `ca_01_los_vectores_de_la_venta` y las otras `ca_01_*`; `calculo.test.ts` y `cobro.test.ts`. Los 209 casos se recalcularon aparte con Python: 0 distintos | Cumplido |
| CA-2 CO-01 y CO-09 | Punta a punta: 201, 1500, tres líneas, tres movimientos y 23 leches. App real: con S/ 20, «Dale de vuelto S/ 5.00». Pruebas `ca_02_*` | Cumplido |
| CA-3 Repetir | Punta a punta: con otro `reloj`, 200 y nada cambia; ocho datos cambiados, ocho 409; cinco vueltas de 20 a la vez, un 201 y diecinueve 200. App real: respuesta perdida, 201 y luego 200, una venta. Pruebas `ca_03_*` | Cumplido |
| CA-4 Costo de la línea | Punta a punta: 380 y 1260, y la primera no cambia. Pruebas `ca_04_*`, con la ganancia de S/ 0.70 y S/ 0.90 | Cumplido |
| CA-5 Marcas | Punta a punta: total de S/ 1.00 (vale S/ 4.50), leche a S/ 0.50 y lo que pasó a kilo. App real: precio y forma cambiados con la venta en camino. Pruebas `ca_05_*` | Cumplido |
| CA-6 Rechazos | Punta a punta: 21 pedidos malos con su código, y no queda nada. Pruebas `ca_06_*`, `topes_solo_vender_llega_a_32_kb` | Cumplido |
| CA-7 CO-08 y a la vez | Punta a punta: arroz de 0 a −2 y a 8; diez carreras de corregir y vender, siempre queda la venta. App real: la última gaseosa desde dos celulares, −1. Pruebas `ca_07_*` | Cumplido |
| CA-8 Hora | Punta a punta: 2 años adelantado, hace 10 minutos y marcada; dos días sin internet, su hora sin marca; 04:59:59 y 05:00:00 UTC caen en días distintos. Pruebas `ca_08_*`, `ningun_reloj_rompe_la_hora` | Cumplido |
| CA-9 Siempre cuadra | La comprobación corre al terminar cada prueba con base; `ca_09_cada_descuadre_hace_fallar_la_prueba` y `ca_09_cada_descuadre_de_una_venta_hace_fallar_la_prueba`. Punta a punta y app real: 0 descuadres al final | Cumplido |
| CA-10 Permisos y costos | Punta a punta: seis escrituras de `mb_tienda` y dos lecturas de `mb_plataforma`, rechazadas; un vendedor vende. App real: ningún costo en los 215 y 223 pedidos y respuestas (uno por tamaño) fuera de `/v1/dueno/`. `ca_10_nada_delata_que_hay_costos`, `base_aislamiento.rs` | Cumplido |
| CA-11 Rapidez | Punta a punta: 200 líneas en 33 ms; con cien de esas a la vez en una bodega, la otra hizo 427 ventas, la más lenta en 73 ms. `pesada_ca_11_*`; con llegadas, correcciones y productos, `escribir_mucho_en_una_bodega_no_deja_a_otra_sin_vender` | Cumplido |
| CA-12 Otro celular | App real: lo que vende otro celular se ve a los 28 s sin tocar nada; vender no anota nada en la bitácora. Pruebas `ca_12_*` | Cumplido |
| CA-13 Versión anterior | Abajo, «Quien tenía la versión anterior». Pruebas `ca_13_*` | Cumplido |
| CA-14 Base trabada y cortes | Punta a punta: con la bodega trabada, 503 a los 2.5 s mientras otra vende; 40 pedidos cortados entre 0 y 16 ms y repetidos, una venta completa cada uno. Con la base congelada, `ca_14_si_la_base_no_responde_nadie_espera_de_mas` | Cumplido |
| CA-15 La venta a medias | App real: sobrevive a matar la app; «Salir» la borra; otra bodega no la ve; tras `sesion_cerrada` sigue ahí. `venta-actual.test.ts` | Cumplido |
| CA-16 Escanear | App real, con la cámara: tres seguidos, una vibración de 60 ms cada uno; la gaseosa retirada y vuelta a mostrar, van 3; dos etiquetas juntas y quietas 8 s, 1 de cada una. `lector.test.ts` | Cumplido; cuánto es «1 segundo» y si se siente la vibración, solo en un celular |
| CA-17 Lo que no entra | App real: el que no existe y el de kilo, con su texto y dos vibraciones, y la venta igual; la tarjeta verde abre el detalle y volver sigue escaneando. `escanear-vender.test.tsx` | Cumplido |
| CA-18 Cantidad y topes | App real: 12, 9999, 10000, «2,5», 0 y vacía; quitar en 1; «Vaciar» con «No» y «Sí»; tope del total. Tope de 200 productos: `venta-actual.test.ts` | Cumplido; falta el teclado de un celular |
| CA-19 Cambia el precio | App real: el total sigue en S/ 5.70, avisa, y tocar el aviso lo cambia; lo que pasó a kilo apaga «Cobrar» hasta quitarlo | Cumplido; ver «Problemas», 2 |
| CA-20 Aviso de stock | App real: 0, −1, alcanza y sin contar. La tabla entera, en `venta-actual-pantalla.test.tsx` y `escanear-vender.test.tsx` | Cumplido |
| CA-21 Cobrar | App real: abre en «Efectivo» y «Justo»; billetes; «Otro» vacío, 0, mal, alto, falta y con vuelto; Yape S/ 2.37; tarjeta S/ 7.11; redondeo a la vista. La tabla de billetes, en `cobro.test.ts` | Cumplido; ver «Problemas», 1 |
| CA-22 S/ 0.05 | App real: apagado y ofrece otro medio; con Yape se cobra | Cumplido |
| CA-23 Tres toques | App real: 3 toques hasta «Venta registrada» y uno más a la cámara; dos toques en el mismo instante, una venta | Cumplido |
| CA-24 Morir a mitad | `archivo.test.ts` corta tras cada operación de `ventas.db`. App real: el navegador muerto cinco veces entre 0 y 60 ms después de confirmar, una venta cada vez; en las cinco ya se había guardado, así que el corte a mitad lo cubre solo la prueba | Cumplido |
| CA-25 Sin internet | App real: dos ventas sin red, app muerta y abierta: llegan solas, una vez, de la más antigua a la más nueva; con la app a la vista y sin tocar nada, a los 25 s | Cumplido; falta el modo avión de un celular |
| CA-26 Cola y sesión | App real: «Salir» avisa; otra bodega ni la ve ni la envía; al volver la suya, llega. También tras `sesion_cerrada` | Cumplido |
| CA-27 Stock que se ve | App real: 42 en el servidor y 2 por enviar, se ve 40; se cuentan 37, la venta viaja primero y queda 37; sin red no se envía la corrección y lo dice; si ya había entrado, queda lo contado | Cumplido; ver «Problemas», 3 y 4 |
| CA-28 No aceptada | App real: sigue guardada, no frena a la siguiente, no se reenvía y se avisa en «Inicio». Forzada por el intermediario | Cumplido |
| CA-29 Inicio y barra | App real: solo lo del plan, vacía, con una venta hecha y otra a medias. `inicio.test.tsx`, `navegacion.test.tsx` | Cumplido |
| CA-30 Nada de costos | App real: ni costos ni token en los bytes de `ventas.db`; ningún costo en OPFS, `localStorage`, `sessionStorage`, cookies ni direcciones; los enlaces sin venta llevan a «Inicio» | Cumplido; el almacén seguro real, solo en un celular |
| CA-31 Llega bajo cero | Punta a punta: 20 carreras de recibir 50 en −14 y vender 2, cada pedido tres veces: 19 quedan en 50 y una en 48, con una sola corrección cada una. App real: −3 sin contar y llegan 50, quedan 50. Pruebas `ca_31_*` | Cumplido |
| CA-32 Una trabada | App real: siete en cola y la primera con 503, llegan las otras seis; con dos trabadas, las otras cinco; sin red se intenta una. `envio.test.ts` | Cumplido |
| CA-33 Venta de hace rato | App real, moviendo el reloj: a las 2 h 59 no pregunta; a las 3 h, sí, en «Inicio» y en «Escanear» sin cámara; también con el reloj para atrás; «Seguir» y «Empezar otra» | Cumplido |
| CA-34 Sin contar | App real: lista y detalle en −2 y la hoja de «Llegó más» en −3; en rojo solo los contados. El escáner, en −14, y las demás hojas: `pendientes.test.tsx` | Cumplido |
| Límites anteriores | `base_aislamiento.rs`. App: letra de 14 o más y nada se sale de ancho en 29 pantallas de cada tamaño. Lo que se toca mide 48 de alto, salvo los botones redondos de arriba (46). En «Venta actual», «−» y «+» miden 44 de ancho y la cantidad 32; en el celular el área de toque se extiende un poco más | Cumplido |

## Problemas

Ninguno pierde dinero, stock ni ventas.

1. **Los billetes quedan escondidos al cobrar con redondeo en un celular chico** (media). A 360×640, con S/ 9.87 en efectivo: se ve «¿Con cuánto paga?» y justo debajo «Sin vuelto»; «Justo», los billetes y «Otro» quedan enteros detrás del pie, y nada indica que hay que desplazarse. Pasa en toda venta en efectivo que no termina en 0 céntimos. Pasos: abrir a 360×640, vender algo de S/ 2.37 y tocar «Cobrar».
2. **«Cobrar» apagado sin decir por qué en un celular chico** (baja). A 360×640, si el tercer producto o uno posterior pasó a kilo, su aviso queda fuera de la vista. Pasos: vender tres productos, el primero con un aviso, y pasar el tercero a kilo.
3. **El stock se resta dos veces mientras no se sabe si una venta entró** (baja). El servidor guarda la venta, se pierde la respuesta, la siguiente bajada llega bien y el reenvío vuelve a fallar: con 43 huevos en la base, la app dice 42. Se arregla solo cuando el reenvío contesta.
4. **«Corregir» puede pedir un segundo toque** (baja). En ese mismo caso, la hoja abre con 33 y al guardar dice «El stock cambió mientras contabas. Revisa tu cuenta y guarda otra vez. La app decía 33 y ahora dice 35.» El segundo toque guarda lo contado. No se pierde nada, pero la persona no vendió nada en medio y puede extrañarle.

## Mutantes

En esta máquina, sin nada más corriendo: 95 mutantes, 24 no compilan, mueren 70 de 71 (98 %). Ningún tiempo agotado. Como la spec toca `filas.rs`, corrieron también las 14 pruebas lentas. Tardó 53 minutos.

Sobrevive uno: `servidor/src/lib.rs:174`, `+` por `-` en `recibir_cuerpo`. Es el plazo de repuesto para leer un pedido cuando nadie le puso uno. La línea es de antes de la 006 y entró porque cambió la de al lado. En el programa real no se usa: `main.rs` le pone su plazo a cada pedido. Solo pasa por ahí la prueba sin conexión, que entrega el cuerpo entero y no llega a esperar. No falta una prueba de esta spec.

## Quien tenía la versión anterior

**Servidor.** Con el programa de `dac1bf7`: dos bodegas, 209 productos, 210 movimientos, 3 costos, una compra, cuatro sesiones (una cerrada) y 216 filas de bitácora. Tras migrar, las nueve tablas son idénticas en todas sus columnas; `ventas` y `venta_lineas`, vacías. Migrar otra vez no cambia nada. Las tres sesiones abiertas sirven y la cerrada no. Los pedidos de la app de la 005 corrigen y reciben contra el servidor de hoy, y lo migrado se vende con su costo. Borrar una bodega con ventas se lleva todo lo suyo y nada de la otra.

**App.** La app de la 005 guardó cuatro productos y recibió mercadería contra el servidor nuevo. Al cambiarla por la de hoy sin internet, abre en «Inicio» con la misma sesión, sin pedir el PIN, y con su catálogo tal cual. Vende sin internet y la venta llega al volver la señal.

## Nada secreto

En el registro del programa durante la prueba de punta a punta no aparecen tokens, PIN, celular ni nombres. Solo escribió «Escuchando en el puerto …», «Fallo: la base no respondió a tiempo» y «Total distinto en céntimos: declarado 100, recalculado 450». Las direcciones de la app llevan solo el identificador del producto.

## Errores puestos a propósito

Los mutantes cubren solo Rust. En la app, en una copia temporal, se pusieron 20 de a uno: se detectan 18.

| Qué se rompió | Pruebas que fallan |
| --- | --- |
| El identificador nace al confirmar y no con la primera línea | 1 |
| La venta a medias se borra fuera de la transacción de la cola | 4 de CA-24 |
| El envío termina al primer 503 | 8 de CA-32 |
| Las que fallaron van primero | 3 de CA-25 y CA-32 |
| Con la respuesta, los productos no entran al catálogo | 6 de CA-27 |
| «Salir» borra las ventas por enviar | 4 de CA-26 y CA-28 |
| Una no aceptada sigue restando stock | 6 de CA-27 y CA-28 |
| Sumar otro igual le pone el precio nuevo | 1 de CA-19 |
| La pregunta sale un milisegundo tarde | 11 de CA-33 |
| El lector cuenta a los 990 ms | 2 de CA-16 |
| El aviso de stock sale cuando alcanza justo | 2 de CA-20 |
| El aviso de stock sale en los sin contar | 7 de CA-20 y CA-34 |
| Se confirma con dinero de menos | 1 de CA-21 |
| Se confirma con S/ 0.00 | 1 de CA-22 |
| Lo que pasó a kilo no apaga «Cobrar» | 1 de CA-19 |
| El total de la venta actual sale redondeado | 1 |
| La última venta de ayer sigue en «Inicio» | 1 de CA-29 |
| La vibración es igual si no entró | 5 de CA-17 y CA-18 |
| Dos toques en «Confirmar venta» la guardan dos veces en el celular | **Ninguna** |
| Al tocar «Otro» no se desplaza hasta la casilla | **Ninguna** |

- **Dos toques.** Tampoco falla nada si se quita el atajo de `ventas.ts`, el de `cobrar.tsx` o los dos. No hay riesgo de cobrar dos veces: la venta tiene un solo identificador, y la app real se probó con dos toques en el mismo instante. Lo que falta es una prueba que toque dos veces antes de que el botón se apague y mire qué contesta el segundo.
- **«Otro».** Es la línea 47 de `Fondo.tsx`: ninguna prueba simula que la pantalla cambia de alto.

## Cobertura por archivo

Líneas. Rust con `-C instrument-coverage`; TypeScript con `jest --coverage`.

- Rust, de los que cambió la spec: 100 % en `dominio/src/{lib,ventas}.rs`, `datos/src/{ventas,stock,productos}.rs` y `servidor/src/{ventas,stock,productos,filas}.rs`; `servidor/src/lib.rs`, 99 %; `servidor/src/fallo.rs`, 98 %; `datos/src/lib.rs`, 92 %. Los de `contratos` son solo tipos y no tienen líneas que medir.
- App y cliente, de los que cambió la spec: 95 % o más, y 100 % en `ventas.ts`, `cobro.ts`, `lector.ts`, `cobrar.tsx`, `venta.tsx`, `venta-lista.tsx`, `escanear.tsx` y `cliente/src/acceso.ts`. **La excepción es `Fondo.tsx`, 80 %**: 4 de sus 5 líneas; la que falta es la de «Otro», arriba.
- Con el código instrumentado fallan 22 pruebas de ingreso, registro y cambio de PIN, que envían muchos PIN a la vez y reciben 503 por la lentitud. Sin instrumentar pasan todas, tres de tres.

## Diferencias con el diseño

Comparadas a 390×844 las diecisiete imágenes de 02b, 03d, 05b, 06b, 08b, 09d y 10d. Los textos son iguales y ninguna diferencia impide usar la app.

- Casi todo queda entre 1 y 11 puntos más arriba o más abajo. La tarjeta de la pregunta en «Inicio» está unos 32 puntos más arriba y la canasta de «Inicio» sin venta, unos 14.
- «Bolsa chica» sale con la canasta y no con su bolsa. «Quitar uno» va sin el relleno claro de la imagen.
- En 10d, «Escríbelo y verás cuánto ganas.» se parte una palabra antes, como en la 005.
- **A 360×640** se miraron las 80 capturas una por una. Además de los problemas 1 y 2: con las notas de «Sin internet» y de ventas no aceptadas a la vez, el vuelto de la última venta queda bajo el botón; un nombre largo se parte sin guion en la cuadrícula («Detergent / e»); en «Venta lista» con aviso, las últimas filas piden desplazarse; en «Corregir», el aviso empuja el botón fuera de la vista, como en la 005. El total, el vuelto, lo que falta y los botones se ven siempre.
- **Textos.** De los 81 textos fijos de `plan.md` y `valores.md`, letra por letra, los guiones y las capturas mostraron todos menos seis, que solo se comprobaron en las pruebas: el del archivo dañado, el de no poder guardar, el tope de 200 productos, «que queda 1», «Ya faltan registrar 2» y «Buenos días».

## Solo en un celular real

La vibración y si basta con ruido; si 1 segundo entre dos lecturas es mucho o poco; la velocidad de la cámara y los 20 segundos de RNF-02; el teclado sobre «Otro» y sobre la cantidad; el modo avión; apagar el celular justo al confirmar; el botón atrás de Android; la letra grande, el lector de pantalla y el almacén seguro. Están en la tabla «Para `POR-PROBAR.md`» de `tasks.md`, salvo el botón atrás y el almacén seguro.
