# 005 · Valores exactos

Lo que aquí no aparece sigue como en `valores.md` de la 002, la 003 y la 004. Una cantidad son unidades o, si el producto va por kilo, gramos; siempre enteros.

**La 006 cambió dos reglas de aquí**, cómo se dice lo que está sin contar y qué hace una llegada bajo cero: vale «Cambia de la 005» en [su `valores.md`](../../006-vender-y-cobrar/contrato/valores.md).

## Errores nuevos

| HTTP | `codigo` | `mensaje` |
| --- | --- | --- |
| 403 | `solo_dueno` | Eso solo lo puede ver el dueño. |
| 422 | `cantidad_invalida` | Esa cantidad no sirve o es muy grande. Revísala. |
| 422 | `costo_invalido` | Lo que pagaste va de S/ 0.01 a S/ 99999.99. Si no lo sabes, déjalo vacío. |
| 422 | `proveedor_invalido` | Escribe el proveedor con letras o números, 60 como máximo, o déjalo vacío. |
| 409 | `stock_cambiado` | El stock cambió mientras contabas. Revisa tu cuenta y guarda otra vez. |
| 409 | `forma_cambiada` | Este producto ahora se vende de otra forma. Escribe la cantidad otra vez. |
| 409 | `ya_guardado` | Esto ya se había guardado antes de que lo cambiaras. Si está mal, toca «Corregir». |

Los 409 llevan el producto de ahora (`ChoqueProducto`), sin costo. Orden de siempre: 400, 401, 403, 422 y luego 404 o 409; un vendedor con un cuerpo mal hecho recibe 400. Un campo que no está en el contrato da 400, igual que un cuerpo que no es un objeto.

## Topes

| Qué | Por unidad | Por kilo |
| --- | --- | --- |
| Lo que llega de una vez (RF-095) | 1 a 9 999 | 1 a 999 999 g |
| Lo que hay, al contar o al crear | 0 a 99 999 | 0 a 9 999 999 g |

Lo pagado y lo que cuesta uno: de 1 a 9 999 999 céntimos. El stock no tiene tope: es una suma.

## Sin contar

`contado` dice si alguien ya dijo cuánto hay. Lo mueve solo la base, con cada fila del libro; ningún pedido lo lleva.

| Pasa | `contado` |
| --- | --- |
| Producto nuevo sin `stock`, o que viene de la 004 | no |
| Crear con `stock`, también 0; una llegada; una corrección, también sin diferencia | sí |
| Venta o anulación (006 y 009) | queda como estaba |
| Pasar de unidad a kilo, o al revés | no |

## Costo

Se guardan lo pagado y lo que llegó, sin dividir. Vale la última fila de `costos` contada como hoy se vende el producto. «Te costó» se guarda como ese monto por 1 unidad, o por 1 000 g.

**Costo de una cantidad** (regla 6) = cantidad × pagado ÷ lo que llegó, redondeado al céntimo y la mitad sube. Casos: regla `costo` de `vectores/calculo.json`. Se muestra el de 1 unidad o 1 000 g, y **ganancia = precio − ese costo ya redondeado**: así lo que se ve siempre cuadra.

| Pagado · llegó | Precio | Te cuesta | Ganas |
| --- | --- | --- | --- |
| S/ 10.00 · 50 | S/ 0.30 | S/ 0.20 | S/ 0.10 |
| S/ 10.00 · 3 | S/ 3.50 | S/ 3.33 (las tres juntas, S/ 10.00) | S/ 0.17 |
| S/ 10.00 · 12 | S/ 1.00 | S/ 0.83 | S/ 0.17 |
| S/ 45.00 · 20 000 g | S/ 3.50 el kilo | S/ 2.25 | S/ 1.25 |
| S/ 17.50 · 50 | S/ 0.30 | S/ 0.35 | pierdes S/ 0.05 |
| S/ 15.00 · 50 | S/ 0.30 | S/ 0.30 | S/ 0.00 |
| S/ 0.30 · 100 | S/ 0.10 | menos de S/ 0.01 | S/ 0.10 |

Costo negativo, cantidad negativa o «llegó 0»: sin resultado en Rust, error en TypeScript.

## Al guardar un producto

Lo de la 004, más esto. Los 422 siguen en orden: código, nombre, precio, cantidad, costo.

- `stock` solo va al crear; con `edicion` da 400. Vacío, queda sin contar y no agrega nada. Con un número, también 0, agrega una corrección `al_crear` cuyo `id` es el del producto.
- `costo` agrega una fila si es distinto del que se muestra. Sin él, no se toca. Al volver a una forma ya usada, se compara con el último costo de esa forma: si es igual, no agrega otra.
- «Los mismos datos» (regla 2 de la 004) incluye: que `costo` falte o sea el que se muestra, y, sin `edicion`, que `stock` sea el que se puso al crear: vacío y 0 son distintos. Si no, 409 `producto_cambiado`.
- Cambiar solo el costo **no** sube `edicion` ni `version`: un vendedor no ve ningún cambio. Solo se salta un número de versión de la bodega, que no dice qué se guardó.
- `costo_visto` es el par que la app mostraba al escribir `costo`, nulo si no se veía ninguno. Al editar sin cambiar de forma, si `costo` no es el que se muestra ahora y `costo_visto` no es el costo de ahora, da 409 `producto_cambiado`: alguien anotó una compra en medio. Va en el lugar de la regla 3 de la 004. Al crear, o sin `costo`, se ignora.
- Repetir la creación cuando el costo ya cambió da 409 `producto_cambiado`, no 200.
- **Pasar de unidad a kilo, o al revés**: si estaba contado o el stock no es 0, primero se agrega una corrección `cambio_de_forma` que lo deja en 0 y sin contar. Los costos no se borran: vale el último que se escribió por la forma nueva, si hay. Un `costo` en ese mismo pedido es ya por la forma nueva.

## Al recibir

`PUT /v1/llegadas/{llegada_id}` y `PUT /v1/dueno/llegadas/{llegada_id}`. Los 422 en orden: cantidad, precio, lo pagado, proveedor. Con el candado de la bodega, lo primero que se cumpla:

1. Ese `id` ya está en el libro. Con los mismos datos: 200 y el producto de ahora. Si algo cambió: 409 `ya_guardado`. Los datos son: que sea llegada, producto, forma, cantidad, si la anotó el dueño, lo pagado, el proveedor y, si trae precio, que sea el de ahora.
2. No tiene ese producto: 404.
3. `se_vende_por` no es el de ahora: 409 `forma_cambiada`.
4. 201: suma la cantidad. El dueño que usa `/v1/llegadas/` cuenta como cualquiera: sin fila en `compras`. Un precio distinto cambia el producto y sube `edicion`; vale el último que llega. Si la anota el dueño, agrega su fila en `compras`; con lo pagado, también en `costos`.

El proveedor se limpia como el nombre de un producto; vacío, `""`, es inválido: la app lo omite. En un `ya_guardado`, el producto que va es el que se pidió; si la bodega no lo tiene, 404. Sin lo pagado, el costo queda como estaba.

## Al corregir

`PUT /v1/correcciones/{correccion_id}`. Primero 422 si `hay` pasa el tope; después:

1. Ese `id` ya está en el libro: 200 si son los mismos producto, forma, motivo y diferencia (`hay` − `habia`); si no, 409 `ya_guardado`.
2. 404 y 409 `forma_cambiada`, como arriba.
3. El stock ya no es `habia`, o el pedido viene sin `motivo` y el producto ya está contado: 409 `stock_cambiado`. La app muestra el de ahora y el segundo toque lo envía como `habia`.
4. 201: el stock queda en `hay`. Si no hay diferencia, también se anota. Sin `motivo`, el libro guarda `primer_conteo`.

Cualquier `habia` sirve, también el entero más chico: nunca da 503. Un motivo en uno sin contar se acepta y se guarda.

`motivo` falta solo la primera vez que se cuenta. Los demás:

| `motivo` | En la pantalla |
| --- | --- |
| `conteo` | Conté y no coincidía |
| `se_malogro` | Se malogró o se venció |
| `se_perdio` | Se perdió o se lo llevaron |
| `uso_propio` | Lo usamos en casa |
| `mal_anotado` | Me equivoqué al anotar |

## Cantidad escrita (solo en la app)

Se quitan los espacios de los extremos. Por unidad: solo cifras. Por kilo: cifras y, si acaso, un punto o una coma con 0 a 3 cifras detrás. Se arma con enteros, nunca con `parseFloat`.

| Por | Se escribe | Queda |
| --- | --- | --- |
| unidad | `50` · ` 0050 ` | 50 |
| kilo | `2.5` · `2,500` · `2.500` | 2 500 g |
| kilo | `0.150` · `0,05` · `0.001` | 150 · 50 · 1 g |
| kilo | `1` · `1.` · `999.999` | 1 000 · 1 000 · 999 999 g |

«2,500» no puede ser dos mil quinientos kilos: pasa el tope. Debajo de la casilla se lee lo entendido: «2 kilos y 500 gramos».

| Entrada | Aviso |
| --- | --- |
| Por unidad: `2.5` · `1,000` · `1.000` · `-3` · `3e2` · `12 34` · `５０` | Escribe un número entero, sin puntos ni comas. Así: 12 |
| Por kilo: `.5` · `medio` · `1/2` · `2.5005` · `1.234,5` · `2.5 kg` | Escribe los kilos con números. Medio kilo es 0.5 |
| Llega: vacío, `0`, `0.000` | Escribe cuánto llegó. |
| Llega: `10000` · `1000` kilos · 400 cifras | Lo más que puedes anotar de una vez es 9999. · … es 999.999 kilos. |
| Hay: vacío | Escribe cuánto hay. Si no queda nada, escribe 0. |
| Hay: `100000` · `10000` kilos | Lo más que puedes anotar es 99999. · … es 9999.999 kilos. |

Lo pagado y «Te costó» se leen como el precio de la 004, y vacíos valen. En 0: «Escribe cuánto pagaste, o déjalo vacío.» Alto: «Lo más que puedes anotar es S/ 99999.99.» Mal escrito: «Escribe el monto así: 10.50»

## Cómo se dice

| Cantidad | En casillas y botones | En palabras |
| --- | --- | --- |
| 46 unidades | 46 | — |
| 2 500 · 150 · 20 050 g | 2.5 kg · 0.15 kg · 20.05 kg | 2 kilos y 500 gramos · 150 gramos · 20 kilos y 50 gramos |
| 0 g | 0 kg | — |
| 1 000 · 1 001 · 1 g | 1 kg · 1.001 kg · 0.001 kg | 1 kilo · 1 kilo y 1 gramo · 1 gramo |

| Stock | En la lista | Al escanear |
| --- | --- | --- |
| 46 · 1 · 2 500 g · 1 000 g | Quedan 46 · Queda 1 · Quedan 2.5 kg · Queda 1 kg | S/ 0.30 · quedan 46 · (por kilo) S/ 3.50 el kilo · quedan 2.5 kg |
| 0, contado | Agotado, en rojo | … · agotado |
| 0 sin contar, o más de 0 si se anula una venta vieja | Sin contar, en gris | … · sin contar |
| −2 · −1 · −500 g · −1 000 g | Faltan registrar 2 · Falta registrar 1 · Faltan registrar 0.5 kg · Falta registrar 1 kg, en rojo, contado o no | … · faltan registrar 2 |

## Catálogo guardado

- `stock` y `contado` viajan en `Producto` como un cambio más; las respuestas del dueño guardan solo su `producto`.
- **Formato anterior**: si a algún producto guardado le falta `stock` o `contado`, el archivo vale como dañado: se borra y se baja todo.
- Lo pagado, el costo y el proveedor viven en memoria: nunca en `catalogo.db` ni en `expo-secure-store`. Se olvidan al salir y con `sesion_cerrada`.

## Acciones que se anotan

En la misma transacción, con `objeto` = el producto. Repetidos y rechazados, ninguna.

| `accion` | `antes` | `despues` |
| --- | --- | --- |
| `mercaderia_recibida` | stock | stock |
| `stock_corregido` (también al cambiar de forma, si estaba contado) | stock | stock |
| `costo_cambiado` (solo a mano, no al recibir ni al crear) | — | — |
| `precio_cambiado` | céntimos | céntimos |

Donde dice «stock», va vacío si está sin contar: un primer conteo de 40 deja vacío y 40. El monto del costo no va en la bitácora: está en `costos`. Crear con stock deja solo `producto_creado`.
