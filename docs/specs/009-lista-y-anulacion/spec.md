# 009 · Lista y anulación

Nivel: A · Estado: aprobada · Requerimientos: RF-026 (sin lo fiado, que es de la 011), RF-027, RF-061, RF-062 (anulaciones), RNF-03, RNF-10; S5; ADR 0002, 0005 a 0007

## Objetivo

Ver qué se vendió cada día y dejar sin efecto una venta equivocada o devuelta, sabiendo cuánto dinero devolver, sin que se anule por error y sin que las cuentas dejen de cuadrar.

## Alcance

- Servidor: la tabla `anulaciones`, que solo se agrega, y tres rutas: `GET /v1/ventas`, `GET /v1/ventas/{venta_id}` y `PUT /v1/ventas/{venta_id}/anulacion`.
- App: «Ventas» (la lista) y «Venta» (una, con «Anular venta»), nuevas; «Venta lista» (P8) e «Inicio» llevan a ellas. Textos en `plan.md`, «Pantallas».

## Fuera de alcance

- Anular un fiado y su deuda: 011. Enviarla por WhatsApp: 012. Decirle al dueño qué ventas están marcadas: 014. Ganancia y efectivo del día: 015. Quién vendió y quién anuló: se guarda aquí y lo muestra la 024. Anular una parte de la venta: no se hace; se anula entera y se vende otra vez.

## Nivel de riesgo

1. Dinero o stock: sí, lo vendido del día y lo que vuelve.
2. Costos o datos ajenos: sí, tres rutas nuevas sobre una tabla con costos.
3. Nadie lo notaría: sí, un stock devuelto dos veces.
4. Combinaciones: sí, dos celulares, cortes, cambio de forma y conteos.

## Criterios de aceptación

Mensajes, reglas y tablas exactas: `contrato/valores.md`.

**Servidor**

- CA-1 (CO-01): con 24 leches, 24 gaseosas, 24 panes y 3 kilos de papa, vender CO-01 deja 23, 21, 19 y 2 429 g. Anularla da 201 y vuelven a 24, 24, 24 y 3 000 g. La venta y sus líneas no cambian. Queda una fila con quién, qué celular, la hora del servidor y la del celular, y cuatro filas `anulacion` en el libro, cada una unida a la que devuelve.
- CA-2: Repetirla desde el mismo celular y la misma persona da 200 y no cambia nada, aunque `hora` sea otra. Desde otro celular o de otra persona, 409. Veinte a la vez desde uno: un 201 y diecinueve 200. Desde dos: un solo 201, y los del otro reciben 409. Cortada en cualquier momento y repetida: una anulación entera.
- CA-3: Vuelve lo que dice la tabla «Qué vuelve», caso por caso. Anular no cambia `contado`, precio, `edicion`, costos ni bitácora.
- CA-4: Una venta de las 23:59 del 22 anulada el 23 sale de lo vendido el 22; el 23 no cambia. Las ganancias son las de `valores.md`, y una compra posterior no las mueve.
- CA-5: Con CO-01, 677 g de papa en efectivo y «Otro monto» de 1.50 con Yape, la lista trae 3 ventas, de la más nueva a la más antigua, y suma S/ 20.80. Anulada la segunda: 2 ventas por S/ 18.50 y 1 anulada por S/ 2.30, que sigue en su lugar.
- CA-6: 120 ventas de un día, 10 de ellas en el mismo instante, llegan en páginas de 50, 50 y 20: cada una sale una vez y la suma es la del día entero en las tres. Una venta atrasada que entra en medio no repite ni esconde otras.
- CA-7: Una venta de las 04:59:59 UTC del 23 sale en el 22; una de las 05:00:00, en el 23. `anterior` y `siguiente` saltan los días sin ventas; antes del primero no hay nada y después del último está hoy. «Hoy» es el del servidor.
- CA-8: `2026-02-29`, `2026-2-3`, un día vacío, un `despues_de` que no es un identificador y un cuerpo sin `hora`, con decimales o con un campo de más: 400. Una venta ajena o que no existe: 404 en las tres rutas, igual las dos.
- CA-9: Un vendedor ve y anula las ventas de todos, igual que el dueño. Ninguna respuesta dice quién vendió o anuló, costos ni marcas. Dos bodegas iguales, una con costos y otra sin, reciben lo mismo, también en los errores y con `?orden=costo`.
- CA-10: `mb_tienda` no puede cambiar ni borrar una anulación, ni escribir `en`; `mb_plataforma` no la lee. La base rechaza por sí sola una segunda anulación de la venta, devolver dos veces la misma fila y una fila `anulacion` suelta. Borrar una bodega se lleva todo.
- CA-11: Después de **cada** prueba con base se comprueba lo de «Siempre cuadra», y hay una prueba de que cada descuadre nuevo la hace fallar.
- CA-12: Una venta anulada que el celular envía otra vez da 200 y sigue anulada: el stock no se mueve.
- CA-13: Con 200 000 ventas en la bodega y 2 000 en un día, cualquier página llega en 0.5 segundos o menos. Anular una de 200 líneas, 1 segundo o menos. 100 anulaciones a la vez de una bodega no le dan 503 a otra que vende.
- CA-14: Con la base congelada, 503 en 3 segundos. Migrar una base de la 008 no cambia ninguna fila, y la app de la 008 sigue vendiendo igual.

**App**

- CA-15: «Anular venta» y «Sí, anular» son 2 toques desde «Venta lista» y 4 desde «Inicio». Dos toques rápidos en el mismo punto no anulan desde ninguna pantalla: «Sí, anular» no queda donde estaba «Anular venta» y no responde en sus primeros 600 milisegundos.
- CA-16: La pregunta dice cuánto devolver y cómo, según su tabla: 677 g en efectivo, S/ 2.30 y no 2.37; con Yape, S/ 2.37. Dice que no se puede deshacer y, si la venta no es de hoy, de qué día se resta. «No» y el botón de atrás no cambian nada.
- CA-17: Si la venta sigue en la cola, primero se envía. Si no entra en 3 segundos, no se pide anular y se dice qué hacer. Si ya había entrado sin que el celular lo supiera, se anula una vez. Una no aceptada no ofrece anular y dice por qué.
- CA-18: Sin internet, «Ventas» y «Venta» lo dicen arriba y «Anular venta» está apagado, también en «Venta lista». Al volver la señal se enciende solo. Una venta por enviar muestra igual sus líneas.
- CA-19: Si no llega respuesta, la pregunta sigue abierta y lo dice; tocar otra vez la deja anulada una sola vez. Si la app muere en medio, al abrir esa venta dice si quedó anulada y cuánto había que devolver.
- CA-20: Al anular, el stock que se ve sube en ese momento y no salta con la siguiente bajada. La venta queda en la lista, tachada y con «Anulada»; la suma baja; «Última venta» también lo dice. Desde ahí no se vuelve a «Venta registrada».
- CA-21: Con 409 no dice «Devuelve»: dice que ya estaba anulada y que se pregunte antes de devolver el dinero.
- CA-22: La lista se mueve de día con dos botones y dice «Hoy», «Ayer» o la fecha. Con 2 000 ventas trae más al bajar, no las pinta todas y no repite ninguna. Un día sin ventas lo dice.
- CA-23: Si hay ventas por enviar, la lista dice cuántas y que no están en la suma. Una venta marcada se ve como las demás.
- CA-24: La lista no se guarda en el celular. `ultima` suma dos datos, sin costos, y la que dejó la app anterior se sigue leyendo.
- CA-25: Un enlace a una venta solo la muestra: nunca abre la pregunta ni anula, aunque lo pida en la dirección. A una ajena: «Esa venta no está en tus cuentas.»

Se mantienen los límites anteriores: aislamiento por rutas, botones de 48 puntos o más, letra de 14 o más, cobertura de 90 % y mutantes en 80 %.

## Ataques que cubre

De `ATAQUES.md`, «Vender y cobrar»: dos celulares anulan la misma venta a la vez. «Vendedores»: cobrar S/ 17.00, anular una hora después y quedarse el dinero, que deja quién, cuándo y cuánto (la 024 lo avisa); dos bodegas iguales, una con costos; ordenar por costo. «Acceso»: identificadores ajenos, también en `despues_de`, y enlaces.

Agrega: anular mientras se corrige, se recibe, se vende o cambia de forma el mismo producto; pasar a kilo y volver entre la venta y la anulación; dos líneas del mismo producto; anular una venta de antes de contar; reenviar una venta anulada con otra línea; `despues_de` de otro día; ventas en el mismo instante en el borde de una página; con SQL inyectado, devolver dos veces; anular ventas viejas para mover los días ya vistos: entra, y queda con su autor.

## Casos de oro que aplican

CO-01, CO-02 y CO-05, vendidos y luego anulados. CO-09, con la anulación en lugar de la venta. CO-07 es de la 011.

## Preguntas abiertas

Ninguna.

## Decisiones del equipo (2026-12-22, reversibles)

- **Anular necesita internet.** El usuario decidió que sin internet solo se vende, y al aprobar las correcciones de P8 aceptó «Anular» apagado sin señal. El «también en modo avión» del backlog vale para cobrar; se corrige al cerrar. Una cola de anulaciones haría creer que ya está anulada cuando otro celular todavía la ve.
- **Sin límite de tiempo.** Una devolución llega cuando llega. Queda quién y cuándo, y un tope dejaría cuentas malas sin arreglo.
- **No se deshace.** Se dice antes. Quien se equivoca vende otra vez, y esa venta es de hoy.
- **Sin motivo.** Es un toque más con el cliente delante y ningún requerimiento lo pide. Si el dueño lo echa de menos, es una columna nueva.
- **Vuelve al stock aunque alguien haya contado después**, y se avisa. Solo quien está ahí sabe si el producto volvió o nunca salió; RF-026 dice que vuelve.
- **Repetir se reconoce por persona y celular**, no por un número nuevo: el mismo celular no debe asustar a quien repite por mala señal, y otro no debe devolver el dinero por segunda vez.
- **Los dos ven todas las ventas.** La única restricción del vendedor son los costos. Quién hizo cada una es solo del dueño, según `01`.
- **Se devuelve el total que vale en las cuentas**, el del servidor. Si el celular había dicho otro, la venta ya está marcada y la 014 lo muestra.
- **Lo pasado puede cambiar**: un día ya mirado baja si se anula una venta suya. Es lo que pide RF-026.
