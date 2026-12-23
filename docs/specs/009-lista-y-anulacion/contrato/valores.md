# 009 · Valores exactos

Lo que aquí no aparece sigue como en `valores.md` de la 006, la 008 y las anteriores.

## Errores nuevos

| HTTP | `codigo` | `mensaje` |
| --- | --- | --- |
| 404 | `venta_no_existe` | Esa venta no está en tus cuentas. |
| 409 | `venta_ya_anulada` | Esta venta ya estaba anulada. Antes de devolver el dinero, pregunta si ya se devolvió. |

Los dos llevan `ErrorApi`. Orden en las tres rutas: 400, 401, 404 y, al anular, 200, 409 o 201. Una venta ajena responde igual que una que no existe.

## Al anular

`PUT /v1/ventas/{venta_id}/anulacion` con `{ "hora": … }`. `hora` va de 0 a 253402300799999, como en vender; solo se guarda. Un campo de más da 400. El cuerpo tiene el tope de 16 KB: los 32 KB son solo para vender.

Hace fila con todo lo que guarda su bodega, y con el candado, lo primero que se cumpla:

1. La bodega no tiene esa venta: 404.
2. Ya está anulada por la misma persona desde el mismo celular: 200, sin cambiar nada.
3. Ya está anulada por otra persona o desde otro celular: 409.
4. 201. En una transacción, una fila en `anulaciones` y una `anulacion` en el libro por cada línea que vuelve.

La respuesta es la misma en 200 y 201: la venta como quedó y sus productos como están ahora, una vez cada uno y en el orden de las líneas. Con solo «Otro monto», `[]`.

| Se guarda | De dónde sale |
| --- | --- |
| Quién y qué celular | la sesión |
| `en`, la hora que vale | el reloj del servidor. Anular necesita internet: es el mismo momento |
| `hora_celular` | lo que marcaba el celular. No decide nada |
| Motivo | no hay |

La venta no se toca: ni una columna, ni una marca, ni su costo. Tampoco se anota en la bitácora: la fila dice quién, cuándo y desde dónde, y no se puede borrar.

**Sin límite de tiempo**, y no se deshace.

## Qué vuelve

Vuelve lo que movió cada línea, con el signo opuesto, si el producto se cuenta hoy de la misma forma. En la lista de líneas, `al_anular` lo dice antes; en una ya anulada, dice lo que pasó.

| Línea | Stock antes de anular | Queda | `al_anular` |
| --- | --- | --- | --- |
| 1 leche | 23 | 24 | `vuelve` |
| 677 g de papa, por peso | 2 323 g | 3 000 g | `vuelve` |
| «2 soles» de papa: 571 g | 2 429 g | 3 000 g | `vuelve` |
| «Otro monto» | — | — | no lleva: nada vuelve |
| La que entró con `forma_cambiada` | 0 | 0 | `no_vuelve` |
| 4 panes, y después el pan pasó a kilo | 0, sin contar | 0, sin contar | `no_vuelve` |
| 677 g de papa, que pasó a unidad y volvió a kilo | 0, sin contar | 677 g, sin contar | `vuelve` |
| 14 velas sin contar | −14, sin contar | 0, sin contar | `vuelve` |
| Lo mismo, y llegaron 50 después | 50 | 64 | `vuelve` |
| 2 y 1 leche en dos líneas; después se contaron 20 | 20 | 23 | `vuelve_y_se_conto`, las dos |

- **`vuelve_y_se_conto`**: después de la venta, y antes de la anulación si la hay, alguien corrigió o contó ese producto. Se compara `version`, no la hora: una venta atrasada que entró después del conteo ya se restó de lo contado, y ahí `vuelve` está bien. No cuentan `al_recibir` ni `cambio_de_forma`, que los pone el servidor.
- `contado` nunca cambia por anular.
- Un conteo hecho mientras el producto se vendía de la otra forma también es `vuelve_y_se_conto`.

## De qué día se resta

Del día de Lima de la **venta**. El día en que se anuló no cambia. **Vendido** de un día = suma de `total` de sus ventas sin fila en `anulaciones`. La ganancia (015) es la misma cuenta de la 006 sobre esas mismas ventas, con el costo que guardó cada línea. Una anulada no suma ni resta: tampoco su redondeo.

| El 22 se vende | Vendido y ganancia del 22 | Se anula el 23 | Queda el 22 | Cambia el 23 |
| --- | --- | --- | --- | --- |
| 1 leche a 4.50 con costo 3.80, y 3 con costo 42.00 entre 10 | S/ 18.00 · S/ 1.60 | la de 3 | S/ 4.50 · S/ 0.70 | nada |
| Lo mismo, y llegan 10 leches por S/ 50.00 antes de anular | S/ 18.00 · S/ 1.60 | la de 3 | S/ 4.50 · S/ 0.70 | nada |
| 677 g de papa en efectivo, costo 2.50 el kilo | S/ 2.30 · S/ 0.61 | esa | S/ 0.00 · S/ 0.00 | nada |

El dinero sale de la caja el día en que se anula. La 015 decide si lo muestra: `en` lo dice.

## La lista

`GET /v1/ventas?dia=2026-12-22&despues_de={venta_id}`, los dos opcionales.

- `dia`: cuatro, dos y dos cifras de un día que existe, del año 1970 al 9999. Sin él, hoy según el servidor. Uno futuro da una lista vacía. Otro parámetro no hace nada.
- **50 por página**, por `hora` y luego por `id`, de mayor a menor. `despues_de` es la última recibida: siguen las menores que ella. Si no es de la bodega, 404. Vale una de otro día: igual solo salen las de `dia`.
- `hay_mas`: falta otra página.
- `suma` es del día entero en todas las páginas: `ventas` y `vendido`, sin las anuladas; `anuladas` y `anulado`, aparte.
- `anterior` y `siguiente`: los días con ventas más cercanos. Un día con solo ventas anuladas cuenta. Si no hay ninguno adelante y `dia` es de antes de hoy, `siguiente` es hoy.
- Cada venta: `id`, `hora`, `primero` (nombre de su primera línea), `lineas` (cuántas), `medio`, `total` y `anulada`. `hora` y `en` se cortan al milisegundo, no se redondean: una venta de las 23:59:59.9999 no puede verse a las 00:00. Una página pesa de 7 a 13 KB, según los nombres.

`GET /v1/ventas/{venta_id}` trae las líneas con el nombre y el precio que se guardaron. Ninguna de las tres rutas dice quién, marcas, `precio_catalogo`, total declarado ni costos.

## Siempre cuadra

Lo de la 008, y además:

- Cada fila `anulacion` del libro devuelve la fila `venta` de una línea de una venta anulada: mismo producto, misma forma, cambio opuesto, y la `version` y la persona de esa anulación.
- En una venta anulada, cada línea con movimiento tiene la suya. Si no la tiene, el producto cambió de forma: hoy se cuenta de otra manera, o tiene un `cambio_de_forma` entre la venta y la anulación.
  Límite de esta comprobación, no del servidor: un producto sin contar y en 0 cambia de forma sin dejar fila. Si se anula en ese momento y después vuelve a la forma de antes, parece sin devolver. Ninguna prueba debe terminar así.
- Lo vendido de cada día, sumado desde las tablas, es lo que responde la ruta.

La base impide además: dos anulaciones de una venta, dos filas que devuelvan la misma, una `anulacion` que no diga cuál devuelve, y cambiar o borrar cualquiera.

## Cuánto dinero devolver

Siempre `total`, lo que se cobró. En efectivo no es el monto exacto.

| Medio | Al preguntar y al terminar |
| --- | --- |
| Efectivo | Devuelve S/ 2.30 en efectivo. |
| Yape / Plin | Devuelve S/ 2.37 con tu Yape o Plin. La app no lo hace sola. |
| Tarjeta | Anula el cobro de S/ 17.00 en tu máquina de tarjetas. La app no lo hace sola. |

Al abrir después una anulada: «Había que devolver S/ 2.30 en efectivo.», «… S/ 2.37 con Yape o Plin.» o «Había que anular el cobro de S/ 17.00 en la máquina de tarjetas.»

## Mensajes

**La pregunta**, en este orden. Lo que no toca no sale.

| Cuándo | Texto |
| --- | --- |
| Siempre | ¿Anular esta venta? |
| Siempre | el dinero, según su tabla |
| Alguna línea vuelve | Los productos vuelven al stock. |
| Hay `vuelve_y_se_conto` | Se contó Leche Gloria 400 g después de esta venta. Cuando anules, revisa cuánto queda. |
| Hay `no_vuelve` | Pan francés no vuelve solo al stock. Cuéntalo después. |
| La venta no es de hoy | Se restará de lo que vendiste ayer. · … el 20 de diciembre. |
| Siempre | No se puede deshacer. Si te equivocas, tendrás que vender otra vez. |
| Botones | «Sí, anular» · «No» |

Con varios productos: «Leche Gloria 400 g y Pan francés no vuelven solos al stock. Cuéntalos después.» Cada nombre una vez, hasta tres; luego «… y 4 más».

**Al terminar**: «Venta anulada», el dinero y, si toca, «Revisa cuánto queda de Leche Gloria 400 g: se contó después de esta venta.» y la de `no_vuelve`. Botón «Listo».

| Pasa | Texto |
| --- | --- |
| Sin respuesta | No hay conexión con el servidor. Toca «Sí, anular» otra vez: no se anula dos veces. |
| 503 | el mensaje del servidor |
| 409 | el mensaje del servidor; la pregunta se va y la venta se ve anulada |
| 404 | el mensaje del servidor y «Volver» |
| Sin internet, en «Ventas» | Para ver tus ventas necesitas internet. |
| Sin internet, con la lista ya en pantalla | Sin internet. Puede haber ventas más nuevas. |
| Sin internet, en «Venta» y bajo su botón | Necesitas internet para anular. |
| Sin internet, bajo el botón de «Venta lista» | Necesita internet |
| Abrir sin internet una venta ya enviada | Necesitas internet para ver esta venta. Botón «Probar de nuevo», como en «Ventas» |
| Sigue en la cola | Esta venta todavía no llegó a internet. La podrás anular cuando llegue. Si ya devolviste el dinero, acuérdate de anularla: la verás en «Ventas». |
| No aceptada | Esta venta no entró a tus cuentas y no hace falta anularla. Si devuelves el dinero, táchala de tu cuaderno. |
| Día sin ventas · hoy | Ese día no hubo ventas. · Hoy todavía no hay ventas. |

## En el celular

- **La lista y las ventas ya enviadas no se guardan**: solo están en memoria mientras se ven. Sin internet no hay nada que mostrar, y al salir de la cuenta no queda nada.
- `ultima`, en `ventas.db`, suma `id` y, al anularla desde este celular, `anulada: true`. La tabla no cambia. La que dejó una app anterior no tiene `id`: se muestra igual y no se marca. Dura un día.
- Si la anula otro celular, «Última venta» no se entera; la lista sí.
- Al recibir 200 o 201, los productos entran al catálogo en el mismo instante, como los de una venta. Lo que falta enviar se sigue restando.
- **Pide otra vez la primera página**: al mostrar «Ventas», al volver a la app, al anular, al volver la señal y cuando una venta de este celular termina de enviarse. No cada 30 segundos.
- Al sumar una página se salta lo que ya está, por `id`.
- «Hoy» y «Ayer» salen de `hoy` y `dia`, no del reloj del celular. Las horas, de `hora`, en Lima.

## Permisos y bitácora

`mb_tienda` lee y agrega en `anulaciones` y escribe `movimientos_stock.anula`; no cambia, no borra ni escribe `en`. `mb_plataforma`, nada. Ninguna función nueva. La bitácora no cambia.
