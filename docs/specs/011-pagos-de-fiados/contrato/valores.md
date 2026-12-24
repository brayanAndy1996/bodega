# 011 · Valores exactos

Lo que aquí no aparece sigue como en `valores.md` de la 009 y la 010, y como en `papel.md` de la 028.

## Errores nuevos

| HTTP | `codigo` | `mensaje` |
| --- | --- | --- |
| 422 | `pago_invalido` | Escribe cuánto te pagó. En efectivo, sin céntimos sueltos: S/ 8.50, no S/ 8.57. |
| 409 | `pago_mayor_que_la_deuda` | Ahora debe menos que eso. Mira cuánto debe y anota el pago otra vez. |
| 409 | `pago_ya_guardado` | El pago que tocaste antes sí se anotó. Revisa la cuenta antes de anotar otro. |
| 404 | `pago_no_existe` | Ese pago no está en tu bodega. |

Los dos 409 llevan `ChoqueCliente`, con el cliente del pedido como está ahora, aunque el pago sea de otro. Los demás, `ErrorApi`. Ninguno dice el nombre. **Se va `fiado_no_se_anula`.**

## Pagar

`PUT /v1/clientes/{cliente_id}/pagos/{pago_id}` con `monto` y `medio` (`efectivo`, `yape_plin` o `tarjeta`). El identificador nace en el celular. Orden: 400, 401, 422, y con el candado de la bodega, lo primero que se cumpla:

1. La bodega no tiene ese cliente: 404 `cliente_no_existe`.
2. Ese `id` ya es un pago suyo con el mismo monto y medio: 200, sin cambiar nada. Si lo anularon en medio, sigue anulado y `anulado` lo dice.
3. Ese `id` ya es otra cosa: 409 `pago_ya_guardado`.
4. Debe menos que `monto`, no debe o tiene a favor: 409 `pago_mayor_que_la_deuda`.
5. 201. Una fila `pago` y, si toca, una `redondeo`, en la misma transacción.

- **422**: `monto` de 0 o menos; en efectivo, uno que no termina en cero. **400**: con decimales, `medio` `fiado` o desconocido, o un campo de más.
- **Paga todo** quien entrega la deuda entera o, en efectivo, la deuda bajada a la decena. Solo entonces se redondea. Lo decide el servidor con la deuda de ese momento, no con la que veía el celular.
- La hora es la del servidor: anotar un pago necesita internet.

| Debe | Paga | Queda | Redondeo |
| --- | --- | --- | --- |
| 22.50 | 10.00 en efectivo | 12.50 | — |
| 8.57 | 8.50 en efectivo | 0.00 | 0.07 |
| 8.57 | 8.50 con Yape o tarjeta | 0.07 | — |
| 8.57 | 8.57 con Yape o tarjeta | 0.00 | — |
| 8.57 | 8.40 en efectivo | 0.17 | — |
| 8.57 | 8.57 en efectivo | 422 | |
| 8.57 | 8.60 en efectivo | 409 | |
| 0.07 | 0.10 en efectivo | 409: no hay cómo cobrarlo en efectivo | |
| 20.00 | 15.00 y 15.00, a la vez | 5.00: uno 201 y el otro 409 | — |

**Vectores**: 24 casos de una regla nueva, `pago`, al final de `vectores/calculo.json`: 1 284 en total. Ahí, lo que no se acepta es `null`, sea 422 o 409.

## Anular un pago

`PUT /v1/dueno/pagos/{pago_id}/anulacion` con `{}`. Solo el dueño. Orden: 400, 401, 403, y con el candado: 404 `pago_no_existe`; ya estaba anulado, 200, sea quien sea; 201. No tiene límite de tiempo ni se deshace. Un fiado, un redondeo o el pago de otra bodega dan el mismo 404.

## Anular una venta fiada

La misma ruta y el mismo orden de la 009, para el dueño y el vendedor. En la misma transacción vuelven los productos y baja la deuda. La respuesta suma `cliente`, como quedó, en 200 y en 201. En otro medio no va: responde igual que antes, letra por letra.

**No se devuelve dinero.** Si ya había pagado, queda a favor y se descuenta solo en su próximo fiado (S6). No sirve para una venta en efectivo.

## Qué redondeo se quita

Al anular un pago se quita el suyo. Al anular un pago o un fiado, también **el del pago que lo dejó en cero después**: ese pago ya no fue «todo lo que debía».

Ese pago es el de la primera `version`, desde la de lo anulado, en que la suma de lo que vale, por `version`, da 0 o menos. Si ahí no hay redondeo, no se quita ninguno. Los demás no se tocan: perdonar 0.03 hace un mes no se cobra hoy.

**Y lo perdonado nunca pasa de lo fiado.** Si después de eso los redondeos que valen suman más que los fiados que valen, se quitan desde el último, en la misma transacción, hasta que no pase. Pueden ser dos. Casi nunca ocurre, pero sin esto quedaría a favor más de lo que pagó (RF-097).

| Pasó | Se anula | Queda |
| --- | --- | --- |
| Fiado 8.57; pagó 8.50 en efectivo | el fiado | a favor 8.50, no 8.57 |
| Lo mismo | el pago | debe 8.57 |
| Fiados 5.00 y 3.57; pagó 8.50 en efectivo | el de 5.00 | a favor 4.93 |
| Lo mismo | los dos | a favor 8.50 |
| Fiado 8.57, pagó 8.50 en efectivo; fiado 10.00 | el de 8.57 | debe 1.50 |
| Fiado 8.57, pagado con Yape; fiado 5.03, pagó 5.00 en efectivo | el de 8.57 | a favor 8.57 |
| Fiado 8.57; pagó 5.00 con Yape y 3.50 en efectivo | el de 5.00 | debe 5.07 |
| Fiado 8.57, pagó 8.50; fiado 5.03, pagó 5.00, todo en efectivo | el pago de 8.50, el fiado de 5.03 y el de 8.57, en ese orden | debe 8.57; debe 3.54; a favor 5.00, no 5.03 |
| Lucía (CO-07): fiado 17.00, pagó 10.00 | el fiado | a favor 10.00; con otro de 12.00, debe 2.00 |

## La cuenta

`GET /v1/clientes/{cliente_id}/cuenta` lista **fiados y pagos**. Un redondeo o una anulación no salen sueltos ni cuentan en los 50 de la página, y su identificador en `despues_de` da 404.

| Campo | Fiado | Pago |
| --- | --- | --- |
| `cambio` | 1700 | −850: lo que entregó |
| `venta_id` | el suyo | `null` |
| `medio` | `null` | `efectivo`, `yape_plin` o `tarjeta` |
| `redondeo` | 0 | 7, o 0 si no hubo, si se quitó o si el pago está anulado |
| `anulado` | cuándo, o `null` | igual |

La deuda es la suma de `cambio` menos la de `redondeo`, sin los anulados. Un anulado sigue en su lugar, por la hora en que ocurrió.

## Siempre cuadra

Lo de la 009 y la 010, menos «Hasta la 011…», y además:

- Cada `anulacion` devuelve entera otra fila: mismo cliente, misma `hora`, cambio opuesto. Nunca otra `anulacion`.
- Una venta fiada está en `anulaciones` si y solo si su fila `fiado` está devuelta, con la misma `version` y persona.
- Cada `redondeo` es de un pago en efectivo del mismo cliente y `version`. Si el pago está anulado, su redondeo también.
- Lo que responde la cuenta, sumado, es `deuda`.
- Un saldo a favor nunca pasa de la suma de los pagos que valen.

La base rechaza por sí sola: un pago mayor que la deuda, sin medio, positivo o en efectivo con céntimos sueltos; un redondeo suelto, de 10 céntimos o que no deja la cuenta en cero; una anulación suelta, por otro monto, de otro cliente o de otra anulación; y devolver dos veces lo mismo.

## Permisos y bitácora

En `movimientos_cuenta`, `mb_tienda` agrega también `id`, `medio`, `de_pago`, `anula` y `dispositivo`. Sigue sin cambiar, borrar ni escribir `en`. `mb_plataforma`, nada. `mover_deuda` cambia por dentro y sigue sin que nadie pueda ejecutarla. `ultima_vez` sube con un pago; no con una anulación, que lleva la `hora` de lo que anula.

La bitácora no cambia: la fila dice quién, cuándo y desde qué celular.

## En el celular

- **«Todo» no cambia bajo el dedo.** Si ya se tocó y la deuda cambia, se suelta, y hay que elegir otra vez viendo el monto nuevo. Al cambiar de medio sigue elegido y se rehace: 8.57 con Yape, 8.50 en efectivo.
- **No se guarda nada nuevo.** Un pago por confirmar está en memoria, en `pendientes`, y se olvida al salir.
- Con 200 o 201, el `cliente` entra a la lista en el mismo instante: la deuda cambia en todas las pantallas y no salta con la siguiente bajada.
- Se paga contra la deuda del **servidor**, no contra la que se ve. Al abrir «Registrar pago» se envían primero los fiados de esa persona que falten: 3 segundos como máximo entre todos.

## Textos de «Registrar pago»

| Pasa | Texto |
| --- | --- |
| Nada elegido | botón apagado: Elige cuánto te paga |
| Al abrir, mientras se envían sus fiados | Enviando lo que se llevó… · el botón apagado y la casilla ya sirve |
| No debe, o tiene a favor | No te debe nada. · «Ver su cuenta»; sin casilla ni botón |
| Atajo | Todo: S/ 29.50 · en efectivo, debiendo 8.57, «Todo: S/ 8.50» |
| Elegido | botón: Anotar pago de S/ 10.00 |
| Antes de confirmar | Quedará debiendo S/ 19.50 · Quedará en cero · con redondeo, además «Redondeo − S/ 0.07» |
| Lo mismo, con un fiado suyo por enviar | Se suma lo que falta enviar: con 12.50 en el servidor y 17.00 por enviar, «Todo: S/ 12.50» deja «Quedará debiendo S/ 17.00», nunca «Quedará en cero» |
| Escribe más, en efectivo, y todo llegó al servidor | Debe S/ 22.50. Si te dio S/ 50.00, dale S/ 27.50 de vuelto y toca «Todo». |
| Lo mismo, debiendo 8.57 y con 10.00 | Debe S/ 8.57. Si te dio S/ 10.00, dale S/ 1.50 de vuelto y toca «Todo». |
| Escribe más, con otro medio | Debe S/ 22.50. No puedes anotar más que eso. |
| Escribe más, con un fiado suyo por enviar | el de «Falta enviar parte de lo que se llevó». Nunca un vuelto: debe más de lo que el servidor sabe |
| Efectivo con céntimos sueltos | el mensaje de `pago_invalido` |
| Efectivo, y debe menos de 0.10 | En efectivo no se puede cobrar S/ 0.07. Usa Yape / Plin o tarjeta, o súmalo a su próximo fiado. |
| Falta enviar parte de lo que se llevó | Falta enviar S/ 17.00 que se llevó. Por ahora puedes anotar hasta S/ 12.50. |
| Falta enviar todo | Lo que se llevó todavía no llegó a internet. Podrás anotar su pago cuando llegue. |
| Mientras se envía | Anotando… |
| Sin respuesta | No hay conexión con el servidor. Toca el botón otra vez: no se anota dos veces. |
| Sin internet | Necesitas internet para anotar un pago. |
| 409, 404 o 503 | el mensaje del servidor. En los 409 la deuda se pone al día, y con `pago_ya_guardado` sale «Ver su cuenta». Si con eso ya no debe, el mensaje va arriba de «No te debe nada.»: quien perdió al cobrar a la vez tiene que saber que su pago no se anotó |
| Repetido que ya anularon | Este pago ya se había anotado, y después se anuló. |
| Listo | Pago anotado · Sra. Carmen te pagó · S/ 10.00 · «Ahora debe S/ 19.50», «Ya no te debe nada» |

## Textos de «Cuenta», y el pago

| Pasa | Texto |
| --- | --- |
| Tiene a favor | Tiene a favor · S/ 10.00 · Se descuenta solo en su próximo fiado. |
| Movimiento | Pagó en efectivo · Ayer, 6:15 p. m. · − S/ 10.00. Los otros: «Pagó con Yape o Plin», «Pagó con tarjeta» |
| El medio en la hoja «Pago» y en «Pago anotado» | En efectivo · Con Yape o Plin · Con tarjeta |
| Con redondeo | debajo de la hora: más S/ 0.07 de redondeo |
| Anulado | tachado y en gris, con «Anulado» en lugar de la hora |
| Un pago sin confirmar. Va antes que las demás notas | No sabemos si se anotó el pago de S/ 10.00. Toca para terminar. |
| Botón sin internet | apagado, y debajo: Necesita internet |
| La pregunta | ¿Anular este pago? · Vuelven S/ 8.57 a su deuda. · Hazlo solo si se anotó mal. No se puede deshacer. · «Sí, anular» · «No» |
| Listo | Pago anulado. Ahora debe S/ 8.57. |
| Sin respuesta | No hay conexión con el servidor. Toca «Sí, anular» otra vez: no se anula dos veces. |
| Sin internet | Necesitas internet para anular. |
| 403 | Solo el dueño puede anular un pago. |

«Vuelven» es lo que entregó más su redondeo. Si además se quita el redondeo de un pago posterior, vuelven unos céntimos más: «Ahora debe» lo dice bien.

## Textos al anular una venta fiada

| Cuándo | Texto |
| --- | --- |
| La pregunta, en lugar del dinero | Se restan S/ 17.00 de lo que debe Sra. Carmen. |
| Debajo, siempre | No le devuelvas dinero. |
| Debe menos que esa venta | Ya te pagó una parte: le quedará a favor para su próximo fiado. |
| Al terminar | Se restaron S/ 17.00 de lo que debía Sra. Carmen. No le devuelvas dinero. · y «Ahora debe S/ 12.50», «Ya no te debe nada» o «Tiene S/ 10.00 a favor» |
| Al abrir después una anulada | Se restaron S/ 17.00 de su deuda. |
| 409 | Esta venta ya estaba anulada. Era un fiado: no devuelvas dinero. |
| Sigue en la cola | Este fiado todavía no llegó a internet. Lo podrás anular cuando llegue. |
| No aceptada | Este fiado no entró a tus cuentas ni a su deuda. Táchalo de tu cuaderno. |

Los avisos de stock, el día y «No se puede deshacer…» no cambian. Si no se sabe el nombre, «… de su deuda.». Se va la frase «Una venta fiada todavía no se puede anular…».

## Textos con saldo a favor

| Dónde | Debe −10.00 | Con otro fiado |
| --- | --- | --- |
| «Cobrar» y su hoja | Tiene a favor S/ 10.00 | — |
| El elegido, en «Cobrar» | — | de 12.00: Con esta deberá S/ 2.00 · de 10.00: Con esta queda en cero · de 7.00: Le quedarán S/ 3.00 a favor |
| «Venta registrada» | — | Ahora debe S/ 2.00 · Ya no te debe nada · Tiene S/ 3.00 a favor |
| «Fiados» | «Tiene a favor» y, a la derecha y en verde, «S/ 10.00». Va con los que no deben | — |

«Te deben en total» no lo resta.

## El papel

El renglón después de `TOTAL` cambia: «Queda por pagar» es mentira al imprimir uno que ya pagó. Ahora es `Fiado. Anotado en su cuenta.` y, en una anulada, `Fiado.` Un pago no se imprime.

| CO-01 fiado | Letras | Ancho | Renglones | Bytes | SHA-256, primeras 16 |
| --- | --- | --- | --- | --- | --- |
| Vale | 1 | 32 | 14 | 425 | `ed50b031d9fd04fd` |
| Vale | 3 | 32 | 14 | 422 | `15ef6a35734467e9` |
| Vale | 1 | 48 | 14 | 589 | `0910bcf776200441` |
| Anulada a las 11:05 a. m. | 1 | 32 | 15 | 433 | `a7eee8d05a082fdd` |
| Anulada a las 11:05 a. m. | 1 | 48 | 15 | 605 | `fe8f740c0c1311b7` |
