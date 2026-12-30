# 01 · Definiciones base

Estado: **aprobado por el usuario** (Puerta 1) · 2026-12-22

«(propuesto)» marca lo que sugirió el equipo; quedó aprobado junto con el resto. «S1» a «S10» son los supuestos confirmados en `02-requerimientos.md`.

## El problema

En una bodega se vende rápido y se anota poco. El dueño no sabe con certeza cuánto le queda, cuánto gana ni cuánto le deben. Mi Bodega lo resuelve desde el celular: escanear, cobrar y listo.

## Actores y permisos

- **Dueño**: registra la bodega y paga la suscripción.
- **Vendedor**: atiende con su propio celular y PIN, que crea con un código que le da el dueño. Solo existe en el plan Negocio.
- **Administrador**: tú, que alquilas la app. Trabaja desde un panel web.
- **Cliente**: compra en la bodega. No usa la app; solo recibe mensajes de WhatsApp.

| Acción | Dueño | Vendedor | Administrador |
| --- | --- | --- | --- |
| Vender, cobrar y fiar | Sí | Sí | No |
| Anular ventas | Sí | Sí | No |
| Crear y cambiar productos y precios, corregir stock | Sí | Sí | No |
| Recibir pagos de fiados | Sí | Sí | No |
| Anular un pago de fiado mal anotado | Sí | No | No |
| Ver costos y ganancias | Sí | **No** | No |
| Registrar mercadería | Sí | Solo la cantidad (S8) | No |
| Ver gastos y compras a proveedores, completar lo pagado y anular una compra | Sí | No (propuesto) | No |
| Ver quién hizo cada cosa | Sí (propuesto) | No | No |
| Crear y quitar vendedores | Sí | No (propuesto) | No |
| Descargar los datos, cambiar ajustes | Sí | No (propuesto) | No |
| Activar una bodega, restablecer un PIN | No | No | Sí |

El administrador ve el nombre, el celular, el plan y el estado de cada bodega. No ve sus ventas ni sus clientes (propuesto).

## Glosario

**Dinero**

- **Monto exacto**: suma de las líneas de la venta, al céntimo.
- **Total cobrado**: lo que se le cobra al cliente. En efectivo es el monto exacto menos el redondeo. Con Yape, Plin, tarjeta o fiado es igual al monto exacto.
- **Redondeo**: lo que se perdona en efectivo para bajar a la decena de céntimos. Va de S/ 0.00 a S/ 0.09.
- **Vuelto**: lo que entrega el cliente menos el total cobrado. Solo en efectivo.
- **Costo**: lo que pagaste en la última compra del producto, repartido entre lo que llegó. Vale el de la compra más nueva que no esté anulada, aunque lo pagado se escriba después. El que escribes en el producto vale desde ahí. Cada venta guarda su costo: ni una compra posterior, ni completarla, ni anularla lo cambian.
- **Ganancia**: total cobrado menos el costo de lo vendido, menos el redondeo de los pagos de fiados, el día del pago (S5). No descuenta gastos (S7). Lo que no tiene costo no suma (S8). Puede ser negativa. Un fiado gana el día de la venta.
- **Efectivo recibido**: lo que entró en billetes y monedas: ventas en efectivo no anuladas y pagos de fiados en efectivo, cada uno en su día. Puede pasar de lo vendido. No resta lo devuelto por ventas de antes: eso se dice aparte.
- **Vendido**: suma de los totales cobrados, sin ventas anuladas. Un fiado cuenta el día de la venta, no el del pago (propuesto).

**Venta**

- **Venta**: productos entregados a un cliente en una sola operación, con un solo medio de pago.
- **Línea**: un producto dentro de la venta, con su cantidad y su importe.
- **Venta por peso**: escribes los gramos y la app calcula el importe.
- **Venta por monto**: escribes los soles y la app calcula los gramos. El importe no cambia.
- **Otro monto**: línea con importe y sin producto. No mueve stock ni tiene costo.
- **Anulación**: deja la venta sin efecto. No la borra: queda marcada. La de una compra, en «Stock».
- **Tiquetera**: impresora chica de papel en rollo. Imprime el detalle de una venta, que no es boleta ni factura.

**Stock**

- **Stock**: cuánto queda según la app, en unidades o en gramos. Puede ser negativo: significa que falta registrar mercadería.
- **Movimiento de stock**: cada cambio del stock, con fecha y motivo: venta, anulación, llegada o corrección.
- **Compra**: mercadería que llega de un proveedor. Suma stock y puede cambiar el costo. La que anotó un vendedor, o una sin monto, la completa el dueño.
- **Anular una compra**: el dueño dice «me equivoqué». Se resta del stock, salvo que alguien lo haya contado después, y el costo vuelve al de antes. No se deshace.
- **Gasto**: dinero que sale y no es mercadería, como luz o alquiler.
- **Código propio**: código de barras de 13 cifras, empieza en 2, que la app crea para un producto sin código. No se repite dentro de la bodega, y lleva cifras propias de ella. Un código en 2 hecho por otra tienda no se acepta.

**Fiados**

- **Fiado**: venta que se anota en la cuenta del cliente en vez de cobrarse.
- **Pago**: dinero que el cliente entrega contra su cuenta, no contra una venta en particular. En efectivo termina en cero céntimos.
- **Deuda**: fiados no anulados, menos los pagos no anulados y sus redondeos (S5). El redondeo cuenta solo mientras valga su pago y mientras valga lo que ese pago dejó en cero; todos juntos nunca pasan de lo fiado (RF-097).
- **Saldo a favor**: lo que la bodega le debe al cliente cuando la deuda baja de cero. Nunca pasa de lo que de verdad pagó, y solo baja con su próximo fiado (S6).

**Sin internet**

- **Catálogo guardado**: copia de productos, precios, stock y clientes que queda en el celular para poder vender.
- **Cola**: ventas hechas sin internet que esperan para enviarse. Cada una entra una sola vez.

**Suscripción**

- **Plan Básico**: un celular. **Plan Negocio**: varios celulares y vendedores.
- **Prueba**: días gratis desde el registro.
- **Gracia**: días después del vencimiento en que todo sigue funcionando.
- **Solo ver**: estado sin pago tras la gracia. Se pueden ver y descargar los datos; no se vende ni se anota nada nuevo. Siguen las etiquetas, imprimir, enviar por WhatsApp, marcar las ventas como revisadas y lo que cuida la cuenta: entrar, salir, cambiar el PIN y cerrar celulares. Lo vendido antes entra aunque llegue después. Al pagar, sigue donde se quedó.

## Alcance de la versión 1

**Entra**: las 17 funcionalidades aprobadas, los planes Básico y Negocio, y el panel del administrador. App para Android, en español, para Perú y en soles. Los datos oficiales están en el servidor.

**No entra**: facturación electrónica SUNAT (versión 2.0), iPhone (después, con el mismo código) y cobro automático de la suscripción.

**Se especifica al final del desarrollo**: despliegue, respaldos del servidor y versiones viejas de la app.
