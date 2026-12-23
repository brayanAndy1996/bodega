# 010 · Fiar

Nivel: A · Estado: aprobada · Requerimientos: RF-023 (fiado), RF-030, RF-031, RF-108, RF-050 y RF-053 (fiando), RF-061, RF-107 (que la venta entre), RF-118, RNF-03, RNF-05, RNF-09, HU-06; S3, S5; CO-06 (sin el pago); ADR 0002, 0005 a 0007; `03b`

## Objetivo

Fiarle a alguien conocido en tres toques, también sin internet, sin equivocarse de persona, y saber cuánto debe cada uno sin que la deuda se pierda, se repita o la vea quien no debe.

## Alcance

- Servidor: `clientes` y el libro `movimientos_cuenta`, el medio `fiado` en la ruta de vender, y cuatro rutas: listar, crear, corregir y ver la cuenta.
- App: «Fiado» y «¿A quién le fías?» en «Cobrar» (P7); «Fiados» (P14), «Cuenta» (P15) y «Cliente nuevo», nuevas; la pestaña «Fiados»; y lo fiado en «Venta lista», «Inicio», «Ventas», «Venta», «Ventas por enviar» y el papel.

## Fuera de alcance

- Pagos, saldo a favor y anular un fiado: 011. Recordar la deuda y enviar el detalle: 012. Decir quién fió: 024. Ocultar, anonimizar y entregar los datos de un cliente: 026. Fiar a alguien nuevo sin internet: no se hace (S3).

## Nivel de riesgo

1. Dinero o stock: sí, una deuda mal guardada.
2. Costos o datos ajenos: sí, nombres, celulares y deudas de personas.
3. Nadie lo notaría: sí, un fiado repetido o en la cuenta de otro.
4. Combinaciones: sí, dos celulares, cortes y ventas atrasadas.

## Criterios de aceptación

Mensajes, reglas y tablas exactas: `contrato/valores.md`.

**Servidor**

- CA-1: Los 5 casos nuevos de `vectores/calculo.json` dan lo mismo en Rust y en TypeScript, y los 1 255 de antes no cambian. Un fiado de 2.37 cobra 2.37.
- CA-2 (CO-06): Carmen no debe. Fiarle 5 leches a 4.50 da 201 y `deuda` 2250; fiarle CO-01, 1700, la deja en 3950. El stock baja como en cualquier venta. Hay dos filas `fiado`, cada una unida a su venta.
- CA-3: Repetirla da 200 y no suma. Veinte a la vez: un 201, diecinueve 200 y una sola deuda. El mismo identificador con otro cliente, u otro medio: 409, y ninguna deuda cambia.
- CA-4: Dos celulares le fían 40 ventas de S/ 1.00 a la vez a la misma persona: debe S/ 40.00 más. Cortada en cualquier momento y repetida: una venta con su fila, o ninguna de las dos.
- CA-5: Una de hace dos días que llega hoy entra en su día, suma a la deuda y sale en su lugar de la cuenta. Con otro total declarado, la deuda sube el del servidor y la venta queda marcada.
- CA-6: Un cliente ajeno o que no existe: 404, iguales, y no se guarda nada. Un fiado sin cliente o con `paga_con`: 400. Si corrigieron al cliente después de vender, entra y la respuesta trae el nombre de ahora.
- CA-7: Crear y corregir cumplen sus tablas de `valores.md`. Repetir un pedido no crea otro. Corregir con una `edicion` vieja da 409 y no pisa nada; un vendedor recibe 403.
- CA-8: Los cambios bajan por `version`, de 200 en 200, sin perder ni repetir. Otro celular ve la deuda nueva en 30 segundos.
- CA-9: Una cuenta de 120 movimientos, 10 en el mismo instante, llega en 50, 50 y 20, cada uno una vez, aunque entre una venta atrasada en medio.
- CA-10: `mb_tienda` no puede escribir `deuda` ni `ultima_vez`, cambiar ni borrar el libro, borrar un cliente ni usar `mover_deuda`; `mb_plataforma` no lee ninguna de las dos tablas. La base rechaza por sí sola lo que lista «Siempre cuadra». Borrar una bodega se lleva todo.
- CA-11: Después de **cada** prueba con base se comprueba lo de «Siempre cuadra», y hay una prueba de que cada descuadre nuevo la hace fallar.
- CA-12: Anular un fiado da 409 `fiado_no_se_anula`; no cambian la venta, el stock ni la deuda. Una venta pagada se sigue anulando igual.
- CA-13: Con un cliente de nombre y celular reconocibles, se provocan 400, 401, 403, 404, 409, 422 y 503 en las rutas nuevas y al vender: ninguno aparece en lo que escribe el servidor, en un mensaje ni en la bitácora.
- CA-14: Un vendedor crea, fía y ve las deudas igual que el dueño. Dos bodegas iguales, una con costos y otra sin, reciben lo mismo. Una venta que no es fiada responde igual que en la 009.
- CA-15: Con 5 000 clientes y 200 000 movimientos, cualquier página y fiar toman 0.5 segundos o menos. Con la base congelada, 503 en 3 segundos. Migrar una base de la 009 no cambia ninguna fila.

**App**

- CA-16: Desde «Cobrar» son 3 toques: «Fiado», la persona y «Fiar S/ 17.00 a Sra. Carmen». En 360×640 se ven sin desplazar los cuatro medios, dos personas, lo que deberá la elegida y el botón.
- CA-17: Nadie viene elegido. El botón y «Venta registrada» dicen el nombre. Mientras la pantalla está abierta, la lista no se mueve, aunque llegue una bajada. Dos con el mismo nombre se distinguen.
- CA-18: Antes de confirmar se lee lo que ya debe y lo que deberá. No hay tope.
- CA-19: Con 5 000 clientes, buscar por palabras sin tildes o por 3 cifras del celular encuentra a la persona, y ninguna lista los pinta todos.
- CA-20: «Cliente nuevo» desde «Cobrar» vuelve con la persona elegida y la venta igual. Sin respuesta, tocar otra vez crea uno solo. Con un nombre o un celular que ya está, no guarda: lo dice y ofrece a esa persona.
- CA-21: Sin internet se fía a los ya guardados y se dice de cuándo son las deudas. «+ Cliente nuevo» está apagado con «Necesita internet»; la venta a medias no se pierde, y al volver la señal se enciende solo.
- CA-22: La deuda que se ve cumple su tabla en todas las pantallas: 12.50 y 17.00 por enviar son 29.50, y no salta al llegar la respuesta. Un fiado no aceptado no suma, sigue a la vista y no frena a los demás.
- CA-23: «Fiados», con 29.50, 8.50, 8.20 y 0, dice S/ 46.20 y los ordena así. Funciona sin internet.
- CA-24: «Cuenta» muestra primero lo por enviar y luego sus movimientos, y trae más al bajar. Tocar uno abre esa venta, y volver regresa a la cuenta. Un fiado que está en los dos lados sale una vez. Sin internet, dice la deuda y que los movimientos necesitan internet.
- CA-25: Corregir un nombre se ve enseguida en todas las pantallas. Con 409, lo escrito sigue ahí y guardar otra vez lo deja.
- CA-26: Después de «Salir», de `sesion_cerrada` o de entrar con otra bodega, ningún archivo de la app contiene un nombre, un celular ni una deuda. Los fiados por enviar siguen, se envían una vez al volver a entrar y otra vez dicen a quién.
- CA-27: En `ventas.db` hay un `cliente_id` y nunca un nombre. La app no permite copias en la cuenta de Google. Una lista o una cuenta que llega tarde de otra sesión se descarta.
- CA-28: Si la app muere tras cualquier operación de `ventas.db`, el fiado está a medias o confirmado, nunca los dos, y entra una vez. Dos toques en «Fiar» guardan uno.
- CA-29: Un enlace a «Cobrar», «Cuenta» o «Cliente nuevo», con lo que sea en la dirección, no elige, no llena ni guarda nada. A una cuenta ajena: «Ese cliente no está en tu bodega.» Ningún nombre viaja en una dirección.
- CA-30: Un fiado no ofrece «Anular venta» y dice por qué. No es «Yape o Plin» en ninguna pantalla.
- CA-31: El papel de un fiado es el de `valores.md`, letra por letra: sin nombre ni deuda.
- CA-32: La barra tiene «Fiados», y «Escanear» sigue al centro.
- CA-33: Al actualizar desde la app anterior siguen la venta a medias, la cola y el catálogo, y los clientes bajan solos.

Se mantienen los límites anteriores: aislamiento por rutas, botones de 48 puntos o más, letra de 14 o más, cobertura de 90 % y mutantes en 80 %.

## Ataques que cubre

De `ATAQUES.md`: los cuatro de «Fiados y pagos» son de la 011. «Acceso»: identificadores ajenos, marcas invisibles en el nombre, enlaces, y función con permisos propios desde una tabla temporal. «Cola»: la misma venta dos veces y con un dato cambiado, y una respuesta con el identificador de otra. «Vendedores»: dos bodegas iguales, una con costos. «Panel»: pedir clientes o deudas.

Agrega: repetir una venta a nombre de otro cliente; buscar el nombre de una persona, byte por byte, en los archivos del celular después de salir; una bajada que reordena la lista bajo el dedo; «Salir» con los clientes a medio bajar; la respuesta de una venta con otro cliente; corregir a la vez desde dos celulares; dos celulares que crean a la misma persona; provocar un error de la base con un nombre dentro; con SQL inyectado, bajar una deuda sin dejar fila; y fiar por una suma enorme a quien no la debe, que entra y queda con su autor.

## Casos de oro que aplican

CO-06 sin su pago: 22.50 y luego 39.50. Entero, y CO-07, en la 011. CO-09, con un fiado.

## Preguntas abiertas

Ninguna.

## Decisiones del equipo (2026-12-23, reversibles)

- **Sin tope de deuda.** Se muestra lo que debe y lo que deberá. Un tope pide un número por persona que ningún requerimiento menciona; es una columna si lo piden.
- **Nadie viene elegido y no hay otra pregunta.** El nombre está en el botón: preguntar «¿seguro?» en cada fiado se contesta sin leer.
- **La app no deja dos nombres iguales; el servidor sí.** En una lista, dos «Carmen» son un error esperando. El servidor no lo impide, porque dos celulares pueden crearlas a la vez y rechazar una no ayuda.
- **Tampoco dos con el mismo celular**: la 012 le mandaría a uno la deuda del otro, y `03b` lo prohíbe.
- **Un cliente que la bodega no tiene no se acepta**, igual que un producto ajeno. La venta queda en el celular, a la vista. Con la app no puede pasar: nadie se borra y solo se elige a quien ya confirmó el servidor.
- **Corregir nombre y celular entra aquí**, solo para el dueño, y no espera a la 026: es RF-108 entero. Un celular mal escrito no puede llegar así a la 012.
- **La lista entera vive en el celular**, como los productos: S3 pide fiar sin internet. Con ella, buscar y ordenar no necesitan rutas.
- **Los movimientos no se guardan en el celular**: son el detalle de lo que compra una persona, y nadie los necesita sin internet.
- **El papel no lleva el nombre ni la deuda.** Puede quedar en el mostrador o ir con un niño, y está prohibido avisar la deuda a terceros.
- **Anular un fiado espera a la 011**: hacerlo a medias aquí obligaría a rehacerlo con los pagos. Hasta la publicación no hay datos reales.
- **«Te deben» no resta saldos a favor**: es lo que hay que cobrar.
- **Se ordena por deuda**: quien abre «Fiados» quiere saber a quién cobrarle.
