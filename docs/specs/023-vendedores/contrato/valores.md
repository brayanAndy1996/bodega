# 023 · Valores exactos

✔ = probado el 2026-12-28 con una sonda en PostgreSQL 16 sobre la 0018 · ◐ = supuesto. Lo que no está aquí sigue como en la 005, 013, 014, 016, 020, 021 y 022.

## Qué hace cada uno

**La ruta lo dice**: lo que empieza en `/v1/dueno/` es solo del dueño, y lo demás es de los dos. Una prueba recorre `openapi.json` con los dos roles.

| | Dueño | Vendedor |
| --- | --- | --- |
| Vender, cobrar, fiar, imprimir, enviar por WhatsApp | sí | sí |
| Ver ventas y anular una | sí | sí |
| Crear y editar productos, precio, mínimo, vencimiento y foto; contar y corregir el stock | sí | sí |
| Etiquetas, avisos y lista de compras por WhatsApp | sí | sí |
| Llegó mercadería | cantidad, lo pagado y proveedor | solo cantidad, precio de venta y vencimiento |
| Clientes: crear, ver su cuenta, recibir un pago, recordarle | sí | sí |
| Resumen: vendido, más vendidos, efectivo | sí | sí |
| Cambiar su PIN, salir, la tiquetera de su celular | sí | sí |
| Costo, ganancia, gastos | sí | **no** |
| Ver compras, completar lo pagado, anular una | sí | **no** |
| Corregir a un cliente, anular un pago de fiado | sí | **no** |
| Ventas por revisar | sí | **no** |
| Vendedores, celulares abiertos, «Mi plan» | sí | **no** |
| Lo que falta programar: historial (024), descargar (025), ocultar y anonimizar (026), borrar la cuenta (027) | sí | **no** |

Nadie cambia de rol: ninguna ruta lo hace y la base no lo permite ✔.

## Rutas

| Ruta | Responde |
| --- | --- |
| `GET /v1/dueno/vendedores` | 200 `ListaVendedores` |
| `PUT /v1/dueno/vendedores/{vendedor_id}` | 201 `VendedorConCodigo`. Lo crea; el `id` nace en el celular |
| `POST /v1/dueno/vendedores/{vendedor_id}/codigos-de-pin` | 201 `VendedorConCodigo`. También devuelve el acceso |
| `DELETE /v1/dueno/vendedores/{vendedor_id}` | 200 `Vendedor` |
| `DELETE /v1/sesiones/actual?todas=si` | como hoy, y cierra lo de «Salir». Sin el dato, solo la suya |
| `POST /v1/sesiones`, `POST /v1/pin/olvidado`, `PUT /v1/bodegas/{id}` | como hoy, más `rol` |
| `GET /v1/dueno/celulares` | como hoy, más `persona` |
| `GET /v1/dueno/compras` | como hoy, más `anoto` y lo que anotó un vendedor |
| `PUT /v1/dueno/compras/{compra_id}/pagado` | 201 `Compra`, o 200 si ya decía eso |
| `PUT /v1/dueno/compras/{compra_id}/anulacion` | 201 `CompraAnulada`, o 200 si ya estaba |

## Errores nuevos

| HTTP | `codigo` | `mensaje` |
| --- | --- | --- |
| 422 | `nombre_de_vendedor_invalido` | Escribe el nombre del vendedor con letras o números, 40 como máximo. |
| 404 | `vendedor_no_existe` | Ese vendedor no está en tu bodega. |
| 409 | `vendedor_ya_guardado` | Ese vendedor ya se había guardado. Míralo en tu lista. |
| 409 | `plan_sin_vendedores` | Tu plan Básico no incluye vendedores. |
| 409 | `tope_de_vendedores` | Ya tienes 10 vendedores con acceso. Quítaselo a uno que ya no trabaje. |
| 409 | `numero_de_otra_cuenta` | Ese número ya tiene cuenta en Mi Bodega. Usa otro, o que su otra bodega le quite primero el acceso. |
| 409 | `compra_anulada` | Esa compra ya está anulada. |
| 409 | `compra_ya_completada` | Esa compra ya dice cuánto pagaste. Si está mal, anúlala y anótala otra vez. |

`sesion_cerrada`, en la app. Se dicen aunque la persona ya no tenga acceso, menos `pin_restablecido`:

| `motivo_cierre` | `mensaje` |
| --- | --- |
| `retirado` | El dueño de la bodega te quitó el acceso. |
| `cambio_de_plan`, a un vendedor | La bodega cambió de plan y sus vendedores ya no pueden entrar. Habla con el dueño. |
| `pin_restablecido`, a un vendedor | Se creó un PIN nuevo para tu cuenta con un código del dueño. Si no fuiste tú, avísale. |
| `numero_liberado` (021), a un vendedor | Esta bodega ya no se puede usar. Habla con el dueño. |

**Orden**: 400; 401; 403 `solo_dueno`; 422 (nombre, celular, forma del PIN); el PIN del dueño (403 `pin_actual_errado` o 429 `demasiados_intentos`); 429 `demasiados_codigos`; y con el candado, 401 si ya no puede, 403 `pin_actual_errado` si el PIN cambió mientras esperaba, 404, 409 `plan_sin_vendedores` y `vendedor_ya_guardado`, 403 `solo_ver`, 409 `tope_de_vendedores` y `numero_de_otra_cuenta`. **`solo_ver` va antes de mirar el número**: si no, serviría para averiguar cuáles tienen cuenta. **El código se cuenta después del PIN**: quien no lo sabe no ocupa los 20 del dueño. En compras: 400, 401, 403, 422, 404, 409, `solo_ver`.

## Dar un código

Es el de la 021: 12 cifras, 24 horas, una vez, y nada cambia hasta usarlo. **Es la única puerta**: crear a alguien, cambiarle el PIN y devolverle el acceso son lo mismo, y siempre piden el PIN del dueño. Errarlo cuenta como en «Cambiar mi PIN» (003): 5 errores, 15 minutos.

| Está | Pide código | Queda |
| --- | --- | --- |
| No existe | `PUT` con nombre y celular | con acceso, sin PIN |
| El mismo `id`, con los mismos datos y con acceso | `PUT` otra vez | uno solo, con otro código. El de antes no sirve |
| El mismo `id`, con otros datos o sin acceso | `PUT` | 409 `vendedor_ya_guardado` |
| Con acceso | `POST` | igual. Su PIN de antes vale hasta que use el código |
| Sin acceso | `POST` | con acceso. También puede entrar con su PIN de antes |
| Sin acceso, y su número ya es de otra cuenta | `POST` | 409 `numero_de_otra_cuenta` |
| Básico | sin acceso, `PUT` o `POST` | 409 `plan_sin_vendedores`, antes que `vendedor_ya_guardado` |
| «Solo ver» | crear o devolver el acceso: 403 `solo_ver` | a quien ya tiene acceso: sí, también al repetir su `PUT` |
| El `id` del dueño, o de otra bodega | `POST`, `DELETE` | 404 |

- **Nombre**: se limpia como el de un cliente (010), de 1 a 40. **Celular**: el de la 002. Dos vendedores pueden llamarse igual; en la lista se ve su número.
- **Usarlo** es `POST /v1/pin/olvidado` de la 021, que ahora acepta a un vendedor. Una diferencia: respeta el tope de cinco celulares, con 409 `tope_de_celulares` con `celulares: []`, y entonces no se gasta.
- **Quien no tiene PIN** (`pin_hash` vacío) recibe al ingresar el mismo 401 que un número sin cuenta, con el mismo trabajo.
- **Un número ocupado por error**: si un vendedor nunca creó su PIN y no tiene un código vivo, pierde el lugar cuando otra persona se registra con ese número, o cuando una bodega, también la misma con otro `id`, lo agrega o devuelve el acceso a quien lo tenía ✔: queda `sin_acceso`. Con un PIN creado, solo lo libera su dueño. **No prueba que esa persona aceptó**: el código se le muestra a quien la agregó, que puede usarlo. Quien ocupe así un número ajeno lo bloquea; se aceptó por ahora (backlog, 027).
- **Renovar la cuenta del administrador** (021) borra todos los códigos sin usar, también los de vendedores. Nadie pierde su acceso ni su PIN: el dueño da otro.

| Tope | Cuánto |
| --- | --- |
| Vendedores con acceso | Básico 0 · Negocio y prueba 10 |
| Celulares abiertos | los de la 013: 5, contando el del dueño |
| Códigos por bodega | 20 en 24 horas, aparte de los 20 del administrador. Un `numero_de_otra_cuenta` también cuenta: si no, serviría para averiguar números. Lo demás que no crea un código se devuelve |

## La lista

`ListaVendedores`: `vendedores` y `tope` (0 o 10). Primero los que tienen acceso, por nombre; después, los 20 últimos que se crearon entre los que no, el más nuevo primero.

| `estado` | Cuándo |
| --- | --- |
| `por_entrar` | con acceso y sin PIN. `codigo_vence` va vacío si venció o se borró |
| `con_acceso` | con PIN |
| `sin_acceso` | se lo quitaron |
| `sin_acceso_por_plan` | la bodega bajó a Básico |

`nombre`: uno puesto a mano antes de la 023 no tiene; sale «Vendedor», aquí y en `persona` de «Celulares abiertos». Vacío ahí es el dueño. Igual en `anoto`.

`usado`: el uso más nuevo de cualquiera de sus sesiones, o vacío.

## Quitar

Con el candado, en la fila de accesos y todo o nada:

| Qué | Queda |
| --- | --- |
| La persona | sin acceso. Quitarla otra vez: 200, sin cambios |
| Sus sesiones abiertas | cerradas, con motivo `retirado` |
| Todas las que tuvo | con `apartada_en`; las ya cerradas conservan su hora y su motivo |
| Su código | borrado |
| Un pedido suyo que hacía fila | si no había entrado, 401 y no guarda nada ✔ |
| Sus ventas por enviar | entran marcadas, a su nombre, si las hizo hasta 3 días después (014). Él no recibe datos. Las que hizo antes y envía otra persona, con su sesión abierta en ese celular, entran **sin marca**: manda la sesión que envía, como en la 014 |
| Lo que ya hizo: ventas, anulaciones, pagos, stock | igual, a su nombre. **El nombre no se borra**: es el que tenía. Lo verá el dueño en «Vendedores» y, desde la 024, en cada venta |
| Su número | libre para otra bodega, o para registrar la suya |
| Su celular, con internet | sale en 1 minuto o menos. Sin internet, vende hasta 3 días (S2) |

Sin mirar otra vez con el candado, el pedido de alguien ya retirado entró en 194 de 200 rondas; mirando, en ninguna ✔.

## Al cambiar de plan

| Pasa | Vendedores | Sus celulares | Lo que ya vendieron |
| --- | --- | --- | --- |
| Negocio → Básico, activando o deshaciendo | `sin_acceso_por_plan`; códigos borrados | cerrados, `cambio_de_plan` | entra **sin marca**; lo hecho hasta 3 días después, marcado |
| Básico → Negocio, también al deshacer | siguen sin acceso | siguen cerrados | — |
| El dueño les da un código | con acceso; vale su PIN de antes | entran de nuevo | — |
| En Básico, el dueño los quita | `sin_acceso` | — | desde ahí, marcado |
| Vence la gracia («Solo ver») | siguen, y solo miran | siguen | 022 |

En Básico nunca hay un vendedor con acceso. Si uno llegara a ingresar, recibe 401 y no cierra el celular del dueño.

## Al guardar

Toda ruta que guarda mira otra vez, ya con el candado, que la persona siga con acceso y, en `/v1/dueno/`, que sea el dueño. Si no: 401 con su motivo o 403, y no se guarda ni se responde nada más. El motivo es el de la última sesión que tuvo en ese celular; solo se busca cuando ya no puede. Mirar cuesta 0.1 milisegundos ✔. **Vender no lo mira**: entrega también lo de quien ya no está (014).

Si una venta es de otra persona que la que la envía, `ventas.entrego_id` dice quién la envió. No sale por ninguna ruta hasta la 024.

## Salir

Con `todas=si`, y con el candado, cierra con motivo `salir` todas las sesiones abiertas de ese celular en esa bodega, de cualquier persona. También las que ya vencieron sin cerrarse. Una fila `salida`, de quien salió, si cerró alguna. El celular deja su lugar en el acto.

| La app envía | Cuándo |
| --- | --- |
| con `todas=si` | la persona toca «Salir» |
| sin el dato | descarta un ingreso que llegó tarde; no pudo guardar la sesión recién abierta; o alguien entró sin que el anterior saliera, con el token del anterior. También si entró creando su PIN con un código (021): si la cuenta de antes era la misma, el servidor ya la cerró y no pasa nada |

Las tres últimas, una vez, sin esperar y sin decir nada si fallan.

## Completar

`{ "pagado": 4200, "proveedor": "…" }`; el proveedor es opcional: la app manda lo que dice la casilla, y sin él la compra queda sin proveedor, aunque antes tuviera uno. Sirve para la de un vendedor y para una tuya sin monto. Agrega el costo **con la `version` de esa llegada** ✔.

| Había | Se completa | Costo de ahora |
| --- | --- | --- |
| 10 leches por S/ 38.00; María anota 10 más | S/ 42.00 | S/ 4.20 |
| María anota 10; después llegan 10 por S/ 40.00 | la de María, S/ 42.00 | S/ 4.00: manda la última |
| María anota 10; después el dueño escribe S/ 3.90 en «Editar» | S/ 42.00 | S/ 3.90 |
| 12 jabones tuyos, sin monto | S/ 10.00 | S/ 0.83 |
| Panes por unidad, que hoy van por kilo | S/ 10.00 | el del kilo no cambia |
| Ya completada, con los mismos datos | — | 200, igual |
| Ya completada, con otros; también si no dice el proveedor y la guardada tiene uno | — | 409 `compra_ya_completada` |
| Anulada | — | 409 `compra_anulada` |

Lo vendido antes de completar sigue sin costo: no suma ganancia, y el resumen lo avisa.

## Anular

`{}`. Sin límite de tiempo y no se deshace. Vale también para la que anotó un vendedor.

| Había | Se anula | Stock | Costo de ahora |
| --- | --- | --- | --- |
| 46 panes; llegan 50 por S/ 10.00 | esa | 96 → 46 | el de antes, o «sin costo» si no había ✔ |
| 10 leches por S/ 38.00 y 10 por S/ 42.00 | la segunda | 20 → 10 | S/ 3.80 ✔ |
| Después de esas, otras 10 por S/ 40.00 | la de S/ 42.00 | 30 → 20 | S/ 4.00 ✔ |
| 46; se anotan 50 dos veces y luego se cuentan 96 | la repetida | **sigue en 96** ✔ | S/ 0.20 |
| 24; llegan 10; se venden 30 | esa | 4 → −6 ✔ | el de antes |
| Llegó por unidad y hoy va por kilo | esa | no cambia | el del kilo no cambia |
| CO-08: 0, vende 2, llegan 10 | esa | 8 → −2 | el de antes |

- **Si alguien contó o corrigió después, el stock no se toca**: ya dijeron cuánto hay. `resto` lo dice. No cuenta `al_recibir`. **Si el producto cambió de forma después de la llegada, tampoco se toca**, aunque haya vuelto a la de antes: el cambio ya lo dejó en 0 (como en la 009).
- No vuelven el precio, el vencimiento ni `contado`. Tampoco cambia el costo de lo ya vendido.
- **La que se anula deja de estar pendiente** en «Llegó más»: si su respuesta se había perdido, anotarla otra vez es otra llegada, con otro `id`. También si este celular se entera por un 409 `compra_anulada`. Si la anuló otro celular y este no lo sabe, o se perdió la respuesta de anularla, el primer intento dice «Ya estaba guardado de antes» y el segundo ya la anota: se aceptó.
- **Corregir un monto** es anular y anotar otra vez. Vale entonces como la última compra: si hubo una posterior, el costo de hoy se corrige en «Editar».
- **Repetir la llegada** después: 200, sin sumar otra vez. En la ruta de todos ya no se mira si hay compra: así un vendedor no nota que la completaron. En la del dueño, lo que el pedido no dice (`pagado` o `proveedor`) no se compara: repetir una llegada sin monto, ya completada o anulada, es 200. Si el pedido no trae monto y la compra ya lo tiene, tampoco se compara el proveedor: pudo corregirse al completar. Si dice otro monto, 409 `ya_guardado` (005).

## La lista de compras

Salen todas las llegadas del mes que no estén anuladas, también las de un vendedor. `anoto` lleva su nombre; vacío si fue el dueño. Con las de la 016, en diciembre:

| Pasa | `compras` | `pagado` | `sin_monto` |
| --- | --- | --- | --- |
| Con las 6 gaseosas que anotó María | 5 | 97.00 | 2 |
| Se completan con S/ 15.00 | 5 | 112.00 | 1 |
| Se anula la leche de S/ 42.00 | 4 | 70.00 | 1 |

## Permisos y bitácora ✔

| | `mb_tienda` | `mb_plataforma` |
| --- | --- | --- |
| `usuarios` | leer `id`, `rol`, `activo` y `nombre`; nunca `pin_hash` ni `celular` | suma `por_plan`; no cambia `rol` ni `nombre` |
| `compras` | escribir `pagado` y `proveedor` solo donde `pagado` está vacío: lo exige la base | nada |
| `compras_anuladas` | leer y agregar | nada |
| `costos` | no ve los de una compra anulada: los esconde la base | nada |

`bitacora`: `vendedor_creado`, `vendedor_con_codigo`, `vendedor_quitado`, con la persona en `objeto`; `compra_completada` y `compra_anulada`, con la llegada. Sin nombres ni montos.

## Lo que no ve un vendedor

Con `rol: vendedor` en la sesión, la app no pide ninguna ruta del dueño. **Una sesión guardada sin `rol` es de un dueño**: antes de esta spec no había vendedores. Uno que la app no conoce vale como `vendedor`: ante la duda, no enseña nada del dueño. Si el servidor igual dice `solo_dueno`, vale lo del servidor.

| Pantalla | Un vendedor |
| --- | --- |
| Inicio | sin «Ventas por revisar» ni avisos del plan |
| Inicio y Escanear, en «Solo ver» (022) | la tarjeta dice desde el ingreso «Por ahora no se puede vender ni anotar. Avísale al dueño.», sin «Ver mi plan». Hoy lo sabe recién con el 403 del plan |
| Detalle | solo el cuadro del stock, a todo lo ancho; nada de costo |
| Producto nuevo · Editar | sin «Te costó» ni «Ganas…». Guarda por `/v1/productos/` |
| Llegó mercadería | sin «¿Cuánto pagaste…?», «¿A quién…?» ni su nota. Guarda por `/v1/llegadas/` |
| Resumen | sin ganancia, sin «Gastos» y sin decir que falta un costo |
| Ventas | sin la fila «Ventas por revisar» |
| Cuenta · Pago | sin lápiz · sin «Anular pago» |
| Ajustes | sin «Vendedores», «Celulares con tu cuenta» ni «Mi plan» |
| Una de esas por un enlace | «Eso solo lo puede ver el dueño.», escrito en la app y sin pedir nada, y «Volver»; **sin «Probar de nuevo»** |

## Textos

| Dónde | Pasa | Texto |
| --- | --- | --- |
| Ajustes, dueño | fila | Vendedores · 2 con acceso (0: «Dales acceso sin mostrar tus ganancias»; sin internet: «Necesita internet») |
| Vendedores | arriba | 2 vendedores · Hasta 5 celulares a la vez, contando el tuyo. |
| | ninguno | Todavía no tienes vendedores. Venderán con su celular y no verán tus costos, ganancias ni gastos. |
| | nadie con acceso, y sí sin acceso | Ningún vendedor tiene acceso ahora. |
| | botón | Agregar vendedor |
| | una fila | María · 900 000 002 · y debajo una de estas |
| | `con_acceso` | Usó la app hoy, 10:40 a. m. · nunca: Tiene acceso |
| | `por_entrar` | Falta que cree su PIN. Su código vence mañana, 10:40 a. m. · vencido: Falta que cree su PIN. Su código venció. |
| | los demás, tras el rótulo «Sin acceso» | Ya no puede entrar. (también en Básico: el motivo ya está arriba) |
| | Básico | Tu plan Básico no incluye vendedores. Con el plan Negocio puedes tener hasta 10. (sin el botón) |
| | «Solo ver», bajo el botón apagado | En «Solo ver» no se puede anotar. |
| | sin internet | Necesitas internet para ver tus vendedores. · «Probar de nuevo» |
| Agregar vendedor | casillas | Su nombre · Su celular · Tu PIN |
| | bajo el PIN | Te lo pedimos para que nadie dé acceso sin ti. |
| | botón | Crear su código |
| | ya está en la lista | Ese número ya es de María. |
| | sin respuesta | No sabemos si se guardó. Toca «Crear su código» otra vez: no se repite. |
| Código | título | Código para María |
| | cuerpo | 1234 5678 9012 · Vence el 29/12/2026, 10:40. Sirve una vez. · Con él crea su propio PIN en su celular. |
| | si ya tenía PIN | Mientras no lo use, vale su PIN de antes. |
| | botones | Enviar por WhatsApp · Listo |
| | debajo | Al salir de aquí no se vuelve a mostrar. Si lo pierde, crea otro. |
| | no se abre | Tu celular no pudo abrir WhatsApp. Díctale el código. |
| María | con acceso | Crear un código para su PIN · Quitarle el acceso |
| | sin acceso | Volver a darle acceso (en Básico, sin botón) |
| | sin respuesta al crear el código | No sabemos si se creó el código. Toca otra vez: te damos otro. |
| | un enlace a quien no está | Ese vendedor no está en tu bodega. · Volver (a la pantalla anterior; si no hay, a «Vendedores») |
| | pedir el PIN | Escribe tu PIN |
| Quitar | pregunta | ¿Quitarle el acceso a María? · Su celular se cierra apenas tenga internet. Lo que ya vendió se queda en tus cuentas, y lo que le falte enviar entrará para que lo revises. |
| | botones | Sí, quitar · No · Quitando… |
| | listo | María ya no puede entrar. ¿Sabe tu PIN? Cámbialo. · Cambiar mi PIN |
| | sin respuesta | No hay conexión con el servidor. Toca «Sí, quitar» otra vez. |
| Celulares, y la lista al entrar con los 5 ocupados (013) | una fila de un vendedor | Redmi 23053RN02A · María · Se usó ayer… |
| Bienvenida | enlace nuevo | Tengo un código |
| Olvidé mi PIN | se agrega | ¿Eres vendedor? Pídele un código al dueño: lo crea en «Ajustes», «Vendedores». |
| Crear mi PIN nuevo (021) | la casilla, para todos | El código que te dieron |
| Inicio, una vez | un vendedor entró con código | Listo. Ya vale tu PIN. |
| Cuenta, vendedor | el cliente no tiene celular | Para recordarle, pídele al dueño que agregue su celular. |
| Mi plan | «Qué incluye», tras la línea de los celulares: Negocio · Básico | Hasta 10 vendedores · Sin vendedores. Los que tenías quedan sin acceso. |
| Panel, Activar y Deshacer | pasa a Básico, tras lo de los celulares | Si tiene vendedores, quedarán sin acceso. |
| Compras | una sin monto | — · Falta lo que pagaste. Toca para escribirlo. |
| | la anotó un vendedor | Gaseosa · 6 · — · 20 de diciembre · La anotó María |
| Compra | sin monto | ¿Cuánto pagaste por todo? · ¿A quién le compraste? (opcional) · Vale para lo que vendas desde ahora. Lo ya vendido no cambia. · Guardar |
| | listo | Listo. Pagaste S/ 42.00 por 10 de Leche Gloria 400 g. |
| | sin respuesta | No hay conexión con el servidor. Toca «Guardar» otra vez. |
| | monto vacío · 0 | Escribe cuánto pagaste. · Debe ser de S/ 0.01 o más. (alto o mal escrito: los de «Llegó mercadería») |
| | abajo | Anular compra |
| Compra, ya con monto | sin casillas | Pan francés · 50 · Hoy · Panadería San Juan · S/ 10.00 · Ver el producto · Anular compra |
| Anular | pregunta | ¿Anular esta compra? · Pan francés · 50 · S/ 10.00 · Hoy · Se restan del stock, salvo que alguien lo haya contado después. El costo vuelve al de antes. No cambian el precio ni lo ya vendido, y no se puede deshacer. |
| | botones | Sí, anular · No · Anulando… |
| | listo | Listo. Ahora la app dice que hay 46. Si no es así, corrígelo en el producto. (bajo cero: «dice que faltan registrar 6») · sin restar: Listo. El stock no cambió: lo contaron después, o ahora se vende de otra forma. Si la anotas otra vez, se va a sumar: después corrige cuánto hay. |
| | sin respuesta | No hay conexión con el servidor. Toca «Sí, anular» otra vez. |

**El mensaje** que abre WhatsApp, al número de María:

```text
Hola, María. Este es tu código para entrar a Mi Bodega:
1234 5678 9012
Vence el 29/12/2026, 10:40 y sirve una vez.
Abre la app, toca «Tengo un código» y crea tu PIN.
No se lo des a nadie.
```

- Si el nombre lleva algún número, empieza «Hola. Este es…», sin él: el lector podría tomarlo por el código.
- Se abre con `whatsapp://send` ◐ y no con `wa.me`: sin WhatsApp, un enlace web dejaría el código en el historial del navegador.
- En las imágenes, siempre `1234 5678 9012`, María y `900 000 002`.

## «Salir» y «Ventas por enviar»

| Pasa | Antes | Ahora |
| --- | --- | --- |
| Salió el aviso de «Salir» y enseguida entraron todas | el aviso se borraba solo | cambia, en verde: Ya se enviaron. Toca «Salir» para salir. |
| Tras el aviso, otra venta vuelve a la cola con «Probar otra vez» | el segundo toque salía sin decirlo | avisa otra vez: solo sale si todas las que faltan estaban en el aviso |
| Con sesión, tocó «Enviar ahora» sin red y después la app probó sola | seguía «Prende los datos…» | dice cómo le fue al último intento, como ya hace sin sesión (014) |
| Lista de 500 en la versión web | `gap` descuadra el alto | separador entre filas, como en «Ventas». «Productos» ya lo tiene, desde la 017 |

## Un dato, dos programas

| Dato | Quiénes lo leen | Para que no difieran |
| --- | --- | --- |
| Código | La app del dueño lo muestra, WhatsApp lo lleva y la app del vendedor lo saca | Una prueba pasa el mensaje entero por el lector de la 021 |
| Rol | El servidor lo decide; la app elige con él qué pedir | La app nunca decide un permiso: con `rol` cambiado a mano, el servidor igual da 403 |
| Si una compra vale | La lista y el costo de cada venta | Los dos miran `compras_anuladas`; al costo se lo impone la base |
