# 006 · Valores exactos

Lo que aquí no aparece sigue como en `valores.md` de las specs anteriores.

**Cambió después.** Los modos `peso`, `monto` y `otro`, `forma_cambiada` en los dos sentidos, el costo según la forma, el aviso de la línea 201 y cómo se guarda una línea en el celular: `valores.md` de la 008. Contar lo que falta enviar, «Probar otra vez», «Ya la anoté» y los 3 días: `plan.md` de la 007, «Valores exactos».

## Errores nuevos

| HTTP | `codigo` | `mensaje` |
| --- | --- | --- |
| 422 | `venta_invalida` | Esta venta está vacía, es muy grande o quedaría en S/ 0.00. |
| 409 | `venta_ya_guardada` | Esta venta ya se había guardado con otros datos. Vale la primera. |

Los dos llevan `ErrorApi`, sin producto. Orden: 400, 401, 422 y luego 409 o 404. Un campo de más en la venta, en una línea o en el pago da 400; también un medio o un modo desconocidos, efectivo sin `paga_con`, otro medio con él, y `hora` o `reloj` fuera del contrato. Una línea o un pago en forma de lista vale igual que el objeto: no hace daño.

## Topes

| Qué | Va de · a |
| --- | --- |
| Líneas | 1 · 200 |
| Cantidad por línea | 1 · 9 999 |
| Precio | 1 · 9 999 999 céntimos |
| Monto exacto | hasta 99 999 999 céntimos |
| Total cobrado | desde 1 céntimo |
| `paga_con` | 1 · 99 999 999 céntimos |

El cuerpo de esta ruta puede llegar a **32 KB**: 200 líneas ocupan 20 920 bytes y las demás rutas siguen en 16 KB. El total declarado puede ser cualquier entero: solo se guarda. Dos líneas del mismo producto valen, y cada una mueve lo suyo.

## Lo que se cobra

Importe de una línea = cantidad × precio. Monto exacto = suma de importes. En efectivo, redondeo = lo que sobra de la decena de céntimos; con otro medio, 0. Total = monto exacto − redondeo.

**Regla `venta` de los vectores**: 209 casos nuevos, ya en `vectores/calculo.json` y comprobados con Python. Entrada: `medio` y `lineas`, cada una `[cantidad, precio]`. Esperado: `monto_exacto`, `redondeo` y `total`. En el generador van al final, después de los de `costo`: primero los 9 fijos en el orden del archivo; luego 200 al azar con el mismo `Azar`, `efectivo`, `yape_plin` y `tarjeta` por turno, y para cada uno `entre(1, 6)` líneas, y por línea `entre(1, 30)` y `entre(10, 5_000)`.

## Al llegar

`PUT /v1/ventas/{venta_id}`. Con el candado de la bodega, lo primero que se cumpla:

1. Ese `id` ya es una venta. Mismas líneas en el mismo orden, mismo pago, mismo total declarado y misma `hora`: 200. Si no: 409 `venta_ya_guardada`. No se comparan `reloj` ni quién la envía.
2. La bodega no tiene alguno de los productos: 404 `producto_no_existe`.
3. 201. Se guardan la venta, sus líneas y un movimiento `venta` por línea, en una sola transacción.

La respuesta es la misma en 200 y 201: `id`, el total que vale y los productos de la venta como están ahora, una vez cada uno y en el orden de las líneas. No dice las marcas: son para el dueño (014).

Todo lo que guarda una misma bodega (ventas, llegadas, correcciones y productos) pasa de uno en uno **antes** de pedir una conexión a la base, y nadie espera su turno más de 5 segundos: luego, 503. Si la base falla, los que esperan reciben 503 enseguida. Leer no hace fila.

## Marcas

Una venta que ya ocurrió no se rechaza por un descuadre.

| `marcas` | Cuándo | Qué se guarda |
| --- | --- | --- |
| `total_distinto` | El declarado no es el recalculado | Los dos; vale el del servidor. Al registro van las dos cifras, sin más datos |
| `precio_distinto` | Alguna línea no tiene el precio del catálogo al llegar | El cobrado y, en `precio_catalogo`, el otro |
| `forma_cambiada` | Algún producto ya se vende por kilo | La línea entera, sin `precio_catalogo` ni movimiento |
| `hora_corregida` | La calculada y la del celular difieren en más de 5 minutos | Las dos |

Vender sin stock no se marca. Un `paga_con` menor que el total tampoco se rechaza: se guarda como llegó.

## Hora

Se calcula ahora en el servidor − (`reloj` − `hora` del pedido). Si se aleja 5 minutos o menos de la hora del celular, vale la del celular, tal cual; si se aleja más, vale la calculada y se marca. Así la persona ve la misma hora en todos lados, y lo que tarda el pedido en llegar no pasa una venta de las 23:59 al día siguiente. Nunca después de ahora ni antes de que se creara la bodega. Vale también con una diferencia tan grande que la base no podría escribirla como fecha. `dia` es el de `hora` en Lima y lo calcula la base.

| Celular | Venta y envío, según él | Queda |
| --- | --- | --- |
| Bien | 10:42 y 10:52 | 10:42, sin marca |
| 4 minutos atrasado | 10:38 y 10:48, cuando son las 10:52 | 10:38, sin marca |
| Adelantado 2 años | 10:42 y 10:52 de 2028 | hace 10 minutos, marcada |
| Corregido entre los dos | 2028 y 2026 | ahora, marcada |
| Sin internet dos días, y bien | lunes y miércoles | lunes, sin marca |

## Costo y ganancia

El costo de una línea es la regla 6 con la última fila de `costos` por unidad **al llegar la venta**. Vacío si no hay. No cambia nunca más.

**Ganancia de una venta** = suma de (importe − costo) de las líneas con costo, menos el redondeo. El redondeo se resta una vez y no se reparte entre líneas. Sin ninguna línea con costo, la venta no suma ni resta. La 015 la muestra; aquí se comprueba que lo guardado alcanza.

| Venta | Cuenta | Ganancia |
| --- | --- | --- |
| 1 leche a 4.50, costo 3.80 | 450 − 380 | S/ 0.70 |
| 3 leches a 4.50, costo 42.00 entre 10 | 1350 − 1260 | S/ 0.90 |
| Efectivo: algo a 4.55 con costo 3.80 y algo a 1.02 sin costo. Cobra 5.50 | (455 − 380) − 7 | S/ 0.68 |

## Siempre cuadra

Después de cada prueba con base, en todas las bodegas:

- Toda venta tiene líneas numeradas desde 1 sin saltos, y sus importes suman el monto exacto.
- Cada línea con movimiento tiene el suyo: tipo `venta`, mismo producto, por unidad y cambio igual a −cantidad. Todo movimiento `venta` es de una línea.
- Una venta tiene líneas sin movimiento si y solo si lleva `forma_cambiada`, y las demás marcas salen de sus propias columnas.
- El stock sigue siendo la suma de su libro (005).

Lo demás lo impide la base: total = exacto − redondeo, redondeo según el medio, importe = cantidad × precio, y `paga_con` solo en efectivo.

## En el celular: `ventas.db`

Un archivo aparte de `catalogo.db`, con `PRAGMA synchronous = FULL`. Sus escrituras van en fila, de a una.

| Tabla | Guarda | Se borra |
| --- | --- | --- |
| `actual` | Por bodega: identificador, líneas y hora del último cambio de la venta a medias | Al confirmar, al vaciar, con «Salir», o si entra otra bodega |
| `cola` | Ventas confirmadas: `id`, `bodega`, lo que se envía menos `reloj`, y `rechazo` | Cada una, al recibir 200 o 201 |
| `ultima` | Por bodega: total, vuelto y hora de la última | Con «Salir», o si entra otra bodega |

- **El identificador nace con la primera línea**, no al confirmar. Confirmar pasa la venta de `actual` a `cola` y escribe `ultima` en una transacción: dos toques, o morir en medio, no hacen dos ventas.
- Si no se puede guardar al confirmar, la venta sigue a medias: «Tu celular no pudo guardar la venta. Toca «Confirmar venta» otra vez.» Si falla al agregar, sigue en memoria.
- **Dañado**: el archivo no se borra, porque puede tener ventas. Se prueba con `ventas-2.db`, `ventas-3.db` y así hasta uno que abra o no exista, y «Inicio» dice: «Tu celular no pudo leer algunas ventas que faltaba enviar.»
  - Si ninguno abre, como con el disco fallando, no se crea nada: se vende en memoria y confirmar dice que no pudo.
  - El celular recuerda en `expo-secure-store` hasta qué número llegó. Al abrir se revisan todos hasta ese: se usa el primero que abra, y lo de los demás que abran pasa a él: la `cola`, con su mismo identificador, y la venta a medias y la última, que son más nuevas y reemplazan a las suyas. Primero se escribe en uno y después se borra del otro: morir en medio no pierde ni repite una venta. Sin esto, una falla de una sola vez dejaría ventas que nunca se envían.
- **Una fila que no se entiende** no se borra ni frena a las demás. Si es de la `cola`, «Inicio» lo dice como un archivo dañado.

## Envío

Una venta por pedido y un solo recorrido a la vez: primero las que nunca fallaron, de la más antigua a la más nueva, y luego las que sí. Los fallos se recuerdan en memoria: al abrir la app se empieza de nuevo. Empieza al confirmar, al abrir la app con sesión y con cada bajada de catálogo que sale bien, o sea cada 30 segundos con la app a la vista. Lo bajado se muestra cuando el recorrido termina: puede contar ya una venta que el celular cree por enviar, y se restaría dos veces. Queda un caso, aceptado: si la venta entró, su respuesta se perdió, la bajada llega y el reenvío falla otra vez, el stock que se ve la resta dos veces hasta que el reenvío conteste. Mientras tanto «Corregir» puede pedir un segundo toque; lo contado se guarda bien.

| Respuesta | Qué pasa |
| --- | --- |
| 200 · 201 | Sale de la cola y sus productos entran al catálogo, en el mismo instante |
| `pedido_invalido` · `producto_no_existe` · `venta_invalida` · `venta_ya_guardada` | Queda con su `rechazo`, no se envía más y se sigue con la siguiente |
| 503, una respuesta que no cumple el contrato o la de otra venta | Queda por enviar, cuenta como fallo y se prueba la siguiente. **Dos seguidas así** terminan el recorrido |
| Sin respuesta en 10 segundos, o sin red | Queda por enviar y el recorrido termina. Cuenta como fallo solo para el orden: una venta grande que nunca alcanza a subir tampoco debe ir siempre primero |
| `sesion_cerrada` | Queda por enviar, el recorrido termina y se va al ingreso como siempre |

**Stock que se ve** = el del catálogo menos lo vendido en ventas por enviar de esa bodega, solo en productos por unidad. Vale en todas las pantallas. No cambia `contado`. Las rechazadas no restan.

**Las hojas con ventas por enviar.** Al tocar el botón, «Llegó» y «Corregir» primero envían lo pendiente, 3 segundos como máximo.
- «Llegó» sigue aunque no se pueda.
- «Corregir» sigue solo si no queda por enviar ninguna venta de ese producto; las rechazadas no cuentan. Si queda alguna, no envía nada, conserva lo escrito y dice: «Una venta de este producto todavía se está guardando. Espera un momento y toca el botón otra vez.»
- `habia` es el stock que se veía al abrir: con 46 en el servidor y 2 por enviar, 44. Se cuentan 40, entra la venta, viajan 44 y 40, y quedan 40.

## Venta a medias de hace rato

Si entre el último cambio y ahora hay **3 horas o más**, para adelante o para atrás, está olvidada. Cambio es agregar, cambiar la cantidad o usar otro precio; mirarla, no. La regla vive en un solo lugar, `ventas.ts`: se mira al abrir, al volver a la app, al mostrar una pantalla de venta y dentro de `agregar`, que entonces no agrega.

«Quedó una venta a medias de ayer, 6:40 p. m.: 2 productos, S/ 7.50.» Con «Seguir con esta venta», que cuenta como un cambio, y «Empezar otra», que la vacía.

| Último cambio, en Lima | Se dice |
| --- | --- |
| Hoy | de hoy, 9:00 a. m. |
| Ayer | de ayer, 6:40 p. m. |
| Otro día | del 20 de diciembre, 6:40 p. m. |

Es un producto: «1 producto». Escanear para llenar un formulario no pregunta: no toca la venta.

## Escanear

- Cada código recuerda cuándo se leyó por última vez, también si se leyó otro en medio. Cuenta de nuevo solo si pasó **1 segundo** o más sin leerlo.
- Entró: una vibración de 60 ms. No entró: dos de 60 ms con 80 en medio.
- Un código que no está guardado se busca como en la 004. Si aparece, entra 1, aunque ya se haya leído otro; si la persona salió de la pantalla, no.
- «Escribir el número» suma 1 con cada «Buscar».

## Avisos de la venta actual

| Pasa | Texto |
| --- | --- |
| Más de 9 999 de uno | Lo más que puedes vender de un producto es 9999. |
| Producto 201 | Una venta puede tener hasta 200 productos distintos. Cóbrala y empieza otra. |
| Monto sobre el tope | Una venta llega hasta S/ 999999.99. Cóbrala y empieza otra. |
| Cantidad mal escrita | Escribe un número entero, sin puntos ni comas. Así: 12 |
| Cantidad vacía o 0 | vuelve la que había |
| Subió o bajó el precio | Ahora cuesta S/ 5.00. Toca aquí para cambiarlo. |
| Pasó a kilo | Ahora se vende por kilo. Quítalo para poder cobrar. |
| Lo mismo, junto a «Cobrar» | Para cobrar, quita Papa amarilla: ahora se vende por kilo. |

**Sin stock** (RF-025). Con el stock que se ve y la cantidad de la línea:

| Stock | Aviso |
| --- | --- |
| Sin contar, cualquiera | ninguno |
| Contado, alcanza | ninguno |
| Contado, 2 y se llevan 3 · 1 y se llevan 2 | La app dice que quedan 2. Puedes venderlo igual. · … que queda 1. … |
| Contado, 0 | La app dice que no queda ninguno. Puedes venderlo igual. |
| Contado, −2 · −1 | Ya faltan registrar 2. Puedes venderlo igual. · Ya falta registrar 1. … |

## Cambia de la 005

**Cómo se dice el stock.** Primero se mira `contado`:

| Stock | En la lista | Al escanear | En Detalle |
| --- | --- | --- | --- |
| Sin contar: 0 · 3 · −14 · −500 g | Sin contar, en gris | … · sin contar | «— / sin contar», sin nota roja |
| Contado: −2 | Faltan registrar 2, en rojo | … · faltan registrar 2 | «2 / faltan registrar» y su nota |

Las hojas dicen «Vela misionera · sin contar». Si al contar uno sin contar responde `stock_cambiado` y sigue sin contar, porque alguien vendió, sale solo su mensaje, sin decir ningún número. Lo demás de esa tabla sigue igual.

**Al recibir.** En el paso 4, si el producto **no estaba contado y su stock es menor que 0**, antes de la llegada se agrega una corrección con motivo `al_recibir` que lo deja en 0, en la misma transacción. Su identificador lo pone la base. En la bitácora hay una sola fila, `mercaderia_recibida`, de vacío a 50. Una llegada repetida se reconoce antes: no agrega ninguna de las dos.

| Antes | Llegan | Libro | Queda |
| --- | --- | --- | --- |
| −14, sin contar | 50 | +14 `al_recibir`, +50 | 50, contado |
| 0, sin contar | 50 | +50 | 50, contado |
| −2, contado | 10 | +10 | 8, contado |

**Una venta de antes que llega después** resta como cualquiera: de 50 pasa a 48. No se sabe si quien recibió ya la había descontado, y rechazarla la perdería. Si está mal, se arregla con «Corregir». Pasa solo con otro celular, porque este envía lo suyo antes.

## Billetes

Los tres primeros mayores que el total entre 0.50, 1, 2, 5, 10, 20, 50, 100 y 200. Si hay menos de tres, se suman el siguiente múltiplo de 50 y el de 100, sin repetir, de menor a mayor y hasta tres. Ninguno pasa de S/ 999999.99. Se escriben «S/ 0.50» y «S/ 20».

| Total | Billetes | Total | Billetes |
| --- | --- | --- | --- |
| 0.30 | 0.50 · 1 · 2 | 60.00 | 100 · 200 |
| 3.50 | 5 · 10 · 20 | 100.00 · 120.00 | 150 · 200 |
| 10.00 · 17.00 | 20 · 50 · 100 | 180.00 | 200 |
| 20.00 · 45.00 | 50 · 100 · 200 | 200.00 · 230.00 | 250 · 300 |

«Otro» se lee como el precio de la 004. Vacío o 0: «Escribe con cuánto paga.» Mal escrito: «Escribe el monto así: 10.50». Alto: «Lo más que puedes anotar es S/ 99999.99.»

## Hora y saludo

En Lima, UTC − 5: «10:42 a. m.», «12:00 p. m.», «12:00 a. m.». De 5:00 a 11:59 «Buenos días»; de 12:00 a 18:59 «Buenas tardes»; lo demás, «Buenas noches».

## Permisos y bitácora

`mb_tienda` lee y agrega en las dos tablas; no cambia, no borra ni escribe `recibida_en` o `dia`. `mb_plataforma`, nada. Ninguna función nueva corre con permisos propios. Vender no anota nada en la bitácora.
