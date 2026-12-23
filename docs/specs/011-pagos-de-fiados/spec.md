# 011 · Pagos de fiados

Nivel: A · Estado: aprobada · Requerimientos: RF-026 (fiado), RF-032, RF-093, RF-096, RF-097, RF-061, RF-062 (pagos), RNF-03, RNF-05, RNF-09, HU-06; S5, S6; CO-06, CO-07; ADR 0002, 0005, 0007; `03b`

## Objetivo

Que quien debe pague todo o una parte y se sepa al céntimo cuánto queda; que el dueño arregle un pago mal anotado, y que anular un fiado corrija la deuda, sin que un pago se pierda, se repita o se reste de otra persona.

## Alcance

- Servidor: pagos, redondeos y anulaciones en `movimientos_cuenta`; dos rutas nuevas, registrar y anular un pago; y la de anular ventas acepta lo fiado.
- App: «Registrar pago», nueva; «Pago» con «Anular pago», una hoja sobre «Cuenta»; el saldo a favor en «Cuenta», «Fiados» y «Cobrar»; y anular una venta fiada desde «Venta» y «Venta lista».

## Fuera de alcance

- Recordar la deuda: 012. Efectivo recibido del día: 015. Decir quién recibió o anuló un pago: se guarda aquí, lo muestra la 024. Devolver en efectivo un saldo a favor o usarlo en una venta que no es fiada: no se hace (S6). Pagar sin internet: no se hace (RF-050). Imprimir un pago: nadie lo pidió. Unir dos cuentas de la misma persona: no se hace.

## Nivel de riesgo

1. Dinero o stock: sí, una deuda mal corregida.
2. Costos o datos ajenos: sí, dos rutas nuevas sobre deudas de personas.
3. Nadie lo notaría: sí, un pago restado dos veces, o el de otro.
4. Combinaciones: sí, dos celulares, cortes, redondeos y anulaciones en cualquier orden.

## Criterios de aceptación

Mensajes, reglas y tablas exactas: `contrato/valores.md`.

**Servidor**

- CA-1: Los 24 casos de la regla `pago` de `vectores/calculo.json` dan lo mismo en Rust y en TypeScript, y los 1 260 de antes no cambian.
- CA-2 (CO-06): Carmen se lleva 22.50 fiado, paga 10.00 en efectivo y se lleva 17.00: `deuda` 2250, 1250 y 2950.
- CA-3 (RF-096): La tabla de «Pagar», fila por fila y por la ruta. Con 8.50 en efectivo de 8.57 hay dos filas, −850 y −7; con Yape, una.
- CA-4: Repetir un pago da 200 y no resta otra vez. Veinte a la vez: un 201, diecinueve 200. Con otro monto, medio o cliente: 409 y ninguna deuda cambia. Cortado en cualquier momento y repetido: un pago entero, con su redondeo.
- CA-5: Dos de 15.00 a la vez contra 20.00: uno entra, el otro 409, y debe 5.00. 40 de 1.00 desde dos celulares contra 30.00: entran 30 y queda en 0.
- CA-6: Un pago mientras le fían a la misma persona: entran los dos y la deuda es la suma. Si al llegar ya no paga todo, no se redondea.
- CA-7: Un cliente o un pago ajeno o que no existe: 404, iguales. `0`, `-10`, `857` en efectivo: 422. Decimales, medio `fiado` o un campo de más: 400. Nada se guarda.
- CA-8 (RF-093): El dueño anula un pago y la deuda vuelve, con su redondeo. El pago sigue en la cuenta, con cuándo. Otra vez: 200. Veinte a la vez: un 201. Un vendedor: 403 y nada cambia.
- CA-9 (CO-07): con 24 leches, 24 gaseosas, 24 panes y 3 kilos de papa, Lucía se lleva CO-01 fiado y paga 10.00: debe 7.00. Anular la venta deja −1000 y el stock como estaba. Fiarle 12.00 deja 200.
- CA-10 (RF-097): La tabla «Qué redondeo se quita», fila por fila.
- CA-11: Anular un fiado cumple además CA-2 a CA-4 y CA-12 de la 009: se repite, choca, se corta y se resta de su día igual que otra venta. Repetido el envío de esa venta, la deuda no se mueve.
- CA-12: Una cuenta con 60 fiados, 60 pagos, redondeos y anulados llega en 50, 50 y 20, cada uno una vez, y sumada da `deuda`.
- CA-13: La base rechaza por sí sola lo que lista «Siempre cuadra», también con SQL inyectado como `mb_tienda`. `mb_plataforma` no lee nada. Borrar una bodega se lleva todo.
- CA-14: Después de **cada** prueba con base se comprueba lo de «Siempre cuadra», y hay una prueba de que cada descuadre nuevo la hace fallar.
- CA-15: 2 000 cuentas al azar, de 3 a 25 operaciones, dan lo mismo que una segunda implementación escrita en la prueba. Al anular todo, todas quedan en 0.
- CA-16: Un vendedor registra pagos y anula fiados igual que el dueño. Dos bodegas iguales, una con costos, reciben lo mismo. Anular una venta que no es fiada responde igual que en la 009, letra por letra.
- CA-17: Con un nombre y un celular reconocibles, se provocan 400, 401, 403, 404, 409, 422 y 503 en las rutas nuevas y al anular: no aparecen en lo que escribe el servidor, en un mensaje ni en la bitácora.
- CA-18: Con 5 000 clientes y 200 000 movimientos, 2 000 de ellos de una persona, pagar, anular y ver su cuenta toman 0.5 segundos o menos. Con la base congelada, 503 en 3 segundos. Migrar una base de la 010 no cambia ninguna fila.

**App**

- CA-19: Desde «Cuenta» son 3 toques para el total: «Registrar pago», «Todo» y «Anotar pago de S/ 29.50». A 360×640 con el teclado abierto se ven el monto, cuánto quedará y el botón.
- CA-20: El monto no viene elegido. Antes de confirmar se lee cuánto quedará y el redondeo, si hay. El botón dice el monto y la confirmación, el nombre. Los textos cumplen su tabla.
- CA-21: Sin respuesta se dice, y otro toque no anota dos veces. Al salir así, «Cuenta» lo dice y lleva a terminarlo con el mismo pago. Si la app muere, al abrir la cuenta el pago está o no está. Dos toques anotan uno.
- CA-22: Con un fiado de esa persona por enviar, primero se envía. Si no entra en 3 segundos, se puede pagar hasta lo que sabe el servidor, y la pantalla lo dice.
- CA-23: Sin internet, «Registrar pago» y «Anular pago» están apagados y dicen por qué; lo escrito sigue y se encienden solos.
- CA-24: Al anotar o anular, la deuda cambia en ese instante en todas las pantallas y no salta con la siguiente bajada.
- CA-25: «Cuenta» muestra fiados y pagos con su redondeo; lo anulado sigue, tachado. Tocar un fiado abre su venta; un pago, su hoja.
- CA-26: Dos toques rápidos en el mismo punto no anulan un pago: «No» queda donde estaba «Anular pago», y «Sí, anular» no responde en sus primeros 600 milisegundos.
- CA-27: El saldo a favor cumple su tabla en «Cuenta», «Fiados», «Cobrar» y «Venta registrada», no resta de «Te deben» y no ofrece «Registrar pago».
- CA-28: Una venta fiada se anula desde «Venta lista» y desde «Venta». Ninguna pantalla pide devolver dinero por ella, tampoco con 409, en la cola o no aceptada.
- CA-29: El papel de un fiado es el de `valores.md`, letra por letra.
- CA-30: Un enlace a «Registrar pago», con lo que sea en la dirección, no llena, no anota ni anula nada. No hay enlace que abra la hoja de un pago.
- CA-31: Después de «Salir», de `sesion_cerrada` o de entrar con otra bodega no queda ningún pago a medias, y una respuesta tardía se descarta. Los archivos del celular no cambian de forma: quien viene de la 010 sigue igual.

Se mantienen los límites anteriores: aislamiento por rutas, botones de 48 puntos o más, letra de 14 o más, cobertura de 90 % y mutantes en 80 %.

## Ataques que cubre

De `ATAQUES.md`, los cuatro de «Fiados y pagos». «Vendedores»: cobrar, anular después y quedarse el dinero, ahora con fiados; dos bodegas iguales, una con costos. «Acceso»: identificadores ajenos, enlaces y una función con permisos propios. «Cola»: la misma venta otra vez, ya anulada.

Agrega: el identificador de un fiado, o de un pago de otro cliente, como pago nuevo; anular un pago mientras se anula su venta, en los dos órdenes; pagar todo mientras llega un fiado atrasado; cambiar el monto tras una respuesta perdida; anular el mismo pago desde dos celulares; un vendedor que llama a la ruta del dueño, y si su 403 delata que el pago existe; juntar redondeos anulando y pagando muchas veces, para ver si alguien gana céntimos; un pago que se repite después de anulado; «Salir» con un pago sin respuesta; y, con SQL inyectado, un redondeo sin pago o una anulación por más.

## Casos de oro que aplican

CO-06 y CO-07, enteros.

## Preguntas abiertas

Ninguna.

## Decisiones del equipo (2026-12-23, reversibles)

- **En efectivo solo se anotan montos terminados en cero.** No hay monedas más chicas. Quien debe S/ 0.07 paga con Yape o lo suma a su próximo fiado.
- **También se paga con tarjeta**: son los mismos medios de una venta.
- **El redondeo lo decide el servidor con la deuda de ese momento.** Si mientras tanto le fiaron, no fue un pago total.
- **Se quita solo el redondeo del pago que cerró lo anulado.** Quitar todos los que hubo le cobraría a la persona céntimos perdonados hace meses; no quitarlo crea saldo a favor, y RF-097 lo prohíbe.
- **Un saldo a favor solo baja fiando.** Lo decidió el usuario (S6). La app nunca dice «devuelve» en un fiado.
- **No hay monto sugerido marcado.** Un pago total anotado por error borra una deuda; un toque más lo evita.
- **El vuelto se dice cuando escriben de más**, sin preguntar con cuánto paga: aquí casi siempre se entrega justo.
- **Se paga contra lo que sabe el servidor**, no contra la suma con lo que falta enviar.
- **Repetir la anulación de un pago da 200 desde cualquier celular del dueño.** No hay dinero que devolver, así que no hace falta asustar.
- **Anular un pago no pide motivo**, igual que una venta.
- **El papel ya no dice «Queda por pagar.»**: se puede imprimir después de que pagó.
