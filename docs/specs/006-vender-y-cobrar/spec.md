# 006 · Vender y cobrar

Nivel: A · Estado: aprobada (2026-12-22, por el orquestador; ver «Autonomía» en la skill) · Requerimientos: RF-020, RF-023 (sin fiado), RF-024, RF-025, RF-051 (parcial), RF-053, RF-090, RF-094 y RF-095 (por unidad), RF-062 (ventas), RNF-02, RNF-03, RNF-10, HU-01, HU-02; S5 a S8; ADR 0002, 0004 a 0008

## Objetivo

Atender en el mostrador: escanear varios productos seguidos, cobrar con pocos toques y saber cuánto vuelto dar. La venta queda guardada pase lo que pase con la señal.

## Alcance

- Servidor: `ventas` y `venta_lineas`, que solo se agregan, su fila en el libro de stock y una ruta, `PUT /v1/ventas/{venta_id}`.
- App: «Inicio» (P2), «Escanear» vendiendo (P3), «Venta actual» (P5), «Cobrar» (P6) y «Venta lista» (P8). Textos en `plan.md`, «Pantallas».
- El celular guarda cada venta antes de enviarla y la envía solo.
- Dos reglas de la 005 cambian: qué se dice de un producto sin contar y qué hace una llegada si estaba bajo cero.

## Fuera de alcance

- Por kilo, por monto y «Otro monto»: 008. Contar las que faltan enviar, 3 días, reloj atrasado y pausas crecientes: 007. Lista y anular: 009. Fiado: 010. WhatsApp: 012. Lista de ventas marcadas, límites de hora por sesión y vender tras un cierre: 014. «Hoy vendiste», ganancia y más vendidos: 015.

## Nivel de riesgo

1. Dinero o stock: sí, lo que se cobra y lo que queda.
2. Costos al vendedor: sí, cada línea guarda su costo y la ruta es de todos.
3. Nadie lo notaría: sí, una venta perdida o repetida.
4. Combinaciones: sí, varios celulares, cortes y repeticiones.

## Criterios de aceptación

Mensajes, topes y tablas exactas: `contrato/valores.md`.

**Servidor**

- CA-1: Los 209 casos de la regla `venta` de `vectores/calculo.json` dan lo mismo en Rust y en TypeScript. Vacía, más de 200 líneas, un total de S/ 0.00 o más de S/ 999999.99: sin resultado en Rust.
- CA-2 (CO-01 por unidad, CO-09): con 24 leches, 1 leche a 4.50, 3 gaseosas a 3.00 y 5 panes a 0.30, pagando con S/ 20, da 201 y total 1500. Quedan una venta, tres líneas, tres movimientos `venta` y 23 leches.
- CA-3: Repetirla da 200 y no cambia nada, aunque `reloj` sea otro. Veinte a la vez: un 201, diecinueve 200. El mismo identificador con otra línea, cantidad, precio, orden, pago, total u `hora`: 409 y queda la primera, intacta.
- CA-4 (CO-05): con costo 380 se vende 1 leche; llegan 10 por S/ 42.00; se venden 3. Las líneas guardan costo 380 y 1260, y quedan 16. Con la cuenta de `valores.md` se ganan S/ 0.70 y S/ 0.90. Sin costo conocido queda vacío. Una compra o un costo posterior no cambia ninguna línea.
- CA-5: Entra **marcada** la venta con otro total (vale el del servidor), otro precio, un producto que pasó a kilo u hora corregida, según la tabla «Marcas». Lo que pasó a kilo se cobra y no mueve stock.
- CA-6: No entra y no guarda nada: un producto ajeno o inexistente (404), algo fuera de tope o una venta en S/ 0.00 (422), un cuerpo que no cumple el contrato (400).
- CA-7 (CO-08): Arroz a 5.60, contado y con stock 0: vender 2 con Yape cobra S/ 11.20 y deja −2; llegan 10 y quedan 8. Hay 1 gaseosa y dos celulares la venden a la vez: entran las dos y queda −1. Corregir el stock mientras entra una venta de 2 nunca la pierde.
- CA-8: Con el celular adelantado 2 años, una venta de hace 10 minutos queda con la hora de hace 10 minutos y marcada. Nunca queda en el futuro. Una de las 04:59:59 UTC del día 23 es del 22 en Lima; una de las 05:00:00, del 23.
- CA-9: Después de **cada** prueba con base se comprueba lo de «Siempre cuadra» de `valores.md`; hay una prueba de que cada descuadre la hace fallar.
- CA-10: `mb_tienda` no puede cambiar ni borrar ventas o líneas, ni escribir cuándo llegaron; `mb_plataforma` no las lee. Ninguna respuesta de vender lleva costos, y dos bodegas iguales, una con costos y otra sin, reciben respuestas iguales. Un vendedor vende como el dueño.
- CA-11: Una venta de 200 líneas con los números más largos entra en 1 segundo o menos. Mientras una bodega envía 100 de esas a la vez, otra vende y cada venta le toma 1 segundo o menos. Lo mismo si lo que envía son llegadas, correcciones o productos.
- CA-12: Otro celular recibe el stock nuevo al bajar cambios. Vender no toca `edicion`, precio ni `contado`, y no escribe en la bitácora.
- CA-13: Migrar una base de la 005 no cambia nada de lo que hay, y borrar una bodega con ventas se lleva todo.
- CA-14: Con la base congelada, 503 en 3 segundos. Cortar el pedido en cualquier momento y repetirlo deja una sola venta completa.
- CA-31: Sin contar, se venden 14 (−14) y llegan 50: 201, stock 50 y contado; en el libro, `al_recibir` de +14 y la llegada de +50. Repetirla da 200 y no suma. Contado en −2, llegan 10 y quedan 8. Si una venta de 2 entra a la vez, queda en 50 o en 48, según cuál pase primero, y el stock es la suma de su libro.

**App**

- CA-15: La venta actual sobrevive a cerrar la app del todo. «Salir» la borra. Si entra otra bodega no la ve; si vuelve la misma tras `sesion_cerrada`, sigue ahí.
- CA-16: Escanear suma 1 y se nota sin sonido. La misma etiqueta quieta ante la cámara, o dos juntas, suman 1 cada una; retirada 1 segundo y vuelta a mostrar, suma otro.
- CA-17: Un código que no existe o un producto por kilo no entra ni toca la venta, y se dice por qué. Tocar la tarjeta verde abre su detalle, y volver sigue escaneando.
- CA-18: Se cambia la cantidad con «−», «+» o escribiéndola; en 1, «−» quita la línea. «Vaciar» pregunta antes. Pasar un tope no agrega y lo dice.
- CA-19: Si cambia un precio con la venta abierta, el total no se mueve solo: la línea lo avisa y la persona decide. Si pasó a kilo, hay que quitarlo para cobrar.
- CA-20: El aviso de stock cumple su tabla, no pide ningún toque y nunca sale en un producto sin contar.
- CA-21: «Cobrar» abre en efectivo y «Justo». Los billetes son los de la tabla. «Otro» acepta un monto; si falta dinero, dice cuánto y no deja confirmar. Yape o Plin y tarjeta cobran el monto exacto. El redondeo se ve si lo hay.
- CA-22: Un total de S/ 0.05 en efectivo no se puede confirmar y ofrece otro medio; con Yape se cobra S/ 0.05.
- CA-23: Con 3 productos escaneados, de «Escanear» a «Venta registrada» hay 3 toques, y uno más vuelve a la cámara. Dos toques seguidos en «Confirmar venta» guardan una.
- CA-24: Si la app muere tras cualquier operación de `ventas.db`, al abrirla la venta está a medias o confirmada, nunca las dos ni ninguna; y el servidor la recibe una vez.
- CA-25: Sin internet, o sin respuesta, «Venta registrada» y el vuelto salen igual. La venta se envía sola al volver la señal con la app abierta, o al abrirla: primero las que nunca fallaron, de la más antigua a la más nueva.
- CA-26: Las ventas por enviar sobreviven a «Salir» y a `sesion_cerrada`, y solo se envían con una sesión de su bodega. «Salir» con alguna pendiente avisa antes.
- CA-27: El stock baja en el celular al confirmar y no salta al llegar la respuesta. Si otro celular vendió, queda el del servidor. Con 46 en el servidor y una venta de 2 por enviar se ve 44; al contar 40, esa venta se envía primero y queda en 40. Si no logra guardarse, la corrección no se envía y la hoja lo dice. Si ya había entrado sin que el celular lo supiera, también queda lo que se contó.
- CA-28: Una venta que el servidor no acepta sigue guardada, no frena a las demás y se avisa en «Inicio».
- CA-29: «Inicio» y la barra tienen solo lo del plan, y todo lo que se toca hace algo. Se ve bien con una venta hecha y otra a medias.
- CA-30: Nada de costos en `ventas.db`. Un enlace a «Cobrar» o «Venta lista» sin venta lleva a «Inicio».
- CA-32: Una venta que da siempre 503 no frena a las demás: con siete en cola y la primera trabada, llegan las otras seis en el primer recorrido. Con las dos primeras trabadas, llegan las otras cinco en el segundo. Sin red se intenta una sola.
- CA-33: Con una venta sin cambios desde hace 3 horas o más, «Inicio» y «Escanear» muestran solo la pregunta de `valores.md`, y nada se agrega hasta responder. A las 2 h 59 min no sale. Cerrar la app no la evita ni la borra. «Seguir con esta venta» deja las líneas igual; «Empezar otra» la vacía.
- CA-34: Un producto sin contar dice «Sin contar», en gris, también en −14: en lista, escáner, detalle y hojas. No sale en rojo ni lleva la nota de «Vendiste más». «Faltan registrar 2» sale solo si está contado.

Se mantienen los límites anteriores: aislamiento por rutas, tamaños de botón y letra, mutantes en 80 %.

## Ataques que cubre

De `ATAQUES.md`, «Vender y cobrar»: cantidades −3 y 999 999 999, total enviado de S/ 1.00 y efectivo de S/ 0.05. «Stock y costo»: última gaseosa y corregir mientras se vende. «Cola»: la misma venta dos veces y con otro total, reloj 2 años adelantado, y leche a 4.50 que subió a 5.00. «Vendedores»: vender a 0.50 y reponer el precio deja la venta a 0.50 con su autor, y revisar lo que recibe y guarda el celular. «Acceso»: identificadores ajenos y enlaces.

Agrega: mil lecturas por segundo de dos etiquetas juntas; repetir con otro `reloj`; morir entre guardar y enviar; una bodega con 100 ventas grandes a la vez frente a otra; un producto que pasa a kilo con ventas en camino; cambiar de cuenta con ventas por enviar; una venta que el servidor nunca puede guardar; y recibir, vender y repetir a la vez en uno sin contar y bajo cero.

## Casos de oro que aplican

CO-01 (lo que es por unidad: S/ 15.00 y vuelto S/ 5.00), CO-05, CO-08 y CO-09. De CO-02, el redondeo: 2.37 cobra 2.30 en efectivo y 2.37 con Yape.

## Preguntas abiertas

Ninguna.

## Decisiones del equipo (2026-12-22, reversibles)

- **El precio de una línea es el que tenía al agregarla.** Seguir al catálogo cambiaría el total después de decírselo al cliente.
- **Escanear siempre vende.** Un botón para elegir entre ver y vender se olvidaría en el modo equivocado. Para solo mirar un precio está «Quitar uno» en la misma tarjeta.
- **Sin contar es siempre «Sin contar», en gris**, aunque esté bajo cero (cambia la 005): quien empieza vende sin contar, y vería toda su lista en rojo. Tampoco avisa al vender.
- **Lo que llega a uno sin contar y bajo cero parte de 0** (cambia la 005): quien anotó 50 no puede leer «Ahora hay 36». CO-08 sigue igual, porque ese arroz está contado.
- **Una venta a medias de hace 3 horas o más pregunta antes de seguir**: un precio que alguien solo miró se le cobraría a otro cliente. No se borra sola, porque pudo cobrarse sin confirmar.
- **Una venta trabada no frena a las demás**: dos fallos seguidos del servidor terminan el recorrido, y las que fallaron van al final del siguiente. Sin eso último, dos trabadas al inicio frenarían todo para siempre.
- **Sin internet ya se vende**: guardar antes de enviar lo da gratis, y prohibirlo sería trabajo de más.
- **Lo que pasó de unidad a kilo entra sin mover stock.** Se cobró, y su stock por unidad ya no existe.
- **«Efectivo» y «Justo» vienen elegidos**: es lo más rápido.
- **No se anotan ventas en la bitácora**: la propia venta dice quién, cuándo y desde qué celular, y no se puede borrar.
- **«Inicio» muestra la última venta**, para que quien cerró la app sin ver «Venta registrada» no la cobre dos veces.
- **«Sin código de barras» son los productos con código creado por la app.** No hace falta que nadie los elija.
- Se cuentan productos distintos, no unidades: «3 productos», como en P8.
- La hora que vale se calcula desde ahora; la 014 solo ajusta sus límites.
