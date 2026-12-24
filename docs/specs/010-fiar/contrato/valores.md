# 010 · Valores exactos

Lo que aquí no aparece sigue como en `valores.md` de la 006, la 008 y la 009, y como en `papel.md` de la 028.

## Errores nuevos

| HTTP | `codigo` | `mensaje` |
| --- | --- | --- |
| 422 | `nombre_de_cliente_invalido` | Escribe el nombre del cliente con letras o números, 40 como máximo. |
| 404 | `cliente_no_existe` | Ese cliente no está en tu bodega. |
| 409 | `cliente_ya_guardado` | Este cliente ya se había guardado con otros datos. Quedaron los primeros. |
| 409 | `cliente_cambiado` | Este cliente cambió mientras lo escribías. Si guardas otra vez, queda lo que escribiste. |
| 409 | `fiado_no_se_anula` | Una venta fiada todavía no se puede anular. Anótalo en tu cuaderno. |

Los dos 409 de guardar llevan `ChoqueCliente`, con el cliente como está ahora. Los demás, `ErrorApi`. Un celular malo usa `celular_invalido`, que ya existe. **Ningún mensaje lleva el nombre ni el celular.** Un cliente ajeno responde igual que uno que no existe.

## Crear un cliente

`PUT /v1/clientes/{cliente_id}` con `nombre` y `celular`. El identificador nace en el celular. Orden: 400, 401, 422 (primero el nombre), y con el candado de la bodega:

1. Ese `id` ya es un cliente con el mismo nombre y celular, ya limpios: 200, sin cambiar nada.
2. Ya es un cliente con otros datos: 409 `cliente_ya_guardado`.
3. 201. Una fila en `clientes` con deuda 0 y otra en la bitácora.

| Se escribe | Se guarda |
| --- | --- |
| «  Sra.  Carmen » | «Sra. Carmen» |
| «A» + U+202E + «na» | «Ana» |
| vacío, solo un emoji, 41 letras, un control | 422 |
| celular `+51 987-654-321` | `987654321` |
| sin `celular`, o `null` | sin celular |
| celular vacío, `123`, `887654321` | 422 |
| celular como número, o un campo de más | 400 |

El nombre se limpia como el de una bodega. **El servidor acepta dos clientes con el mismo nombre o celular**: existen. Lo cuida la app, más abajo.

## Corregirlo

`PUT /v1/dueno/clientes/{cliente_id}` con `nombre`, `celular` y `edicion`. Solo el dueño. Orden: 400, 401, 403, 422, y con el candado: 404; ya está así, 200; `edicion` no es la de ahora, 409 `cliente_cambiado`; 200. Sin `celular`, se le quita. No toca la deuda. Fiar no sube `edicion`.

## Vender fiado

El pago es `{ "medio": "fiado", "cliente_id": … }`. Sin cliente, con `paga_con`, o un cliente en otro medio: 400. Total = monto exacto: no se redondea. Al llegar, el orden de la 006 suma un paso:

1. El `id` ya es una venta: 200 si es igual, **también en el cliente**; si no, 409 `venta_ya_guardada`.
2. Falta un producto: 404 `producto_no_existe`.
3. **La bodega no tiene ese cliente: 404 `cliente_no_existe`.** Nada se guarda.
4. 201. En la misma transacción, la venta, sus líneas, sus movimientos y una fila `fiado` en la cuenta.

La respuesta suma `cliente`, como quedó, en 200 y en 201. En otro medio no va: responde igual que antes, letra por letra.

- **Del cliente solo se mira que exista.** Si lo corrigieron entre la venta y su llegada, entra. Desde la 026, si está oculto o anonimizado, también.
- La venta lleva el identificador y nunca el nombre.
- No hay marcas nuevas. Una venta con `total_distinto` sube la deuda en el total del servidor.

| Se fía | Total | Deuda |
| --- | --- | --- |
| Carmen, sin deuda: 5 leches a 4.50 | 22.50 | 22.50 |
| Carmen: CO-01, 17.00 | 17.00 | 39.50 |
| Lucía, sin deuda: 677 g de papa a 3.50 | 2.37, no 2.30 | 2.37 |
| Lucía: lo mismo, y el celular dijo 2.30 | 2.37, marcada | 4.74 |
| Lucía: 1 leche a 4.50 de hace dos días, que llega ahora | 4.50, en su día | 9.24 |

**Anular un fiado**, hasta la 011: 404 si no existe; si no, 409 `fiado_no_se_anula`. Ni la venta, ni el stock, ni la deuda cambian.

**Vectores**: 5 casos nuevos de la regla `venta` con `medio` `fiado`, al final de `vectores/calculo.json`: 1 260 en total.

## Leer

- `GET /v1/clientes?desde=`: igual que los productos. 200 por página más los que empaten, por `version`. Fiarle a alguien también lo cambia. Una página pesa unos 28 KB.
- `GET /v1/clientes/{cliente_id}/cuenta?despues_de=`: el cliente y **50 movimientos por página**, por `hora` y luego por `id`, de mayor a menor. `despues_de` que no es de esa cuenta: 404, igual que sin cliente. Cada uno dice `tipo`, `hora`, `cambio` y `venta_id`. No dice quién lo anotó.
- `deuda` y `cambio` van en céntimos con signo: la 011 los usa bajo cero.

## Siempre cuadra

Lo de la 009, y además:

- `deuda` es la suma de los `cambio` del cliente, y `ultima_vez`, su `hora` más alta. Sin movimientos, 0 y vacío.
- Cada venta `fiado` tiene exactamente una fila `fiado`, con el mismo cliente, `cambio` = `total`, y la `hora`, la `version` y la persona de la venta. Ninguna otra venta tiene.
- Hasta la 011, ninguna venta `fiado` está en `anulaciones`.

La base impide además: un fiado sin cliente, un cliente en otro medio, un fiado redondeado, dos filas de una misma venta, un `cambio` de 0 o menos, otro `tipo`, y borrar a un cliente con ventas.

## Permisos y bitácora

| | `clientes` | `movimientos_cuenta` | `ventas.cliente_id` |
| --- | --- | --- | --- |
| `mb_tienda` | leer; crear; cambiar nombre, celular, `version` y `edicion` | leer y agregar, sin `id` ni `en` | leer y agregar |
| `mb_plataforma` | nada | nada | nada |

Nadie escribe `deuda` ni `ultima_vez`: las mueve el disparador `mover_deuda`. Es `SECURITY DEFINER`, ve solo la bodega fijada y nadie puede ejecutarlo ni engancharlo.

Bitácora: `cliente_creado` y `cliente_corregido`, con el identificador y nada más (RF-108). Fiar no se anota: lo dice la venta.

## En el celular

| Dato | Dónde | Se borra |
| --- | --- | --- |
| Nombre, celular, deuda y última vez de todos | `catalogo.db`: `clientes (id TEXT PRIMARY KEY, version INTEGER NOT NULL, datos TEXT NOT NULL)` y `estado_clientes (bodega TEXT PRIMARY KEY, desde INTEGER NOT NULL, completo INTEGER NOT NULL)` | Con el archivo entero: «Salir», `sesion_cerrada` u otra bodega |
| A quién se le fió una venta por enviar | `ventas.db`, en `pago`: solo `cliente_id` | Al entrar la venta |
| Que la última venta fue un fiado | `ultima`, con `fiado: true` | «Salir», u otra bodega |
| Movimientos de una cuenta | En memoria, mientras se ve | Al cerrar la pantalla |

- `catalogo.db` se abre con `PRAGMA secure_delete = ON`. Si al salir no se puede borrar el archivo, se vacían sus dos tablas de clientes.
- Después de «Salir», ningún archivo de la app tiene un nombre, un celular ni una deuda. Las ventas por enviar siguen, y al volver a entrar recuperan el nombre con la lista.
- `app.json` lleva `android.allowBackup: false`: si no, Android sube estos archivos a la cuenta de Google del celular.
- Sin tope de clientes: 5 000 ocupan cerca de 1 MB.
- **La bajada** trae primero los productos y luego los clientes, cada uno desde su propia `version`. Cada página espera a que termine el envío de la cola, menos la primera lista. `lista`, la fecha que se dice sin internet, se anota al terminar las dos. Si falla la de clientes, los productos ya se ven y se puede vender.
- **Archivo de la app anterior**: las tablas se crean al abrir, sin migrar. Si no se pueden crear, los clientes viven en memoria.

## La deuda que se ve

= la del servidor más el `total` de cada fiado suyo **por enviar**. Vale en todas las pantallas. Un fiado no aceptado no suma.

| Servidor | Por enviar | Se ve |
| --- | --- | --- |
| 12.50 | 17.00 | 29.50 |
| llega la respuesta: 29.50 | — | 29.50, sin saltar |
| 12.50, y otro celular fió 5.00 | llega la respuesta: 34.50 | 34.50 |

La venta sale de la cola y el cliente entra a la lista en el mismo instante. De dos copias de un cliente vale la de mayor `version`; su nombre y su celular, los de mayor `edicion`. Queda el caso que ya acepta la 006: si la venta entró, su respuesta se perdió y la bajada llega antes que el reenvío, se suma dos veces hasta que el reenvío conteste.

**«Te deben en total»** suma solo a quienes deben. Desde la 011, un saldo a favor no resta.

## Orden y búsqueda

| Dónde | Orden |
| --- | --- |
| «¿A quién le fías?» | Primero a quien se le fió hace menos, contando lo por enviar; después los demás, por nombre. **No cambia mientras la pantalla está abierta.** Si se va la señal se ven 2 y no 3; si la elegida era la tercera, pasa al segundo lugar para seguir a la vista |
| «Fiados» | De la deuda más alta a la más baja; si empatan, por nombre. Los que no deben, al final |

Se busca por todas las palabras del nombre, sin tildes ni mayúsculas, o por 3 cifras seguidas o más del celular. Buscando, el orden es el mismo.

**Dos con el mismo nombre**, sin tildes ni mayúsculas: en todas las listas, su segundo renglón suma «· cel. termina en 321», o «· sin celular».

## Textos

**Deuda, debajo del nombre**

| Dónde | Debe | No debe |
| --- | --- | --- |
| «Cobrar» y su hoja | Ya debe S/ 12.50 | Sin deuda |
| El elegido, en un segundo renglón | Con esta deberá S/ 29.50 | Con esta deberá S/ 17.00 |
| «Fiados» | Última vez: hoy | No debe nada |

**Última vez**, en días de Lima: «Última vez: hoy» · «Última vez: ayer» · de 2 a 30, «Hace 5 días» · más, «Última vez: 20 de octubre», con el año si es otro.

**Al fiar**

| Pasa | Texto |
| --- | --- |
| Nadie elegido | botón apagado: Elige a quién le fías |
| Elegido | Fiar S/ 17.00 a Sra. Carmen |
| Hay más de los que se ven | Buscar otro cliente |
| No hay clientes | Todavía no tienes clientes. Agrega al primero. |
| Sin internet | Sin internet. Deudas de ayer, 6:40 p. m. |
| Sin internet, «+ Cliente nuevo» | apagado, y debajo: Necesita internet |
| Sin internet y sin clientes | Para agregar a tu primer cliente necesitas internet. Hoy cobra de otra forma. |
| La lista todavía baja | Trayendo a tus clientes… |
| Buscar y no hallar | No encuentro a «juana». · botón «Agregar cliente nuevo» |
| El celular no guardó el fiado | Tu celular no pudo guardar la venta. Toca el botón otra vez. |
| Falla otra vez | Tu celular no puede guardar la venta. Quizá está lleno: borra fotos o videos y toca el botón otra vez. Si no puedes, anótala en tu cuaderno. |

**Venta registrada**: «Le fiaste a Sra. Carmen», «S/ 17.00», y las filas «4 productos», «Ahora debe S/ 29.50» y «Hora». No aceptada: sin «Ahora debe».

**Guardar un cliente**, sobre el botón

| Pasa | Texto |
| --- | --- |
| Nombre vacío | Escribe el nombre del cliente. |
| Nombre de más de 40 | el del servidor |
| Celular mal escrito | Escribe un celular de 9 números que empiece en 9, o déjalo vacío. |
| Otro cliente tiene ese nombre, sin mirar tildes ni mayúsculas | Ya tienes a «Sra. Carmen». Si es otra persona, escribe algo que la distinga, como «Sra. Carmen del 302». |
| Otro cliente tiene ese celular | Ese celular ya es de «Sra. Carmen». Si es otra persona, déjalo vacío. |
| En esos dos casos y en `cliente_ya_guardado` | un botón: desde «Cobrar», «Elegir a Sra. Carmen»; si no, «Ver su cuenta» |
| Sin respuesta | No hay conexión con el servidor. Toca «Guardar cliente» otra vez: no se crea dos veces. |
| Sin respuesta, al corregir | No hay conexión con el servidor. Toca «Guardar cambios» otra vez. |
| Sin internet | Necesitas internet para guardar un cliente. |

En los casos de nombre o celular repetido **la app no guarda**. Al corregir, un cliente no choca consigo mismo.

**Fiados y cuenta**

| Pasa | Texto |
| --- | --- |
| Hay deudas | Te deben en total · S/ 46.20 · 3 clientes te deben (1: «1 cliente te debe») |
| Nadie debe | Nadie te debe. |
| Fiados por enviar, con la regla de los 60 segundos de la 007 | Falta enviar 1 fiado de S/ 17.00. Ya está en esta suma. · Faltan enviar 3 fiados, S/ 40.00. Ya están en esta suma. |
| Sin clientes | Todavía no tienes clientes. Cuando le fíes a alguien, lo verás aquí. |
| Sin internet y sin lista | Para ver tus fiados necesitas internet la primera vez. |
| Cuenta, debe · no debe | Te debe · S/ 29.50 — No te debe nada. |
| Movimiento | Se llevó fiado · Hoy, 10:42 a. m. · S/ 17.00 |
| Movimiento que falta enviar | Se llevó fiado · Por enviar · S/ 17.00 |
| Cuenta sin internet | Para ver sus movimientos necesitas internet. |
| Cuenta sin movimientos | Todavía no le has fiado. |

**En otras pantallas**: «Ventas», «10:42 a. m. · Fiado». «Ventas por enviar», «S/ 17.00 · Fiado a Sra. Carmen»; si no se sabe el nombre, «Fiado». «Última venta», «Fiado» en lugar del vuelto. «Venta», «Fiaste» sobre el total, la fila «Fiado a Sra. Carmen» y, en lugar de «Anular venta», el mensaje de `fiado_no_se_anula`.

## El papel de un fiado

Después de `TOTAL`, un renglón: `Fiado. Queda por pagar.` Ni nombre, ni deuda anterior. Lo demás no cambia. CO-01 fiado:

```text
         Bodega Rosita          | negrita
    22/12/2026   10:42 a. m.    |
--------------------------------|
1 x Leche Gloria 400 g      4.50|
3 x Gaseosa 500 ml          9.00|
5 x Pan francés             1.50|
0.571 kg Papa amarilla      2.00|
--------------------------------|
TOTAL                   S/ 17.00| negrita
Fiado. Queda por pagar.         |
--------------------------------|
    ¡Gracias por su compra!     |
                                |
    No es boleta ni factura.    |
```

| Letras | Ancho | Renglones | Bytes | SHA-256, primeras 16 |
| --- | --- | --- | --- | --- |
| 1 | 32 | 14 | 420 | `f36884a169f7c74a` |
| 3 | 32 | 14 | 417 | `257217e6d6b40c3c` |
| 1 | 48 | 14 | 584 | `acc1ce3cfe3770c3` |
