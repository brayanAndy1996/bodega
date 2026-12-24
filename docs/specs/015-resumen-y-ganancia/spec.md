# 015 · Resumen y ganancia

Nivel: B · Estado: aprobada · Requerimientos: RF-043, RF-099, RF-061, RF-053, RNF-03, RNF-05, RNF-06, RNF-09, RNF-10, HU-08; S5, S7, S8; ADR 0002, 0005 y 0007

## Objetivo

Que el dueño sepa cuánto vendió, cuánto ganó y cuánto efectivo recibió hoy, en 7 días y en el mes, y que cuadre con sus ventas y su caja.

## Alcance

- Servidor: dos rutas que solo leen. `GET /v1/resumen`, sin ganancia, y `GET /v1/dueno/resumen`, con ella.
- App: «Resumen» (P16), con su lugar en la barra; en «Inicio» (P2), «Hoy vendiste», «Ver resumen» y «Lo más vendido».

## Fuera de alcance

- Gastos: 016. Crear vendedores: 023. Descargar: 025. Otras fechas y cuánto entró por Yape: nadie lo pidió. Corregir el costo de lo ya vendido: no se hace (006).

## Nivel de riesgo

1. Dinero o stock mal guardado: no. Solo se muestra.
2. Datos ajenos: no. Usa el envoltorio, y la ganancia va en `/v1/dueno/`: una máquina ya comprueba las dos cosas en cada ruta.
3. Nadie lo notaría: sí, una ganancia mal sumada.
4. Combinaciones: sí, medios, costos que faltan, redondeos, anuladas, atrasadas y días.

Es B, con un ataque corto: que una ganancia llegue a quien no es dueño, y que pedir resúmenes frene a otra bodega.

## Criterios de aceptación

Reglas, cifras y textos exactos: `contrato/valores.md`.

**Servidor**

- CA-1 (HU-08): «El martes de la bodega» da su tabla entera: hoy, S/ 57.50 en 5 ventas, S/ 14.25 de ganancia y S/ 24.70 en efectivo.
- CA-2: «Casos sueltos», fila por fila, y «Más vendidos».
- CA-3 (S8): Sin ninguna línea con costo, `ganancia` va vacía y no en 0. Un costo escrito después no cambia lo ya vendido.
- CA-4 (S5): El redondeo de una venta se resta una vez. El de un pago, el día del pago, mientras valga.
- CA-5: Anular baja el día de la venta. Una del 20 que llega el 22 suma en el 20, también marcada, y repetida no suma otra vez.
- CA-6 (RNF-10): La venta de las 04:59:59 UTC es del día anterior; la de las 05:00:00, no. Lo mismo con un pago. Los periodos son los de su tabla, también el 1 de enero y el 1 de marzo.
- CA-7 (RNF-06): `/v1/resumen` no lleva ganancia, costos ni nada que diga si faltan. Dos bodegas iguales, una con costos, reciben lo mismo. Un vendedor recibe 403 en la del dueño.
- CA-8: Dos bodegas con los mismos identificadores ven solo lo suyo. Una nueva recibe ceros, 7 días y listas vacías.
- CA-9: Mientras otro vende, anula y cobra, cada respuesta es de un solo instante.
- CA-10: «Siempre cuadra» se comprueba después de **cada** prueba con base, y hay una prueba de que cada descuadre la hace fallar.
- CA-11 (RNF-03): Con 200 000 ventas, 15 000 en el mes y 3 líneas cada una, las dos rutas responden en 0.5 segundos o menos. Con 30 pedidos a la vez de una bodega, otra vende en menos de 1 segundo. Con la base congelada, 503 en 3 segundos.
- CA-12: Migrar una base de la 014 no cambia filas ni permisos.

**App**

- CA-13: «Resumen» se abre desde la barra y desde «Inicio», siempre en «Hoy». Cambiar de periodo no pide nada ni espera.
- CA-14: Los textos cumplen su tabla: costo que falta, ganancia vacía, pérdida, fiado, pagos, devuelto y sin ventas. Lo que está en 0 no se dice.
- CA-15: Las barras miden lo de su regla, y el lector dice los siete montos.
- CA-16: Con 403, «Resumen» queda sin ganancia ni avisos de costo, y en esa sesión no se pide otra vez la ruta del dueño.
- CA-17: «Inicio» muestra «Hoy vendiste» y, sin cifras, «Última venta». Tras vender, cobrar un fiado o anular se pide sin esperar el minuto; 50 ventas en la cola hacen un solo pedido.
- CA-18: Lo que falta enviar se dice en las dos pantallas y no se suma. Sin internet quedan las cifras de antes, con su aviso; sin ellas, «Probar de nuevo». Vender nunca espera al resumen.
- CA-19: Si cambia el día con la app abierta, lo de ayer no se muestra como de hoy.
- CA-20: «Lo más vendido» agrega a la venta con el precio del catálogo. Uno por kilo abre su hoja.
- CA-21 (RNF-06): Ningún archivo del celular lleva ganancias. Al cambiar de cuenta no queda ninguna cifra, y una respuesta tardía se descarta.
- CA-22: A 360×640 se ven, sin desplazar, vendido y sus tres cuadros.

Siguen los límites anteriores: botones de 48 puntos o más, letra de 14 o más, cobertura de 90 % y mutantes en 80 %.

## Ataques que cubre

De `ATAQUES.md`, «Vendedores»: el resumen sin ganancia ni costos; dos bodegas iguales; ordenar por costo; el dueño sale y el vendedor entra en el mismo celular. Agrega: pedir resúmenes sin parar, y la respuesta del dueño que llega después de entrar otro.

## Casos de oro que aplican

CO-02 (677 g en efectivo) y CO-05 (S/ 1.60).

## Preguntas abiertas

Ninguna.

## Decisiones del equipo (2026-12-23, reversibles)

- **El efectivo no resta lo devuelto por ventas de antes**: es «recibido» (RF-043). Se dice aparte.
- **«7 días» incluye hoy**, como las barras de P16. **«Este mes»** empieza el día 1.
- **Las barras son siempre las de los últimos 7 días.**
- **«Para cuadrar tu caja»** no está en P16. Va al final y solo si hay qué decir.
