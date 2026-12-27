# 016 · Valores exactos

Lo que aquí no aparece sigue como en `valores.md` de la 005, la 009 y la 015. Los ejemplos son inventados; hoy es martes 22 de diciembre de 2026.

## Errores nuevos

| HTTP | `codigo` | `mensaje` |
| --- | --- | --- |
| 422 | `concepto_invalido` | Escribe en qué gastaste, con letras o números, 40 como máximo. |
| 422 | `gasto_invalido` | El monto va de S/ 0.01 a S/ 99999.99. |
| 422 | `fecha_invalida` | Elige un día de este mes o del mes pasado, hasta hoy. |
| 409 | `gasto_ya_guardado` | Ese gasto ya se había anotado con otros datos. Míralo en tu lista. |
| 404 | `gasto_no_existe` | Ese gasto no está en tus cuentas. |
| 404 | `compra_no_existe` | Esa compra no está en tus cuentas. |

Todos llevan `ErrorApi`. Orden en las cuatro rutas: 400, 401, 403, 422 y luego 404, 409 o 2xx. `fecha_invalida` va al final (ver «Anotar»).

## Anotar

`PUT /v1/dueno/gastos/{gasto_id}` con `concepto`, `monto` y `fecha`. El identificador nace en el celular. Los 422 en orden: concepto, monto. Con el candado de la bodega, lo primero que se cumpla:

1. Ese `id` ya está con el mismo concepto, monto y fecha: 200, sin cambiar nada. Si lo quitaron, sigue quitado.
2. Ese `id` ya está con otros datos: 409 `gasto_ya_guardado`.
3. La fecha no vale: 422 `fecha_invalida`. Va aquí para que repetir después de medianoche no falle.
4. 201.

- **Concepto**: se limpia como el nombre de un producto (004), de 1 a 40 caracteres. Se guarda y se compara ya limpio.
- **Monto**: de 1 a 9 999 999 céntimos. **Fecha**: `AAAA-MM-DD` de un día que existe; si no, 400.

**Qué fechas valen**: del día 1 del mes pasado a hoy, en días de Lima y según el servidor.

| Hoy | Vale desde | Vale hasta | No vale |
| --- | --- | --- | --- |
| 22/12/2026 | 01/11/2026 | 22/12/2026 | 31/10/2026 · 23/12/2026 |
| 03/01/2027 | 01/12/2026 | 03/01/2027 | 30/11/2026 |
| 01/03/2027 | 01/02/2027 | 01/03/2027 | 31/01/2027 |

## Quitar

`PUT /v1/dueno/gastos/{gasto_id}/anulacion` con `{}`. La bodega no lo tiene: 404. Si lo tiene: 200, esté quitado o no. Vale uno de cualquier mes y no se deshace. La fila queda con quién y cuándo lo quitó, y no sale en ninguna ruta.

## Ver un mes

`GET /v1/dueno/gastos?mes=2026-12&despues_de={id}` y `GET /v1/dueno/compras`, igual. Los dos datos son opcionales.

- `mes`: cuatro y dos cifras, del año 1970 al 9999. Sin él, el de hoy según el servidor. Uno futuro da una lista vacía.
- **50 por página**. Gastos: por `fecha`, luego por cuándo se anotó, luego por `id`; compras: por su hora y luego por `id`. De mayor a menor.
- `despues_de` es la última recibida; si no es de la bodega, 404. Vale una que se quitó en medio.
- `suma` es del mes entero en todas las páginas.
- Las dos hacen la fila de los resúmenes (015): de a uno por bodega, 503 a los 5 segundos. Al tomar su turno, y antes de leer, se miran otra vez la sesión y el rol: 401 o 403 si cambiaron.
- `anterior` y `siguiente`: los meses más cercanos que tienen algo en esa lista. Si no hay ninguno adelante y `mes` es de antes de este, `siguiente` es este.

**Una compra** es una llegada con fila en `compras`: la que anotó el dueño. Su día es el de Lima en que se anotó. El nombre del producto es el de ahora; la forma, la de cuando llegó. Sin lo pagado, `pagado` va vacío y cuenta en `sin_monto`. No sale lo que anotó un vendedor (S8) ni el costo escrito a mano.

## En el resumen

`Ganancia`, de `GET /v1/dueno/resumen`, suma el campo `gastos`: los del periodo, por su `fecha`, sin los quitados, leídos en el mismo instante que lo demás. Con la ganancia vacía o sin ventas, `gastos` va igual. **No se resta de `ganancia`** (S7), y `GET /v1/resumen` no cambia.

## Los gastos de la bodega

Sobre «El martes de la bodega» (015):

| Fecha | Concepto | Monto |
| --- | --- | --- |
| 22/12 | Bolsas | 12.00 |
| 21/12 | Luz, mal escrito y quitado | 8.64 |
| 20/12 | Pasajes al mercado | 14.50 |
| 15/12 | Luz | 86.40 |
| 01/12 | Alquiler | 350.00 |
| 30/11 | Agua | 41.30 |

| Visto el 22 | Hoy | 7 días (16 al 22) | Este mes |
| --- | --- | --- | --- |
| `gastos` | 12.00 | 26.50 = 12.00 + 14.50 | 462.90 = 26.50 + 86.40 + 350.00 |
| `ganancia`, igual que antes | 14.25 | 126.60 | 274.32 |

La lista de diciembre trae 4, suma 462.90 y su `anterior` es `2026-11`. La de noviembre trae 1, suma 41.30 y su `siguiente` es `2026-12`.

**Cambio de año**: con uno de 5.00 el 28/12/2026 y otro de 7.50 el 02/01/2027, visto el 03/01/2027: hoy 0.00, 7 días 12.50, este mes 7.50.

## Las compras de la bodega

| Se anotó | Producto | Llegó | Pagado | Proveedor |
| --- | --- | --- | --- | --- |
| 22/12 | Pan francés | 50 | 10.00 | Panadería San Juan |
| 22/12 | Leche Gloria 400 g | 10 | 42.00 | Distribuidora de ejemplo |
| 19/12 | Papa amarilla | 20 000 g | 45.00 | — |
| 18/12 | Jabón | 12 | — | Distribuidora de ejemplo |

Diciembre: `compras` 4, `pagado` 97.00, `sin_monto` 1. Además, el 20/12 un vendedor anotó 6 gaseosas: no sale ni cuenta.

## Siempre cuadra

Después de cada prueba con base: `gastos` de los tres periodos es lo que suman las filas sin quitar, contadas una por una en otra consulta, también en una bodega con gastos y sin ventas; y el de este mes es `suma.gastado` de `GET /v1/dueno/gastos`.

## Permisos

`mb_tienda` lee `gastos`, agrega filas sin `en`, `quitado_en` ni `quitado_por`, y solo cambia `quitado_en` y `quitado_por`. No borra. `mb_plataforma`, nada. Borrar la bodega se los lleva.

## Textos en la app

| Dónde | Pasa | Texto |
| --- | --- | --- |
| Resumen, tarjeta «Gastos» | hay | S/ 26.50 · No están restados de tu ganancia ni de tu efectivo. · Ver gastos |
| | no hay | No anotaste gastos. · Anotar un gasto |
| Gastos y compras | título y lados | Gastos y compras · «Gastos» · «Compras» |
| | mes | Este mes · Noviembre · con otro año: Diciembre de 2025 |
| | arriba, en «Gastos» | Gastaste · S/ 462.90 · 4 gastos (1: «1 gasto») |
| | arriba, en «Compras» | Compraste · S/ 97.00 · 4 compras · 1 sin lo que pagaste |
| | un gasto | Luz · 15 de diciembre · S/ 86.40, con un tacho y no «›» · con lector: Quitar Luz, S/ 86.40, 15 de diciembre |
| | una compra | Pan francés · 50 · S/ 10.00 · Hoy · Panadería San Juan |
| | por kilo · sin monto | 20 kg · «—» |
| | sin gastos | Este mes no anotaste gastos. · En noviembre no anotaste gastos. |
| | sin compras | Este mes no anotaste compras. · En noviembre no anotaste compras. |
| | abajo, en «Compras» | Una compra se anota en su producto, con «Llegó más». |
| | sin internet, sin lista | Para ver tus gastos necesitas internet. (en «Compras»: Para ver tus compras necesitas internet.) · «Probar de nuevo». Bajo «Anotar gasto», apagado: Necesita internet |
| | sin internet, con lista | Sin internet. Puede faltar lo último que anotaste. |
| Anotar gasto | campos | ¿En qué gastaste? · ¿Cuánto? · ¿Cuándo fue? |
| | para tocar | Luz · Agua · Internet · Alquiler · Pasajes · Bolsas |
| | botón | Anotar gasto de S/ 86.40 · sin monto: Anotar gasto |
| | concepto vacío | Escribe en qué gastaste. |
| | monto vacío, 0 o alto | Escribe cuánto gastaste. · Debe ser de S/ 0.01 o más. · Lo más que puedes anotar es S/ 99999.99. |
| | sin internet, bajo el botón | Necesita internet |
| | sin respuesta | No hay conexión con el servidor. Toca el botón otra vez: no se anota dos veces. |
| | 201 · 200 | Listo. Anotaste S/ 86.40 de Luz. · Ya estaba anotado: S/ 86.40 de Luz. |
| Quitar | pregunta | ¿Quitar este gasto? · Luz · S/ 86.40 · 15 de diciembre · Deja de sumar en tus gastos. Si te equivocas, anótalo otra vez. |
| | botones | «Sí, quitar» · «No» |
| | sin respuesta | No hay conexión con el servidor. Toca «Sí, quitar» otra vez. |
| | listo · 404 | Quitaste el gasto. · el mensaje del servidor, y la lista se pide otra vez |

El monto se lee como el precio de la 004. Los días se nombran como en «Ventas» (009): Hoy, Ayer, 15 de diciembre.

## En el celular

- Nada se guarda en archivos. Vive en memoria y se olvida al salir, con `sesion_cerrada` o al entrar otra cuenta.
- La hoja usa un solo `id` hasta que el servidor contesta 200, 201 o 409; después, uno nuevo. Cerrarla olvida lo escrito: si quedó alguna duda, la lista se pide otra vez y lo dice.
- «¿Cuándo fue?» empieza en hoy, según el celular, y se mueve de a un día con flechas, sin pasar de «Qué fechas valen».
- Anotar o quitar llama a `algoCambio` (015), también con 409 o 404, que dicen que la lista era otra: la siguiente cifra de «Resumen» no espera el minuto. Como siempre, sí espera el envío en curso, y no empieza ninguno. La lista de gastos no espera envíos: no depende de las ventas.
- La tarjeta «Gastos» sale de `ganancias`: si es `null`, no hay tarjeta. Se quita con ella, en el 403.
- Con 403 `solo_dueno`, «Gastos y compras» muestra el mensaje del servidor y nada más, como «Ventas por revisar» (014).
- La app no suma dinero: muestra `suma` y `gastos`.
