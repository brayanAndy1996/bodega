# 02 · Requerimientos

Estado: **aprobado por el usuario** (Puerta 1) · 2026-12-22

«P5» es la pantalla aprobada 5. **SP** = sin pantalla aprobada: si hace falta una, la apruebas antes de programar. **(propuesto)** = idea del equipo, aprobada con el resto. «S1» a «S10» son los supuestos confirmados del final.

## Reglas de cálculo

El dinero va en céntimos enteros y el peso en gramos enteros. «Redondear» es siempre al entero más cercano, y la mitad exacta sube.

1. **Por unidad**: cantidad × precio.
2. **Por peso**: gramos × precio por kilo ÷ 1000, redondeado al céntimo. 150 g a S/ 3.50 = S/ 0.53.
3. **Por monto**: el importe es el pedido. Gramos = monto ÷ precio por kilo, redondeado al gramo, mínimo 1 g. El importe no se recalcula.
4. **Monto exacto**: suma de líneas ya redondeadas. Dos pesadas del mismo producto son dos líneas.
5. **Total en efectivo**: el monto exacto baja a la decena de céntimos. Una vez por venta, nunca por línea.
6. **Costo de una línea**: cantidad × lo pagado ÷ lo que llegó, redondeado al céntimo. No se redondea antes el costo por unidad. 12 jabones por S/ 10.00: vender 5 cuesta S/ 4.17.

## Requerimientos funcionales

**Acceso y suscripción**

- RF-001 La bodega se registra sola con nombre, celular y PIN de 6 cifras, y empieza su prueba. SP
- RF-002 Se entra con celular y PIN. Un celular pertenece a una sola bodega (propuesto). SP
- RF-003 Si se olvida el PIN, el administrador pone uno temporal, que se cambia al entrar (propuesto). Se entrega solo por WhatsApp al número registrado (S9). SP. Precisado en la spec 021: no es un PIN temporal, es un código de 12 números con el que la persona crea su PIN nuevo; sin crearlo no entra.
- RF-004 El dueño ve su plan, su estado y cuándo vence. SP
- RF-005 Pasada la gracia, la bodega solo ve y descarga; al activarse, sigue donde se quedó. SP
- RF-006 Las ventas hechas antes del bloqueo y aún en cola se aceptan (propuesto). SP
- RF-007 El dueño descarga productos, ventas, fiados y gastos en un archivo para Excel (formato propuesto). SP

**Productos y stock**

- RF-010 Escanear un código muestra producto, precio y stock. P3
- RF-011 Se busca por nombre o código y se filtra «se acaban» y «por vencer». P9
- RF-012 Se crea y edita un producto: código, nombre, foto opcional, por unidad o kilo, precio, costo y stock. P10, P11
- RF-013 Dos productos de una bodega no comparten código. P11
- RF-014 Sin código, la app crea uno propio. P11
- RF-015 Un código nuevo trae su nombre de Open Food Facts, si existe; se puede corregir y apagar. P11, P18
- RF-016 Al llegar mercadería sube el stock; si escribes lo pagado, cambia el costo. P12. Precisado en la spec 023: el dueño puede escribirlo después, una vez, y no pisa el costo de una compra posterior; o anular la compra, y el costo vuelve al de antes. Lo ya vendido no cambia.
- RF-017 Corregir el stock guarda cantidad anterior, nueva y motivo (motivo propuesto). SP
- RF-018 Las etiquetas salen en PDF para A4, carta o etiquetera de 50×25 mm, con nombre, precio y código. P13

**Vender y cobrar**

- RF-020 Se agregan productos escaneando, buscando o tocando, y se cambia la cantidad. P2, P3, P5
- RF-021 Lo que va por kilo se vende por peso o por monto. P4
- RF-022 «Otro monto» agrega un importe sin producto. P2
- RF-023 Se cobra con efectivo, Yape/Plin, tarjeta o fiado; uno por venta. P6, P7
- RF-024 En efectivo se muestran redondeo y vuelto; no se confirma si falta dinero. P6, P8
- RF-025 Con stock insuficiente la app avisa y deja vender; el stock queda negativo. SP
- RF-026 Anular devuelve el stock, la resta del día en que se vendió (propuesto) y corrige la deuda si fue fiada. Si se pagó en efectivo, indica devolver el total cobrado. P8
- RF-027 Hay una lista de ventas para ver o anular una anterior (propuesto). SP
- RF-028 El detalle se envía por WhatsApp. P8

**Fiados**

- RF-030 Se crea un cliente con nombre y celular opcional. P7, P14
- RF-031 Se ve cuánto deben en total, cuánto debe cada uno y sus movimientos. P14, P15
- RF-032 Se registra un pago, total o parcial, con su medio; nunca mayor que la deuda (límite propuesto). Redondeo según S5. SP
- RF-033 Se recuerda la deuda con un mensaje de WhatsApp ya escrito. P15

**Avisos, resumen y gastos**

- RF-040 Avisa cuando el stock llega al mínimo del producto (mínimo por producto, propuesto). P17
- RF-041 Avisa 15 días antes del vencimiento. P17
- RF-042 La lista de compras se envía por WhatsApp. P17
- RF-043 El resumen de hoy, 7 días y mes muestra vendido, ganancia, número de ventas, más vendidos y efectivo recibido, incluidos pagos de fiados (propuesto). P16
- RF-044 Se registran gastos y compras, con su proveedor. SP. Precisado en la spec 023: la lista trae también lo que anotó un vendedor, con su nombre, y no lo anulado.

**Sin internet**

- RF-050 Sin señal se puede vender con el catálogo guardado; lo demás muestra «Necesita internet». SP
- RF-051 Al volver la señal, la cola se envía sola y cada venta entra una sola vez. SP
- RF-052 El celular muestra cuántas ventas faltan enviar. SP
- RF-053 La venta conserva el precio cobrado y su hora; toma el costo vigente al llegar al servidor (propuesto). SP

**Vendedores (plan Negocio)**

- RF-060 El dueño crea vendedores y les quita el acceso. SP. Precisado en la spec 023: dar o devolver un acceso pide su PIN; quitarlo, no.
- RF-061 El vendedor nunca recibe costos ni ganancias, en ninguna pantalla. SP
- RF-062 **(propuesto)** Queda registrado quién hizo cada venta, anulación, cambio de precio y corrección de stock; lo ve el dueño. SP

**Panel del administrador**

- RF-070 Lista las bodegas con plan, estado y vencimiento. SP
- RF-071 Activa o renueva una bodega y anota el pago recibido. SP
- RF-072 Restablece un PIN. SP
- RF-073 Libera un número registrado por otra persona, si esa bodega nunca se activó (S9, propuesto). SP

## Historias

- HU-01 Como dueño, me registro y hago mi primera venta el mismo día, sin ayuda.
- HU-02 Como vendedor, escaneo, cobro y sé cuánto vuelto dar.
- HU-03 Como vendedor, atiendo «dame 2 soles de papa» sin sacar cuentas.
- HU-04 Como dueño, pongo código a mis productos sueltos e imprimo etiquetas.
- HU-05 Como dueño, registro lo que llegó y veo cuánto gano ahora.
- HU-06 Como vendedor, fío a una clienta y luego recibo parte del pago.
- HU-07 Como vendedor, sigo vendiendo cuando se va el internet.
- HU-08 Como dueño, veo cuánto vendí y gané hoy.
- HU-09 Como dueño, envío mi lista de compras con lo que se acaba.
- HU-10 Como dueño, doy acceso a un vendedor sin mostrarle mis ganancias.
- HU-11 Como administrador, activo una bodega cuando me yapea.

## No funcionales

Todas las cifras son propuestas.

- RNF-01 De enfocar el código a ver el producto: 1 segundo o menos en 95 de 100 intentos, en un Android con 3 GB de memoria.
- RNF-02 Vender 3 productos con código toma 20 segundos o menos.
- RNF-03 Con internet, el servidor responde en 0.5 segundos o menos en 95 de 100 pedidos.
- RNF-04 La cola guarda 500 ventas y resiste apagar el celular: 0 perdidas y 0 repetidas en pruebas con cortes.
- RNF-05 Ninguna bodega accede a datos de otra: 0 fallos probando todas las rutas del servidor.
- RNF-06 Los costos no se envían al celular del vendedor, ni ocultos.
- RNF-07 Tras 5 PIN errados se bloquea el ingreso 15 minutos. El PIN nunca se guarda legible.
- RNF-08 Quitar un vendedor cierra su sesión en 1 minuto si tiene internet; si no, al conectarse o al cumplirse S2.
- RNF-09 Botones de 48 puntos o más, letra de 14 o más y contraste mínimo de 4.5 a 1.
- RNF-10 El día empieza a las 00:00, hora de Lima.

## Casos de oro

Verificados con un script. CO-07 depende de S6; la ganancia de CO-02, de S5.

| Caso | Entrada | Resultado exacto |
| --- | --- | --- |
| CO-01 Vuelto | 1 leche a 4.50, 3 gaseosas a 3.00, S/ 2.00 de papa, 5 panes a 0.30. Paga con S/ 20 | Total S/ 17.00. Vuelto S/ 3.00 |
| CO-02 Redondeo | 677 g de papa a S/ 3.50 el kilo; costo S/ 2.50 el kilo | Monto exacto S/ 2.37. **Efectivo**: cobra S/ 2.30; con S/ 5, vuelto S/ 2.70; ganancia S/ 0.61. **Yape**: cobra S/ 2.37; ganancia S/ 0.68 |
| CO-03 Por peso | Dos pesadas de 150 g de papa a S/ 3.50 el kilo | S/ 0.53 cada una. Monto exacto S/ 1.06 (no 1.05). En efectivo, S/ 1.00 |
| CO-04 Por monto | S/ 5.00 de queso a S/ 22.00 el kilo; hay 3.000 kg | 227 g. Cobra S/ 5.00 (no 4.99). Quedan 2.773 kg |
| CO-05 Último costo | 10 leches con costo 3.80, precio 4.50. Vende 1. Llegan 10 por S/ 42.00. Vende 3 | Ganancia S/ 0.70 en la primera venta y S/ 0.90 en la segunda; total S/ 1.60. Quedan 16 |
| CO-06 Pago parcial | Carmen se lleva S/ 22.50 fiado, paga S/ 10.00 y se lleva S/ 17.00 fiado | Debe S/ 22.50, luego S/ 12.50, luego S/ 29.50 |
| CO-07 Anular fiado | Lucía no debe nada. Se lleva S/ 17.00 fiado, paga S/ 10.00 y se anula la venta. Luego se lleva S/ 12.00 fiado | Debe S/ 7.00. Tras anular, saldo a favor de S/ 10.00 y el stock vuelve. Al final debe S/ 2.00 |
| CO-08 Stock 0 | Arroz a 5.60 con stock 0. Vende 2 con Yape. Luego llegan 10 | Avisa y deja vender: S/ 11.20. Stock −2, luego 8 |
| CO-09 Envío doble | La venta de CO-01 llega dos veces. Había 24 leches | Una sola venta de S/ 17.00. Quedan 23 leches |
| CO-10 Dos celulares | Hay 2 gaseosas a 3.00. Sin internet, uno vende 2 y otro vende 1. Ambos envían | Entran las dos ventas: S/ 9.00. Stock −1 |

## Diferencias con las pantallas aprobadas

| Pantalla | Diferencia | Corrección propuesta |
| --- | --- | --- |
| P18 | Dice que los datos viven en el celular y pide copias manuales | Cambiar por «Tus datos están guardados en internet» y «Descargar mis datos». Quitar «Restaurar una copia» |
| P18 | País y moneda parecen editables | Quitar esa fila: solo Perú y soles |
| P1 | «Funciona sin internet» promete de más. Falta entrar con cuenta | «Vende aunque se vaya el internet». Agregar «Ya tengo cuenta» |
| P10, P11, P12, P16 | Muestran costo o ganancia, y el vendedor usa productos | Versión del vendedor sin esos datos |
| P6, P8 | No muestran el redondeo. Solo se paga justo o con 20, 50 o 100 | Agregar la línea «Redondeo» y «Otro» para escribir cuánto entrega |
| P7, P8 | «Cliente nuevo» y «Anular» necesitan internet | Sin señal, desactivarlos con «Necesita internet» |
| P11, P12 | Falta el vencimiento, que P17 pide, y el mínimo para avisar | Agregar ambos, opcionales. Una fecha por producto: la más próxima |
| P3, P9 | Falta el stock negativo | Mostrar «Faltan registrar 2» |

## Supuestos confirmados por el usuario (2026-12-22)

| N.º | Supuesto | Propuesta | Si dices que no |
| --- | --- | --- | --- |
| S1 | Días de prueba y de gracia | 15 de prueba. 5 de gracia, también después de la prueba | Cambian los números; nada más |
| S2 | Cuánto vende un celular sin conectarse | 3 días. Luego pide internet para seguir; la cola no se pierde | Más días: un vendedor retirado o una bodega sin pagar venden más tiempo |
| S3 | Fiar sin internet | Sí, a clientes ya registrados. La deuda mostrada puede estar atrasada | Sin señal se oculta «Fiado» |
| S4 | Segundo celular en plan Básico | Entra el nuevo y se cierra el anterior, que aún puede enviar su cola | Se rechaza el nuevo; si pierdes el celular, te ayuda el administrador |
| S5 | Quién asume el redondeo | La bodega: baja la ganancia. Al pagar toda la deuda en efectivo también se redondea: debe 8.57, paga 8.50 y queda en cero. El pago parcial no se redondea | La ganancia no cuadraría con la caja, o quedarían deudas de céntimos |
| S6 | Anular un fiado ya pagado en parte | Queda saldo a favor para su próximo fiado | Hay que registrar devoluciones de efectivo |
| S7 | Los gastos en la ganancia | Se muestran aparte; no se restan | La ganancia del resumen baja con cada gasto |
| S8 | Mercadería y productos sin costo | El vendedor registra solo la cantidad y el dueño completa lo pagado. Lo que no tiene costo no suma ganancia y el resumen lo avisa | El vendedor no registra mercadería, o verá lo que pagaste |
| S9 | Comprobar de quién es un número, sin SMS | El administrador envía el código para crear un PIN (spec 021) solo por WhatsApp al número registrado, nunca a otro. Si alguien se registró con un número ajeno y no pagó, lo libera | Hay que pagar mensajes SMS o WhatsApp para verificar cada registro |
| S10 | Tope del plan Negocio y plan de la prueba | Negocio: hasta 5 celulares, contando el del dueño. La prueba usa Negocio, para que conozcan todo | Cambia el número, o la prueba queda con un solo celular |

## Agregados aprobados en la Puerta 2

Estado: **aprobados por el usuario** · 2026-12-22. Donde precisan o cambian algo anterior, vale lo de esta sección.

Cubren los huecos que halló el paso 0.2. «Origen» dice de dónde sale cada uno: `03a` (riesgo), `03b` (datos personales), `ATAQUES` o un ADR. **Ojo** marca lo que precisa o cambia algo ya aprobado. Las cifras son propuestas.

**Ingreso y PIN**

- RF-080 Cinco PIN errados seguidos desde un celular que ya entró a esa cuenta bloquean solo ese celular, 15 minutos. Origen: 03a riesgo 4. **Ojo: RF-080 a RF-082 reemplazan la primera frase de RNF-07**; «el PIN nunca se guarda legible» sigue.
- RF-081 Los celulares que nunca entraron a una cuenta comparten un contador por número: 5 fallos los bloquean 15 minutos; 10 fallos en 24 horas, un día. Los celulares conocidos siguen entrando. Un número sin cuenta responde igual. Origen: 03a riesgo 4, ATAQUES. Mejora la recomendación «por número más celular»: el celular se identifica solo, así que un atacante inventaría uno nuevo en cada intento.
- RF-082 Desde una misma conexión se aceptan como máximo 30 PIN errados por hora y 10 registros de bodega al día. Origen: ATAQUES (un PIN contra 1 000 números). Precisado en la spec 003: los celulares que ya entraron a la cuenta no gastan ni sufren este límite, para no dejar fuera a vecinos que comparten dirección; un registro rechazado porque el celular ya tiene cuenta suma como PIN errado.
- RF-083 Al crear o cambiar un PIN se rechazan los fáciles: cifras iguales, secuencias, patrones repetidos y las últimas 6 cifras del celular. La lista exacta va en la spec. Origen: 03a riesgo 4.
- RF-084 Cada persona cambia su PIN desde la app escribiendo el actual; al cambiarlo se cierran sus otras sesiones. SP. Origen: 03a riesgo 4.
- RF-085 El dueño ve los celulares con sesión abierta y cierra cualquiera. El cerrado deja de recibir datos en 1 minuto si tiene internet. SP. Origen: celular perdido (ADR 0008).
- RF-086 En Negocio, con 5 celulares abiertos el sexto no entra y la app explica por qué. Origen: S10 no decía qué pasa.

**Sin internet**

- RF-087 Una venta en cola hecha hasta 3 días después de un bloqueo por pago, del retiro del vendedor o del cierre de ese celular entra una sola vez y queda marcada para el dueño. Pasado ese plazo se rechaza y queda visible en el celular como «no aceptada». El celular cerrado no recibe ningún dato. Origen: ATAQUES. **Ojo: amplía RF-006**, que solo hablaba de las ventas hechas antes del bloqueo.
- RF-088 El servidor corrige la hora de cada venta con el desfase del reloj del celular. Nunca queda en el futuro ni antes del inicio de esa sesión. Guarda también la hora original y marca la venta si corrigió más de 5 minutos. Origen: ATAQUES. **Ojo: precisa RF-053**: la hora que vale es la corregida.
- RF-089 Si el reloj del celular retrocede más de 10 minutos estando sin internet, la app pide conexión para seguir vendiendo. La cola no se pierde. Origen: ATAQUES (atrasar la hora).
- RF-090 Si el total que envía el celular no coincide con el que recalcula el servidor, la venta entra con el total del servidor, guarda el declarado y queda marcada. Origen: ADR 0005. **Ojo: cambia el resultado escrito en ATAQUES** (decía «rechaza»); rechazarla sacaría de las cuentas una venta que sí ocurrió.
- RF-091 El dueño ve la lista de ventas marcadas, con su motivo: hecha tras un cierre, hora corregida, total distinto o precio distinto al del catálogo. SP. Origen: 03a riesgo 3.
- RF-092 La cola se envía con la app abierta o al abrirla. Con la app cerrada no se garantiza. Origen: ADR 0006. **Ojo: precisa RF-051** («se envía sola»).

**Dinero**

- RF-093 Solo el dueño anula un pago de fiado mal anotado. No se borra: queda marcado y la deuda vuelve. SP. Origen: paso 0.2. **Ojo: es una fila nueva en la tabla de permisos de `01`.**
- RF-094 No se registra una venta con total cobrado de S/ 0.00 ni una línea de S/ 0.00. La app propone otro medio de pago o agregar algo. Origen: ATAQUES.
- RF-095 Topes: precio y «otro monto» hasta S/ 99 999.99; hasta 9 999 unidades o 999 999 g por línea; 200 líneas y S/ 999 999.99 por venta. Fuera de tope, un mensaje claro y nada se guarda. Origen: ATAQUES.
- RF-096 Quien debe S/ 8.57 y entrega S/ 8.50 en efectivo hace un pago total: la deuda queda en S/ 0.00 con redondeo de S/ 0.07. Con Yape sigue debiendo S/ 0.07. Origen: S5, ATAQUES. Vuelve verificable lo que S5 ya decía.
- RF-097 El redondeo de un pago no crea saldo a favor: un fiado de S/ 8.57 pagado con S/ 8.50 y luego anulado deja S/ 8.50 a favor, no S/ 8.57. Origen: ATAQUES. **Ojo: precisa la definición de «Deuda» en `01`.**
- RF-098 El código propio es un EAN-13 válido: 12 cifras que empiezan en 2 más el dígito de control. Precisado en la spec 004: cinco de esas cifras son de la bodega y un código usado no se reutiliza. Origen: ADR 0010. **Ojo: precisa RF-014 y el glosario**; siguen siendo 13 cifras.

**Vendedores**

- RF-099 El vendedor ve lo vendido, los más vendidos y el efectivo recibido, pero nunca la ganancia ni los costos. Origen: decisión del usuario del 2026-12-22, que se mantiene. Alternativa del paso 0.2: que el vendedor no tenga resumen, para que no sepa cuánto mueve la bodega.
- RF-100 El dueño restablece el PIN de sus vendedores: pone uno temporal, que se cambia al entrar, y se cierran las sesiones de ese vendedor. SP. Origen: paso 0.2. **Ojo: precisa RF-003 y RF-072**: el administrador solo restablece el PIN de dueños. Precisado en la spec 023: no hay PIN temporal. El dueño da un código de 12 cifras, que sirve una vez y vence en 24 horas, y el vendedor crea su PIN con él. Sus sesiones se cierran al usarlo, no al crearlo. Con el mismo código entra la primera vez y vuelve quien fue quitado. El dueño nunca sabe el PIN de otro (ADR 0017).
- RF-101 Al quitar a un vendedor, su número queda libre para otra bodega y su nombre sigue en el historial. Origen: paso 0.2. Precisa RF-002. Precisado en la spec 023: quien nunca creó su PIN y ya no tiene un código que sirva pierde el número cuando otra persona lo pide.
- RF-102 Al bajar de Negocio a Básico los vendedores quedan desactivados, no borrados. Se cierran sus sesiones y queda abierto solo el último celular del dueño. Al volver a Negocio, el dueño los reactiva. Origen: paso 0.2. Precisado en la spec 023: los reactiva uno por uno, con un código. Lo que vendieron antes de bajar entra sin marca. En Negocio y en la prueba son 10 con acceso como máximo.
- RF-103 Al abrir la app, el dueño ve las anulaciones y las bajas de precio que hicieron sus vendedores desde su última visita: quién, cuándo y cuánto. SP. Origen: 03a riesgo 3.

**Administrador**

- RF-104 El administrador entra con usuario, contraseña y un código de 6 cifras de una app autenticadora. Sin el código no entra. Su acceso es aparte del de las bodegas y no hay registro de administradores por web. SP. Origen: 03a riesgo 5, ADR 0009.
- RF-105 Cada ingreso y cada acción del administrador quedan registrados con quién y cuándo. El registro no se puede editar y nunca contiene un PIN. Origen: 03a riesgo 5, 03b.
- RF-106 Restablecer un PIN cierra todas las sesiones de esa cuenta. El PIN temporal sirve una vez y vence en 24 horas. Al entrar, el dueño ve «El administrador restableció tu PIN» con la fecha. Origen: ATAQUES. Precisa RF-003. Precisado en la spec 021: lo que sirve una vez y vence en 24 horas es el código, y las sesiones se cierran al usarlo, no al crearlo; hasta entonces el PIN y los celulares de antes siguen. Los códigos sin usar se anulan al renovar la cuenta del administrador.

**Ocultar en vez de borrar**

- RF-107 Un producto o un cliente no se borra: se oculta. Deja de salir al vender y al buscar, conserva su historial y su código, y se puede volver a mostrar. Un cliente con deuda o saldo a favor no se puede ocultar. Una venta en cola de un producto oculto entra con su nombre y su precio. SP. Origen: ATAQUES.

**Datos personales**

- RF-108 El dueño corrige el nombre y el celular de un cliente. El historial anota que hubo un cambio, sin guardar el dato anterior. Origen: 03b.
- RF-109 El dueño anonimiza a un cliente que lo pida: su nombre pasa a «Cliente eliminado» y su celular se borra, sin vuelta atrás. Sus movimientos y montos quedan. Si aún debe, la app lo avisa antes. SP. Origen: 03b.
- RF-110 El dueño descarga en un archivo los datos de un cliente (nombre, celular y movimientos) para entregárselos. SP. Origen: 03b.
- RF-111 El aviso de privacidad se acepta al registrarse y se puede leer siempre en Ajustes y en una página web pública. SP. Origen: 03b.
- RF-112 El dueño pide borrar su cuenta desde la app, con su PIN, o desde una página web pública, con su celular y su PIN. La bodega se cierra al instante. Puede arrepentirse durante 30 días; después se borran productos, ventas, clientes, fotos y usuarios. SP. Origen: 03b (exigencia de Google Play). Qué debe conservarse por ley queda por consultar.
- RF-113 Al recordar una deuda (RF-033) entre las 20:00 y las 07:00, o en sábado, domingo o feriado nacional, la app avisa que es un horario restringido para cobrar y pide confirmar. Origen: 03b. Los feriados se actualizan con cada versión de la app.
- RNF-11 El registro de acciones (RF-062, RF-105) y de ingresos se conserva 2 años como mínimo y nadie puede editarlo. Origen: 03b.

## Pedidos del usuario después de las puertas

**Imprimir en una tiquetera** (pedido el 2026-12-22). El pedido es RF-114; lo demás es propuesta del equipo para cumplirlo, y se puede cambiar.

- RF-114 La app se conecta a una tiquetera e imprime una venta: recién cobrada, o una anterior desde la lista, las veces que haga falta. P8, 26
- RF-115 Cada celular recuerda su tiquetera. Se elige en Ajustes entre las que ya están unidas a su Bluetooth, con papel de 58 o de 80 mm, y se puede imprimir una prueba. Origen: propuesta.
- RF-116 «Imprimir siempre al cobrar» se enciende en Ajustes; viene apagado. Origen: propuesta.
- RF-117 Imprimir no necesita internet y nunca frena, cambia ni repite una venta. Si falla, la app dice qué revisar y que la venta ya está guardada. Origen: propuesta.
- RF-118 El papel lleva el nombre de la bodega, la fecha y hora, cada producto con su importe, el redondeo, el total, cómo pagó y el vuelto. Dice «No es boleta ni factura.» y no usa la palabra «ticket». Nunca lleva costos. Una venta anulada lo dice. Origen: Reglamento de Comprobantes de Pago, artículos 2 y 15: el «ticket» de máquina registradora es un comprobante, y sobre S/ 5.00 la boleta es obligatoria. Este papel no la reemplaza.
