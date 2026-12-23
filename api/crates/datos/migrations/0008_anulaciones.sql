-- Anular una venta (spec 009, RF-026 y RF-027, ADR 0007).

-- Una venta anulada tiene una fila aquí; la venta no se toca. La clave impide anularla dos veces.
CREATE TABLE anulaciones (
    bodega_id uuid NOT NULL REFERENCES bodegas ON DELETE CASCADE,
    venta_id uuid NOT NULL,
    -- Quién y desde qué celular: lo lee el dueño (spec 024). La ruta de todos no lo dice.
    usuario_id uuid NOT NULL,
    dispositivo uuid NOT NULL,
    -- Lo que marcaba el celular al tocar «Sí, anular». No decide nada.
    hora_celular timestamptz NOT NULL,
    -- La que vale. Anular necesita internet: es el mismo momento.
    en timestamptz NOT NULL DEFAULT now(),
    -- La de la bodega en esa escritura, igual que la de sus filas en el libro.
    version bigint NOT NULL,
    PRIMARY KEY (bodega_id, venta_id),
    FOREIGN KEY (bodega_id, venta_id) REFERENCES ventas ON DELETE CASCADE,
    FOREIGN KEY (bodega_id, usuario_id) REFERENCES usuarios
);

ALTER TABLE anulaciones ENABLE ROW LEVEL SECURITY;
ALTER TABLE anulaciones FORCE ROW LEVEL SECURITY;
CREATE POLICY bodega_fijada ON anulaciones TO mb_tienda
    USING (bodega_id = nullif(current_setting('app.bodega_id', true), '')::uuid)
    WITH CHECK (bodega_id = nullif(current_setting('app.bodega_id', true), '')::uuid);

-- Sin permiso para cambiar ni borrar. Cuándo se anuló lo dice la base.
GRANT SELECT, INSERT (bodega_id, venta_id, usuario_id, dispositivo, hora_celular, version)
    ON anulaciones TO mb_tienda;

-- El movimiento `venta` que devuelve esta fila del libro. Cada uno se devuelve una sola vez.
ALTER TABLE movimientos_stock
    ADD COLUMN anula uuid,
    ADD CONSTRAINT movimientos_stock_anula_fkey
        FOREIGN KEY (bodega_id, anula) REFERENCES movimientos_stock ON DELETE CASCADE,
    ADD CONSTRAINT movimientos_stock_anula_check CHECK ((tipo = 'anulacion') = (anula IS NOT NULL));
CREATE UNIQUE INDEX movimientos_stock_anula ON movimientos_stock (bodega_id, anula)
    WHERE anula IS NOT NULL;
GRANT INSERT (anula) ON movimientos_stock TO mb_tienda;

-- La lista de un día, de la más nueva a la más antigua, y el día con ventas de antes o de después.
CREATE INDEX ventas_dia ON ventas (bodega_id, dia, hora, id);

-- Saber si alguien contó un producto después de una venta sin recorrer todo lo que se movió desde
-- entonces. Vender no lo toca. La condición es la misma que la de la consulta.
CREATE INDEX movimientos_stock_conteos ON movimientos_stock (bodega_id, producto_id, version)
    WHERE motivo NOT IN ('al_recibir', 'cambio_de_forma');
