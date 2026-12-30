# Mi Bodega

Aplicación para bodegas del Perú: ventas, stock y fiados desde el celular. Esta versión deja registrar una bodega, escanear y crear sus productos, llevar su stock y su costo, vender y cobrar, y dar acceso a tus vendedores. También trae el panel web del administrador, para anotar los pagos de cada bodega y ayudar a quien olvidó su PIN.

## Lo que necesitas

- Docker, abierto en la computadora.
- Node.js 22.13 o más nuevo.
- Expo Go en el celular.
- El celular y la computadora en el mismo wifi.

## Cómo empezar

Abre una terminal en la carpeta del proyecto y corre, una por una:

1. `docker compose -f infra/docker-compose.yml up -d --build`
2. `npm install`
3. `npm run app`

Cuando bajes una versión nueva, corre otra vez los tres pasos en orden: primero se actualiza el servidor y después se abre la app.

Aparece un código QR. Escanéalo con Expo Go en el celular. Al abrir la app se ve la bienvenida. Cuando entras con tu cuenta, la primera pantalla es **Inicio**.

## Cómo instalar la app que imprime

Para usar la tiquetera hace falta instalar **Mi Bodega** en el celular. Expo Go no puede imprimir; lo demás funciona igual en las dos.

1. En **Expo Go**, mira que no falte enviar ninguna venta. La app nueva es otra: empieza vacía y entras con tu cuenta.
2. En el navegador del celular, entra a GitHub con tu cuenta y abre este proyecto. Toca **Actions** y luego **App para instalar**.
3. Abre la primera de la lista con la marca verde. Abajo, en **Artifacts**, toca **mi-bodega.apk**. Pesa más de 100 MB: usa wifi.
4. Abre el archivo desde **Descargas**. Si el celular pregunta, permite instalar desde el navegador y vuelve.
5. Si sale un aviso de que no conoce la app, toca **Más detalles** y **Instalar de todos modos**.
6. En la computadora, corre `npm run app:instalada`. Abre **Mi Bodega** en el celular y escanea el código QR.
7. Entra a **Ajustes**, **Tiquetera**, y sigue los pasos.

Vuelve a instalarla solo si este archivo lo dice.

**Ahora toca instalarla otra vez.** Si ya tenías **Mi Bodega** en el celular, la app necesita partes nuevas para crear las etiquetas y para poner fotos a los productos. Antes, mira que no falte enviar ninguna venta. Luego sigue los pasos 2 a 6.

GitHub borra ese archivo a los 90 días. Si ya no está, en **App para instalar** toca **Run workflow**, dos veces, y espera unos 15 minutos.

## Cómo registrar una bodega de prueba

Usa datos inventados. No escribas datos de una bodega real.

1. Toca **Empezar**.
2. Escribe un nombre inventado, como «Bodega de prueba».
3. Escribe un celular inventado y un PIN de 6 números que no sea fácil, por ejemplo que no sea 123456.
4. Escribe el PIN otra vez y toca **Crear mi bodega**.

Si el celular ya tiene una cuenta, toca **Ya tengo cuenta** y entra con tu PIN. Si tú no creaste esa cuenta, toca **Yo no creé esa cuenta** y escribe a quien te alquila la app.

## Cómo crear un producto escaneando su código

La primera vez, el celular pregunta si la app puede usar la cámara. Toca **Mientras la app está en uso** o **Permitir**. Si dijiste que no, toca **Permitir cámara** en la app.

1. Toca **Escanear** en la barra de abajo.
2. Apunta la cámara al código de barras del producto. Espera a que la app lo lea. Si el producto ya está en tus productos, la app lo agrega a la venta y no hace falta crearlo.
3. Si la app dice «No está en tus productos», toca **Crear producto**.
4. Escribe el nombre. Toca **Por unidad** o **Por kilo**. Escribe el precio de venta.
5. Toca **Guardar producto**.

## Si el producto no tiene código

1. Toca **Productos** en la barra de abajo y luego el **+**.
2. Deja vacío **Código de barras**. La app crea uno.
3. Escribe el nombre y el precio.
4. Toca **Guardar producto**.

Para venderlo, mira «Cómo vender» más abajo. Está en **Inicio**, en la parte **Sin código de barras**.

## Nombres automáticos

Cuando creas un producto con su código de barras, la app puede buscar el nombre en Open Food Facts, una lista pública y gratuita de internet. Viene apagado en tu computadora. Para encenderlo, esa lista pide saber a quién escribir: un correo o una página tuya.

1. Abre una terminal en la carpeta del proyecto.
2. En Windows, corre `notepad infra\.env` y acepta crear el archivo. En Mac o Linux, crea el archivo `infra/.env` con un editor de texto.
3. Escribe esta línea, con tu correo en lugar del ejemplo: `NOMBRES_CONTACTO=contacto@ejemplo.com`
4. Guarda el archivo y corre `docker compose -f infra/docker-compose.yml up -d --build`.

El correo va sin espacios ni paréntesis, y tiene de 5 a 100 letras o signos. Si está mal escrito, el servidor no enciende. Para ver el motivo, corre `docker compose -f infra/docker-compose.yml logs servidor`.

El archivo `infra/.env` se queda en tu computadora: git lo ignora y no se sube a internet con el proyecto. No escribas tu correo en otro archivo del proyecto.

Qué cambia al encenderlo:

- Al crear un producto nuevo, la app intenta escribir el nombre por ti. Revísalo y corrígelo si hace falta.
- Necesita internet. Conoce sobre todo alimentos: muchas veces tendrás que escribir el nombre tú.
- A Open Food Facts le llegan el código del producto y tu correo de contacto. No le llegan datos de tu bodega, de tus clientes ni de tu celular.
- Los códigos que crea la app no se buscan.

Para apagarlo en un solo celular, en **Ajustes** toca **Nombres automáticos**. Para apagarlo en todos, borra esa línea, guarda y repite el paso 4.

## Cómo vender

Una venta es lo que se lleva tu cliente. Puedes armarla así:

1. Toca **Escanear** en la barra de abajo y apunta la cámara al código de barras. Cada lectura suma 1 al producto. Si es por kilo, se abre una hoja para elegir.
2. O escribe el nombre o el código en la casilla **Buscar por nombre o código**, en **Inicio**, y toca el producto.
3. Si el producto no tiene código, toca su dibujo en **Inicio**, en la parte **Sin código de barras**. Cada toque suma 1. Si es por kilo, se abre la misma hoja.
4. Para ver lo que lleva tu cliente, toca **Ver venta** con el total, abajo. En **Venta actual**, toca **+** o **−** para cambiar la cantidad. Para empezar de nuevo, toca **Vaciar** y luego **Sí, vaciar**.
5. Cuando todo esté listo, toca **Cobrar**.

## Cómo vender por kilo o por soles

Sirve para la papa, el queso y lo que se vende por kilo.

1. Toca la papa en **Inicio**, en la parte **Sin código de barras**. O escanéala con **Escanear**.
2. Se abre la hoja **Por kilo o monto**. Toca **Por monto** si el cliente pide soles, como «dame S/ 5». Toca **Por peso** si pide un peso, como «medio kilo».
3. Escribe el número, o toca un atajo, como **S/ 5** o **¼ kilo**.
4. Toca **Agregar a la venta**. La hoja se cierra y la papa queda en **Venta actual**.

Para cambiarla, toca **Cambiar** en **Venta actual**, cambia el dato y toca **Guardar cambio**.

## Otro monto

Úsalo para cobrar algo que no está en tu lista. No cambia el stock.

1. En **Inicio**, toca **Otro monto**. Es la última casilla, con un **+**.
2. Escribe cuánto vas a cobrar.
3. Toca **Agregar a la venta**.

## Cómo cobrar y dar vuelto

1. En **Venta actual**, toca **Cobrar**. Arriba ves **Total a cobrar**.
2. Si cobras en efectivo, el total baja a la decena de céntimos. Por ejemplo, S/ 2.37 queda en S/ 2.30. La app muestra cuánto se rebajó, con **Redondeo**.
3. Toca cómo paga: **Efectivo**, **Yape / Plin** o **Tarjeta**.
4. Si paga en efectivo, viene marcado **Justo**. Si paga con otro billete, toca ese billete. Si no aparece, toca **Otro** y escribe cuánto te da.
5. Mira el pie de la pantalla. **Vuelto S/ 5.00** es lo que le devuelves. **Sin vuelto** quiere decir que no hay que devolver nada. Si sale **Falta S/ 3.00**, en rojo, todavía no alcanza: el botón no se puede tocar.
6. Si paga con **Yape / Plin**, mira en tu Yape o Plin que llegó el pago. Con **Tarjeta** no hay nada más que hacer.
7. Toca **Confirmar venta**. Aparece **Venta registrada** con el vuelto. Toca **Nueva venta** para seguir, o **Volver al inicio**.

Si en efectivo el total queda en S/ 0.00, cobra con **Yape / Plin** o agrega algo más.

## Cómo fiar

Fiar es dejar que el cliente pague después. En **Cobrar**, toca **Fiado** y elige a quien le fías: la venta queda anotada en su cuenta. Hasta la etapa 6, usa solo nombres inventados para tus clientes.

## Cómo registrar un pago de un fiado

Necesitas internet para anotar un pago.

1. Abre **Fiados** y toca a la persona que te pagó. Ahí ves cuánto debe.
2. Toca **Registrar pago**.
3. Escribe cuánto te pagó. Si te paga todo, toca **Todo** y sale lo que debe.
4. Elige cómo pagó: **Efectivo**, **Yape / Plin** o **Tarjeta**. Viene marcado **Efectivo**.
5. Mira lo que sale debajo: **Quedará debiendo** con cuánto le queda, o **Quedará en cero**. Si pagó todo en efectivo, la app dice cuánto se perdona con **Redondeo**.
6. Toca **Anotar pago de S/** con el monto que escribiste. Sale **Pago anotado**.

En efectivo, escribe montos que terminen en 0, como S/ 8.50. Si debe menos de S/ 0.10, no se puede cobrar en efectivo: usa Yape / Plin o tarjeta.

Si la app dice que el pago es más que lo que debe, mira cuánto debe ahora y anota el pago otra vez. Si no hay conexión, toca el botón otra vez: la app no anota el pago dos veces.

## Cómo anular un pago

Solo el dueño puede anular un pago. Necesitas internet. No se puede deshacer: úsalo solo si el pago se anotó mal.

1. Abre **Fiados**, toca a la persona y toca el pago.
2. Toca **Anular pago**. La app pregunta **¿Anular este pago?** y dice cuánto vuelve a su deuda.
3. Toca **Sí, anular**. Sale **Pago anulado**. Si no era, toca **No** y no pasa nada.

La app no devuelve dinero. El pago queda tachado en la cuenta.

## Cómo enviar un detalle o recordar una deuda por WhatsApp

Necesitas internet y WhatsApp en el celular. La app solo abre WhatsApp con el mensaje escrito: lo envías tú.

- **El detalle de una venta:** al terminar de cobrar, o al abrir una venta en **Ver ventas**, toca **Enviar detalle por WhatsApp** y elige a quién.
- **Una deuda:** abre **Fiados**, toca a la persona y toca **Recordar por WhatsApp**. Tiene que tener su celular anotado. Si es sábado, domingo, feriado o muy tarde, la app te pregunta antes.

Para probarlo, usa tu propio número.

## Cómo ver las ventas y anular una

Necesitas internet para ver las ventas y para anular.

1. En **Inicio**, toca **Ver ventas**.
2. Salen las ventas del día, de la más nueva a la más antigua. Arriba está cuánto se vendió. Las anuladas no suman. Para ver otro día, usa los dos botones de al lado de la fecha.
3. Toca una venta para verla. Si está anulada, sale tachada y con **Anulada**.
4. Para anularla, toca **Anular venta**. La app pregunta «¿Anular esta venta?» y dice cuánto devolver: en efectivo, con Yape o Plin, o anular el cobro de la tarjeta. La app no devuelve el dinero sola.
5. Toca **Sí, anular**. Sale «Venta anulada» con lo que hay que devolver. Toca **Listo**. Si no era, toca **No** y no pasa nada.

Anular no se puede deshacer. Si te equivocas, tendrás que vender otra vez. Si un producto se contó después de la venta, la app lo dice: revisa cuánto queda.

## Cómo anular un fiado

Anular un fiado quita la venta de lo que debe la persona y devuelve los productos al stock. Necesitas internet. No se puede deshacer.

1. En **Inicio**, toca **Ver ventas** y toca la venta fiada.
2. Toca **Anular venta**. La app dice cuánto se resta de lo que debe la persona y pregunta si quieres anularla.
3. Toca **Sí, anular**. Sale el aviso con lo que se restó y cuánto debe ahora.

Un fiado no es dinero que se devuelve. Debajo la app dice **No le devuelvas dinero**. Si la persona ya te había pagado una parte, le queda a favor para su próximo fiado.

Si la venta todavía está por enviar, podrás anularla cuando llegue a internet.

## Qué pasa si no hay internet

- Puedes seguir vendiendo. Las ventas se guardan en tu celular.
- En **Inicio** sale: «Sin internet. Puedes seguir vendiendo: las ventas se guardan en tu celular.»
- Si la respuesta tarda, sale: «Guardada en tu celular. Se enviará sola cuando haya internet.» No la anotes otra vez. Cuando vuelva el internet, la app la envía sola.
- Si sale «Hay 1 venta que no se pudo guardar en internet», sigue en tu celular. Espera a tener internet.
- Si el servidor no acepta una venta, sale en rojo: «El servidor no aceptó esta venta. Anótala aparte.» Anota esa venta en un cuaderno, con su total.

## Cómo anotar mercadería que llegó

Necesitas internet para guardar. Si no hay, el botón queda apagado.

1. Toca **Productos** en la barra de abajo y toca el producto que llegó.
2. Toca **Llegó más**.
3. Escribe cuánto llegó. Si el producto va por kilo, escribe los kilos.
4. Si quieres, escribe cuánto pagaste por todo y a quién le compraste. Puedes dejarlo vacío.
5. Toca **Sumar 50 al stock**, con tu número. Si no escribiste nada, el botón dice **Sumar al stock**.

La app dice cuánto te costó cada uno y cuánto ganas.

Un vendedor anota cuánto llegó, sin lo que se pagó ni a quién se compró. Tú completas lo pagado después.

## Cómo completar lo que pagaste y anular una compra

Solo el dueño puede hacerlo. Necesitas internet.

Para ver tus compras, toca **Resumen**, baja a **Gastos**, toca **Ver gastos** (o **Anotar un gasto**) y luego **Compras**. La que anotó un vendedor dice quién fue, como **La anotó María**.

Para completar lo que pagaste:

1. Toca la compra que dice **Falta lo que pagaste. Toca para escribirlo.**
2. Escribe en **¿Cuánto pagaste por todo?** y, si quieres, en **¿A quién le compraste? (opcional)**.
3. Toca **Guardar**. Sale, por ejemplo, «Listo. Pagaste S/ 42.00 por 10 de Leche Gloria 400 g.»

Vale para lo que vendas desde ahora. Lo ya vendido no cambia. Si la compra ya dice cuánto pagaste y está mal, anúlala y anótala otra vez.

Para anular una compra:

1. Toca la compra y, abajo, **Anular compra**.
2. La app pregunta **¿Anular esta compra?** Toca **Sí, anular**. Si no era, toca **No**.
3. Sale «Listo. Ahora la app dice que hay 46. Si no es así, corrígelo en el producto.», con tu número. Si sale «Listo. El stock no cambió: lo contaron después, o ahora se vende de otra forma. Si la anotas otra vez, se va a sumar: después corrige cuánto hay.», el stock quedó como estaba.

Al anular, se resta del stock, salvo que alguien lo haya contado después, y el costo vuelve al de antes. No cambian el precio ni lo ya vendido. **No se puede deshacer.** Si sale «No hay conexión con el servidor. Toca «Sí, anular» otra vez.», hazlo.

## Cómo corregir el stock

Usa esto cuando contaste y el número no coincide con lo que dice la app.

1. Toca **Productos** y toca el producto.
2. Toca **Corregir**.
3. Escribe cuánto hay de verdad.
4. Elige por qué cambió: **Conté y no coincidía**, **Se malogró o se venció**, **Se perdió o se lo llevaron**, **Lo usamos en casa** o **Me equivoqué al anotar**.
5. Toca **Guardar: hay 40**, con tu número.

Si otro celular cambió el stock mientras contabas, la app te dice cuánto dice ahora. Revisa y guarda otra vez.

## Qué quiere decir «Sin contar»

«Sin contar» quiere decir que nadie ha dicho todavía cuánto hay. No quiere decir que se acabó.

- Pasa con un producto nuevo al que no escribiste cuánto tiene.
- Se ve en gris, en la lista y en el detalle.
- Para decir cuánto hay, toca **Contar** en el detalle del producto, escribe el número y toca **Guardar: hay 40**, con tu número.
- Si escribes 0, el producto queda **Agotado**, en rojo.

## Cómo salir

Necesitas internet para salir.

1. En **Inicio**, toca **Ajustes**, arriba a la derecha.
2. Toca **Salir**. La app intenta enviar primero las ventas que quedan. Si alguna no se envió, sale «Hay ventas que todavía no se enviaron. Si sales, se enviarán solas cuando haya internet. No borres la app. Toca «Salir» otra vez para salir.» Toca **Salir** otra vez para salir.
3. Si mientras tanto se envían todas, el aviso cambia, en verde, a «Ya se enviaron. Toca «Salir» para salir.»

Al salir, en ese celular no queda abierta la cuenta de nadie. Sirve igual para el dueño y para un vendedor.

## Cómo cambiar el PIN

1. En **Inicio**, toca **Ajustes**, arriba a la derecha, y luego **Cambiar mi PIN**.
2. Escribe tu PIN de ahora.
3. Escribe el PIN nuevo dos veces.
4. Toca **Cambiar mi PIN**. Si sale «Listo. Tu PIN cambió.», el PIN nuevo ya sirve.

Tus otros celulares tendrán que entrar con el PIN nuevo.

## Si olvidaste tu PIN

Necesitas internet. No borres la app: tus ventas por enviar no se pierden.

Si eres vendedor, pídele un código al dueño: lo crea en **Ajustes**, **Vendedores**. Con él, toca **Tengo un código** en la primera pantalla y sigue desde el paso 4.

Si eres el dueño:

1. En **Ingresar**, toca **¿Olvidaste tu PIN?**.
2. Toca **Escribir por WhatsApp**. Escribe desde el celular con el que te registraste. Si no sale ese botón, escríbele por WhatsApp a quien te alquila la app.
3. Te envían un código de 12 números. Toca **Ya tengo mi código**.
4. Escribe tu celular, **El código que te dieron** (puedes pegar el mensaje entero) y tu PIN nuevo dos veces.
5. Toca **Crear mi PIN**.

El código sirve una vez y vence a las 24 horas. Tu cuenta se cierra en tus otros celulares. Nunca te llamaremos para pedirte el código: no se lo des a nadie.

¿Perdiste el chip? Pide a tu operador el mismo número: el código solo se envía a ese número.

## Si te roban o pierdes el celular

Hazlo desde otro celular, con internet.

1. Entra con tu celular y tu PIN.
2. Si te sacan apenas entras, en **Ingresar** marca **Cerrar mi cuenta en los otros celulares** y toca **Ingresar**. Esa opción sale cuando la app te sacó.
3. Si no te sacan, ve a **Ajustes**, **Celulares con tu cuenta**, y toca **Cerrar** en el celular que perdiste y luego **Sí, cerrar**.
4. Después cambia tu PIN, en **Ajustes**, **Cambiar mi PIN**.

Si el celular perdido es de un vendedor, quítale el acceso o cierra ese celular (mira **Cómo dar acceso a un vendedor**).

Si ya no puedes entrar con tu PIN, mira **Si olvidaste tu PIN**. Quien tenga tu celular desbloqueado puede leer tu WhatsApp: primero recupera tu número con tu operador.

## Si te equivocas con el PIN

- Si escribes mal el PIN 5 veces, la app pide esperar 15 minutos.
- Si llegas a 10 errores en 24 horas con el mismo número, hay que esperar 24 horas.
- La app dice cuánto falta. Espera ese tiempo y vuelve a probar.

## Cómo ver y cerrar tus celulares

Tu bodega puede estar abierta en varios celulares a la vez. En el plan Negocio son hasta 5, contando el tuyo y los de tus vendedores. En el plan Básico, solo 1. Esta lista la ve solo el dueño; los celulares de un vendedor llevan su nombre.

Para verlos:

1. En **Inicio**, toca **Ajustes**, arriba a la derecha.
2. Toca **Celulares con tu cuenta**. Salen los celulares abiertos, con su modelo y cuándo se usaron. El que tienes en la mano dice **Este celular**.

Para cerrar uno, por ejemplo si lo perdiste o ya no lo usas:

1. En la lista, toca **Cerrar** en ese celular.
2. La app pregunta si quieres cerrarlo. Toca **Sí, cerrar**.
3. Cuando ese celular tenga internet, dejará de ver tus ventas y tus datos. Para volver a entrar pedirá el PIN. Si le faltaban ventas por enviar, se enviarán solas cuando tenga internet.

Si lo perdiste, cierra el celular y después cambia tu PIN. Mira **Si te roban o pierdes el celular**.

Tu propio celular no tiene el botón **Cerrar**. Para salir de él, usa **Salir**.

Si ya tienes 5 celulares abiertos y entras desde otro, la app te muestra la lista para que elijas uno y lo cierres. Después entra el nuevo. Un vendedor que usa su código no ve la lista: tú tienes que cerrar uno, y su código sigue sirviendo.

## Cómo dar acceso a un vendedor

Tu vendedor usa su propio celular. Vende, cobra, fía y anota la mercadería que llega, pero **no ve tus costos, ganancias ni gastos**. Los dos necesitan internet. El plan Negocio (y la prueba gratis) permite hasta 10 vendedores; el Básico, ninguno.

En tu celular:

1. En **Inicio**, toca **Ajustes** y luego **Vendedores**.
2. Toca **Agregar vendedor**.
3. Escribe **Su nombre**, **Su celular** y **Tu PIN**. Te pedimos tu PIN para que nadie dé acceso sin ti. Su número no puede tener ya una cuenta en Mi Bodega.
4. Toca **Crear su código**. Sale **Código para María**, con 12 números. Vence en 24 horas y sirve una vez.
5. Toca **Enviar por WhatsApp**: se abre su chat con el mensaje escrito y lo envías tú. O díctale el código.
6. Toca **Listo**. Al salir de ahí el código no se vuelve a mostrar. Si lo pierde, crea otro.

En el celular de tu vendedor:

7. Abre la app y toca **Tengo un código**.
8. Escribe su celular, **El código que te dieron** (puede pegar el mensaje entero) y un PIN nuevo dos veces. Toca **Crear mi PIN**. Sale **Inicio** con «Listo. Ya vale tu PIN.»

Después, en **Vendedores**, toca su nombre:

- **Crear un código para su PIN**: si olvidó su PIN. Mientras no use el código, vale su PIN de antes.
- **Quitarle el acceso**: la app pregunta «¿Quitarle el acceso a María?». Toca **Sí, quitar**. Su celular se cierra apenas tenga internet. Lo que ya vendió se queda en tus cuentas, y lo que le falte enviar entrará para que lo revises. Si sabe tu PIN, toca **Cambiar mi PIN**.
- **Volver a darle acceso**: sale en los que están bajo **Sin acceso**. También te pide tu PIN y le da un código.

## Cómo probar los vendedores con dos celulares

Usa datos inventados. Los dos celulares tienen que estar en el mismo wifi que tu computadora. `900 000 002` no debe tener ya una cuenta en tu base de prueba.

1. Levanta el servidor con `docker compose -f infra/docker-compose.yml up -d --build` y corre `npm run app`, como en **Cómo empezar**. Escanea el código QR con los dos.
2. En el primero, entra con tu bodega de prueba. Ten un producto con su costo anotado.
3. En el primero, ve a **Ajustes**, **Vendedores**, **Agregar vendedor**. Escribe María, `900 000 002` y tu PIN, y toca **Crear su código**.
4. En el segundo, si tiene una cuenta abierta, ve a **Ajustes** y toca **Salir**. Toca **Tengo un código**, escribe `900 000 002`, el código que ves en el primero y un PIN nuevo dos veces. Toca **Crear mi PIN**.
5. En el segundo sale «Listo. Ya vale tu PIN.» Abre el producto: se ve el stock y nada del costo. En **Resumen** no salen la ganancia ni **Gastos**. En **Ajustes** no están **Vendedores**, **Celulares con tu cuenta** ni **Mi plan**.
6. En el segundo, vende algo. En el primero, en **Inicio**, toca **Ver ventas**: ahí está.
7. En el segundo, abre el producto, toca **Llegó más**, escribe 6 y súmalo al stock: no pregunta cuánto se pagó.
8. En el primero, abre **Compras** (mira **Cómo completar lo que pagaste y anular una compra**). La compra dice **La anotó María**. Complétala con 15.00 y después anúlala.
9. En el primero, ve a **Ajustes**, **Celulares con tu cuenta**: el segundo celular lleva el nombre María.
10. En el primero, ve a **Vendedores**, toca **María**, **Quitarle el acceso** y **Sí, quitar**. Sale «María ya no puede entrar.»
11. Mira el segundo, con la app abierta. En menos de un minuto debe volver a **Ingresar** y decir «El dueño de la bodega te quitó el acceso.»

## Cómo probar con dos celulares

Así ves que cada celular se reconoce por su nombre y que cerrar uno lo saca. Los dos tienen que estar en el mismo wifi que tu computadora.

1. Levanta el servidor y corre `npm run app`, como en **Cómo empezar**.
2. Escanea el mismo código QR con los dos celulares.
3. En el primero, registra una bodega de prueba o entra con tu cuenta. En el segundo, entra con el mismo número y el mismo PIN.
4. En el primero, ve a **Ajustes**, **Celulares con tu cuenta**. Deben salir los dos, y uno dice **Este celular**.
5. Toca **Cerrar** en el otro y luego **Sí, cerrar**.
6. Mira el segundo celular, con la app abierta. En menos de un minuto debe volver a **Ingresar** y decir que el dueño cerró la sesión.

## Cómo probar las ventas por revisar, con dos celulares

Sirve para ver que una venta hecha desde un celular que después se cierra llega igual, y que tú la ves. Usa la misma bodega de prueba en los dos. Entra con el mismo número y el mismo PIN en los dos.

1. En el primer celular, entra con tu cuenta de prueba.
2. Quita el internet de ese celular: pon el **modo avión**.
3. Vende algo en efectivo, con un producto que ya tengas cargado. La app lo guarda en el celular.
4. En el segundo celular, ve a **Ajustes**, **Celulares con tu cuenta**, toca **Cerrar** en el primero y luego **Sí, cerrar**.
5. Quita el modo avión del primer celular y déjalo con la app abierta. En menos de un minuto vuelve a **Ingreso**, y la venta se envía sola, sin escribir el PIN. Si todavía la está enviando, ahí lo dice.
6. En el segundo celular, toca **Inicio**. Debe decir «1 venta por revisar. Toca para verla.» Si no sale, espera un minuto y vuelve a tocar **Inicio**.
7. Toca ese aviso. La venta sale en **Ventas por revisar**, con un aviso: llegó de un celular al que le quitaste el acceso. Toca **Ya la revisé**, y el aviso de **Inicio** desaparece. También puedes abrir **Ventas por revisar** desde **Ventas**.

## Cómo probar el resumen y la ganancia

Sirve para ver que lo que vendes, fías, cobras y anulas se suma bien en **Inicio** y en **Resumen**. Usa datos inventados.

Las cifras de ejemplo de esta sección, como «S/ 14.25», son solo ejemplos. No son lo que saldrá si sigues los pasos.

1. Levanta el servidor con `docker compose -f infra/docker-compose.yml up -d --build` y corre `npm run app`, como en **Cómo empezar**.
2. Entra con tu cuenta de prueba.
3. Anota una mercadería con su costo: toca **Productos**, toca el producto y toca **Llegó más**. Escribe en **¿Cuánto llegó?** la cantidad y en **¿Cuánto pagaste por todo? (opcional)** lo que pagaste. Toca **Sumar N al stock** (N es la cantidad que escribiste; antes de escribirla dice **Sumar al stock**). Un producto sin costo sale aparte en el resumen.
4. Vende en efectivo: arma una venta, toca **Cobrar**, toca **Efectivo**, toca **Justo** (o el billete con que paga) y toca **Confirmar venta**.
5. Fía una venta: arma otra, toca **Cobrar** y toca **Fiado**. Aparece **¿A quién le fías?**. Si no hay clientes, o no está el tuyo, toca **+ Cliente nuevo**, escribe en **¿Cómo se llama?** un nombre inventado, como «Cliente de prueba», y toca **Guardar cliente**. Vuelves a **Cobrar** con ese cliente elegido. Toca **Fiar S/ … a Cliente de prueba**.
6. Cobra un fiado: toca **Fiados** en la barra de abajo, toca al cliente y toca **Registrar pago**. En **¿Cómo te paga?** toca **Efectivo**. En **¿Cuánto te paga?** escribe un monto que termine en 0 céntimos, o toca **Todo: S/ …**. Toca **Anotar pago de S/ …**.
7. Anula una venta: en **Inicio**, toca **Ver ventas**, toca una venta, toca **Anular venta** y luego **Sí, anular**.

Ahora mira **Inicio**:

- Debe decir **Hoy vendiste**, con el monto de hoy. Las ventas anuladas no suman.
- Toca **Ver resumen**.

Ahora mira **Resumen**:

- Arriba están los periodos: **Hoy · 7 días · Este mes**.
- Salen los cuadros de ganancia, ventas y efectivo. Por ejemplo: «S/ 14.25 ganancia», «5 ventas» y «S/ 24.70 en efectivo». Lo que dice **Hoy** debe ser lo mismo que el total de **Ver ventas**.
- Si hay productos sin costo, sale: «S/ 4.90 de lo que vendiste no tiene costo anotado. No está en tu ganancia.»
- Si ninguno tenía costo, la ganancia sale como «—» con este texto: «No se sabe cuánto ganaste: lo que vendiste no tiene costo anotado. Escribe cuánto te cuesta cada producto y lo sabrás en tus próximas ventas.»
- Si vendiste bajo el costo, la ganancia sale en rojo, como «S/ 0.50 pérdida».
- En **Para cuadrar tu caja** sale lo que fue fiado, como «S/ 15.00 de lo que vendiste fue fiado», y lo que del efectivo son pagos de fiados, como «S/ 8.50 del efectivo son pagos de fiados».
- Abajo están las barras de los últimos 7 días, y la última dice «hoy».
- **Lo que más vendiste** muestra los productos que más se vendieron, con sus unidades y sus soles.

En **Inicio**, debajo, sale **Lo más vendido**, con **Ver todos**.

Si no ves un cambio, espera un minuto y vuelve a abrir **Resumen**.

Si no hay internet:

- Si ya veías cifras, sale: «Sin internet. Puede faltar lo último que se vendió.»
- Si no había cifras, sale: «Para ver tu resumen necesitas internet.» y el botón **Probar de nuevo**.

## Cómo probar los gastos

Sirve para anotar y quitar gastos, ver tus compras y ver que **Resumen** los cuenta. Usa datos inventados. Las cifras salen así si la bodega no tiene otros gastos.

1. Levanta el servidor con `docker compose -f infra/docker-compose.yml up -d --build` y corre `npm run app`, como en **Cómo empezar**. Entra con tu cuenta de prueba.
2. Toca **Resumen** y baja hasta **Gastos**. Dice «No anotaste gastos.». Toca **Anotar un gasto**: se abre **Gastos y compras**.
3. Toca **Anotar gasto** y toca **Luz** (o escribe en **¿En qué gastaste?**). En **¿Cuánto?** escribe 86.40. En **¿Cuándo fue?** deja «Hoy». Toca **Anotar gasto de S/ 86.40**. Sale «Listo. Anotaste S/ 86.40 de Luz.».
4. Anota uno de ayer: toca **Anotar gasto**, toca **Pasajes** y escribe 14.50. Toca una vez la flecha izquierda junto a «Hoy»: pasa a decir «Ayer». Toca **Anotar gasto de S/ 14.50**.
5. Vuelve a **Resumen** con la flecha de arriba a la izquierda. En **Hoy**, **Gastos** dice S/ 86.40. En **7 días** y **Este mes** dice S/ 100.90 (si hoy es día 1, ayer cuenta en el mes pasado).
6. Debajo dice «No están restados de tu ganancia ni de tu efectivo.». Tu ganancia no cambió.
7. Toca **Ver gastos** y toca el de **Pasajes**. Sale **¿Quitar este gasto?**. Toca **No**: sigue ahí. Tócalo otra vez y toca **Sí, quitar**. Sale «Quitaste el gasto.» y la suma baja.
8. Anota una compra: vuelve a **Resumen**, toca **Productos**, toca un producto y toca **Llegó más**. Llena **¿Cuánto llegó?**, **¿Cuánto pagaste por todo? (opcional)** y **¿A quién le compraste? (opcional)**. Toca **Sumar N al stock** (N es lo que llegó).
9. En **Resumen**, en **Gastos**, toca **Ver gastos** (o **Anotar un gasto**) y luego **Compras**. Arriba, **Compraste** dice lo que pagaste. Una compra sin monto sale con «—» y **Falta lo que pagaste. Toca para escribirlo.**, y se cuenta como «sin lo que pagaste». Las compras no suman en **Gastos**.
10. Las flechas junto a **Este mes** llevan a otros meses que tengan algo.
11. Con la lista a la vista, pon el modo avión, sal de la app y vuelve. Sale «Sin internet. Puede faltar lo último que anotaste.» y bajo **Anotar gasto** dice «Necesita internet». Si entras sin haber visto la lista, dice «Para ver tus gastos necesitas internet.».

## Cómo probar los avisos y la lista de compras

Sirve para ver que la app avisa lo que se acaba y lo que vence. Usa datos inventados.

1. Levanta el servidor con `docker compose -f infra/docker-compose.yml up -d --build` y corre `npm run app`, como en **Cómo empezar**.
2. Crea **Gaseosa 500 ml** sin código, con 8 unidades, **Avísame cuando queden** 5 y una fecha de dentro de una semana.
3. En **Inicio**, la campana dice 1. Tócala: la gaseosa sale en **Vencimientos**.
4. Vende 3 gaseosas. La campana sigue en 1 y la gaseosa sale además en **Se están acabando**.
5. Toca **Enviar lista de compras**: se abre WhatsApp con el nombre, sin cantidades ni precios.
6. En el producto, toca **Llegó más** y suma 24. Deja de estar en **Se están acabando**.
7. Edítalo y borra las tres casillas de la fecha. La campana queda sin número.
8. Pon el celular en modo avión: **Avisos** se ve igual y el botón de la lista dice **Necesita internet**.

## Cómo probar las etiquetas y los nombres

Sirve para imprimir etiquetas y ver que el nombre de un producto se escribe solo. Las dos cosas necesitan internet.

1. Levanta el servidor con `docker compose -f infra/docker-compose.yml up -d --build` y corre `npm run app`, como en **Cómo empezar**. Si usas la app que imprime, instálala otra vez con su archivo nuevo.
2. Crea **Pan francés** a 0.30 y **Huevo** a 0.60, sin código: la app les pone uno.
3. En **Productos**, toca el botón de etiqueta, junto al **+**.
4. Pon 12 en el pan y 8 en el huevo, elige **Hoja A4** y toca **Crear 20 etiquetas**.
5. Se abre el menú para compartir `Etiquetas.pdf`. Envíalo o imprímelo eligiendo **Tamaño real**. Cada etiqueta mide 50 × 25 mm.
6. En **Escanear**, apunta a una etiqueta impresa: debe entrar el producto.
7. Para los nombres, enciéndelos como dice **Nombres automáticos**. Toca **Producto nuevo** y escanea un alimento de fábrica que no tengas: el nombre aparece solo. Revísalo antes de guardar.
8. En **Ajustes**, apaga **Nombres automáticos** y repite con otro: ya no se busca.
9. Pon el modo avión y abre **Etiquetas**: el botón se apaga y dice que necesitas internet.

## Cómo probar las fotos

Sirve para ponerle foto a un producto y ver que aparece. Para guardar una foto necesitas internet. Usa datos inventados y fotos de cosas, no de personas.

1. Levanta el servidor con `docker compose -f infra/docker-compose.yml up -d --build` y corre `npm run app`, como en **Cómo empezar**. Si usas la app que imprime, instálala otra vez con su archivo nuevo: mira **Cómo instalar la app que imprime**.
2. Toca **Productos** y luego el **+**. Arriba, toca **Tomar foto (opcional)**.
3. Si el celular pregunta, permite usar la cámara. Pon el producto dentro del cuadro y toca **Tomar foto**.
4. Escribe el nombre y el precio, y toca **Guardar producto**. La foto sale en **Productos**, en **Inicio** y en **Escanear**.
5. Toca el producto, toca el lápiz y toca **Cambiar foto**. Ahora toca **Elegir de tu galería**. Toca **Guardar producto**.
6. Vuelve a editarlo, toca **Quitar foto** y **Guardar producto**. Vuelve a salir el dibujo de siempre.
7. Con dos celulares en la misma bodega de prueba, pon una foto en uno: en menos de un minuto sale en el otro.
8. Pon el modo avión: las fotos que ya viste siguen ahí y puedes vender igual.

## El panel del administrador

El panel es una página web para quien alquila la aplicación. Desde ahí buscas una bodega, ves cómo está su suscripción y anotas lo que te pagó. No muestra sus ventas, sus clientes ni sus productos.

Para entrar necesitas tres cosas: un usuario, una contraseña y una app de códigos en tu celular. Sirve cualquiera que haga códigos «basados en la hora» (TOTP), por ejemplo Google Authenticator, que es gratis. Cada 30 segundos muestra un código nuevo de 6 números.

## Tu WhatsApp de contacto

Es el número al que te escriben quienes olvidan su PIN. **Lo verá cualquiera que abra la app**, también quien no tiene cuenta: conviene usar un número de trabajo.

1. Abre una terminal en la carpeta del proyecto.
2. En Windows, corre `notepad infra\.env`. En Mac o Linux, abre `infra/.env` con un editor de texto. Si el archivo no existe, créalo.
3. Agrega esta línea, con tu número en lugar del ejemplo: `CONTACTO_WHATSAPP=900000009`
4. Guarda el archivo y corre `docker compose -f infra/docker-compose.yml up -d --build`.

Es un celular del Perú, de 9 números. Si está mal escrito, el servidor no enciende: para ver el motivo, corre `docker compose -f infra/docker-compose.yml logs servidor`. Sin esa línea, la app no muestra el botón **Escribir por WhatsApp** y pide escribir a quien te alquila la app.

El archivo `infra/.env` se queda en tu computadora: git lo ignora. No escribas tu número en otro archivo del proyecto ni compartas capturas donde se vea.

## Cómo crear la cuenta del administrador

Se hace una vez, en la computadora donde corre el servidor. Nadie más debe estar mirando la pantalla.

1. Instala la app de códigos en tu celular.
2. Enciende el servidor: `docker compose -f infra/docker-compose.yml up -d --build`
3. Corre esta orden. Cambia `ejemplo` por tu usuario: de 3 a 20 letras minúsculas o números, sin espacios ni tildes.

```bash
docker compose -f infra/docker-compose.yml run --rm administrador ejemplo
```

4. Sale tu contraseña. Guárdala donde solo tú la veas: no se vuelve a mostrar.
5. Sale también una clave larga. En tu app de códigos, agrega una cuenta escribiendo la clave a mano y elige el tipo «basada en la hora».
6. Escribe en la terminal el código de 6 números que te muestra la app y presiona Enter.
7. Sale «Listo. Ya puedes entrar al panel.»

Tienes 3 intentos. Si sale «No se guardó nada. Corre la orden otra vez.», repite el paso 3. Saldrán una contraseña y una clave nuevas: borra de tu app la anterior.

No escribas tu usuario, tu contraseña ni la clave en ningún archivo del proyecto, ni compartas una foto de esa pantalla. Cuando termines, cierra la terminal.

## Cómo abrir el panel

1. Con el servidor encendido, abre una terminal en la carpeta del proyecto.
2. La primera vez, y al bajar una versión nueva, corre `npm install`.
3. Corre `npm run panel`.
4. En el navegador de esa computadora, abre `http://localhost:5173`.
5. Escribe tu usuario, tu contraseña y el código de 6 números, y toca **Entrar**. Los guiones de la contraseña no hacen falta.

Cada código sirve una sola vez. Si sales y quieres entrar otra vez, espera el siguiente.

Al recargar la página, o tras 30 minutos sin tocar nada, hay que entrar otra vez.

## Si perdiste la contraseña o tu app de códigos

En la computadora del servidor, corre la misma orden de **Cómo crear la cuenta del administrador**, con el mismo usuario:

```bash
docker compose -f infra/docker-compose.yml run --rm administrador ejemplo
```

La orden avisa que ese usuario ya existe. Al terminar, la contraseña y la app de códigos de antes dejan de servir, y se cierran las sesiones abiertas. Sirve también si alguien más vio tu contraseña, si perdiste el celular o si el panel te pide esperar por muchos errores con el código.

Correr la orden también anula todos los códigos de PIN que no se hayan usado. A esas personas tienes que darles otro: mira **Cómo dar un código para un PIN nuevo**.

Si no recuerdas tu usuario, míralo con:

```bash
docker compose -f infra/docker-compose.yml exec db psql -U mb_migra -d mi_bodega -c "SELECT usuario FROM administradores"
```

## Si el código no funciona: revisa la hora

El código depende de la hora. Si el reloj de la computadora, de Docker o del celular está mal por más de medio minuto, la orden no acepta el código o el panel dice que no es correcto.

1. En el celular y en la computadora, activa la hora automática.
2. Mira la hora que tiene Docker: `docker compose -f infra/docker-compose.yml exec db date -u`. Sale en hora UTC, que va 5 horas adelante de la hora del Perú.
3. Si está atrasada o adelantada, cierra Docker y ábrelo otra vez. Suele pasar después de que la computadora estuvo suspendida.
4. Enciende el servidor y prueba con el código siguiente.

## Cómo probar el panel

Usa datos inventados.

1. Enciende el servidor, crea un administrador de prueba y abre el panel, como arriba.
2. En el celular, registra una bodega de prueba. Mira **Cómo registrar una bodega de prueba**.
3. En el panel, toca el filtro **Todas** y busca la bodega por su nombre o su celular.
4. Tócala. Se ve su plan, su estado y hasta cuándo está cubierta. Una bodega nueva está **En prueba** y en plan Negocio.
5. Toca **Activar o ampliar**. Elige el plan y los meses, y escribe 0 en **¿Cuánto te pagó?**, porque nadie pagó de verdad.
6. Mira el resumen, con la fecha hasta la que quedará, y toca **Sí, activar**. Sale **Listo** y el pago aparece en **Pagos anotados**.
7. Toca **Deshacer** y luego **Sí, deshacer**. La bodega vuelve a su plan y fecha de antes, y el pago queda tachado.
8. Toca **Volver** y luego **Salir**.

## Cómo pasar una bodega de prueba a Básico

En Básico se usa un celular a la vez: si entras en otro, el primero se cierra. Se cambia desde el panel, así queda anotado.

1. Entra con tu bodega de prueba en los dos celulares.
2. En el panel, toca la bodega, toca **Activar o ampliar**, elige **Básico**, 1 mes, escribe 0 y toca **Sí, activar**.
3. Se cierra la sesión en los celulares, menos en el último que usó el dueño. El otro, al usar la app con internet, vuelve a **Ingreso** y dice que tu plan permite usar un solo celular.
4. Entra otra vez en ese celular: ahora se cierra el primero.
5. Para volver a Negocio, toca **Deshacer** en ese pago. Los celulares que se cerraron tienen que entrar otra vez.

Los vendedores quedan sin acceso al pasar a Básico, y sus celulares se cierran: les sale «La bodega cambió de plan y sus vendedores ya no pueden entrar. Habla con el dueño.» Al volver a Negocio siguen sin acceso: en **Vendedores**, dale a cada uno **Volver a darle acceso**.

## Cómo dar un código para un PIN nuevo

Antes de crearlo, comprueba que es el dueño:

- Te escribió por WhatsApp desde el celular de la bodega. Si fue desde otro número, no sigas.
- Te dijo el nombre de su bodega y más o menos cuándo la registró.

Si le robaron el celular, espera a que recupere su número con su operador: quien tiene ese celular puede escribirte desde su WhatsApp. Si dice que no creó esa bodega, no le des un código: vería datos de otra persona. Mira **Cómo liberar un número**.

1. En el panel, busca la bodega, tócala y toca **Olvidó su PIN**.
2. Marca **Ya comprobé las dos cosas** y toca **Crear código**.
3. Toca **Copiar mensaje** y luego **Abrir su WhatsApp**. Pega el mensaje en ese chat y en ningún otro.
4. Toca **Listo**. Al salir de ahí, el código no se vuelve a mostrar.

El código sirve una vez y vence a las 24 horas. Si creas otro, el anterior deja de servir. Puedes crear hasta 20 códigos en 24 horas.

## Cómo liberar un número

Sirve cuando alguien registró una bodega con el celular de otra persona. Solo se puede si esa bodega nunca tuvo un pago anotado. **No se puede deshacer.**

Hazlo solo si te escribieron desde ese número y dicen que no crearon la bodega.

Hazlo cuando la dueña del número esté en el chat, lista para crear su bodega en ese momento: quien lo usaba podría registrarlo otra vez. Si pasa, puedes liberarlo de nuevo.

1. En el panel, busca la bodega, tócala y toca **Liberar número**.
2. Marca **Me escribieron desde** (sale el número) y toca **Sí, liberar**.
3. Sale que ese número ya puede crear su bodega. Avísale por WhatsApp.

Quien usaba esa bodega ya no puede entrar. Sus datos se guardan, pero nadie los ve. Puedes liberar hasta 20 números en 24 horas.

## Cómo probar el PIN olvidado

Usa datos inventados. El número de ejemplo es `900 000 009`: nadie contesta ahí.

1. Pon `CONTACTO_WHATSAPP=900000009`, como en **Tu WhatsApp de contacto**, enciende el servidor y abre el panel.
2. En el celular, registra una bodega de prueba. Luego ve a **Ajustes** y toca **Salir**.
3. Toca **Ya tengo cuenta** y, en **Ingresar**, toca **¿Olvidaste tu PIN?**. Se ven los tres pasos y el botón **Escribir por WhatsApp**.
4. En el panel, busca la bodega, toca **Olvidó su PIN**, marca **Ya comprobé las dos cosas** y toca **Crear código**.
5. En el celular, toca **Ya tengo mi código**. Escribe el celular de la bodega, el código de la pantalla del panel y un PIN nuevo dos veces. Toca **Crear mi PIN**.
6. Sale **Inicio** con «Listo. Ya vale tu PIN nuevo.»
7. Ve a **Ajustes**, toca **Salir** y luego **Ya tengo cuenta**: el PIN de antes ya no entra y el nuevo sí.
8. Toca **Salir**, luego **Ya tengo cuenta**, **¿Olvidaste tu PIN?** y **Ya tengo mi código**. Prueba el mismo código otra vez: la app dice que no sirve. Vuelve e ingresa con tu PIN nuevo.
9. Para liberar un número, toca **Salir** y registra otra bodega de prueba con otro celular inventado.
10. En el panel, busca esa bodega, toca **Liberar número**, marca **Me escribieron desde** y toca **Sí, liberar**.
11. En menos de un minuto, con la app abierta, el celular vuelve a **Ingresar**. Con ese mismo número se puede crear otra bodega: toca **Crear mi bodega**.

## Cómo probar «Solo ver»

Una bodega queda en **Solo ver** cuando se le termina el plan: puede mirar todo, pero no vender ni anotar. Sirve para probarlo sin esperar semanas.

**Solo para la base de prueba de tu computadora.** Nunca corras este comando con datos de una bodega real.

1. Enciende el servidor y registra una bodega de prueba con el nombre `Bodega de prueba`. Mira **Cómo registrar una bodega de prueba**. Crea un producto.
2. Abre una terminal en la carpeta del proyecto y corre:

```bash
docker compose -f infra/docker-compose.yml exec db psql -U mb_migra -d mi_bodega -c "UPDATE bodegas SET prueba_hasta = ((now() AT TIME ZONE 'America/Lima')::date - 6)::timestamp AT TIME ZONE 'America/Lima', pago_hasta = NULL, suscripcion_en = now() - interval '1 day' WHERE nombre = 'Bodega de prueba'"
```

3. Debe salir `UPDATE 1`. Si sale `UPDATE 0`, el nombre no es igual. Si sale un número mayor, se vencieron todas las bodegas de prueba con ese nombre.
4. Abre la app en el celular, con internet, y espera medio minuto.
5. En **Inicio** sale **Tu bodega está en «Solo ver»**: «Tu plan terminó el (fecha). Puedes ver todo lo tuyo, pero no vender ni anotar. Tus datos siguen guardados.» Tiene los botones **Ver mi plan** y **Probar de nuevo**. Si tenías una venta a medias, la puedes terminar.
6. Toca **Ajustes** y luego **Mi plan**. Sale tu plan con la etiqueta **Solo ver** y «Terminó el (fecha). Puedes ver todo lo tuyo, pero no vender ni anotar. Tus datos siguen guardados.»

Un vendedor ve en **Inicio** «Por ahora no se puede vender ni anotar. Avísale al dueño.», sin **Ver mi plan**. El dueño no puede agregar vendedores mientras tanto.

Para ver los avisos de antes, corre el mismo comando con otro número en lugar de `- 6`. Cierra la app y ábrela otra vez: el aviso sale en **Inicio**.

| Pon | Qué dice el aviso |
| --- | --- |
| `+ 6` | Tu prueba gratis termina el (dentro de 5 días) |
| `+ 2` | Tu prueba gratis termina mañana |
| `- 1` | Tu plan terminó. Puedes vender hasta el (dentro de 3 días) |

Para activarla otra vez:

1. Abre el panel, como en **Cómo abrir el panel**.
2. Toca el filtro **Todas** y busca `Bodega de prueba`. Tócala.
3. Toca **Activar o ampliar**, elige el plan y 1 mes, escribe 0 en **¿Cuánto te pagó?** y toca **Sí, activar**.
4. En el celular, deja la app abierta: en medio minuto vuelve sola. Ya puedes vender y anotar.

## Para empezar de cero

Corre `docker compose -f infra/docker-compose.yml down -v`. Borra todo: la base, las bodegas de prueba, sus fotos, la cuenta del administrador y la clave de los PIN. Después vuelve a correr el paso 1 de arriba.

Para no esperar en las pruebas, empieza de cero: así se quitan los bloqueos.

## Si algo no funciona

- **El cortafuegos bloquea el puerto 8080 u 8081.** Permite Node.js y Docker en el cortafuegos de Windows, o abre esos puertos.
- **Expo Go dice que el proyecto usa otra versión.** Instala la versión de Expo Go para SDK 58 desde expo.dev/go y vuelve a escanear.
- **El celular está en otra red.** Conecta el celular al mismo wifi que la computadora y vuelve a escanear.

## Cómo apagar todo

- En la terminal donde corre `npm run app`, presiona `Ctrl + C`. Lo mismo donde corre `npm run panel`.
- Para apagar el servidor y la base, corre: `docker compose -f infra/docker-compose.yml down`

Los comandos son iguales en PowerShell.
