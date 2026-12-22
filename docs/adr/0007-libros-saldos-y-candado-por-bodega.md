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
- Toda transacción de escritura empieza subiendo `bodegas.version`. Eso bloquea la fila de la bodega: sus escrituras ocurren de una en una. Lo hace el envoltorio, no cada desarrollador.
- Las lecturas no esperan. Cada una ve una foto fija de la base de principio a fin y no puede escribir (spec 005).
- Tras cada prueba de integración se comprueba que cada saldo es la suma de su libro.

## Consecuencias

- Comprobado: dos pagos simultáneos de S/ 15.00 contra S/ 20.00: entra uno, el otro se rechaza y quedan S/ 5.00.
- Comprobado: 8 conexiones sobre una sola bodega, unas 440 ventas por segundo; repartidas en 200 bodegas, unas 2 800. Hacen falta menos de 10.
- Sin interbloqueos dentro de una bodega: todas las escrituras piden primero el mismo candado.
- La misma `version` ordena los cambios del catálogo (ADR 0006).
- Regla obligada: ninguna llamada externa dentro de una transacción.
- La opción 2 exige ordenar candados a mano; la 4, programar reintentos. Esta carga no lo justifica.
- En la prueba, dos líneas del mismo producto descuadraron el saldo; la comprobación de saldos lo detectó.
