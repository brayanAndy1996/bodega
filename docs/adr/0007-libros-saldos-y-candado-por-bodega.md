# ADR 0007 · Libros que solo se agregan, saldos guardados y un candado por bodega

Estado: aceptado (Puerta 2) · 2026-12-22

## Contexto

Stock y deuda cambian desde varios celulares a la vez. No puede perderse un cambio, ni un pago superar la deuda aunque lleguen dos juntos.

## Opciones

1. Calcular el saldo sumando el libro en cada lectura.
2. Saldo guardado, con candados por producto y por cliente.
3. **Saldo guardado y un candado por bodega.**
4. Transacciones serializables con reintentos.

## Decisión

Opción 3.

- `movimientos_stock` y `movimientos_cuenta` solo aceptan filas nuevas: el rol de tienda no tiene permiso para modificar ni borrar.
- `productos.stock` y `clientes.deuda` se actualizan en la misma transacción que el movimiento.
- El stock lo mueve la base (spec 005): al agregar una fila a `movimientos_stock`, el disparador `mover_stock` cambia `stock`, `contado` y `version`. El rol de tienda no puede escribir `stock` ni `contado`. La deuda, igual (spec 010): `mover_deuda`, al agregar una fila a `movimientos_cuenta`.
- Toda transacción de escritura empieza subiendo `bodegas.version`. Eso bloquea la fila de la bodega: sus escrituras ocurren de una en una. Lo hace el envoltorio, no cada desarrollador.
- Las lecturas no esperan. Cada una ve una foto fija de la base de principio a fin y no puede escribir (spec 005).
- Tras cada prueba de integración se comprueba que cada saldo es la suma de su libro.

## El disparador del stock (spec 005)

- **Por qué en la base**: sumar en cada ruta obliga a que ninguna se olvide. Así vender, anular, recibir y corregir solo agregan una fila.
- **Va después de agregar la fila, no antes**: antes, una fila repetida con `ON CONFLICT` movería el stock. Dos líneas del mismo producto en una orden suman bien.
- **Rechaza lo que se cuenta en la otra forma**: gramos de un producto por unidad, o al revés, no entran.
- **Corre con los permisos del dueño de las tablas** (`SECURITY DEFINER`): es la única manera de mover una columna que el rol de tienda no puede escribir. Aun así ve solo la bodega fijada, por la regla `libro_de_stock`.
- **El permiso de ejecutarla está retirado a todos.** Una función de disparador se puede enganchar a cualquier tabla propia. Con SQL inyectado bastaba una tabla temporal para mover el stock sin dejar fila en el libro, también en otra bodega. PostgreSQL pide ese permiso al crear el disparador, no al dispararse: el nuestro sigue funcionando.
- **Tampoco se pueden crear tablas temporales**, como segunda defensa. Esta solo vale si quien migra es dueño de la base: si no, PostgreSQL avisa y la deja abierta. Se comprueba en la publicación.
- Toda función nueva con permisos propios nace sin permiso de ejecución y con su prueba. La deuda sigue este camino.

## El disparador de la deuda (spec 010)

- `mover_deuda` suma `cambio` a `clientes.deuda`, pone en el cliente la `version` del movimiento y sube `ultima_vez` si su `hora` es mayor: una venta atrasada suma, y no atrasa la última vez.
- Vale todo lo de arriba: va después de la fila, con los permisos del dueño de las tablas, ve solo la bodega fijada (regla `libro_de_cuenta`) y nadie puede ejecutarla ni engancharla.
- **La fila de un fiado se copia de la venta ya guardada**, con una sola orden, y no del pedido: cliente, monto y hora no pueden diferir. La base impide dos filas de una misma venta.
- **Lo que no impide**: con SQL inyectado, una fila `fiado` a nombre de otro cliente o por otro monto que los de su venta. Aceptado: quien ya escribe SQL puede inventar la venta entera, y «Siempre cuadra» lo nota.
- `deuda` admite menos de cero.

## Lo que rechaza desde los pagos (spec 011)

`mover_deuda` mira cómo queda la deuda después de sumar, y no deja entrar:

- un **pago** que la deje bajo cero;
- un **redondeo** que no la deje justo en cero, o que no sea de un pago en efectivo del mismo cliente y la misma `version`;
- una **anulación** que no devuelva entera otra fila de ese cliente: el mismo monto con el signo opuesto, y nunca otra anulación.

Lo que se sabe sin mirar la deuda lo exige la tabla: un pago en efectivo termina en cero, un redondeo va de 1 a 9 céntimos, un pago tiene un redondeo como máximo y nada se devuelve dos veces.

- **Para eso lee el libro**, y solo el de la bodega fijada: la regla `libro_de_cuenta` está también en `movimientos_cuenta`.
- **Una anulación lleva la `hora` de lo que devuelve**: corregir un error no cambia la última vez, y la función no necesita saberlo.
- **Lo que no decide**: qué redondeos se van con una anulación. Eso lo hace una sola consulta, `devolver`, en `datos/src/pagos.rs`. Un error ahí deja a favor unos céntimos de más y la base no lo nota: lo cuidan «Siempre cuadra», 2 000 cuentas al azar y los casos escritos a mano. Los mutantes de GitHub no tocan SQL: quien cambie esa consulta le pone errores a mano.

## Completar y anular una compra (spec 023)

- **Anular agrega dos filas y no toca ninguna**: una en `compras_anuladas`, que impide la segunda vez, y otra `anulacion` en el libro. La del libro no va si alguien contó o corrigió después, o si cambió la forma de venta: ese número ya manda.
- **El costo de una compra anulada lo esconde la base**, con una política de lectura sobre `costos` (`valen`). Ninguna consulta de `mb_tienda` tiene que acordarse, y vuelve solo el de la compra anterior. Lo ya vendido guardó el suyo y no cambia.
- **`costos.llegada_id`** dice de qué llegada es un costo. Vacío, lo escribió el dueño en el producto.
- **Completar es la única excepción a «solo se agrega»**: `mb_tienda` escribe `pagado` y `proveedor` en `compras`, y la base lo deja solo donde `pagado` está vacío (`se_completa`). El costo entra con la `version` de su llegada: no pisa el de una posterior.
- **Quién guarda se mira con el candado ya tomado** (`escribir_como`, ADR 0017): quitarle el acceso a alguien espera el mismo candado.
- Los mutantes de GitHub no tocan SQL: quien cambie `vendedores.rs`, `compras.rs`, la 0020 o la 0021 les pone errores a mano.

## Consecuencias

- Comprobado: dos pagos simultáneos de S/ 15.00 contra S/ 20.00: entra uno, el otro se rechaza y quedan S/ 5.00.
- Comprobado: 8 conexiones sobre una sola bodega, unas 440 ventas por segundo; repartidas en 200 bodegas, unas 2 800. Hacen falta menos de 10.
- Sin interbloqueos dentro de una bodega: todas las escrituras piden primero el mismo candado.
- La misma `version` ordena los cambios del catálogo (ADR 0006).
- Regla obligada: ninguna llamada externa dentro de una transacción.
- La opción 2 exige ordenar candados a mano; la 4, programar reintentos. Esta carga no lo justifica.
- En la prueba, dos líneas del mismo producto descuadraron el saldo; la comprobación de saldos lo detectó.
