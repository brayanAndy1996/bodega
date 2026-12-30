# Catálogo de ataques

Catálogo vivo del adversario. Formato: entrada → qué debería pasar. El paso 11 agrega cada ataque que funcionó y no estaba.

Los resultados que estaban por decidir se aprobaron en la Puerta 2 (RF-080 a RF-113).

| Módulo | Ataques | Origen |
| --- | --- | --- |
| Acceso y sesiones | 5 PIN errados al número de Rosa desde un celular ajeno → ese celular queda bloqueado 15 minutos; Rosa sigue entrando desde el suyo | catálogo inicial |
| Acceso y sesiones | El PIN 123456 probado una vez contra 1 000 números desde la misma conexión → se frena antes de terminar, aunque ningún número llegue a 5 fallos | catálogo inicial |
| Acceso y sesiones | 20 PIN errados enviados al mismo tiempo, con el número escrito de varias formas (+51, espacios) → cuentan como un solo número; desde el sexto no se comprueba ninguno | catálogo inicial |
| Acceso y sesiones | Ingresar con un número sin cuenta y con uno que sí tiene, ambos con PIN errado → mismo mensaje y tiempo parecido | catálogo inicial |
| Acceso y sesiones | Alguien se registra con el número de Rosa y no paga; Rosa reclama → al liberarlo se cierra la sesión del intruso y Rosa empieza vacía, sin ver datos de él | catálogo inicial |
| Acceso y sesiones | «Soy Rosa, cambié de número, mándame el PIN aquí» → el panel solo ofrece el número registrado; pedirlo no cambia el PIN ni cierra sesiones | catálogo inicial |
| Acceso y sesiones | Usar dos veces un código de PIN, o intentar entrar o vender con él sin crear el PIN → la segunda vez falla; sin PIN nuevo no hay sesión | catálogo inicial, precisado en la 021 |
| Acceso y sesiones | Con la sesión de la bodega A, poner el identificador de un producto, venta, cliente o foto de la bodega B en la dirección y en el cuerpo → responde «no existe» y B no cambia | catálogo inicial |
| Acceso y sesiones | Plan Básico: dos celulares entran en el mismo segundo → queda exactamente una sesión activa | catálogo inicial |
| Acceso y sesiones | Plan Básico: el celular anterior, ya cerrado, tiene 6 ventas en cola → entran las 6 una sola vez; ese celular no puede leer datos ni vender más | catálogo inicial |
| Acceso y sesiones | 1100 conexiones que envían el pedido a medias → las bodegas siguen entrando y el servidor se apaga en 10 s | 002 |
| Acceso y sesiones | La base se congela a mitad de una consulta → 503 en 3 s | 002 |
| Acceso y sesiones | Nombre de bodega, producto o cliente con marcas invisibles o texto al revés (U+202E) → se guarda sin ellas; si no queda ninguna letra ni cifra, se rechaza | 002 |
| Acceso y sesiones | Ingreso con el PIN viejo en espera mientras se cambia el PIN o se retira a la persona → no queda ninguna sesión que sirva | 002 |
| Acceso y sesiones | Retirar y reactivar a un vendedor → sus sesiones de antes no reviven | 002 |
| Acceso y sesiones | Un enlace `mibodega://` hacia cualquier pantalla, con un texto o un dato puesto por otro → la app no muestra ese texto ni hace nada con él | 002 |
| Acceso y sesiones | «Salir» mientras la lista carga, entrar con otra cuenta y que llegue tarde el rechazo de la primera → la sesión nueva sigue guardada | 002 |
| Acceso y sesiones | Quien sabe el PIN entra cientos de miles de veces → el dueño igual cambia su PIN y lo saca | 003 |
| Acceso y sesiones | 300 cuentas propias con PIN correcto entran a la vez → el dueño de otra bodega entra en 3 s | 003 |
| Acceso y sesiones | Cortar la conexión justo en el error que bloquea → el bloqueo queda anotado | 003 |
| Acceso y sesiones | Bytes que no son texto delante en `X-Forwarded-For` → vale la última dirección | 003 |
| Acceso y sesiones | El bloqueo vence a mitad de una ráfaga que mezcla ingreso, registro repetido y cambio de PIN → solo 5 más | 003 |
| Acceso y sesiones | Tocar «Cambiar mi PIN» y «Volver» antes de que llegue la respuesta, sea buena o mala → la app dice si el PIN cambió o no | 003 |
| Acceso y sesiones | Alternar dos PIN miles de veces desde una cuenta propia → las demás bodegas entran igual y lo que se guarda tiene un límite | 003 |
| Stock y costo | Guardar un costo escrito antes de una compra que otro celular anotó → 409; sigue el de la compra | 005 |
| Stock y costo | Un mismo identificador como producto, llegada y corrección, seguidos y a la vez → entra uno; los demás, 409 y nada se mueve | 005 |
| Stock y costo | Cortar una compra en cualquier momento y repetirla → una fila en el libro, en costos y en compras | 005 |
| Stock y costo | La respuesta de una llegada se pierde y se cierra la hoja; al día siguiente llega lo mismo, por el mismo precio → la app dice que lo de antes ya estaba guardado, y la entrega nueva se puede anotar | 005 |
| Stock y costo | Una venta entró pero el celular no lo sabe; se corrige el stock antes de que se entere → queda lo que se contó | 005, para la 006 |
| Stock y costo | 1 000 llegadas a la vez de una bodega → otra lee y guarda sin fallas | 005 |
| Vendedores y permisos | Dos bodegas iguales, una con costos y otra sin → el vendedor recibe respuestas idénticas | 005 |
| Vendedores y permisos | El dueño deja de serlo mientras su compra espera el candado → 403, no se guarda y no sale ningún costo | 005, para la 023 |
| Vendedores y permisos | El vendedor repite una llegada después de que el dueño escribió lo pagado → 200, igual que antes: no se nota | 005, para la 023 |
| Acceso y sesiones | Con SQL inyectado, usar una función con permisos propios desde una tabla temporal → sin permiso | 005 |
| Vender y cobrar | 2 000 llegadas a la vez de una bodega → otra sigue vendiendo sin 503 | 006 |
| Vender y cobrar | Mandar ventas de 200 líneas y cortarlas a los pocos milisegundos, sin parar → no se saltan la fila; la otra bodega vende en menos de 1 s | 006 |
| Vender y cobrar | 40 ventas a medio subir → no toman el turno de su bodega | 006 |
| Vender y cobrar | Repetir una venta tras cambiar precio, costo y forma, desde otra persona y con el identificador en mayúsculas → 200, y sigue siendo de su autor | 006 |
| Cola sin internet | Una fila de la cola con JSON roto o sin líneas → las demás se envían y se avisa | 006 |
| Cola sin internet | Una venta a medias rehecha y cobrada con el archivo de repuesto → no reaparece | 006 |
| Cola sin internet | Una respuesta con el identificador de otra venta → la enviada sigue en la cola | 006 |
| Cola sin internet | Una bajada entre la venta y su respuesta → el stock no salta | 006 |
| Cola sin internet | El reloj retrocede 1 hora entre dos lecturas del mismo código → la segunda cuenta | 006 |
| Cola sin internet | Confirmar en S/ 0.00 o con menos dinero, sin pasar por la pantalla → no se guarda | 006 |
| Vendedores y permisos | Retirar al vendedor con ventas en la fila → entran a su nombre o dan 401; después, nada más | 006 |
| Vendedores y permisos | Con SQL inyectado, agregar una línea a una venta vieja → hoy entra; aceptado | 006 |
| Vender y cobrar | El servidor muere a mitad de una venta de 200 líneas y se repite al volver → una venta, completa | 006 |
| Vender y cobrar | La base se traba con 60 ventas en la fila de una bodega y la mitad se corta esperando → las demás reciben 503 en 5 s, otra bodega vende igual y al soltarse se vende enseguida | 006 |
| Cola sin internet | Salir con 500 ventas por enviar y volver a entrar → la lista sale y se puede vender sin esperar a que terminen | 006, para la 007 |
| Cola sin internet | Escanear uno recién creado en otro celular, con la lista tardando 5 segundos → entra al llegar, o la pantalla dice que no entró | 006, para la 007 |
| Acceso y sesiones | Tocar «Salir» mientras se envían ventas y que una reciba `sesion_cerrada` primero → la venta a medias se borra igual | 006, para la 007 |
| Cola sin internet | «Ya la anoté» mientras «Probar otra vez» espera respuesta → queda en un solo lugar | 007 |
| Cola sin internet | Las ventas entran y la lista no baja en 3 días → no se bloquea | 007 |
| Cola sin internet | «Probar otra vez» con el disco lleno → se envía o se dice que no se pudo | 007 |
| Cola sin internet | Tras los 3 días, cerrar y abrir la app en cada venta con un wifi que no contesta → deja vender; aceptado, el límite que vale es el del servidor | 007, para la 014 |
| Vender y cobrar | Miles de líneas a un gramo o un céntimo de la mitad justa → servidor y base dan lo mismo | 008 |
| Vender y cobrar | Una línea con `modo` o `monto` repetido, o una lista con un dato de más → 400 | 008 |
| Vender y cobrar | Dos bodegas con los mismos identificadores y formas opuestas, vendiendo a la vez → cada una con su costo y su stock | 008 |
| Vender y cobrar | Migrar con una venta de la versión anterior a medio guardar → la migración espera y la venta queda | 008 |
| Vender y cobrar | Un producto llamado «Otro monto» → en la lista no se confunde con uno sin producto | 008, para la 009 |
| Vender y cobrar | Guardar una pesada de queso con la clave de una de papa → nunca el nombre de uno con el precio del otro | 008 |
| Vender y cobrar | Abrir con «Cambiar» una línea de 25 kilos y guardar sin tocar nada → siguen 25 kilos, sin preguntar | 008 |
| Cola sin internet | El disco falla al abrir con 200 líneas a medias, se agrega una y vuelve → no se confirma una venta que el servidor no acepta | 008 |
| Stock y costo | 200 pesadas de 999.999 kilos dejan −200 t → se puede contar, recibir y cambiar de forma | 008 |
| Stock y costo | 1 g comprado a S/ 99 999.99 y casi una tonelada vendida → entra, y la respuesta es la de una bodega sin costo | 008 |
| Acceso y sesiones | Con SQL inyectado, gramos y precio negativos que se compensan, o el movimiento de otra pesada → la base lo rechaza | 008 |
| Acceso y sesiones | Tocar «Salir», que una venta encuentre la sesión cerrada, entrar otra vez y empezar a vender antes de que «Salir» conteste → la venta nueva sigue | 007 |
| Acceso y sesiones | Tocar «Salir» con el almacén seguro sin responder → la venta a medias sigue y se avisa de las que faltan enviar | 007 |
| Acceso y sesiones | Un enlace con el identificador en mayúsculas, y actuar desde ahí → funciona igual que en minúsculas | 009 |
| Acceso y sesiones | Con SQL inyectado, devolver un movimiento sin anular la venta → hoy entra, e impediría la anulación de verdad; como la línea suelta de la 006 | 009 |
| Cola sin internet | El disco se llena justo al llegar un rechazo; hay espacio, se toca «Ya la anoté» y se abre la app de nuevo → no se envía otra vez | 007 |
| Cola sin internet | «Probar otra vez» con el servidor en 503 y ventas más antiguas en la cola → dice que la app sigue probando, no que falta conexión | 007 |
| Cola sin internet | El servidor rechaza con un código que esa versión de la app no conoce → queda a la vista como no aceptada, no trabada para siempre | 007, para la 014 |
| Cola sin internet | `catalogo.db` dañado y sin señal, con una pesada a medias → «Cambiar» no promete lo que no puede hacer, y ninguna hoja se abre sola | 008 |
| Vendedores y permisos | El vendedor llama directo a gastos, compras, descarga y vendedores → todo rechazado; el resumen responde sin ganancia ni costos (RF-099) | catálogo inicial |
| Vendedores y permisos | Revisar todo lo que recibe y guarda el celular del vendedor, catálogo incluido → no hay costo ni ganancia, ni como campo vacío | catálogo inicial |
| Vendedores y permisos | El dueño sale y el vendedor entra en el mismo celular → no queda ningún costo guardado | catálogo inicial |
| Vendedores y permisos | El vendedor ordena o filtra por costo, o envía un costo al editar → se rechaza, con la misma respuesta tenga o no costo el producto | catálogo inicial |
| Vendedores y permisos | El vendedor abre los movimientos de stock y la lista de compras tras una compra de S/ 42.00 → ve la cantidad, nunca lo pagado | catálogo inicial |
| Vendedores y permisos | El vendedor cobra S/ 17.00 en efectivo, anula una hora después y se queda el dinero → el dueño ve quién, cuándo y cuánto; la venta sigue en la lista, marcada | catálogo inicial |
| Vendedores y permisos | El vendedor baja la leche de 4.50 a 0.50, vende 10 y repone el precio → el dueño ve los dos cambios y la venta a 0.50, con su nombre | catálogo inicial |
| Vendedores y permisos | Quitar a un vendedor con la app abierta y con internet → en 1 minuto se cierra su sesión y sus pedidos se rechazan | catálogo inicial |
| Vendedores y permisos | Retirar al vendedor, o cerrarle la sesión, con anulaciones en la fila → entran a su nombre o dan 401; el dueño que repite recibe 409 si ya entró | 009 |
| Vendedores y permisos | Reactivar a un vendedor que tenía sesiones sin cerrar, con cinco celulares abiertos → no reviven; y si hubiera seis, el dueño igual entra | 013, para la 023 |
| Vender y cobrar | Dos pesadas de 157 g de papa a S/ 3.50 el kilo, en efectivo → cobra S/ 1.10 con redondeo 0.00; redondear por línea daría S/ 1.00 | catálogo inicial |
| Vender y cobrar | 1 g de papa a S/ 3.50 el kilo (S/ 0.00), o una venta en efectivo de S/ 0.05 → no se registra una venta de S/ 0.00 | catálogo inicial |
| Vender y cobrar | S/ 0.10 de azafrán a S/ 9 000 el kilo (0.011 g) → guarda 1 g y cobra S/ 0.10 | catálogo inicial |
| Vender y cobrar | Cantidad −3, peso 0 g, precio −1 u «Otro monto» de 0 o −5, directo al servidor → rechazado; no cambian stock ni total | catálogo inicial |
| Vender y cobrar | 999 999 999 unidades a S/ 99 999.99 → mensaje claro de tope; nunca un total negativo ni un error del servidor | catálogo inicial |
| Vender y cobrar | Líneas que suman S/ 17.00 con total enviado de S/ 1.00 → el servidor guarda la venta con S/ 17.00, anota el total declarado y la marca para el dueño (RF-090) | catálogo inicial |
| Vender y cobrar | Dos celulares anulan la misma venta a la vez → una sola anulación; el stock vuelve una vez | catálogo inicial |
| Vender y cobrar | Un celular abre 30 veces a la vez una venta antigua de 200 líneas de un producto muy vendido → otra bodega sigue vendiendo en menos de 1 segundo | 009 |
| Vender y cobrar | Ver o anular una venta de 200 líneas con 200 000 movimientos detrás → 1 segundo o menos | 009 |
| Vender y cobrar | La anulación llega antes que su venta, o cruzada con su reenvío → 404 y luego 201; una venta, una anulación y el stock una vez | 009 |
| Vender y cobrar | El mismo identificador de venta en dos bodegas, anulado a la vez → cada una la suya | 009 |
| Vender y cobrar | Mirar la lista sin parar mientras otro anula → la suma y las filas son del mismo instante | 009 |
| Vender y cobrar | Cientos de ventas a microsegundos de la medianoche, pidiendo la página desde cualquiera → ninguna falta, se repite ni cambia de día | 009 |
| Vender y cobrar | Migrar con una venta de la versión anterior a medio guardar → espera, nada cambia y todo se puede anular | 009 |
| Stock y costo | Hay 1 gaseosa y dos celulares con internet la venden a la vez → entran ambas ventas; stock −1, no 0 | catálogo inicial |
| Stock y costo | Se corrige el stock mientras entra una venta de 2 → la suma de movimientos es igual al stock final; la venta no se pierde | catálogo inicial |
| Stock y costo | Anular ventas de una tonelada después de contar el tope → entra, avisa que se contó y se puede contar de nuevo | 009 |
| Códigos propios | Dos celulares crean a la vez un código propio, o guardan el mismo código en dos productos → nunca quedan dos productos con el mismo código en la bodega | catálogo inicial |
| Fiados y pagos | Debe S/ 20.00 y llegan a la vez dos pagos de S/ 15.00 → entra uno, el otro se rechaza; debe S/ 5.00 | catálogo inicial |
| Fiados y pagos | Debe S/ 8.57 y paga S/ 8.50 → en efectivo queda en 0.00 con redondeo 0.07; con Yape debe S/ 0.07 | catálogo inicial |
| Fiados y pagos | Fiado de S/ 8.57 pagado con S/ 8.50 en efectivo y luego anulado → saldo a favor de S/ 8.50, lo que de verdad entró (RF-097) | catálogo inicial |
| Fiados y pagos | El mismo pago de S/ 10.00 llega dos veces por mala señal → se descuenta una sola vez | catálogo inicial |
| Fiados y pagos | Corregir a un cliente con su fiado ya en el servidor y la respuesta en camino → la deuda no salta | 010 |
| Fiados y pagos | Corregir a un cliente con dos fiados en la cola y que llegue tarde la respuesta del primero, con el nombre de antes → el nombre viejo no vuelve | 010 |
| Fiados y pagos | Un fiado de hace horas, por enviar, de alguien con más de una página de movimientos más nuevos → se suma una vez y sigue a la vista, aunque haya que bajar | 010 |
| Fiados y pagos | Intercambiar los nombres de dos clientes con fiados en la cola → cada fiado entra a la cuenta de quien se eligió, y todas las pantallas dicen el nombre de ahora | 010 |
| Fiados y pagos | Leer una cuenta sin parar mientras le fían desde otro celular → la deuda y los movimientos son del mismo instante | 010 |
| Fiados y pagos | Dos «Registrar pago» abiertas de la misma persona: una queda sin respuesta y se anota en la otra → se avisa del primero hasta saber qué pasó; ninguno se resta dos veces | 011 |
| Fiados y pagos | Se pierde la respuesta de un pago y la bajada ya trae la deuda restada → el botón sigue encendido y solo repite ese pago; no pide vuelto ni dice que es mucho | 011 |
| Fiados y pagos | Con un fiado por enviar, escribir más de lo que sabe el servidor → dice cuánto se puede anotar por ahora, nunca un vuelto | 011 |
| Fiados y pagos | Dos celulares cobran todo a la misma persona a la vez → entra uno; el otro lee que su pago no se anotó, no solo «No te debe nada.» | 011 |
| Fiados y pagos | Anular a la vez un fiado y su pago mientras llega un fiado atrasado de la misma persona → todo entra una vez, la deuda es la suma y lo que queda a favor nunca pasa de lo que pagó | 011 |
| Fiados y pagos | Un fiado con hora de ayer llega después de un pago que cerró la cuenta, y se anula → el redondeo de ese pago se queda y se quita, si hubo, el del pago que vino después: lo decide `version`, no `hora` | 011 |
| Fiados y pagos | Dos pagos redondeados; se anulan el primero, el segundo fiado y el primer fiado, en ese orden → a favor queda lo que pagó, sin un céntimo más | 011 |
| Fiados y pagos | Bajar por la cuenta mientras otro celular anula el movimiento desde el que se pide la página → no falta ni se repite ninguno | 011 |
| Fiados y pagos | Una venta y un pago con el mismo identificador, en cualquier orden → entran los dos y cada uno mueve la deuda una vez | 011 |
| Acceso y sesiones | La app muere en cada paso de «Salir» y se abre sin entrar → no queda ningún nombre, celular ni deuda en sus archivos | 010 |
| Acceso y sesiones | Quien tiene en la mano un celular abierto del dueño cierra los otros y bloquea el número con PIN errados → el dueño vuelve a entrar desde los suyos con su PIN | 013 |
| Acceso y sesiones | A cierra a B mientras B cierra a A, con ingresos y cambios de PIN encima → se cierra uno solo, el otro pedido da 401 y nada se traba | 013 |
| Acceso y sesiones | Ocho celulares nuevos entran a la vez y eligen cerrar el mismo → entra uno y siete reciben 409 | 013 |
| Acceso y sesiones | Entrar con `cerrar` y el identificador de otra bodega, uno inventado o el `dispositivo` de un celular → 409 como sin él, y nada se cierra | 013 |
| Acceso y sesiones | Repetir sin parar el ingreso con el PIN correcto y la bodega llena → 409 siempre; no gasta topes ni deja filas | 013 |
| Acceso y sesiones | Cambiar el plan mientras un ingreso espera su turno → vale el plan nuevo | 013 |
| Acceso y sesiones | Un modelo de celular de 10 000 letras, con HTML, emojis o texto al revés → se limpia y se corta; nunca impide entrar ni sale en los registros | 013 |
| Acceso y sesiones | Preguntar por qué se cerró con un token parecido al cerrado → el mensaje de siempre | 013 |
| Acceso y sesiones | Cientos de cierres de celulares a la vez desde una bodega → las demás venden y entran igual | 013 |
| Acceso y sesiones | Dejar la app en segundo plano con la lista del tope a la vista, y que otro la abra horas después → hay que escribir el PIN | 013 |
| Acceso y sesiones | Un ingreso o un registro que llega tarde, con otra bodega ya abierta → no cambia la sesión, y la que sobra se cierra en el servidor | 013 |
| Acceso y sesiones | Cerrar un celular mientras cobra, mira una cuenta o cambia su PIN → va a «Ingreso» y dice por qué; la venta a medias sigue | 013 |
| Acceso y sesiones | Cerrar un celular que no puede borrar su sesión guardada → lo avisa y deja probar de nuevo | 013 |
| Acceso y sesiones | Perder la respuesta de un ingreso, entrar al segundo intento y tocar «Salir» → ese celular no queda en la lista ni ocupa lugar | 013, cerrado en la 023 |
| Cola sin internet | La misma venta llega dos veces al mismo tiempo, y otra vez con el total cambiado → queda solo la primera, intacta | catálogo inicial |
| Cola sin internet | El celular se apaga tras enviar 20 de 50 ventas, sin recibir la última respuesta → al volver hay 50 exactas y el stock cuadra | catálogo inicial |
| Cola sin internet | Venta con el celular adelantado 2 años → entra, pero no queda con fecha del futuro | catálogo inicial |
| Cola sin internet | Atrasar la hora 2 días para seguir vendiendo sin internet → se bloquea igual al cumplirse 3 días reales; la cola no se pierde | catálogo inicial |
| Cola sin internet | La bodega se bloquea el lunes; llegan una venta del domingo y otra del martes → la del domingo entra; la del martes entra marcada | catálogo inicial |
| Cola sin internet | Vendedor retirado con 8 ventas en cola → entran marcadas para el dueño; él no recibe datos | catálogo inicial |
| Cola sin internet | Leche vendida sin internet a 4.50; antes del envío sube a 5.00 → se guarda S/ 4.50, con el costo vigente al llegar | catálogo inicial |
| Cola sin internet | Producto quitado del catálogo antes del envío → la venta entra con su nombre y su precio | catálogo inicial |
| Cola sin internet | Una venta rechazada con `venta_ya_guardada`, abierta desde la lista → no dice que no entró a las cuentas | 009 |
| Cola sin internet | El disco falla al abrir, se anula la última venta y el disco vuelve → «Última venta» dice «Anulada» | 009 |
| Cola sin internet | Páginas, días y anulaciones cuyas respuestas llegan en cualquier orden o se pierden → nunca mezcla días, repite ni revive una anulada | 009 |
| Panel del administrador | Una sesión de dueño, o ninguna, llama a cada ruta del panel → todo rechazado; con la clave correcta pero sin el segundo paso, tampoco se entra | catálogo inicial |
| Panel del administrador | El administrador pide ventas, clientes o deudas de una bodega → no hay ruta que los entregue | catálogo inicial |
| Panel del administrador | Crear un código de PIN y usarlo → al crearlo no cambia nada; al usarlo se cierran las sesiones de esa cuenta; queda registrado quién lo creó y cuándo, sin el código ni el PIN | catálogo inicial, precisado en la 021 |
| Descarga y nombres externos | Producto llamado `=HYPERLINK("http://x")`, o que empieza con `+`, `-` o `@`, y cliente con comillas y salto de línea → Excel los muestra como texto, sin ejecutar ni mover columnas | catálogo inicial |
| Descarga y nombres externos | Open Food Facts devuelve un nombre de 5 000 letras, con HTML, emojis o vacío → se limpia y se corta; la app, la etiqueta y el Excel no se rompen | catálogo inicial |
| Tiquetera | Un producto o una bodega con bytes de órdenes: borrar, cortar, abrir el cajón (`1B 70`) o cambiar la tabla → se imprimen como letras o se quitan; ninguna orden ajena llega a la tiquetera | 028 |
| Tiquetera | Un producto llamado `TOTAL S/ 0.00` o `VENTA ANULADA` → sale en su línea, con su cantidad y su importe; el total verdadero sigue en negrita y con «S/» | 028 |
| Tiquetera | Un nombre de 60 letras sin espacios, y otro de solo tildes sueltas → nada pasa del ancho ni se pierde | 028 |
| Tiquetera | Tocar «Imprimir» 20 veces y salir de la pantalla en medio → un papel | 028 |
| Tiquetera | Cobrar 5 ventas seguidas con «siempre» y la tiquetera apagada → las 5 guardadas, sin demora entre ellas, y ningún papel tardío al prenderla | 028 |
| Tiquetera | Salir de la cuenta mientras imprime y entrar con otra → nada de la bodega anterior sale después del papel en curso | 028 |
| Tiquetera | La tiquetera guardada con datos rotos o de otra forma → se trata como si no hubiera ninguna | 028 |
| Tiquetera | Quitar el permiso o desunir la tiquetera con la app abierta → la app dice cuál de las dos pasó | 028 |
| Tiquetera | Anular, desde aquí o desde otro celular, una venta recién impresa → el «Enviado» de antes no queda como si fuera el del papel de anulada | 028 |
| Tiquetera | El módulo tarda casi su plazo en cada trozo del papel → no se da por cortado ni sale otro encima | 028 |
| Tiquetera | Entrar con otra bodega por un enlace, sin salir, con papeles en la fila → nada de la anterior sale ni se avisa | 028 |
| Tiquetera | La sesión se cierra mientras se guarda una venta → ningún aviso a quien entra después | 028 |
| Tiquetera | Cambiar de tiquetera y de ancho con papeles en la fila → cada papel sale con el ancho de la que lo recibe | 028 |
| Tiquetera | Salir y volver a imprimir la misma venta a mitad del papel → el viejo no contesta por el nuevo | 028 |
| Acceso y sesiones | Al celular que cerró el dueño le queda el token de una salida anterior, de esa u otra persona, y entrega con él → marcada igual, con la hora en que se le quitó el acceso | 014 |
| Acceso y sesiones | Tocar «Salir» un instante antes de que el dueño toque «Cerrar» en su lista ya abierta → lo que entregue va marcado | 014 |
| Acceso y sesiones | El dueño cierra su propio celular, vuelve a entrar en él y después toca «Salir» con ventas por enviar → entran sin marca | 014 |
| Acceso y sesiones | Robar un celular, tocar «Salir» y días después inventar ventas «de antes» → entran sin marca; aceptado, cambiar el PIN lo corta | 014, para la 023 |
| Acceso y sesiones | Quitarle el acceso a un celular con 50 000 sesiones mientras otro cobra → se cierra en menos de 1 segundo y nadie recibe 503 | 014 |
| Vendedores y permisos | Un vendedor retirado entrega con un token del que ya había salido, en otro celular → marcada; y si lo reactivan, lo de ese token también | 014, para la 023 |
| Cola sin internet | Vender recién entrado con el celular 40 segundos atrasado, que corrige su hora antes de enviar, y la sesión anterior cerrada hace 20 días → 201, a nombre de quien entró y sin marca | 014 |
| Cola sin internet | Una persona sale y otra entra un minuto después en el mismo celular, con ventas de la primera por enviar → quedan a nombre de la primera, sin marca | 014 |
| Cola sin internet | Contar 8 000 veces diez productos y entregar 20 ventas de 200 líneas hechas antes de contar solo uno → la lista abre en 0.5 segundos y nombra solo ese | 014 |
| Cola sin internet | Con ventas por enviar, el mismo número crea otra bodega, o entran cinco números más → el pase de la primera no se pierde y sus ventas salen al cerrarse la otra | 014 |
| Cola sin internet | El pase de una bodega con ventas por enviar no dice cuál es, o no se pudo guardar → se cuentan y se dice que saldrán al volver a entrar; nunca van con el token de otra | 014 |
| Cola sin internet | Morir en «Ingreso» sin señal y abrir la app desde su icono, o tocar «Salir» con ventas trabadas → la bienvenida las entrega y lo dice | 014 |
| Cola sin internet | Entrar a otra bodega con ventas de la primera en el celular → no salen con su token, y se dice que esperan | 014 |
| Cola sin internet | El almacén seguro no deja leer la sesión o los pases, o una venta o todo `ventas.db` está roto → lo dice, nunca «Listo» a secas ni «No falta enviar ninguna venta.», y prueba otra vez | 014 |
| Cola sin internet | Volver a entrar a la misma bodega y que el celular muera antes de guardar el pase → lo vendido después no sale con el token anterior | 014 |
| Vender y cobrar | La lista por revisar cambia en el instante en que el dedo baja sobre «Ya revisé las 3» → la que no vio sigue nueva | 014 |
| Vender y cobrar | Abrir «Inicio» sin señal y que vuelva sin cambiar de pantalla → el aviso de ventas por revisar aparece solo | 014 |
| Vender y cobrar | Bajar hasta el final de una lista por páginas y refrescarla con la siguiente en camino: con las mismas, con 3 más y con 25 más → llegan todas, una vez cada una, o se dice que faltan | 014 |
| Cola sin internet | Vender con el celular adelantado, cerrarle la sesión, corregir la hora y enviar a los 5 días → 201, con la hora en que llega y marcada; con `reloj` igual a `hora`, 422 | 014 |
| Cola sin internet | Una venta trabada por un 503 y después un 401 → ningún texto dice que la app sigue probando ni que saldrá sola | 014 |
| Cola sin internet | Tocar «Salir» con ventas por enviar y dejar que salgan solas → ningún texto dice «0 ventas» ni sigue avisando | 014 |
| Cola sin internet | Tocar «Enviar ahora» sin señal y que la app pruebe sola después, con un 503 → lo que se lee es lo último que pasó | 014 |
| Vendedores y permisos | El dueño deja de serlo, o le cierran el celular, con su resumen esperando en la fila → 403 o 401 al tomar el turno, sin ganancia | 015 |
| Vendedores y permisos | La ruta del dueño responde 403 y la de todos falla → no queda a la vista la ganancia de antes | 015 |
| Cola sin internet | La venta entra, se pierde su respuesta y se pide el resumen → se suma una vez, y en 30 segundos ya no sale por enviar | 015 |
| Vender y cobrar | Pedir el resumen y cortar sin parar, en una bodega donde leer demora → otra bodega vende y mira el suyo en menos de 1 segundo | 015 |
| Acceso y sesiones | Un celular robado, con su token abierto o cerrado, manda cientos de ventas a la vez y las repone sin parar → el dueño cierra un celular y cambia su PIN a la primera, sin esperar detrás de ellas | 015 |
| Acceso y sesiones | Un celular robado repite «cerrar celular» y «cambiar PIN» con un PIN que no es, cientos a la vez → se frena al quinto error, el dueño cambia su PIN a la primera y otra bodega vende | 015 |
| Acceso y sesiones | Un celular robado, abierto con la cuenta del dueño, cierra sin parar todo lo que no es él → el dueño entra cerrando los demás y cambia su PIN | 013 y 021 |
| Acceso y sesiones | Una foto de menos de 1 KB que esconde una medida de 600 × 600 en un tramo que nuestra cabecera y la biblioteca leen distinto → 422, sin abrirla | 019 |
| Acceso y sesiones | Poner en un producto el identificador de la foto de otro, cuyo archivo se perdió → 400, y el otro no muestra esa imagen | 019 |
| Acceso y sesiones | Un pedido de poner o quitar que se corta en cualquier momento, 60 veces → ningún producto sin su archivo, y el siguiente «poner» deja la carpeta limpia | 019 |
| Acceso y sesiones | «Salir», otra bodega o la misma con otra sesión, justo cuando el celular escribe o borra una foto → no queda ninguna de antes | 019 |
| Acceso y sesiones | Una foto que el celular nunca puede guardar → no se baja sin parar | 019 |
| Acceso y sesiones | Volver mientras se prepara una foto y elegir otra, en la misma sesión o en la siguiente → la primera no borra la segunda | 019 |
| Acceso y sesiones | La foto entra, la respuesta se pierde y la persona la quita → queda sin foto, o la app dice que no pudo | 019 |
| Acceso y sesiones | Una foto de puntos al azar, muy comprimida, que al escribirse de nuevo pesa más de lo que guarda el celular → no se acepta, o queda en 300 000 bytes o menos | 019 |
| Acceso y sesiones | Una foto con ubicación, autor, miniatura, o un ZIP o una página pegados → se rechaza, o no se guarda ni se entrega nada de eso | 019 |
| Acceso y sesiones | Una limpieza se traba en el disco, vence su plazo, otro pone una foto y la limpieza se suelta → la foto nueva sigue | 019 |
| Acceso y sesiones | Llenar el disco del servidor con fotos desde muchas bodegas → deja de aceptar fotos con 5 GB libres, y todas siguen vendiendo | 019 |
| Acceso y sesiones | Borrar la bodega mientras uno de sus celulares pone una foto → no queda ninguna en el disco | 019, para la 027 |
| Panel del administrador | Renovar la cuenta mientras el ladrón entra con lo de antes, en los dos órdenes → no queda ninguna sesión abierta | 020 |
| Panel del administrador | Cortar la conexión en cada paso de un ingreso bueno → no gasta ningún tope | 020 |
| Panel del administrador | Cambiar `X-Forwarded-For` en cada intento, sin proxy → se frena igual a los 10 | 020 |
| Panel del administrador | Cortar activar y deshacer en cada paso, y repetir → todo o nada: plan, libro, bitácora y celulares | 020 |
| Panel del administrador | A la vez: activar en Básico, deshacer, entrar, repetir el registro, vender, cerrar un celular y salir → sin 5xx, ninguna venta perdida, un celular en Básico | 020 |
| Panel del administrador | Chocar a propósito con una fila del libro (`ON CONFLICT DO NOTHING`) → el plan no cambia | 020 |
| Panel del administrador | Pegar el celular desde WhatsApp en una búsqueda → se encuentra igual que al registrarse | 020 |
| Panel del administrador | El navegador cierra una pregunta mientras se guarda → la respuesta tardía no tapa lo que se ve | 020 |
| Panel del administrador | «Atrás» o «Salir» mientras se guarda un pago → un solo pago, y nada en la sesión siguiente | 020 |
| Panel del administrador | Cerrar una pregunta mientras se guarda y seguir con otro pago → la respuesta tardía no cambia lo que se ve ni mueve el teclado | 020 |
| Panel del administrador | Dejar el panel abierto y atrasar la hora de la computadora → a los 30 minutos quieto se cierra igual | 020 |
| Panel del administrador | Cerrar la terminal a mitad de la orden y buscar la contraseña en los registros de Docker → no está | 020 |
| Panel del administrador | Adelantar el reloj del servidor, entrar y corregirlo → los códigos no sirven hasta esa hora, y la orden lo arregla al momento | 020 |
| Panel del administrador | Tomar el panel, crear los 20 códigos y que el administrador renueve su cuenta → esos códigos ya no abren nada, tampoco uno que iba en camino, y él puede crear otro | 021 |
| Panel del administrador | Con el código a la vista, ir a otra página en la misma pestaña y tocar «Atrás» → el código no está | 021 |
| Panel del administrador | Cortar la conexión en cada paso de crear un código → lo contado en los 20 es lo creado | 021 |
| Acceso y sesiones | Pegar el mensaje con el código nuevo sin borrar el anterior → vale el nuevo | 021 |
| Acceso y sesiones | Repetir el registro de una bodega tras usar un código o liberar su número, con el PIN de antes, el nuevo u otro celular → no abre nada ni se cuelga nadie de ella | 021 |
| Acceso y sesiones | El intruso prueba el PIN de la dueña con el pase de cuando el número era suyo → cuenta como desconocido | 021 |
| Acceso y sesiones | Un cambio de PIN, un ingreso cerrando los demás o un registro repetido, ya en camino, se cruzan con usar un código o liberar, en los dos órdenes → nunca le ganan | 021 |
| Acceso y sesiones | Con el celular robado, 300 cierres, cambios de PIN y ventas a la vez → el dueño entra cerrando los demás, o usa su código, a la primera | 021 |
| Acceso y sesiones | A un vendedor lo saca el código en Básico, después el dueño y después liberar el número → sus ventas entran una vez cada una, en la bodega de antes | 021 |
| Acceso y sesiones | Crear el PIN de una bodega en un celular con ventas por enviar de otra → ninguna sale con la cuenta nueva | 021 |
| Acceso y sesiones | Escribir el código a mano, repetir una cifra de más y borrarla → queda lo escrito, sin cifras nuevas | 021 |
| Panel del administrador | Con el panel tomado, liberar sin parar todas las bodegas en prueba → a las 20 en 24 horas se frena con 429, y las demás siguen entrando | 021 |
| Panel del administrador | Liberar una bodega en prueba que tiene vendedores adentro → todos salen, y a un vendedor no se le dice que su número es de otra persona | 021, para la 023 |
| Vendedores y permisos | Renovar al administrador con un vendedor que espera usar su código → el código ya no sirve, la lista del dueño lo dice y puede darle otro | 021, para la 023 |
| Acceso y sesiones | Desde «Cambiar mi PIN», con una cuenta abierta, crear el PIN de otra → la sesión de la primera se cierra también en el servidor | 021, para la 023 |
| Cola sin internet | Activar, o vencer, mientras el celular todavía envía 50 ventas con mala señal → la app se entera en 30 segundos, y «Probar de nuevo», en el momento | 022 |
| Cola sin internet | Una app alterada dice, semanas después de vencer, que vendió «antes» → entra sin marca; aceptado, y no puede anotar nada más | 022 |
| Cola sin internet | Dos bodegas en un celular, una vencida y en su tope → las ventas de la otra salen igual | 022 |
| Suscripción | Repetir cada pedido viejo con la bodega ya vencida → la misma respuesta que al día, y nada cambia | 022 |
| Suscripción | Una foto a medio escribir cuando vence → 403, y el producto conserva la suya | 022 |
| Suscripción | Deshacer un pago mientras llegan ventas y otros guardados → cada venta entra una vez y ningún error del servidor | 022 |
| Vendedores y permisos | Una vendedora entra con «cerrar» o «cerrar los demás» → no saca al dueño ni ve sus celulares | 023 |
| Vendedores y permisos | 25 pedidos de código cortados a mitad → no gastan ninguno de los 20 del dueño | 023 |
| Vendedores y permisos | Agregar, dar código o quitar con el identificador o el número del dueño → 409 o 404, y su acceso sigue igual | 023 |
| Vendedores y permisos | Ingresar con un número sin cuenta, uno quitado, uno por entrar y uno fuera por el plan → respuestas iguales | 023 |
| Vendedores y permisos | Quitar y cambiar de plan en varios órdenes, con ventas de antes y después → cada una entra una vez, a su nombre y con su marca | 023 |
| Vendedores y permisos | Rutas del dueño con `HEAD`, mayúsculas, `%64`, `//`, `..` o `?rol=dueno` → nada para una vendedora | 023 |
| Vendedores y permisos | Tres bodegas sueltan números cruzados mientras se da un código y se usa otro justo al vencer → ningún error del servidor y un número por cuenta | 023 |
| Vendedores y permisos | «Salir» con el token de una quitada → no cierra al dueño que entró después en ese celular | 023 |
| Vendedores y permisos | El costo, el resumen o un código del dueño llegan con María ya adentro del mismo celular → no se ven ni quedan guardados | 023 |
| Vendedores y permisos | Quitan a María con 3 ventas por enviar y entra el dueño en su celular → entran las 3 | 023 |
| Vendedores y permisos | Agregar un número ajeno y usar uno mismo su código → esa persona ya no puede registrarse; aceptado hasta la 027 | 023 |
| Vendedores y permisos | Averiguar números en «Solo ver», en Básico o con los 10 vendedores puestos → la misma respuesta con cuenta o sin ella, y nada contado | 023 |
| Vendedores y permisos | Pedir códigos y agregar números ajenos a la vez, en dos servidores y cerca del tope → entre todos cuentan 20 | 023 |
| Vendedores y permisos | La base falla con el PIN ya comparado y el código ya contado → 503, nadie recibe acceso y se devuelve | 023 |
| Vendedores y permisos | Con el PIN del dueño escrito, mandar la app al fondo → se borra | 023 |
| Vendedores y permisos | El código llega con otra pantalla encima, o al volver de ella → no se muestra ni queda, y se puede pedir otro | 023 |
| Vendedores y permisos | Girar, ir a WhatsApp, perder la señal o tocar dos veces con el código a la vista → sigue ahí y no se pide otro | 023 |
| Vendedores y permisos | Un enlace a un vendedor con dos `id`, con un código o con un PIN → no rompe la app ni llena nada | 023 |
| Stock y costo | «Editar» abierto con el costo de una compra que se anula en medio, en los dos órdenes → 409, o queda lo escrito | 023 |
| Stock y costo | Llegada, pasar a kilo, volver y otra llegada; anular las tres en sus seis órdenes → solo resta la última, y el costo es el de la última que vale | 023 |
| Stock y costo | Completar o anular mientras vence la bodega o liberan el número del dueño → nada a medias, y repetir hace lo que faltó una vez | 023 |
| Vendedores y permisos | Dos bodegas iguales, una con compras completadas y anuladas y la otra corregida a mano → la vendedora recibe lo mismo en las dos | 023 |
| Gastos y compras | Con 120 compras, anular la última recibida y toda la página siguiente → no se salta ni se repite ninguna | 023 |
| Gastos y compras | Seguir hasta el final el consejo de un mensaje de error, y mirar cómo quedan el stock, el costo y el mes → descubrió que corregir un monto tras contar sumaba dos veces | 023 |
| Gastos y compras | Anular algo que otra hoja todavía recuerda como pendiente → descubrió que no se podía volver a anotar | 023 |
| Gastos y compras | Guardar lo pagado, borrar a quién se le compró y guardar otra vez tras perder la respuesta → 409, y nunca «Listo.» con el nombre todavía guardado | 023 |
| Stock y costo | Anotar una llegada con costo con el programa anterior sobre la base ya migrada, y anularla con el nuevo → el costo no vuelve; se previene apagando el anterior antes de migrar, y se arregla repitiendo la unión de la 0021 | 023 |
