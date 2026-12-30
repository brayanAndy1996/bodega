-- Completar lo pagado de una llegada y anular una compra (spec 023; RF-016 y RF-044; ADR 0007).

-- Una compra anulada tiene una fila aquí; ni la llegada ni su costo se tocan. La clave impide anularla dos
-- veces.
CREATE TABLE compras_anuladas (
    bodega_id uuid NOT NULL REFERENCES bodegas ON DELETE CASCADE,
    -- El movimiento de la llegada.
    id uuid NOT NULL,
    usuario_id uuid NOT NULL,
    en timestamptz NOT NULL DEFAULT now(),
    -- La de la bodega en esa escritura, igual que la de su fila en el libro.
    version bigint NOT NULL,
    PRIMARY KEY (bodega_id, id),
    FOREIGN KEY (bodega_id, id) REFERENCES movimientos_stock ON DELETE CASCADE,
    FOREIGN KEY (bodega_id, usuario_id) REFERENCES usuarios
);
ALTER TABLE compras_anuladas ENABLE ROW LEVEL SECURITY;
ALTER TABLE compras_anuladas FORCE ROW LEVEL SECURITY;
CREATE POLICY bodega_fijada ON compras_anuladas TO mb_tienda
    USING (bodega_id = nullif(current_setting('app.bodega_id', true), '')::uuid)
    WITH CHECK (bodega_id = nullif(current_setting('app.bodega_id', true), '')::uuid);
-- Sin permiso para cambiar ni borrar: una anulación no se deshace. La hora la pone la base.
GRANT SELECT, INSERT (bodega_id, id, usuario_id, version) ON compras_anuladas TO mb_tienda;

-- De qué llegada es un costo. Vacío: el dueño lo escribió en el producto.
ALTER TABLE costos
    ADD COLUMN llegada_id uuid,
    ADD CONSTRAINT costos_llegada_fkey
        FOREIGN KEY (bodega_id, llegada_id) REFERENCES movimientos_stock ON DELETE CASCADE;
GRANT INSERT (llegada_id) ON costos TO mb_tienda;

-- Los de antes: una llegada y su costo llevan la misma `version`, y ninguna otra cosa del producto. Quien
-- migra puede no ser superusuario: con la seguridad forzada no vería ninguna fila, y sin avisar.
ALTER TABLE costos NO FORCE ROW LEVEL SECURITY;
ALTER TABLE movimientos_stock NO FORCE ROW LEVEL SECURITY;
UPDATE costos k SET llegada_id = m.id
  FROM movimientos_stock m
 WHERE m.bodega_id = k.bodega_id AND m.producto_id = k.producto_id AND m.version = k.version
   AND m.tipo = 'llegada';
ALTER TABLE costos FORCE ROW LEVEL SECURITY;
ALTER TABLE movimientos_stock FORCE ROW LEVEL SECURITY;

-- El costo de una compra anulada no existe para nadie que consulte: ni hoy ni en una consulta futura.
CREATE POLICY valen ON costos AS RESTRICTIVE FOR SELECT TO mb_tienda
    USING (llegada_id IS NULL
           OR NOT EXISTS (SELECT FROM compras_anuladas a
                           WHERE a.bodega_id = costos.bodega_id AND a.id = costos.llegada_id));

-- Lo pagado se escribe una sola vez, donde estaba vacío. El proveedor, solo junto con lo pagado.
CREATE POLICY se_completa ON compras AS RESTRICTIVE FOR UPDATE TO mb_tienda
    USING (pagado IS NULL) WITH CHECK (pagado IS NOT NULL);
GRANT UPDATE (pagado, proveedor) ON compras TO mb_tienda;
