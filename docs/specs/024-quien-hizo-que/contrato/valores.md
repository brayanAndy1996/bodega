# 024 · Valores exactos

✔ = probado el 2026-12-30 con una sonda en PostgreSQL 16 sobre la 0021 · ◐ = supuesto. Lo que no está aquí sigue como en la 003, 005, 009, 011, 014, 022 y 023. Horas de los ejemplos, en Lima.

## Rutas

Todas son del dueño. A un vendedor: 403 `solo_dueno`. No hay códigos de error nuevos.

| Ruta | Responde |
| --- | --- |
| `GET /v1/dueno/historial?despues_de=` | 200 `Historial`: 20 hechos, del más nuevo al más antiguo |
| `GET /v1/dueno/historial/por-ver?antes_de=` | 200 `PorVer`: 20, primero el último que se guardó |
| `PUT /v1/dueno/historial/por-ver/revision` | 200 `Revisadas`, con `{ "hasta": … }` como en la 014 |
| `GET /v1/dueno/ventas/{venta_id}/quien` | 200 `QuienVendio`; 404 `venta_no_existe` |

**Orden**: 400, 401, 403, 404. `despues_de` y `antes_de` se copian de `siguiente`; mal escritos, 400. Vacía `siguiente`, no hay más.

**Páginas.** `Historial` se ordena por hora de guardado y luego por `id`. `siguiente` es una cadena, `<microsegundos>.<id>`, que la app no interpreta: con milisegundos, dos hechos del mismo instante se saltan o se repiten. Inventar una solo mueve el lugar dentro de lo propio. Lo que se guarda mientras se baja aparece al abrir otra vez «Historial»: solo «Por ver» promete no perder nada. `PorVer` se ordena por `version`, y su `siguiente` es ese número.

## Qué lleva un hecho

`en`: cuándo se guardó, en milisegundos. `persona`: el nombre del vendedor; vacío si fue el dueño; «Vendedor» si no tiene nombre (023). `nombre`: como se llama **ahora** ese producto, cliente o vendedor, porque no se guarda el de antes. `objeto` va solo si se puede abrir: un producto o una venta. Cada hecho se reconoce por `accion` junto con `id`: una app alterada puede dar a un pago el identificador de una venta.

`motivo` y `se_vende_por` del stock salen de la fila del libro con el mismo producto y la misma `version`. Lo anotado antes de esta spec no tiene `version`: sale sin motivo ni cantidades.

## Qué sale

El título va arriba, el detalle debajo y después «María · 10:42 a. m.» o «Tú · 10:42 a. m.».

| `accion` | Sale de | Lleva | Título | Detalle |
| --- | --- | --- | --- | --- |
| `venta_anulada` | `anulaciones` | `monto`, `medio`, `vendida`, `vendio`; `nombre`: el cliente, si se fió | Venta anulada | «Una venta anulada» |
| `precio_cambiado`, baja | `bitacora` | `antes`, `despues` | Precio más bajo | Leche Gloria 400 g: de S/ 4.50 a S/ 0.50 |
| `precio_cambiado`, sube | `bitacora` | igual | Precio más alto | Leche Gloria 400 g: de S/ 0.50 a S/ 4.50 |
| `producto_creado` | `bitacora` | `despues`: el precio | Producto nuevo | Leche Gloria 400 g, a S/ 4.50 |
| `nombre_cambiado` | `bitacora` | — | Nombre cambiado | Ahora se llama Leche Gloria 400 g |
| `codigo_cambiado` | `bitacora` | — ; los números no salen: perdieron sus ceros de la izquierda | Código cambiado | Leche Gloria 400 g |
| `forma_de_venta_cambiada` | `bitacora` | `se_vende_por`: la nueva | Cambió cómo se vende | Papa amarilla: ahora por kilo · Papa amarilla: ahora por unidad |
| `mercaderia_recibida` | `bitacora` | `antes`, `despues`, `se_vende_por` | Llegó mercadería | «Cantidades» |
| `stock_corregido` | `bitacora` | igual, y `motivo` | Stock corregido | «Cantidades», y el motivo |
| `costo_cambiado` | `bitacora` | sin montos | Costo cambiado | Leche Gloria 400 g |
| `compra_completada` | `bitacora` | el producto de esa llegada | Compra completada | Leche Gloria 400 g |
| `compra_anulada` | `bitacora` | igual | Compra anulada | Leche Gloria 400 g |
| `cliente_creado` | `bitacora` | — | Cliente nuevo | Carmen |
| `cliente_corregido` | `bitacora` | nunca el dato anterior (RF-108) | Cliente corregido | Carmen |
| `pago_recibido` | `movimientos_cuenta` | `monto`, `medio` | Pago de un fiado | Carmen: S/ 10.00 en efectivo |
| `pago_anulado` | `movimientos_cuenta` | igual | Pago anulado | Carmen: S/ 10.00 en efectivo |
| `vendedor_creado` | `bitacora` | — | Vendedor nuevo | María |
| `vendedor_con_codigo` | `bitacora` | — | Código para un vendedor | María |
| `vendedor_quitado` | `bitacora` | — | Acceso quitado | María |
| `celular_cerrado` | `bitacora` | `nombre`: su modelo | Celular cerrado | Redmi 23053RN02A · sin modelo: Un celular con tu cuenta |
| `ingreso` | `bitacora` | — | Entró a la app | — |
| `salida` | `bitacora` | — | Salió de la app | — |
| `pin_cambiado` | `bitacora` | — | Cambió su PIN | — |
| `pin_restablecido` | `bitacora` | — | Creó un PIN nuevo | Con un código |
| `ingreso_bloqueado` | `bitacora` | `persona`: de quién es la cuenta, no quién lo intentó | PIN errado muchas veces | Alguien probó con el número de María. · Alguien probó con tu número. En lugar de «María · 10:42 a. m.», solo la hora |
| `bodega_registrada` | `bitacora` | — | Bodega registrada | — |
| `otra` | una acción que el servidor no conoce | — | Otro cambio | Actualiza la app para verlo. Lo mismo si la app no conoce la acción |

- **No sale**: vender y fiar (están en «Venta»), gastos, fotos, el redondeo de un pago, la devolución que hace una venta fiada al anularse (ya sale la anulación) ni lo del administrador.
- Tocar un hecho con `objeto` abre esa venta o ese producto. Los demás no se tocan.

## Cantidades

Por kilo se escriben como en «Venta»: 2.773 kg. `antes` vacío: nadie lo había contado.

| `antes` | `despues` | Detalle |
| --- | --- | --- |
| 46 | 40 | Pan francés: había 46, quedaron 40. |
| vacío | 40 | Pan francés: quedaron 40. |
| −2 | 8 | Pan francés: faltaban registrar 2, quedaron 8. |
| −10 | −5 | Pan francés: faltaban registrar 10, faltan registrar 5. |
| −1 | 1 | Pan francés: faltaba registrar 1, quedó 1. |
| 3000 g | 2773 g | Papa amarilla: había 3.000 kg, quedaron 2.773 kg. |
| los dos vacíos, o sin `se_vende_por` | | Pan francés |

Detrás, el motivo: «Conté y no coincidía.», «Se malogró o se venció.», «Se perdió o se lo llevaron.», «Lo usamos en casa.», «Me equivoqué al anotar.» Con `primer_conteo`: «Primer conteo.» Con `cambio_de_forma`, todo el detalle es: «Papa amarilla: cambió cómo se vende. Hay que contar otra vez.»

## Una venta anulada

| `medio` | Detalle |
| --- | --- |
| `efectivo` | S/ 17.00 en efectivo, 1 hora después de venderla. |
| `yape_plin` | S/ 17.00 con Yape o Plin, 1 hora después de venderla. |
| `tarjeta` | S/ 17.00 con tarjeta, 1 hora después de venderla. |
| `fiado` | S/ 17.00 fiada a Carmen, 1 hora después de venderla. Se restó de su deuda. |

Si la vendió otra persona, se agrega «La vendió Luis.» o «La vendiste tú.»

**Cuánto pasó**: `en` menos `vendida`, sin redondear hacia arriba.

| Pasó | Texto |
| --- | --- |
| menos de 60 segundos | al momento de venderla |
| 60 segundos · 59 minutos y 59 segundos | 1 minuto después de venderla · 59 minutos después de venderla |
| 60 minutos · 23 horas y 59 minutos | 1 hora después de venderla · 23 horas después de venderla |
| 24 horas · 72 horas | 1 día después de venderla · 3 días después de venderla |

## Por ver

Entra un hecho si lo hizo alguien con rol de vendedor, tenga o no acceso ahora, y es una venta anulada o un `precio_cambiado` con `despues` menor que `antes`.

| Pasa | ¿Avisa? |
| --- | --- |
| María anula una venta suya, de Luis o del dueño, también fiada | sí |
| María baja un precio en «Editar» o al anotar mercadería | sí |
| Lo baja un céntimo, o lo baja y lo vuelve a subir | sí, la baja |
| Pasa un producto de kilo a unidad, de S/ 8.00 a S/ 0.30 | sí: el número bajó. Avisar de más no hace daño |
| De unidad a kilo, de S/ 4.50 a S/ 4.50 | no: sale en «Historial» |
| Crea un producto barato, o cambia códigos | no: sale en «Historial» |
| Lo hace el dueño, o María con el celular y la cuenta del dueño | no: queda como «Tú» |

- `anuladas` y `bajas`: cuántas tienen `version` mayor que `bodegas.vistos_hasta`, entre todas.
- `hasta`: la `version` del último que entra aquí, o 0.
- La revisión lleva `vistos_hasta` a `hasta`, sin volver atrás ni pasar de la `version` de ahora, y responde cuántos faltan. Vale en «Solo ver».
- **Se cuenta por `version` y no por hora.** La hora es la de empezar: una baja que espera el candado se guarda con una hora anterior a la que vio el dueño, y contando por hora nunca avisaría. Por `version`, sí ✔.
- Al actualizar, `vistos_hasta` es 0: lo ya anulado por vendedores sale nuevo. Las bajas de antes no tienen `version` y no avisan.

## Quién vendió

`{ vendio, envio, anulo }`; cada uno lleva `persona`, `celular` (el modelo, si lo dijo) y `en`.

| Venta | `vendio` | `envio` | `anulo` |
| --- | --- | --- | --- |
| La hace y la envía María | María, a la hora de la venta | vacío | vacío |
| La hace Luis sin señal; la envía María al entrar en ese celular | Luis | María, cuando llegó | vacío |
| La hace María y la anula el dueño | María | vacío | `persona` vacía, y cuándo |
| De antes de la 023 | quien la guardó | vacío | según haya |

El modelo es el último que dijo ese celular. Nunca salen su `dispositivo` ni su sesión.

## El día de María

Lunes 21 de diciembre. Leche a S/ 4.50; 46 panes contados; 6 gaseosas; Carmen debe S/ 22.50.

| Hora | Pasa | En «Historial» | ¿Por ver? |
| --- | --- | --- | --- |
| 10:05 | María vende CO-01: S/ 17.00 en efectivo | no sale; «Venta» dice «Vendió María» | — |
| 11:05 | María la anula | Venta anulada · S/ 17.00 en efectivo, 1 hora después de venderla. | sí |
| 11:20 | María baja la leche | Precio más bajo · de S/ 4.50 a S/ 0.50 | sí |
| 11:25 | María vende 10 leches: S/ 5.00 con Yape | no sale; «Venta» dice «Vendió María» | — |
| 11:40 | María la sube | Precio más alto · de S/ 0.50 a S/ 4.50 | no |
| 12:00 | Tú cuentas 40 panes | Stock corregido · Pan francés: había 46, quedaron 40. Conté y no coincidía. | no |
| 12:10 | María recibe de Carmen S/ 10.00 en efectivo | Pago de un fiado · Carmen: S/ 10.00 en efectivo | no |
| 12:30 | María anota 10 gaseosas | Llegó mercadería · había 6, quedaron 16. | no |

Quedan seis hechos ese día, y `anuladas` 1, `bajas` 1. «Inicio» dice: «Tus vendedores anularon 1 venta y bajaron 1 precio. Toca para ver.»

## Textos

| Dónde | Pasa | Texto |
| --- | --- | --- |
| Inicio, nota ámbar | una anulada | María anuló una venta de S/ 17.00. Toca para verla. |
| | una baja | María bajó un precio: Leche Gloria 400 g, de S/ 4.50 a S/ 0.50. Toca para verlo. |
| | una baja, con «Ventas por revisar» también a la vista | María bajó el precio de Leche Gloria 400 g. Toca para verlo. |
| | varias anuladas | Tus vendedores anularon 2 ventas. Toca para verlas. |
| | varias bajas | Tus vendedores bajaron 3 precios. Toca para verlos. |
| | de las dos | Tus vendedores anularon 2 ventas y bajaron 1 precio. Toca para ver. |
| Ajustes, dueño, bajo «Vendedores» | fila | Historial · Mira quién hizo qué |
| | sin internet | Historial · Necesita internet |
| Historial | primera fila | De tus vendedores · 3 por ver (0: «Ya lo viste todo») · sin ninguno en la lista, no está |
| | por día | Hoy · Ayer · 20 de diciembre |
| | sin internet | Necesitas internet para ver el historial. · «Probar de nuevo» |
| | sin internet, con la lista a la vista | Sin internet. Puede haber cambios que no ves aquí. |
| | no llegó la página siguiente | No se pudieron traer más. Toca para probar otra vez. |
| De tus vendedores | debajo del título | Ventas que anularon y precios que bajaron. |
| | partes | Nuevo · Ya lo viste |
| | una fila | como en «Historial», con «María · hoy, 11:05 a. m.» |
| | botón fijo, con algo nuevo | Ya lo vi · Ya vi los 3 |
| | mientras | Guardando… |
| | sin respuesta | No hay conexión con el servidor. Toca «Ya vi los 3» otra vez. |
| | ninguna | Nada por aquí. · Si un vendedor anula una venta o baja un precio, lo verás aquí. |
| | sin internet | Necesitas internet para ver esto. · «Probar de nuevo» |
| | sin internet, con la lista a la vista | Sin internet. Puede haber algo más por ver. · el botón, apagado |
| Venta, solo el dueño | tarjeta al final | Vendió · y debajo: María, desde Redmi 23053RN02A |
| | la envió otra persona | La envió · y debajo: Luis, hoy, 3:10 p. m. |
| | anulada | Anuló · y debajo: María, 1 hora después, desde Redmi 23053RN02A |
| | fue el dueño · sin modelo | Tú, desde Redmi 23053RN02A · María |
| | ese pedido falló | No se pudo ver quién la vendió. Toca para probar otra vez. |
| | todavía por enviar o no aceptada | nada |
| Historial o De tus vendedores, un vendedor por un enlace | | Eso solo lo puede ver el dueño. · «Volver» |

- El número del botón es `anuladas` más `bajas`, no cuántas se ven. Lo que marca un toque es lo que se veía un segundo antes, como en la 014.
- En «Inicio», con una nota ámbar a la vista, «Hoy vendiste» va sin canasta, como en 02m; vale también con «Ventas por revisar» sola.
- «Ya lo vi» no se toca solo: ni al abrir la pantalla ni con un enlace.
- «Inicio» lo pide con «Ventas por revisar», una vez por minuto como máximo. Nada de esto se guarda en el celular: se olvida con la sesión.

## Base ✔

| | `mb_tienda` | `mb_plataforma` |
| --- | --- | --- |
| `bitacora.version` | la escribe, con la de la bodega en esa escritura | no puede: lo que anota (ingresos, PIN, vendedores) queda sin ella |
| `bodegas.vistos_hasta` | la cambia | nada |
| `sesiones` | lee `bodega_id`, `id`, `dispositivo`, `modelo` y `creada_en`, de su bodega; pedir `huella` falla | como hoy |

**Tamaño**: 250 bytes por fila, con sus índices. Una bodega con 100 cambios al día junta 73 000 en 2 años: 18 MB. Nadie la limpia todavía: publicación.

**Tiempos**, en una bodega con 200 000 filas en la bitácora, 200 000 ventas, 20 000 anulaciones y 50 000 pagos, y 500 000 filas de otras 50:

| Consulta | Sin índice | Con índice |
| --- | --- | --- |
| Primera página de «Historial» | 111 ms | 1.2 ms |
| Una página de hace casi 2 años | — | 1.8 a 10 ms |
| Primera página de «Por ver» | 68 ms | 0.3 ms |
| Contar 2 años sin tocar «Ya lo vi» | 48 ms | 36 a 44 ms |
| 200 000 bajas del dueño y ninguna de un vendedor | — | 330 ms la página, 69 ms contar |

## Un dato, dos programas

| Dato | Quiénes lo leen | Para que no difieran |
| --- | --- | --- |
| Las acciones | `datos::Accion` las escribe, `AccionAnotada` las manda, la app las nombra | Una prueba recorre `Accion`; en la app, una acción sin texto no compila |
| Qué es una baja | El servidor elige lo que avisa; la app, el título | Los dos comparan `despues` con `antes` |
