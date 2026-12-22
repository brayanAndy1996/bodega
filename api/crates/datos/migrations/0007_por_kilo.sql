-- Vender por kilo, por monto y «Otro monto» (spec 008, reglas 2 y 3, RF-021, 022, 094 y 095).

-- Cómo se guarda cada línea:
--   unidad  `cantidad` en unidades;  importe = cantidad × precio
--   peso    `cantidad` en gramos;    importe = gramos × precio del kilo ÷ 1000
--   monto   `importe` es lo que pidió el cliente y `cantidad`, los gramos que le tocan
--   otro    solo `importe`: sin producto, no mueve stock ni tiene costo
-- `forma_cambiada` vale en los dos sentidos: lo pesado de algo que ya va por unidad, y al revés.
ALTER TABLE venta_lineas
    ALTER COLUMN producto_id DROP NOT NULL,
    ALTER COLUMN cantidad DROP NOT NULL,
    ALTER COLUMN precio DROP NOT NULL,
    DROP CONSTRAINT venta_lineas_modo_check,
    DROP CONSTRAINT venta_lineas_check,
    ADD CONSTRAINT venta_lineas_modo_check CHECK (modo IN ('unidad', 'peso', 'monto', 'otro')),
    ADD CONSTRAINT venta_lineas_importe_check CHECK (importe >= 1),
    -- Una regla con un vacío no da falso y dejaría pasar la fila: los vacíos se cuentan aparte.
    ADD CONSTRAINT venta_lineas_producto_check CHECK (
        CASE modo WHEN 'otro'
             THEN num_nonnulls(producto_id, cantidad, precio, precio_catalogo, costo,
                               movimiento_id) = 0
             ELSE num_nulls(producto_id, cantidad, precio) = 0 END),
    -- Se redondea al entero más cercano y la mitad sube; a un monto le toca 1 gramo o más.
    ADD CONSTRAINT venta_lineas_cuenta_check CHECK (
        CASE modo
            WHEN 'unidad' THEN cantidad BETWEEN 1 AND 9999 AND importe = cantidad * precio
            WHEN 'peso' THEN cantidad BETWEEN 1 AND 999999
                             AND importe = (cantidad * precio + 500) / 1000
            WHEN 'monto' THEN cantidad BETWEEN 1 AND 999999 AND importe <= 9999999
                              AND cantidad = greatest(1, (importe * 2000 + precio)
                                                         / nullif(2 * precio, 0))
            ELSE importe <= 9999999
        END);
