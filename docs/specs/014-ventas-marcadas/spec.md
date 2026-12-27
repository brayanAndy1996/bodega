# 014 · Ventas marcadas

Nivel: A · Estado: aprobada · Requerimientos: RF-087, RF-088, RF-091, RF-006 (la regla; el bloqueo llega con la 022), RF-053, RF-061, RNF-03, RNF-05, RNF-09; S2, S4; ADR 0005, 0006 y 0008

## Objetivo

Que lo vendido en un celular al que se le cerró la sesión llegue a las cuentas una sola vez y en su día, y que el dueño vea cada venta rara, con su motivo y qué hacer.

## Alcance

- Servidor: vender acepta una sesión cerrada, la hora se limita a la sesión en que se vendió, dos marcas nuevas y dos rutas del dueño: ver las marcadas y decir que ya las revisó.
- App: «Ventas por revisar», nueva, desde «Inicio» y «Ventas»; «Ingreso» entrega lo que falta enviar y lo dice; «Ventas por enviar» se abre también sin sesión.

## Fuera de alcance

- Bloquear por falta de pago: 022, con la regla de aquí. Retirar vendedores: 023. Quién vendió y desde qué celular: 024. Producto oculto o cliente anonimizado: 026. Anular con la sesión cerrada: no se hace. Corregir una venta marcada: se anula y se vende otra vez (009).

## Nivel de riesgo

1. Dinero o stock: sí, una venta perdida, repetida o en otro día.
2. Datos ajenos: sí, un token cerrado vuelve a servir para algo, y son dos rutas nuevas.
3. Nadie lo notaría: sí.
4. Combinaciones: sí, relojes, cierres, reingresos y dos celulares.

## Criterios de aceptación

Reglas, tablas y textos exactos: `contrato/valores.md`.

**Servidor**

- CA-1 (RF-088): La tabla «Qué hora vale», fila por fila, en `dominio` y por la ruta. La original se guarda siempre.
- CA-2 (RF-087): La tabla «Tras un cierre», fila por fila y con los cinco motivos. Si el celular corrigió su hora hacia atrás antes de enviar, no hay plazo. Con 422 no se guarda nada, y repetir una que ya entró da 200 aunque el plazo haya pasado.
- CA-3 (S4): En Básico, un celular ya cerrado con 6 ventas las entrega: seis 201, y repetidas, seis 200. El stock baja una vez.
- CA-4: Un vendedor retirado con 8 ventas: entran las 8, marcadas y a su nombre.
- CA-5: Con el token cerrado, vender responde `productos: []` y, en un fiado, sin `cliente`; la deuda sube igual. Las demás rutas de `openapi.json` dan 401, y nada cambia.
- CA-6: Después de cambiar el PIN, el token de antes ya no entrega: 401. Tampoco uno sin uso en 90 días.
- CA-7: Al volver a entrar en el mismo celular, lo de antes entra con su hora, a nombre de quien vendió, aunque ahora entre otra persona. Lo hecho entre el cierre y el ingreso va marcado, menos en los 5 minutos de antes de entrar. No cuenta una sesión de otro celular o de otra bodega, ni la de un ingreso que llegó tarde y se cerró (013), si otra seguía abierta.
- CA-8: Cerrar un celular mientras 20 ventas suyas esperan su turno: entran las 20, una vez cada una.
- CA-9: Quedan marcadas `llego_tras_contar` 2 leches vendidas a las 9:00, contadas en 40 a las 10:00 desde otro celular y llegadas a las 11:00: quedan 38. No se marcan si se contó 5 minutos después o menos, si solo llegó mercadería, ni «Otro monto».
- CA-10 (RF-091): La lista trae cada marca con lo que dice «Marcas», en su orden, y ninguna venta sin marca. 45 marcadas llegan en 20, 20 y 5, cada una una vez, aunque entre otra en medio.
- CA-11: Con 3 nuevas, revisar hasta la que vio deja 0. Si llegó otra antes de tocar, queda 1. Repetirlo o enviar un `hasta` menor no cambia nada; uno enorme no esconde la siguiente.
- CA-12: Un vendedor recibe 403 en las dos rutas. Una venta ajena en `despues_de`: 404, igual que una que no existe. Ninguna respuesta lleva costos, quién vendió ni desde qué celular.
- CA-13: La base rechaza una marca que no conoce, `tras_un_cierre` sin `cierre` y `cierre` sin ella. `mb_tienda` sigue sin leer `sesiones`. «Siempre cuadra» incluye las dos marcas nuevas, y hay una prueba de que un descuadre la hace fallar.
- CA-14: Con 200 000 ventas, 20 000 marcadas y 50 000 sesiones en un celular, listar, revisar y vender una atrasada toman 0.5 segundos o menos. Con la base congelada, 503 en 3 segundos.
- CA-15: Migrar una base de la 013 no cambia ninguna fila, y las ya marcadas salen como nuevas.

**App**

- CA-16: Cerrado por el servidor con 6 ventas en cola, «Ingreso» las envía sin escribir el PIN y dice cada estado de su tabla. Al abrir la app sin sesión, o tras «Salir», la bienvenida hace lo mismo.
- CA-17: Si la app muere tras cualquier envío, o la persona entra mientras se entregan, cada venta entra una vez.
- CA-18: Con 401 no se pierde ninguna: siguen en el celular, «Ingreso» lo dice, y salen al volver a entrar. Lo mismo si se perdió el pase de su bodega. Con otra bodega abierta, «Ajustes» y «Ventas por enviar» dicen que esperan. Si algo no se pudo leer, se dice.
- CA-19: Fuera de plazo quedan en «no aceptadas», con el mensaje del servidor, y se abren desde «Ingreso» con sus líneas. Sin sesión no se ve nada más de la bodega.
- CA-20: Un rechazo con un código desconocido queda en «no aceptadas» con su mensaje. Un 503 o una página web, no.
- CA-21: «Inicio» avisa solo si hay nuevas; «Ventas», si hay alguna. A un vendedor, nada.
- CA-22: «Ventas por revisar» dice cada motivo con los textos de su tabla, también con varios productos y anulada. Tocar una abre «Venta», y volver regresa al mismo lugar. Con 45, trae más al bajar.
- CA-23: «Ya revisé las 3» las pasa abajo y quita el aviso de «Inicio». Dos toques hacen un pedido. Sin respuesta lo dice, y repetir sirve. Sin internet, el botón está apagado y se dice por qué.
- CA-24: Una rechazada porque ya estaba en las cuentas no pide anotarla en el cuaderno ni suma en «no entraron».
- CA-25: Un enlace a «Ventas por revisar» no revisa nada, y ninguna dirección lleva un token.
- CA-26: Al actualizar la app con la sesión abierta y ventas en cola, y cerrarla después desde otro celular, se entregan igual.

Se mantienen los límites anteriores: aislamiento por rutas, botones de 48 puntos o más, letra de 14 o más, cobertura de 90 % y mutantes en 80 %.

## Ataques que cubre

De «Cola sin internet»: la misma venta dos veces a la vez y con otro total; el celular 2 años adelantado; la hora atrasada 2 días; la venta del domingo y la del martes, con un cierre en lugar del bloqueo por pago; el retirado con 8; cerrar y abrir la app en cada venta después de 3 días; y el código que la app no conoce. De «Acceso»: el celular de Básico, ya cerrado, con 6 ventas.

Agrega: recorrer todas las rutas con un token cerrado; adivinar con él qué ventas o productos existen; inventar ventas «de antes» desde un celular robado; `hora` y `reloj` elegidos para caer en la sesión de otra persona; copiar el `dispositivo` de otro celular; cerrar y volver a entrar mientras se entrega; un ingreso descartado en medio de la sesión buena; `hasta` de 9 trillones; cambiar el PIN en medio de la entrega; y miles de marcadas para tapar una.

## Casos de oro y preguntas abiertas

CO-09, con el token cerrado. CO-10, y después un conteo. Preguntas, ninguna.

## Decisiones del equipo (2026-12-23, reversibles)

- **El celular cerrado entrega con el token que ya tiene**, sin PIN: quien fue retirado no podría volver a entrar, y en Básico entrar cerraría al otro.
- **Cambiar el PIN corta también esa entrega.** Es la salida del dueño ante un robo, y la app ya se lo ofrece al cerrar. Un celular propio entrega lo suyo al volver a entrar.
- **Lo que llega de un celular al que el dueño le quitó el acceso va siempre marcado**, aunque diga que es de antes y lo envíe con una sesión de la que ya había salido: solo lo dice ese celular.
- **Robar un celular y tocar «Salir» antes de que el dueño mire no deja marca** (`plan.md`, «Riesgos»): aceptado, y cambiar el PIN lo corta.
- **No se rechaza por llegar tarde, sino por hacerse tarde.** Con la sesión abierta no hay plazo: el límite que vale lo pone el cierre.
- **El dueño revisa todas de una vez**, y siguen en la lista. Una por una serían cien toques tras un cambio de precio con otro celular sin señal.
- **`llego_tras_contar` se guarda como marca**, y no se calcula al mirar como proponía la 007: la lista tendría que recorrer todas las ventas.
- **«Ventas por enviar» se abre sin sesión.** Muestra solo lo vendido en ese celular, y quien fue retirado necesita anotarlo.
