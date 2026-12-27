-- El mínimo y el vencimiento de cada producto (spec 017, RF-012). Los avisos los calcula el celular.

-- `minimo`: con cuánto avisa, en unidades o gramos según `se_vende_por`; por unidad, el servidor
-- acepta hasta 99 999. `vence`: el último día en que sirve lo que vence primero. Los dos nacen
-- vacíos, y ninguna `version` cambia: el celular ya los trata como vacíos si le faltan.
ALTER TABLE productos
    ADD COLUMN minimo bigint CHECK (minimo BETWEEN 1 AND 9999999),
    ADD COLUMN vence date CHECK (vence BETWEEN '2020-01-01' AND '2099-12-31');

-- La fecha que se escribió al recibir. No mueve nada: dice si un pedido se repite.
ALTER TABLE movimientos_stock
    ADD COLUMN vence date,
    ADD CONSTRAINT movimientos_stock_vence_check CHECK (vence IS NULL OR tipo = 'llegada');

GRANT INSERT (minimo, vence), UPDATE (minimo, vence) ON productos TO mb_tienda;
GRANT INSERT (vence) ON movimientos_stock TO mb_tienda;
