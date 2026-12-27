# 016 · Gastos

Nivel: C · Estado: aprobada · Requerimientos: RF-044, RF-043 (los gastos, aparte), RF-050, RF-061, RNF-03, RNF-05, RNF-06, RNF-09, RNF-10; S7; `01`, «Actores y permisos»

## Objetivo

Que el dueño anote la luz, el alquiler y lo demás que paga, lo vea junto a su ganancia, y sepa qué compró y a quién.

## Alcance

- Servidor: cuatro rutas del dueño para anotar un gasto, quitarlo, y ver los gastos o las compras de un mes. La ruta de la ganancia (015) suma los gastos de cada periodo.
- App: en «Resumen» (P16), una tarjeta «Gastos»; «Gastos y compras», nueva; la hoja «Anotar gasto» y la pregunta para quitar uno.

Las compras ya se anotan con «Llegó más» (005): aquí se ven.

## Fuera de alcance

- **Anular una compra**: la 005 la dejó para aquí, pero mueve stock y costo: es nivel A (M4). Se propone para la 023, con «Completar lo pagado». Mientras tanto, «Corregir» y «Editar», como hoy.
- Restarlos de la ganancia: no (S7). Con qué se pagó, gastos que se repiten solos o foto del recibo: nadie lo pidió. Descargarlos: 025.

## Nivel de riesgo

1. Dinero o stock mal guardado: no. Un gasto no toca ventas, stock, deuda ni ganancia; mal escrito, está a la vista y se quita.
2. Datos ajenos: no. Rutas de `/v1/dueno/` por el envoltorio, que ya se atacó en M1.
3. Nadie lo notaría: sí, una suma o un día errados.
4. Combinaciones: no. Cada gasto va solo.

Un sí: C, igual que M14. Sin ataque ni escenarios reservados. CA-6 y CA-7 llevan prueba propia.

## Criterios de aceptación

Reglas, cifras y textos exactos: `contrato/valores.md`.

**Servidor**

- CA-1 (RF-044): «Los gastos de la bodega», fila por fila. El 22 de diciembre: hoy S/ 12.00, 7 días S/ 26.50 y el mes S/ 462.90. La ganancia sigue en S/ 14.25, S/ 126.60 y S/ 274.32.
- CA-2: Anotar da 201; repetirlo, 200, y no suma otra vez. Con otro concepto, monto o fecha: 409 y nada cambia. Diez a la vez: un 201.
- CA-3: Quitar da 200, también repetido. Deja de salir y de sumar en todos lados, y anotarlo otra vez con el mismo `id` no lo revive.
- CA-4 (RNF-10): «Qué fechas valen», fila por fila. A las 04:59:59 UTC del 23, el 23 todavía no vale; a las 05:00:00, sí.
- CA-5: Conceptos y montos fuera de su tabla dan su 422; un decimal, un mes que no existe o un campo de más, 400. Nada se guarda.
- CA-6 (RNF-05): Dos bodegas con los mismos identificadores ven, suman y quitan solo lo suyo. Quitar el de otra o uno que no existe da el mismo 404.
- CA-7 (RNF-06): Un vendedor recibe 403 en las cuatro, exista o no el gasto; también quien deja de ser dueño mientras espera turno en una lista. `/v1/resumen` no dice nada de gastos, y el control del contrato falla si alguien lo agrega. El concepto no aparece en registros, errores ni bitácora. `mb_plataforma` no lee la tabla.
- CA-8: Las compras cumplen «Las compras de la bodega»: S/ 97.00 en 4 compras, 1 sin monto. La llegada que anotó un vendedor no sale.
- CA-9: 120 gastos llegan en 50, 50 y 20, cada uno una vez, con la suma del mes en las tres respuestas. Lo mismo con 120 compras.
- CA-10 (RNF-03): Con 200 000 movimientos de stock, 3 000 llegadas y 2 000 gastos, cada ruta responde en 0.5 segundos o menos. Migrar una base de la 015 no cambia sus filas ni sus permisos.

**App**

- CA-11: «Resumen» dice los gastos del periodo elegido y que no están restados. Quien recibe 403 no ve la tarjeta. Tras anotar o quitar, cambia sin esperar el minuto.
- CA-12: Anotar «Luz» de S/ 86.40, de hoy, son 3 toques y el monto. El botón dice el monto. A 360×640 con el teclado abierto se ven el monto y el botón.
- CA-13: Sin respuesta se dice, y otro toque no anota dos veces. Dos toques seguidos anotan uno.
- CA-14: Quitar pregunta antes. «Sí, quitar» no responde en sus primeros 600 milisegundos, y «No» no queda bajo el dedo que abrió la pregunta.
- CA-15 (RF-050): Sin internet, «Gastos y compras» y el botón dicen que lo necesitan; lo escrito sigue y el botón se enciende solo.
- CA-16: Ningún archivo del celular lleva un gasto ni una compra. Al salir o cambiar de cuenta no queda ninguno en memoria, y una respuesta tardía se descarta.

Siguen los límites anteriores: botones de 48 puntos o más, letra de 14 o más y cobertura de 90 %.

## Casos de oro y preguntas abiertas

Ninguno. Preguntas abiertas, ninguna.

## Decisiones del equipo (2026-12-24, reversibles)

- **Un gasto no se edita: se quita y se anota otra vez.** Lo quitado queda en la base, con quién y cuándo.
- **Se anota desde el primer día del mes pasado hasta hoy.** Alcanza para un recibo olvidado.
- **La fecha es la del gasto**, no la de cuando se anotó: un resumen ya mirado puede cambiar.
- **No pregunta con qué se pagó.** La tarjeta dice que no está restado del efectivo.
- **La mercadería no es un gasto** (`01`): va en su propia lista.
- **No va a la bitácora**: la fila ya dice quién y cuándo.
