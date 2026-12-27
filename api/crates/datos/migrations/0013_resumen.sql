-- El resumen de hoy, 7 días y el mes (spec 015, RF-043). No guarda totales: se suman al pedirlo.

-- Lo que entró por pagos de fiados, por su hora. Lo fiado ya se cuenta desde su venta.
CREATE INDEX movimientos_cuenta_cobros ON movimientos_cuenta (bodega_id, hora)
    WHERE tipo IN ('pago', 'redondeo');

-- Lo que se anuló en estos días de ventas de antes.
CREATE INDEX anulaciones_en ON anulaciones (bodega_id, en);
