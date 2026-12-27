# 015 · Valores exactos

Lo que aquí no aparece sigue como en `valores.md` de la 006 a la 014. No hay códigos de error nuevos.

## Qué cuenta, dónde y en qué día

Todo por el **día de Lima**. Una venta va en el suyo (`ventas.dia`), aunque haya llegado después. Un pago, en el de su `hora`.

| Pasa | Vendido | Fiado | Efectivo | Ganancia |
| --- | --- | --- | --- | --- |
| Venta en efectivo | su total, ya redondeado | — | su total | la suya, con el redondeo restado |
| Venta con Yape / Plin o tarjeta | su total | — | — | la suya |
| Venta fiada | su total, el día en que se fió | su total | — | la suya, el día en que se fió, aunque no la hayan pagado |
| Pago de un fiado, en efectivo | — | — | lo que entregó | menos el redondeo de ese pago (S5) |
| Pago de un fiado, con Yape / Plin o tarjeta | — | — | — | — |
| Venta anulada | nada, tampoco en su día | nada | nada | nada |
| Pago anulado, o redondeo que se quitó (011) | — | — | nada | nada |
| Venta marcada (014), por el motivo que sea | como las demás | | | |
| Venta que llega días después, también de un celular con la sesión cerrada (014) | como las demás, en el día en que se hizo | | | |
| Venta en la cola, no aceptada, o fuera de plazo (014) | nada: no está en el servidor | | | |

- **Vendido** y **ventas** de hoy son siempre los de `GET /v1/ventas`.
- **Un pago no es una venta.** Fiar S/ 17.00 y cobrarlo mañana es S/ 17.00 vendido hoy y, si pagó en efectivo, S/ 17.00 de efectivo mañana. El efectivo puede pasar de lo vendido.
- **«Cobrado» no es una cifra del resumen.** «Total cobrado» es de una sola venta (`01`). El dinero que entró por Yape, Plin o tarjeta no se suma en ningún lado: RF-043 pide solo el efectivo.
- **Devuelto**: el efectivo de una venta de **antes del periodo** que se anuló dentro de él. Va aparte y no se resta. Una venta del mismo periodo ya salió de `efectivo`. No cuentan las de Yape, tarjeta o fiadas, ni un pago anulado: ese se anula porque se anotó mal. Dice cuánto se cobró, no que se haya devuelto: el dueño también anula una venta que no conoce («Si no la conoces, anúlala», 014), y de esa no devolvió nada.

## La ganancia

Es la de la 006 y la 008, venta por venta, menos los redondeos de los pagos que valen:

> suma de (importe − costo) de las líneas con costo − redondeo de cada venta que tiene alguna − redondeo de los pagos del periodo

- Vale el costo que guardó cada línea al llegar la venta. Una compra o un costo escrito después **no cambia lo ya vendido**.
- **Puede ser negativa**: se vendió bajo el costo, o solo entró un pago con redondeo.
- **`sin_costo`**: suma de importes de las líneas sin costo, también «Otro monto», que nunca lo tiene.
- **Vacía** (`null`): hubo ventas y ninguna línea tenía costo. No es S/ 0.00: no se sabe. Sin ninguna venta no va vacía: es 0, menos los redondeos de pagos.
- No resta gastos (S7).

## Periodos

| Campo | Desde | Ejemplo, el 22 de diciembre de 2026 | El 3 de enero de 2027 |
| --- | --- | --- | --- |
| `de_hoy` | hoy | 22 | 3 |
| `de_7_dias` | hoy menos 6 días | del 16 al 22 | del 28 de diciembre al 3 |
| `del_mes` | el día 1 de este mes | del 1 al 22 | del 1 al 3: menos que «7 días» |

«Hoy» es el del servidor, uno solo para toda la respuesta. Los tres periodos terminan en él: la venta de la medianoche que entra mientras se arma la respuesta de ayer no cuenta. Tampoco un pago ni una anulación de después. `dias` trae siempre 7, del más antiguo a hoy, con 0 en los que no hubo.

## Lo que más se vendió

Tres productos por periodo, por soles: los kilos y las unidades no se comparan. Se suman los importes de sus líneas, antes del redondeo. Empatados, por nombre y luego por `id`, en el orden de bytes. El nombre es el de ahora. «Otro monto» no es un producto y no sale. Si cambió de forma en medio, es una fila con sus `unidades` y sus `gramos`.

## Quién ve qué

| Ruta | Quién | Lleva |
| --- | --- | --- |
| `GET /v1/resumen` | el dueño y el vendedor (RF-099) | todo menos ganancia, `sin_costo` y cualquier otra señal de que hay o faltan costos |
| `GET /v1/dueno/resumen` | solo el dueño; un vendedor, 403 `solo_dueno` | lo mismo y las tres ganancias, leído todo en el mismo instante |

Orden: 401, 403, 200. Un token cerrado recibe 401 en las dos, con el mensaje de la 013, aunque todavía sirva para entregar ventas (014). Un parámetro en la dirección no hace nada. Los pedidos de resumen de una bodega pasan de uno en uno, en una fila aparte de la de vender: no frenan sus ventas ni ocupan las conexiones de otra bodega. Quien espera más de 5 segundos recibe 503, como en las demás filas. Al tomar su turno, y antes de leer, se miran otra vez la sesión y, en la del dueño, el rol: 401 o 403 si cambiaron mientras esperaba.

## El martes de la bodega

Hoy es martes 22 de diciembre de 2026. Son las cifras de P16. Costos por unidad: leche 3.80; salsa, 24 por 45.60; gaseosa, 12 por 24.00; arroz 4.50; huevo, 30 por 9.60; jabón, 12 por 10.00; papa 2.50 el kilo; queso, 3 kilos por 45.00. El pan francés no tiene.

| Venta del 22 | Total | Cuenta | Ganancia |
| --- | --- | --- | --- |
| 8:10, efectivo: 2 leches y 5 panes | 10.50 | 9.00 − 7.60 | 1.40 |
| 9:30, Yape: 3 salsas a 2.80 y 1 arroz a 5.60 | 14.00 | (8.40 − 5.70) + (5.60 − 4.50) | 3.80 |
| 10:42, fiada a Sra. Carmen: 2 leches y 2 gaseosas | 15.00 | (9.00 − 7.60) + (6.00 − 4.00) | 3.40 |
| 11:05, efectivo: 677 g de papa y «Otro monto» de 3.40 | 5.70 | (2.37 − 1.69) − 0.07 | 0.61 |
| 12:00, tarjeta: 1 leche, 8 huevos a 0.60 y 1 jabón a 3.00 | 12.30 | (4.50 − 3.80) + (4.80 − 2.56) + (3.00 − 0.83) | 5.11 |
| **Suman** | **57.50** | | **14.32** |

Además, el 22: Lucía debía 8.57 y paga 8.50 en efectivo, con 0.07 de redondeo; se anula una de 2 leches en efectivo de esa misma mañana; y se anula una de ayer, 677 g de papa, que se cobró en efectivo a 2.30.

| Antes del 22 | Ventas |
| --- | --- |
| del 16 al 21, cada día | 4 leches con Yape (18.00), y queso por monto por lo que falta para la cifra del día: 43.20, 32.40, 61.80, 69.50 y 36.00 en efectivo, y 49.73 con tarjeta el 21 |
| el 21 | 8.57 de papa, fiada a Lucía, además de la anulada |
| el 3 | 30 leches con Yape (135.00) y 398.30 de queso en efectivo |

| | Hoy | 7 días | Este mes |
| --- | --- | --- | --- |
| Vendido | **57.50** | 466.70 | 1000.00 |
| Ventas | **5** | 18 | 20 |
| Ganancia | **14.25** = 14.32 − 0.07 | 126.60 | 274.32 |
| Efectivo | **24.70** = 10.50 + 5.70 + 8.50 | 267.60 | 665.90 |
| De pagos de fiados | 8.50 | 8.50 | 8.50 |
| Fiado | 15.00 | 23.57 | 23.57 |
| Sin costo | 4.90 = 1.50 + 3.40 | 4.90 | 4.90 |
| Devuelto | 2.30 | 0.00 | 0.00 |
| Primero | Leche · 5 · 22.50 | Queso fresco · 13.301 kg · 292.63 | Queso fresco · 31.406 kg · 690.93 |
| Segundo | Salsa de tomate · 3 · 8.40 | Leche · 29 · 130.50 | Leche · 59 · 265.50 |
| Tercero | Gaseosa · 2 · 6.00 | Papa amarilla · 3.126 kg · 10.94 | Papa amarilla · 3.126 kg · 10.94 |

`dias`: 61.20, 50.40, 79.80, 87.50, 54.00, 76.30 y 57.50.

## Casos sueltos

Cada uno en una bodega vacía. «—» es `null`.

| Pasó | Visto | Periodo | Vendido | Efectivo | Ganancia | Sin costo | Devuelto |
| --- | --- | --- | --- | --- | --- | --- | --- |
| El 21, fiado de 17.00 de «Otro monto»; el 22 pagó 10.00 en efectivo | 21 | hoy | 17.00 | 0.00 | — | 17.00 | 0.00 |
| | 22 | hoy | 0.00 | 10.00 | 0.00 | 0.00 | 0.00 |
| | 22 | 7 días | 17.00 | 10.00 | — | 17.00 | 0.00 |
| Lo mismo, pagado con Yape | 22 | hoy | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| El 21, fiado de 8.57 que costó 5.00; el 22 pagó 8.50 en efectivo | 21 | hoy | 8.57 | 0.00 | 3.57 | 0.00 | 0.00 |
| | 22 | hoy | 0.00 | 8.50 | −0.07 | 0.00 | 0.00 |
| | 22 | 7 días | 8.57 | 8.50 | 3.50 | 0.00 | 0.00 |
| … y el 23 se anula el fiado | 23 | 7 días | 0.00 | 8.50 | 0.00 | 0.00 | 0.00 |
| … o el 23 se anula el pago | 23 | 7 días | 8.57 | 0.00 | 3.57 | 0.00 | 0.00 |
| El 21, 677 g de papa en efectivo; el 22 se anula | 22 | hoy | 0.00 | 0.00 | 0.00 | 0.00 | 2.30 |
| | 22 | 7 días | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| El 30 de noviembre, 17.00 en efectivo; el 1 se anula | 1 | hoy y mes | 0.00 | 0.00 | 0.00 | 0.00 | 17.00 |
| | 1 | 7 días | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| | 7 | 7 días y mes | 0.00 | 0.00 | 0.00 | 0.00 | 17.00 |
| «Otro monto» de 3.05 en efectivo | 22 | hoy | 3.00 | 3.00 | — | 3.05 | 0.00 |
| 4.55 con costo 3.80 y 1.02 sin costo, en efectivo | 22 | hoy | 5.50 | 5.50 | 0.68 | 1.02 | 0.00 |
| 1 leche a 4.50 que costó 5.00, con Yape | 22 | hoy | 4.50 | 0.00 | −0.50 | 0.00 | 0.00 |
| CO-05, con Yape | 22 | hoy | 18.00 | 0.00 | 1.60 | 0.00 | 0.00 |
| 1 leche a las 23:59:59 del 22 y 2 a las 00:00:00 del 23, con Yape | 22 | hoy | 4.50 | 0.00 | 0.70 | 0.00 | 0.00 |
| | 23 | hoy | 9.00 | 0.00 | 1.40 | 0.00 | 0.00 |
| 1 leche el 28 de diciembre y 2 el 2 de enero, con Yape | 3 ene. | 7 días | 13.50 | 0.00 | 2.10 | 0.00 | 0.00 |
| | 3 ene. | mes | 9.00 | 0.00 | 1.40 | 0.00 | 0.00 |
| 1 leche con Yape el 30 de noviembre, que llega el 2 de diciembre, marcada | 2 | hoy y mes | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| | 2 | 7 días | 4.50 | 0.00 | 0.70 | 0.00 | 0.00 |
| 17.00 de «Otro monto» en efectivo el 21, que llega el 22, marcada | 22 | hoy | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| | 22 | 7 días | 17.00 | 17.00 | — | 17.00 | 0.00 |
| … y el 22 el dueño la anula | 22 | hoy | 0.00 | 0.00 | 0.00 | 0.00 | 17.00 |
| | 22 | 7 días | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 |

**Más vendidos**: con Yape, 571 g de papa por peso y S/ 2.00 por monto, 20 panes, 1 leche, 1 gaseosa y «Otro monto» de 90.00. Salen Pan francés · 20 · 6.00, Leche · 1 · 4.50 y Papa amarilla · 1.142 kg · 4.00.

## Siempre cuadra

Después de cada prueba con base, en cada bodega: los tres periodos, sus ganancias y `dias` son lo que da contar venta por venta y pago por pago en otra consulta; `dias` suma `de_7_dias.vendido`, y su último es el de hoy en `GET /v1/ventas`.

## Textos en la app

| Dónde | Pasa | Texto |
| --- | --- | --- |
| Resumen | periodos | Hoy · 7 días · Este mes |
| | cuadros | S/ 14.25 ganancia · 5 ventas (1: «1 venta») · S/ 24.70 en efectivo |
| | ganancia negativa | en rojo: S/ 0.50 pérdida |
| | ganancia vacía | «—» ganancia |
| | hay `sin_costo` y ganancia | S/ 4.90 de lo que vendiste no tiene costo anotado. No está en tu ganancia. |
| | ganancia vacía | No se sabe cuánto ganaste: lo que vendiste no tiene costo anotado. Escribe cuánto te cuesta cada producto y lo sabrás en tus próximas ventas. |
| | barras | Últimos 7 días · mié, jue, vie, sáb, dom, lun y, la última, «hoy» |
| | barras, con lector | Ventas por día: miércoles S/ 61.20, jueves S/ 50.40, … hoy S/ 57.50 |
| | productos | Lo que más vendiste · Leche Gloria 400 g · 5 · S/ 22.50 |
| | solo «Otro monto» | no sale «Lo que más vendiste» |
| | por kilo · de las dos formas | · 13.301 kg · «· 3 y 1.5 kg» |
| | sin ventas | Hoy todavía no hay ventas. · En estos 7 días no hubo ventas. · Este mes todavía no hay ventas. |
| Para cuadrar tu caja | hay `fiado` | S/ 15.00 de lo que vendiste fue fiado. |
| | hay `de_pagos` | S/ 8.50 del efectivo son pagos de fiados. |
| | hay `devuelto` | Anulaste S/ 2.30 en efectivo de ventas de antes. Si lo devolviste, réstalo de tu caja. |
| Resumen | por enviar | Falta enviar 1 venta. No está en esta suma. · Faltan enviar 2 ventas. No están en esta suma. |
| | sin internet, con cifras | Sin internet. Puede faltar lo último que se vendió. |
| | sin internet, sin cifras | Para ver tu resumen necesitas internet. · «Probar de nuevo» |
| Inicio | con cifras | Hoy vendiste · S/ 57.50 · Ver resumen · Ver ventas |
| | por enviar | debajo del monto: Sin contar 1 por enviar · Sin contar 2 por enviar |
| | con lector | Hoy vendiste S/ 57.50 |
| | productos | Lo más vendido · Ver todos |
| | uno, con lector | Agregar Leche Gloria 400 g, S/ 4.50 · por kilo: Agregar Queso fresco, S/ 22.00 el kilo |

## En el celular

- **Nada del resumen se guarda**: vive en memoria y se olvida al salir, con `sesion_cerrada` o al entrar otra cuenta. Una respuesta de otra sesión se descarta.
- «Por enviar» son las de la bodega abierta. Las de otra (014) ya se dicen en «Ajustes» y «Ventas por enviar»: aquí no.
- Se pide `/v1/dueno/resumen`. Con 403 `solo_dueno` se pide `/v1/resumen`, y en esa sesión no se vuelve a pedir el otro. La ganancia que estuviera a la vista se quita con el 403, aunque el segundo pedido falle.
- «Inicio» y «Resumen» usan la misma respuesta. **Se pide** al mostrar cualquiera de las dos, al volver a la app y al volver la señal, una vez por minuto como máximo; y sin esperar el minuto con «Probar de nuevo», al volver la señal si el último pedido falló por falta de ella, o si desde la última entró una venta de este celular, un pago o una anulación. Con ventas en la cola se espera a que termine el envío: 50 ventas, un pedido. El resumen no empieza un envío: una venta que entró sin que llegara su respuesta puede salir sumada y a la vez «por enviar» hasta el siguiente: con señal, 30 segundos como máximo. Lo que entra o se anula en otro celular se ve en el pedido siguiente. Abrir una venta que ya estaba anulada pide una vez, no cada vez que se abre.
- **Cambió el día**: si el día de Lima según el celular ya no es el de cuando se pidió, esas cifras no se muestran como «hoy»: se olvidan y se pide otra vez.
- **«Hoy vendiste»** reemplaza a «Última venta». Mientras llegan las cifras sale sin monto. Si no hay internet, o pasan 3 segundos, queda lo de siempre: «Última venta» y «Ver ventas», que mide lo mismo, o la fila «Ver ventas» si hoy no se vendió en este celular.
- **«Lo más vendido»** de «Inicio» son los de `de_7_dias`, con el precio y el dibujo del catálogo del celular. Uno que no está en el catálogo no sale; sin ninguno, no hay sección. Tocarlo hace lo mismo que tocar uno de arriba.
- **Alto de una barra**: vendido × 88 ÷ el mayor de los siete, redondeado. Con ventas, 4 como mínimo; en 0, una raya de 2 en gris. Los de P16: 62, 51, 80, 88, 54, 77 y 58.
- La app no suma ni resta dinero del resumen: lo muestra.
