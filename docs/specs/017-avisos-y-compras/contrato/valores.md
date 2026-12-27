# 017 · Valores exactos

Lo que aquí no aparece sigue como en `valores.md` de la 004, la 005 y la 012. Los ejemplos son inventados; hoy es martes 22 de diciembre de 2026.

## Errores nuevos

| HTTP | `codigo` | `mensaje` |
| --- | --- | --- |
| 422 | `minimo_invalido` | Esa cantidad para avisarte no sirve o es muy grande. Revísala, o déjala vacía. |
| 422 | `vencimiento_invalido` | Revisa la fecha de vencimiento: el año va de 2020 a 2099. |

## Topes

| Qué | Por unidad | Por kilo |
| --- | --- | --- |
| `minimo` | 1 a 99 999 | 1 a 9 999 999 g |
| `vence` | 2020-01-01 a 2099-12-31 | igual |

Los 422 al guardar, en orden: código, nombre, precio, cantidad, mínimo, vencimiento, costo. Al recibir: cantidad, precio, vencimiento, lo pagado, proveedor.

## Al guardar un producto

- Los dos son datos del producto, como el precio: se envían siempre, vacíos borran, cuentan en «los mismos datos» y cambiarlos sube `edicion`. Una fecha pasada vale.
- `minimo` se lee en la forma de venta de ese mismo pedido.
- La fecha se lee antes de mirar quién pide, como en la 016: si no son cuatro, dos y dos cifras, no existe o es de antes de 1970, 400 `pedido_invalido`. Una de 1970 a 2019, o desde 2100, da el 422.
- **Vacío, no viaja**: ni el servidor lo pone en `Producto` ni la app en lo que envía. Un `null` vale igual.

## Al recibir

`vence` es opcional en las dos rutas de llegadas. Con el candado, y mirando lo que había **antes** de sumar, **qué fecha queda**:

| Había | Vencía | Se escribe | Queda |
| --- | --- | --- | --- |
| 46 | 24/12/2026 | 10/01/2027 | 24/12/2026 |
| 46 | 10/01/2027 | 24/12/2026 | 24/12/2026 |
| 46 | 24/12/2026 | — | 24/12/2026 |
| 46 | — | 10/01/2027 | 10/01/2027 |
| 0, contado | 24/12/2026 | 10/01/2027 | 10/01/2027 |
| 0, contado | 24/12/2026 | — | — |
| −2, contado | 24/12/2026 | — | — |
| 0 o −3, sin contar | 24/12/2026 | 10/01/2027 | 24/12/2026 |

Es la más próxima de las dos; si estaba contado y no quedaba nada, la que se escribe, aunque sea ninguna. Si cambia, sube `edicion`, una sola vez si también cambió el precio.

La fila de la llegada guarda la fecha que se escribió: es un dato más para saber si un pedido se repite. La de ahora del producto no se mira.

## Qué se avisa

«Hoy» es el día de Lima según el celular. El stock es el que se ve: ya resta lo vendido por enviar.

- **Se acaba**: está contado y su stock es igual o menor que su mínimo; sin mínimo, igual o menor que 0.
- **Por vencer**: tiene fecha, faltan 15 días o menos, o ya pasó, y puede quedar algo: stock mayor que 0, o sin contar.

| Producto | Stock | Mínimo | Vence | Se acaba | Por vencer |
| --- | --- | --- | --- | --- | --- |
| Arroz Costeño 1 kg | 0 | — | — | Agotado | |
| Atún | 10 | — | 07/01/2027 | | no: faltan 16 |
| Galletas Soda x 6 | 15 | 15 | — | Quedan 15 | |
| Gaseosa 500 ml | 2 | 5 | — | Quedan 2 | |
| Huevo | −14, sin contar | — | 22/12/2026 | no: sin contar | Vence hoy |
| Jugo de manzana 1 L | 6 | — | 21/12/2026 | | Venció ayer |
| Leche Gloria 400 g | 24 | — | — | | |
| Mantequilla | 1 | 2 | 20/12/2026 | Queda 1 | Venció hace 2 días |
| Pan francés | −2 | — | 23/12/2026 | Faltan registrar 2 | no: no queda |
| Papa amarilla | 2 500 g | 3 000 g | — | Quedan 2.5 kg | |
| Queso fresco | 3 000 g | — | 25/12/2026 | | En 3 días |
| Salsa de tomate 160 g | 9 | 8 | — | no | |
| Vela misionera | 0, sin contar | 5 | — | no: sin contar | |
| Yogurt | 4 | — | 06/01/2027 | | En 15 días |

- **Se están acabando**, 6: primero los que no tienen nada (stock 0 o menos) y luego los demás; cada grupo por nombre, como en «Productos». Arroz, Pan, Galletas, Gaseosa, Mantequilla, Papa.
- **Vencimientos**, 5: por fecha y luego por nombre. Mantequilla, Jugo, Huevo, Queso, Yogurt.
- **La campana**, 10: productos distintos. La mantequilla está en las dos listas y cuenta una vez. Más de 99, «99+».
- **Sin contar**, 2: Huevo y Vela.

## La lista de compras

Los de «Se están acabando», en su orden, solo el nombre. Con dos:

```text
Bodega Rosita
Lista de compras · 22 de diciembre de 2026

- Arroz Costeño 1 kg
- Gaseosa 500 ml
```

Desde el 101, un renglón final: `y 20 más`. El enlace es el de la 012 sin celular:

```text
https://wa.me/?text=Bodega%20Rosita%0ALista%20de%20compras%20%C2%B7%2022%20de%20diciembre%20de%202026%0A%0A-%20Arroz%20Coste%C3%B1o%201%20kg%0A-%20Gaseosa%20500%20ml
```

## Fecha escrita (solo en la app)

Tres casillas de números: «Día», «Mes» y «Año». El aviso sale al tocar el botón, bajo las casillas, y se quita al escribir en una; lo entendido, mientras se escribe. Las tres vacías: sin fecha. Dos cifras de año son 20 y esas dos, menos `20`: es un año a medio escribir, y no dice nada debajo.

| Día | Mes | Año | Queda |
| --- | --- | --- | --- |
| `24` | `12` | `26` | 24/12/2026 |
| `5` | `01` | `2027` | 05/01/2027 |
| — | `3` | `27` | 31/03/2027 |
| — | `2` | `2028` | 29/02/2028 |

| Día | Mes | Año | Aviso |
| --- | --- | --- | --- |
| `24` | — | `26` | Escribe el mes y el año. Si no dice el día, déjalo vacío. |
| `24` | `12` | — · `7` · `20` · `202` | Escribe el año así: 2027 |
| `29` | `2` | `2027` | Ese día no existe. Revísalo. |
| `31` | `4` | `27` | Ese día no existe. Revísalo. |
| `0` | `12` | `26` | Ese día no existe. Revísalo. |
| `24` | `13` | `26` | El mes va del 1 al 12. |
| `1` | `1` | `2019` · `2100` | Revisa el año. |

Se mira en este orden: falta el mes, año, mes, día. **Debajo**, en palabras:

| Fecha | Dice |
| --- | --- |
| 24/12/2026 | Vence el 24 de diciembre de 2026, en 2 días. |
| 31/03/2027 | Vence el 31 de marzo de 2027, en 99 días. |
| 23/12/2026 · 22/12/2026 | Vence el 23 de diciembre de 2026, mañana. · Vence hoy, 22 de diciembre de 2026. |
| 21/12/2026 · 20/12/2026 | Venció ayer, 21 de diciembre de 2026. · Venció el 20 de diciembre de 2026, hace 2 días. |

## Textos en la app

| Dónde | Pasa | Texto |
| --- | --- | --- |
| Inicio, campana, con lector | hay · no hay | Avisos: 4 por revisar · Avisos |
| Avisos | cada uno que se acaba | el nombre · Stock: 2 (Stock: 2.5 kg, Stock: −2) · y su texto de la tabla |
| | cada uno que vence | el nombre · Ofrécelo primero, o «Sácalo de la venta» si ya venció · y su texto; el de mañana: Vence mañana |
| | no se acaba nada | No se está acabando nada. |
| | nada por vencer | Nada vence en los próximos 15 días. |
| | ningún producto en el celular, o no pudo cerrar la sesión | lo mismo que «Productos» en ese caso, y nada más |
| | hay sin contar | 2 productos están sin contar. Cuéntalos y la app te avisará. · 1 producto está sin contar. Cuéntalo y la app te avisará. |
| | siempre, al final | Pon la fecha de vencimiento al registrar un producto y la app te avisa 15 días antes. |
| | botón | Enviar lista de compras. Sin nada que se acabe, no sale |
| | sin internet, bajo el botón | Necesita internet |
| | WhatsApp no se abrió | el de la 012 |
| Productos | filtros | «Todos», «Se acaban · 6», «Por vencer · 5». En 0, sin número. Buscar no cambia los números. Sin ningún producto en el celular, no salen |
| | fila, si se acaba y queda algo | Solo quedan 2 · Solo queda 1 · Solo quedan 2.5 kg, en rojo. También al buscar en «Inicio»: es la misma tarjeta |
| | fila, en «Por vencer» | Venció ayer · Vence hoy · Vence mañana · Vence en 3 días, en lugar del stock y en orden de fecha |
| | filtro vacío · con algo escrito | los dos de «Avisos» · No encontramos ese producto. (el de hoy) |
| Producto nuevo y Editar | mínimo | Avísame cuando queden (opcional) · unidades o kilos |
| | mínimo vacío, debajo | Si lo dejas vacío, te avisa cuando se acabe. |
| | mínimo en 0 | Escribe 1 o más, o déjalo vacío. · por kilo: Escribe más de 0, o déjalo vacío. |
| | mínimo mal escrito o alto | los avisos de «¿Cuánto hay?» de la 005 |
| | cambió de unidad a kilo, o al revés | Escribe otra vez con cuántos kilos te avisa. · Escribe otra vez con cuántas unidades te avisa. |
| | fecha | ¿Cuándo vence? (opcional) · Día · Mes · Año |
| | cambió mientras se editaba | en «Ahora está así: …», antes del primer punto y si los tiene: `, avisa con 5` (o `2.5 kg`) y `, vence el 24 de diciembre de 2026` |
| Llegó mercadería | fecha | ¿Cuándo vence lo que llegó? (opcional) · y, antes de las casillas, uno de los dos de abajo |
| | ya tenía y queda algo, o sin contar | Lo que ya tienes vence el 24 de diciembre de 2026. Te avisará por lo que venza primero. |
| | ya tenía y se acabó | Lo que vencía el 24 de diciembre de 2026 ya se acabó. Escribe la fecha de lo nuevo. |
| Detalle | tiene fecha | Vence el 24 de diciembre de 2026 · en rojo: Venció el 21 de diciembre de 2026 |

## En el celular

- `minimo` y `vence` viajan en `Producto` y se guardan con él en `catalogo.db`. **Si faltan, valen como vacíos**: el archivo de la app anterior no se borra ni se baja otra vez. Al migrar, todos están vacíos en el servidor, y quien los escribe sube `version`.
- Los avisos no se guardan: se rehacen cuando cambia la lista, lo vendido por enviar o el día. El día se mira cada minuto con la app a la vista, y al volver a ella.
- «Productos» se abre siempre en «Todos».
