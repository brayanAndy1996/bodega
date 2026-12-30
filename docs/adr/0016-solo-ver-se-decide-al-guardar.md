# ADR 0016 · «Solo ver» se decide al guardar

Estado: aceptado · 2026-12-30, construido en la spec 022. Precisa los ADR 0006, 0007 y 0014; no los cambia.

## Contexto

Pasada la gracia, una bodega mira y no anota (RF-005). Hay 14 operaciones que guardan, y vendrán más. Una venta que ya ocurrió no se pierde (RF-087). El reloj del celular no es de fiar, y el administrador puede deshacer un pago.

## Opciones

- **Dónde se frena**: en cada ruta; con una regla en la base; o en el único lugar por donde pasa todo lo que se guarda, `Escritura::confirmar`.
- **Desde cuándo**: sumar días al leer; o una columna que calcula la base.
- **Quién lo dice en el celular**: la fecha guardada y su reloj; o lo último que contestó el servidor.
- **Qué hace la venta que llega**: rechazarla, aceptarla siempre, o usar los 3 días del cierre de una sesión.

## Decisión

- **`confirmar` no guarda en «Solo ver»**, y dice 403. Tomar el candado ya trae el dato, sin otra consulta. Una ruta nueva queda frenada sin que nadie se acuerde. Quien sí puede lo pide con otro nombre: vender y «ya revisé».
- **Va al final y no al principio**: así, repetir lo que ya había entrado contesta 200, y la app no cree que se perdió.
- **`bodegas.solo_ver_desde`** la calcula la base: el fin de la gracia, o la última vez que se movió el plan si fue después. Sin lo segundo, deshacer un pago dejaría fuera ventas hechas con derecho.
- **Qué hora vale**: la de empezar a guardar (`now()`), así que lo que empezó antes de la medianoche todavía entra. `solo_ver_desde` se lee ya con el candado, por si se activó mientras esperaba.
- **El celular obedece al servidor**: la lista de productos, que baja cada 30 segundos, trae `solo_ver`, y se guarda. Mientras envía la cola lo pregunta aparte: si no, quien ya activó seguía bloqueado hasta que saliera toda.
- **Las ventas**: 3 días para hacerlas, con su marca propia. Con 2 500 marcadas desde que empezó, las que llevarían la marca esperan en el celular.

## Consecuencias

- Los días de gracia están en dos lugares, `dominio` y esa columna: una prueba los compara. Cambiarlos pide una migración.
- Quien no tiene internet cuando vence vende hasta 3 días más. Es S2, ya aceptado.
- Quien activa estando sin internet espera a tener conexión.
- Una app alterada que dice la hora de verdad puede vender hasta 2 500 veces, todo marcado. **Si miente y dice que vendió antes de vencer, vende sin marca y sin tope.** Se acepta, como en la 014: marcar lo que llega tarde le diría algo falso a quien de verdad vendió antes y estuvo días sin señal. Solo le sirve para vender: no anota productos, mercadería, clientes ni pagos.
- Lo que usa el rol de plataforma (PIN, celulares, panel) no pasa por `confirmar`: por eso sigue, y es lo que se quería.
- Si el reloj del servidor se adelanta, todas las bodegas pasan a «Solo ver»: se vigila en publicación.
