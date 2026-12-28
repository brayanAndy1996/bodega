# 022 · Suscripción

Nivel: B · Estado: aprobada · Requerimientos: RF-004, RF-005, RF-006, RF-087, RF-091, RF-102 (lo que se ve), RNF-03, RNF-05, RNF-09; S1, S2, S10; ADR 0006, 0007, 0014 y 0016

## Objetivo

Que el dueño sepa qué plan tiene y hasta cuándo, y que sin plan se mire todo y no se anote nada, sin perder una venta.

## Alcance

- Servidor: «Mi plan» del dueño, y «Solo ver» en todo lo que guarda.
- App: «Mi plan», nueva; avisos en «Inicio»; y «Solo ver» en cada pantalla.

## Fuera de alcance

- Cobrar, precios, pasarela: no hay. Activar: 020. Vendedores al bajar de plan: 023. Descargar: 025. Borrar la cuenta: 027.
- Notificaciones con la app cerrada.

## Nivel de riesgo

1. Dinero, stock o deuda: no se calcula nada; sí cambia qué venta entra. Por eso lleva ataque y mutantes.
2. Datos ajenos: no. Una bodega lee su propia fila, con el envoltorio.
3. Nadie lo notaría: sí, una venta rechazada de más.
4. Combinaciones: sí: relojes, colas, activar y deshacer.

## Criterios de aceptación

Reglas, tablas y textos exactos: `contrato/valores.md`.

**Servidor**

- CA-1 (RF-004): `MiSuscripcion`, fila por fila, a las 23:59:59 y a las 00:00:00. Un vendedor: 403. No lleva montos ni pagos.
- CA-2 (RF-005): Con la bodega en «Solo ver», las 14 operaciones de «No entra» dan 403 `solo_ver` y no cambia ninguna fila ni archivo, con dueño o vendedor. Lo demás sigue.
- CA-3: Toda operación que escribe está en una fila de esa tabla.
- CA-4: Un pago de S/ 10.00 que entró antes de vencer, repetido después: 200, una sola vez. Uno nuevo: 403.
- CA-5 (RF-087): «Ventas que llegan», fila por fila, en `dominio` y por la ruta.
- CA-6 (RF-006): Con 6 ventas del 11 y 3 del 12 a las 10:00 a. m. por enviar, entran las 9, y solo 3 marcadas. Con el token cerrado, igual.
- CA-7: Un celular cerrado y una bodega en «Solo ver» a la vez: basta que una regla rechace, y las dos marcas pueden ir juntas.
- CA-8: La venta marcada 2 501 recibe 429 y no se guarda. Al activar, entra sin que nadie la toque.
- CA-9: Al activar, lo que daba 403 da 201 en el pedido siguiente. Veinte ventas en la fila mientras se activa: entran todas una vez.
- CA-10: «Desde cuándo», fila por fila. Deshacer el 20 un pago del 12 no rechaza ninguna venta del 12 al 20.
- CA-11: `mb_tienda` y `mb_plataforma` no pueden escribir `suscripcion_en` ni `solo_ver_desde`.
- CA-12: Con una bodega en «Solo ver», otra vende igual, también a la vez.
- CA-13: Migrar una base de la 021 no cambia ninguna otra columna. Guardar una venta y bajar la lista siguen en 0.5 segundos o menos.

**App**

- CA-14: «La app en «Solo ver»», las dos tablas, fila por fila.
- CA-15: Con el celular adelantado o atrasado 2 años, nada se bloquea, se desbloquea ni avisa distinto.
- CA-16: Vencida con una venta a medias: se cobra, entra una vez, y la siguiente no empieza.
- CA-17: Cerrar la app y abrirla sin internet no desbloquea. Al activar, «Inicio» vuelve en 30 segundos o menos, y lo que esperaba sale solo.
- CA-18: «Avisos antes de vencer», fila por fila. Ninguno en «Escanear», «Venta actual» ni «Cobrar», ni a quien no es dueño.
- CA-19: «Textos», fila por fila. Ninguno lleva un precio, una cuenta ni «paga».
- CA-20: «Mi plan» cambia al activar otro, sin cerrar la app.
- CA-21: Al entrar otra cuenta no queda nada del plan anterior, tampoco por una respuesta tardía.
- CA-22: A 360 × 640, la tarjeta se ve con sus botones sin desplazar.

Siguen los límites anteriores.

## Ataques que cubre

De `ATAQUES.md`: la bodega que se bloquea el lunes, con una venta del domingo y otra del martes.

Agrega: atrasar el celular para seguir vendiendo; apagar el internet antes de vencer; una app alterada que corrige su reloj en cada venta; guardar algo por una ruta olvidada; deshacer un pago con ventas en la cola; vencer mientras 20 ventas hacen fila; un vendedor que busca el plan; un enlace a «Mi plan».

## Casos de oro y preguntas para el usuario

Ningún CO aplica. Ninguna bloquea; tras la raya, lo que vale mientras tanto.

1. **¿Cuánto cuesta cada plan?** — La app no dice precios.
2. **Reglas de Google Play, antes de publicar.** Google pide su propio cobro a los programas para negocios que se pagan en la app, y no deja llevar a pagar por fuera. Sí admite una app donde no se compra nada. ¿Basta con lo nuestro? Conviene consultarlo. Apple es parecido. — Sin precios ni «paga». Quizá haya que quitar el botón de WhatsApp.
3. **¿Se cobra un fiado en «Solo ver»?** — No: aprobaste «ver y descargar, nada más».
4. **¿Cuánto se guardan los datos de quien no renueva?** — Todo, sin plazo. También es consulta legal.
5. **¿Y si un cliente pide corregir sus datos?** Consulta legal. — Espera; anonimizar y entregar (026) sí se podrá.

## Decisiones del equipo (2026-12-28, reversibles)

- **Solo el servidor dice si está en «Solo ver»**; el reloj del celular, nunca.
- **Lo que llega tras activar no se marca.**
- **Se avisa 5 días antes.**
- **Lo que protege la cuenta no mira el plan**: PIN, celulares y salir.
