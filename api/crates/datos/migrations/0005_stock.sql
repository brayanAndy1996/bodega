-- Stock, costo y compras (spec 005, ADR 0002, 0005 y 0007).

-- Unidades o gramos, según `se_vende_por`. Puede ser negativo: falta registrar mercadería.
-- `contado` dice si alguien ya dijo cuánto hay: un 0 sin contar no es «Agotado».
-- Nadie los escribe: los mueve el libro de abajo.
ALTER TABLE productos
    ADD COLUMN stock bigint NOT NULL DEFAULT 0,
    ADD COLUMN contado boolean NOT NULL DEFAULT false;

-- Hasta aquí el permiso de agregar era sobre la tabla entera, y ahora incluiría esas dos.
REVOKE INSERT ON productos FROM mb_tienda;
GRANT INSERT (bodega_id, id, codigo, nombre, se_vende_por, precio, version)
    ON productos TO mb_tienda;

-- El libro: solo se agrega. `id` nace en el celular en una llegada o una corrección, y repetirlo
-- no mueve nada. El conteo con el que se crea un producto lleva el `id` del producto.
CREATE TABLE movimientos_stock (
    -- La referencia directa hace que, al borrar la bodega, esto se vaya antes que las personas.
    bodega_id uuid NOT NULL REFERENCES bodegas ON DELETE CASCADE,
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    producto_id uuid NOT NULL,
    tipo text NOT NULL CHECK (tipo IN ('llegada', 'correccion', 'venta', 'anulacion')),
    -- Por qué se corrigió.
    motivo text CHECK (motivo ~ '^[a-z_]{3,40}$'),
    -- En qué se cuenta `cambio`: gramos si es por kilo.
    por_kilo boolean NOT NULL,
    cambio bigint NOT NULL,
    -- La de la bodega en esa escritura: ordena los movimientos.
    version bigint NOT NULL,
    usuario_id uuid NOT NULL,
    en timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (bodega_id, id),
    FOREIGN KEY (bodega_id, producto_id) REFERENCES productos ON DELETE CASCADE,
    FOREIGN KEY (bodega_id, usuario_id) REFERENCES usuarios,
    CHECK ((tipo = 'correccion') = (motivo IS NOT NULL))
);
CREATE INDEX movimientos_stock_producto ON movimientos_stock (bodega_id, producto_id, version);

-- Lo pagado y lo que llegó, sin dividir: así no se pierde ningún céntimo. Solo se agrega; vale la
-- fila de mayor `version` que se cuente como hoy se vende el producto. Solo la leen las rutas
-- `/v1/dueno/`.
CREATE TABLE costos (
    bodega_id uuid NOT NULL REFERENCES bodegas ON DELETE CASCADE,
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    producto_id uuid NOT NULL,
    pagado bigint NOT NULL CHECK (pagado BETWEEN 1 AND 9999999),
    cantidad bigint NOT NULL CHECK (cantidad BETWEEN 1 AND 999999),
    por_kilo boolean NOT NULL,
    version bigint NOT NULL,
    usuario_id uuid NOT NULL,
    en timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (bodega_id, id),
    FOREIGN KEY (bodega_id, producto_id) REFERENCES productos ON DELETE CASCADE,
    FOREIGN KEY (bodega_id, usuario_id) REFERENCES usuarios
);
CREATE INDEX costos_producto ON costos (bodega_id, producto_id, version);

-- Lo que solo el dueño sabe de una llegada. Si la anota un vendedor, no hay fila (S8).
CREATE TABLE compras (
    bodega_id uuid NOT NULL,
    -- El movimiento de la llegada.
    id uuid NOT NULL,
    proveedor text,
    pagado bigint CHECK (pagado BETWEEN 1 AND 9999999),
    PRIMARY KEY (bodega_id, id),
    FOREIGN KEY (bodega_id, id) REFERENCES movimientos_stock ON DELETE CASCADE
);

DO $$
DECLARE
    tabla text;
BEGIN
    FOREACH tabla IN ARRAY ARRAY['movimientos_stock', 'costos', 'compras'] LOOP
        EXECUTE format('ALTER TABLE %I ENABLE ROW LEVEL SECURITY', tabla);
        EXECUTE format('ALTER TABLE %I FORCE ROW LEVEL SECURITY', tabla);
        EXECUTE format(
            $p$CREATE POLICY bodega_fijada ON %I TO mb_tienda
                USING (bodega_id = nullif(current_setting('app.bodega_id', true), '')::uuid)
                WITH CHECK (bodega_id = nullif(current_setting('app.bodega_id', true), '')::uuid)$p$,
            tabla);
    END LOOP;
END
$$;

-- Sin permiso para cambiar ni borrar. La hora la pone la base.
GRANT SELECT, INSERT (bodega_id, id, producto_id, tipo, motivo, por_kilo, cambio, version, usuario_id)
    ON movimientos_stock TO mb_tienda;
GRANT SELECT, INSERT (bodega_id, producto_id, pagado, cantidad, por_kilo, version, usuario_id)
    ON costos TO mb_tienda;
GRANT SELECT, INSERT ON compras TO mb_tienda;

-- `productos.stock` es la suma de su libro porque solo se mueve aquí: `mb_tienda` no tiene permiso
-- para escribirlo, ni `contado`. Una llegada o una corrección lo cuentan; pasar de unidad a kilo lo
-- deja sin contar; vender y anular no dicen nada de eso. Después de agregar la fila y no antes: así
-- una fila repetida no lo mueve, y dos del mismo producto en una orden suman bien. La versión sube
-- para que el cambio llegue a los celulares.
CREATE FUNCTION mover_stock() RETURNS trigger LANGUAGE plpgsql
    SECURITY DEFINER SET search_path = '' AS $$
BEGIN
    UPDATE public.productos
       SET stock = stock + NEW.cambio, version = NEW.version,
           contado = CASE WHEN NEW.tipo IN ('llegada', 'correccion')
                          THEN NEW.motivo IS DISTINCT FROM 'cambio_de_forma'
                          ELSE contado END
     WHERE bodega_id = NEW.bodega_id AND id = NEW.producto_id
       AND (se_vende_por = 'kilo') = NEW.por_kilo;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'el movimiento no se cuenta como se vende el producto';
    END IF;
    RETURN NULL;
END
$$;
CREATE TRIGGER mover_stock AFTER INSERT ON movimientos_stock
    FOR EACH ROW EXECUTE FUNCTION mover_stock();

-- Nadie más la usa. Sin esto, quien lograra escribir SQL la pondría en una tabla temporal suya y
-- movería el stock sin dejar fila en el libro. El disparador no necesita este permiso.
REVOKE EXECUTE ON FUNCTION mover_stock() FROM PUBLIC;
DO $$
BEGIN
    EXECUTE format('REVOKE TEMPORARY ON DATABASE %I FROM PUBLIC', current_database());
END
$$;

-- La función corre como el dueño de las tablas, que tampoco se salta la seguridad por fila si no
-- es superusuario: ve solo la bodega fijada.
CREATE POLICY libro_de_stock ON productos TO CURRENT_USER
    USING (bodega_id = nullif(current_setting('app.bodega_id', true), '')::uuid);
