-- Ventas y sus líneas (spec 006, ADR 0005, 0006 y 0007).

-- Una venta que ya ocurrió: solo se agrega. `id` nace en el celular y repetirlo no guarda otra.
-- Anular no la toca: será una fila en otra tabla (spec 009).
CREATE TABLE ventas (
    bodega_id uuid NOT NULL REFERENCES bodegas ON DELETE CASCADE,
    id uuid NOT NULL,
    usuario_id uuid NOT NULL,
    dispositivo uuid NOT NULL,
    medio text NOT NULL CHECK (medio IN ('efectivo', 'yape_plin', 'tarjeta')),
    -- Lo que recalculó el servidor, en céntimos.
    monto_exacto bigint NOT NULL,
    redondeo bigint NOT NULL,
    total bigint NOT NULL CHECK (total BETWEEN 1 AND 99999999),
    -- Lo que dijo el celular, tal como llegó. No decide nada.
    total_declarado bigint NOT NULL,
    -- Con cuánto pagó, solo en efectivo. El vuelto es esto menos el total.
    paga_con bigint CHECK (paga_con BETWEEN 1 AND 99999999),
    -- El reloj del celular al vender y al enviar. De los dos sale `hora`, la que vale.
    hora_celular timestamptz NOT NULL,
    reloj_celular timestamptz NOT NULL,
    recibida_en timestamptz NOT NULL DEFAULT now(),
    hora timestamptz NOT NULL,
    dia date NOT NULL GENERATED ALWAYS AS ((hora AT TIME ZONE 'America/Lima')::date) STORED,
    -- Por qué tiene que mirarla el dueño. Vacío: no hay nada raro.
    marcas text[] NOT NULL CHECK (
        marcas <@ ARRAY['total_distinto', 'precio_distinto', 'forma_cambiada', 'hora_corregida']
    ),
    -- La de la bodega en esa escritura: ordena las ventas como llegaron.
    version bigint NOT NULL,
    PRIMARY KEY (bodega_id, id),
    FOREIGN KEY (bodega_id, usuario_id) REFERENCES usuarios,
    CHECK (total = monto_exacto - redondeo),
    CHECK (redondeo = CASE WHEN medio = 'efectivo' THEN monto_exacto % 10 ELSE 0 END),
    CHECK ((medio = 'efectivo') = (paga_con IS NOT NULL)),
    CHECK (hora <= recibida_en)
);

CREATE TABLE venta_lineas (
    bodega_id uuid NOT NULL REFERENCES bodegas ON DELETE CASCADE,
    venta_id uuid NOT NULL,
    -- Su lugar en la venta, desde 1.
    numero smallint NOT NULL CHECK (numero BETWEEN 1 AND 200),
    producto_id uuid NOT NULL,
    -- El nombre que tenía el producto cuando llegó la venta.
    nombre text NOT NULL,
    modo text NOT NULL CHECK (modo IN ('unidad')),
    cantidad bigint NOT NULL,
    -- El que se cobró, y el del catálogo cuando llegó la venta; vacío si ya se vende de otra forma.
    precio bigint NOT NULL CHECK (precio BETWEEN 1 AND 9999999),
    precio_catalogo bigint,
    importe bigint NOT NULL,
    -- Lo que costó toda la línea; vacío si no se sabía. Nunca sale por una ruta de vender.
    costo bigint CHECK (costo >= 0),
    -- Su fila en el libro; vacío si no movió stock porque el producto ya se vende de otra forma.
    movimiento_id uuid,
    PRIMARY KEY (bodega_id, venta_id, numero),
    UNIQUE (bodega_id, movimiento_id),
    FOREIGN KEY (bodega_id, venta_id) REFERENCES ventas ON DELETE CASCADE,
    FOREIGN KEY (bodega_id, producto_id) REFERENCES productos ON DELETE CASCADE,
    FOREIGN KEY (bodega_id, movimiento_id) REFERENCES movimientos_stock ON DELETE CASCADE,
    CHECK (modo <> 'unidad' OR (cantidad BETWEEN 1 AND 9999 AND importe = cantidad * precio))
);

DO $$
DECLARE
    tabla text;
BEGIN
    FOREACH tabla IN ARRAY ARRAY['ventas', 'venta_lineas'] LOOP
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

-- Sin permiso para cambiar ni borrar. Cuándo llegó lo dice la base.
GRANT SELECT, INSERT (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto, redondeo, total,
                      total_declarado, paga_con, hora_celular, reloj_celular, hora, marcas, version)
    ON ventas TO mb_tienda;
GRANT SELECT, INSERT ON venta_lineas TO mb_tienda;
