# 008 · Valores exactos

Lo que aquí no aparece sigue como en `valores.md` de la 006 y las anteriores. No hay códigos de error nuevos: lo que no puede ser una venta da 422 `venta_invalida`.

## Las cuatro líneas

| `modo` | Viaja | Se guarda | Mueve |
| --- | --- | --- | --- |
| `unidad` | producto, `cantidad`, `precio` | igual que en la 006 | −cantidad |
| `peso` | producto, `gramos`, `precio` del kilo | los gramos; importe = gramos × precio ÷ 1000 | −gramos |
| `monto` | producto, `monto`, `precio` del kilo | importe = el monto; gramos = monto ÷ precio, 1 como mínimo | −gramos |
| `otro` | `monto` | importe = el monto, con el nombre «Otro monto»; lo demás, vacío | nada |

- **Viaja lo que pasó, no lo calculado.** El celular muestra los gramos de un monto y el servidor los calcula otra vez, con la misma regla y los mismos vectores. Los guardados son los del servidor. Un campo de más da 400: tampoco se aceptan los gramos de un `monto`.
- **El importe de un `monto` nunca se recalcula.** S/ 5.00 de queso a S/ 22.00: 227 g, que por su precio darían S/ 4.99. Se cobra S/ 5.00.
- 571 g y «2 soles» de papa a S/ 3.50 dan los mismos números. Son ventas distintas: repetir una con el `modo` de la otra da 409.
- Dos pesadas son dos líneas, cada una con su redondeo y su movimiento.

## Topes

| Qué | Va de · a |
| --- | --- |
| `gramos` | 1 · 999 999 |
| `monto`, con producto o sin él | 1 · 9 999 999 céntimos |
| Gramos que salen de un `monto` | hasta 999 999 |
| Importe de cualquier línea | desde 1 céntimo |

Los de la venta no cambian: 200 líneas, S/ 999 999.99 y desde S/ 0.01 cobrado. 200 líneas ocupan 20 930 bytes como máximo: caben en los 32 KB.

## Tablas de cálculo

Papa a S/ 3.50 el kilo:

| Peso | Importe | Peso | Importe |
| --- | --- | --- | --- |
| 100 g | S/ 0.35 | 1 kilo y cuarto | S/ 4.38 |
| ¼ (250 g) | S/ 0.88 | 2 kilos y medio | S/ 8.75 |
| ½ (500 g) | S/ 1.75 | 677 g | S/ 2.37 |
| ¾ (750 g) | S/ 2.63 | 2 g | S/ 0.01 |
| 1 kilo | S/ 3.50 | 1 g | S/ 0.00: no se vende |

| Monto | Gramos | Monto | Gramos |
| --- | --- | --- | --- |
| S/ 0.50 | 143 | S/ 3.00 | 857 |
| S/ 1.00 | 286 | S/ 5.00 | 1 429 |
| S/ 1.50 | 429 | S/ 10.00 | 2 857 |
| S/ 2.00 | 571 | S/ 0.10 de azafrán a S/ 9 000 | 1 |

## Vectores

Los 224 casos nuevos ya están en `vectores/calculo.json`, al final y sin mover ninguno; en total son 1 255. Un `esperado` nulo quiere decir **sin resultado**: `None` en Rust, `RangeError` en TypeScript.

- **12 de borde**, en el orden del archivo. `por_peso`: 0 gramos y precio 0 dan 0; gramos o precio negativos, sin resultado. `por_monto`: monto 0, precio 0, los dos en 0 o uno negativo, sin resultado; azafrán; y la mitad justa. Hoy TypeScript solo falla en el de monto 0, que da 1 g.
- **212 de la regla `venta_mixta`**: 12 fijos y 200 al azar. Entrada: `medio` y `lineas`, cada una como viaja y sin producto. Esperado: `importes` y `gramos` de cada línea (nulo si no pesa), `monto_exacto`, `redondeo` y `total`.
- El generador sigue con el mismo `Azar`, después de los de `venta`. Medio por turno; `entre(1, 6)` líneas, y en cada una `entre(0, 3)`:

| Sale | Línea |
| --- | --- |
| 0 | `unidad`: `entre(1, 30)` a `entre(10, 5_000)` |
| 1 | `peso`: `entre(20, 5_000)` gramos a `entre(50, 5_000)` |
| 2 | `monto`: `entre(10, 5_000)` a `entre(50, 5_000)` |
| 3 | `otro`: `entre(10, 5_000)` |

## Al llegar

El orden de la 006 no cambia: 400, 401, 422, y luego 409, 404 o 201. `productos` trae los de la venta, una vez cada uno; con solo «Otro monto», `[]`.

**Forma.** `unidad` va con un producto por unidad; `peso` y `monto`, con uno por kilo. Si al llegar la venta el producto se vende de la otra forma, en cualquiera de los dos sentidos, esa línea entra sin `precio_catalogo` ni movimiento y la venta lleva `forma_cambiada`. Las demás líneas mueven lo suyo. Si volvió a su forma antes de llegar, no hay marca. `otro` nunca marca.

**Precio.** `precio_distinto` compara el del kilo con el del kilo, también en `monto`.

## Costo y ganancia

El costo de una línea es la regla 6 con la última fila de `costos` **de la forma en que se vendió**, por sus unidades o sus gramos. `otro` no tiene costo, nunca. La ganancia de una venta es la de la 006.

| Venta | Cuenta | Ganancia |
| --- | --- | --- |
| 677 g de papa, costo 2.50 el kilo. Efectivo: cobra 2.30 | (237 − 169) − 7 | S/ 0.61 |
| Lo mismo con Yape: cobra 2.37 | 237 − 169 | S/ 0.68 |
| S/ 5.00 de queso, 227 g; costó 45.00 por 3 kilos | 500 − 341 | S/ 1.59 |
| 677 g de papa y «Otro monto» de 1.50. Efectivo: cobra 3.80 | (237 − 169) − 7 | S/ 0.61 |
| Solo «Otro monto» de 3.05. Efectivo: cobra 3.00 | sin costo | no suma ni resta |

Lo vendido sin costo es la suma de importes con `costo` vacío. En «Resumen» (015) el dueño leerá: «S/ 12.00 de lo que vendiste no tiene costo anotado. No está en tu ganancia.»

## Siempre cuadra

Lo de la 006, con dos cambios:

- El movimiento de una línea es por kilo si su modo es `peso` o `monto`, y su cambio es −`cantidad`, en gramos.
- Una venta lleva `forma_cambiada` si y solo si tiene una línea **con producto** y sin movimiento.

La base impide además: `otro` con producto, cantidad, precio, costo o movimiento; las demás sin alguno de los tres primeros; y un importe o unos gramos que no salen de su regla.

## En el celular: `ventas.db`

Las tablas no cambian. Cada línea se guarda así, y `clave` la distingue de las demás:

| `modo` | Campos |
| --- | --- |
| `unidad` | `clave` = `producto_id`, `producto_id`, `nombre`, `precio`, `cantidad` |
| `peso` | `clave`, `producto_id`, `nombre`, `precio`, `gramos` |
| `monto` | `clave`, `producto_id`, `nombre`, `precio`, `monto` |
| `otro` | `clave`, `monto` |

- **Lo que dejó la 006 no tiene `modo` ni `clave`: es por unidad.** Se entiende al leer. No se reescribe nada hasta que esa venta cambie, y lo que está en cola se envía con el mismo cuerpo de antes, salvo `reloj`.
- Un `modo` que no se conoce es una fila que no se entiende: se queda y se avisa, como en la 006.
- Los gramos van en `gramos` y no en `cantidad`: si vuelve la app de la 006, no entiende la fila y la guarda. No la vende como 571 unidades.

**Stock que se ve**: resta también los gramos de `peso` y `monto` por enviar, si el producto se vende por kilo. `otro` y las líneas de la otra forma no restan. Hay 3 kilos y «2 soles» por enviar: «Quedan 2.429 kg».

**Contar**: «3 productos» son las líneas. Dos pesadas de papa cuentan 2, y «Otro monto», 1.

## Por peso: atajos

Dos filas: «100 g», «¼ kilo», «½ kilo», «¾ kilo» y «1 kilo», «2 kilos», «3 kilos», «5 kilos». Se elige uno de cada una y se suman. Escriben en la casilla y se iluminan los que forman lo que dice. Tocar uno iluminado lo quita. Si lo que hay no sale de los atajos, tocar uno empieza de nuevo.

| Había | Se toca | Queda |
| --- | --- | --- |
| nada | ½ kilo | 500 g |
| 250 g | 1 kilo | 1 250 g |
| 1 250 g | ½ kilo | 1 500 g |
| 1 500 g | 1 kilo | 500 g |
| 500 g | ½ kilo | nada |
| 677 g · 4 kilos | 1 kilo · ¼ kilo | 1 000 g · 250 g |

## Por peso: lo escrito

La balanza dice kilos («0.677») y la gente, gramos («doscientos»). Con punto o coma son kilos, como en la 005. Sin ellos:

| Se escribe | Se entiende |
| --- | --- |
| `0.677` · `0,677` | 677 g |
| `1.25` · `1,250` | 1 kilo y 250 gramos |
| `2` · `9` | 2 kilos · 9 kilos |
| `10` · `677` · `999` | se pregunta |
| `1000` · `1250` · `999999` | gramos: 1 kilo · 1 kilo y 250 gramos · 999.999 kilos |
| `10.` | 10 kilos |

**Pregunta**: «¿677 gramos o 677 kilos?» y dos botones: «677 gramos · S/ 2.37» y «677 kilos · S/ 2369.50». Nada se agrega sin elegir.

## Avisos

Salen sobre el botón al tocarlo y no cambian la venta.

| Pasa | Texto |
| --- | --- |
| Monto vacío o 0 · en «Otro monto» | Escribe cuántos soles quiere. · Escribe cuánto vas a cobrar. |
| Monto mal escrito | Escribe el monto así: 2.50 |
| Monto alto | Lo más que puedes anotar es S/ 99999.99. |
| Pasaría de 999.999 kilos | Con ese monto serían demasiados kilos. Revísalo. |
| Peso vacío o 0 | Escribe cuánto pesa. |
| Peso mal escrito | Escribe los kilos con números. Medio kilo es 0.5 |
| Peso alto | Lo más que puedes vender de una vez es 999.999 kilos. |
| Falta elegir | Toca si son gramos o kilos. |
| Saldría S/ 0.00 | Con ese peso saldría S/ 0.00. Pesa un poco más, o véndelo por monto. |
| Línea 201 | Esta venta ya está llena. Cóbrala y empieza otra. |
| El total pasa del tope | el de la 006 |
| Pasó a unidad con la hoja abierta | Ahora se vende por unidad. Cierra y agrégalo otra vez. |

«Esta venta ya está llena…» reemplaza en todos lados a «Una venta puede tener hasta 200 productos distintos…»: ahora un producto puede ser varias líneas.

En la venta actual:

| Pasa | Bajo la línea |
| --- | --- |
| Cambió el precio del kilo | Ahora cuesta S/ 4.00 el kilo. Toca aquí para cambiarlo. |
| Pasó de unidad a kilo (cambia la 006) | Ahora se vende por kilo. Quítalo y agrégalo otra vez para cobrar. |
| Pasó de kilo a unidad | Ahora se vende por unidad. Quítalo y agrégalo otra vez para cobrar. |

Tocar el precio lo cambia en todas las líneas de ese producto. Con S/ 4.00, 677 g pasan a S/ 2.71; «2 soles» sigue en S/ 2.00 y pasa a 0.5 kg. Si alguna quedara fuera de tope o en S/ 0.00, no cambia ninguna y sale su aviso.

**Sin stock**: se comparan los gramos de todas las líneas por kilo de ese producto. El aviso va una vez, bajo la última.

| Stock contado y lo que se lleva | Aviso |
| --- | --- |
| 2 500 g y dos de 1 250 g | ninguno |
| 2 500 g y 3 000 g | La app dice que quedan 2.5 kg. Puedes venderlo igual. |
| 1 000 g y 1 250 g | La app dice que queda 1 kg. Puedes venderlo igual. |
| 0 | La app dice que no queda nada. Puedes venderlo igual. |
| −500 g · −1 000 g | Ya faltan registrar 0.5 kg. Puedes venderlo igual. · Ya falta registrar 1 kg. … |
| Sin contar, cualquiera | ninguno |

## Escanear uno por kilo

- Una vibración de 60 ms y se abre la hoja. Al agregar no vibra: la persona está mirando.
- Con la hoja abierta la cámara sigue encendida, pero nada de lo que lee entra: cuenta solo como «visto». Al cerrar, una etiqueta que sigue ahí no la abre otra vez hasta que se retire 1 segundo.
- «Escribir el número» con un producto por kilo abre la misma hoja.

## Permisos y bitácora

Sin cambios. Ninguna columna ni función nueva.
