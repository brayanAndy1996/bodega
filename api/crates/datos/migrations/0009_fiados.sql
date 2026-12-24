-- Clientes y lo que se les fía (spec 010, RF-023, RF-030 y RF-031, ADR 0002 y 0007).

-- El nombre y el celular son datos personales: no van a registros, errores ni direcciones.
CREATE TABLE clientes (
    bodega_id uuid NOT NULL REFERENCES bodegas ON DELETE CASCADE,
    -- Nace en el celular: repetir el pedido no crea otro.
    id uuid NOT NULL,
    nombre text NOT NULL,
    celular text CHECK (celular ~ '^9[0-9]{8}$'),
    -- En céntimos. Bajo cero será saldo a favor (spec 011). Nadie escribe estas dos: las mueve el
    -- libro de abajo.
    deuda bigint NOT NULL DEFAULT 0,
    ultima_vez timestamptz,
    -- La de la bodega en la escritura que tocó la fila por última vez: ordena lo que baja el celular.
    version bigint NOT NULL,
    -- Cuenta las veces que alguien guardó sus datos. Fiarle no la sube.
    edicion integer NOT NULL DEFAULT 1,
    PRIMARY KEY (bodega_id, id)
);
CREATE INDEX clientes_version ON clientes (bodega_id, version);

-- Fiar es un medio más, con su cliente. No se redondea: esa regla ya valía solo para el efectivo.
ALTER TABLE ventas
    ADD COLUMN cliente_id uuid,
    DROP CONSTRAINT ventas_medio_check,
    ADD CONSTRAINT ventas_medio_check
        CHECK (medio IN ('efectivo', 'yape_plin', 'tarjeta', 'fiado')),
    ADD CONSTRAINT ventas_cliente_fkey FOREIGN KEY (bodega_id, cliente_id) REFERENCES clientes,
    ADD CONSTRAINT ventas_cliente_check CHECK ((medio = 'fiado') = (cliente_id IS NOT NULL));
GRANT INSERT (cliente_id) ON ventas TO mb_tienda;
-- Solo lo fiado. Sin él, borrar una bodega mira todas sus ventas por cada cliente.
CREATE INDEX ventas_cliente ON ventas (bodega_id, cliente_id) WHERE cliente_id IS NOT NULL;

-- El libro de la cuenta: solo se agrega. Su suma es la `deuda`.
CREATE TABLE movimientos_cuenta (
    bodega_id uuid NOT NULL REFERENCES bodegas ON DELETE CASCADE,
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    cliente_id uuid NOT NULL,
    -- Por ahora, solo lo fiado. Los pagos y las anulaciones son de la spec 011.
    tipo text NOT NULL CHECK (tipo IN ('fiado')),
    -- La venta que se fió. Ninguna se anota dos veces.
    venta_id uuid,
    -- En céntimos: lo que sube la deuda.
    cambio bigint NOT NULL,
    -- La que vale, igual a la de su venta: ordena la cuenta como la ve la persona.
    hora timestamptz NOT NULL,
    -- La de la bodega en esa escritura: ordena los movimientos como llegaron.
    version bigint NOT NULL,
    usuario_id uuid NOT NULL,
    en timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (bodega_id, id),
    UNIQUE (bodega_id, venta_id),
    FOREIGN KEY (bodega_id, cliente_id) REFERENCES clientes,
    FOREIGN KEY (bodega_id, venta_id) REFERENCES ventas,
    FOREIGN KEY (bodega_id, usuario_id) REFERENCES usuarios,
    CHECK ((tipo = 'fiado') = (venta_id IS NOT NULL)),
    CHECK (tipo <> 'fiado' OR cambio >= 1)
);
CREATE INDEX movimientos_cuenta_cliente ON movimientos_cuenta (bodega_id, cliente_id, hora, id);

DO $$
DECLARE
    tabla text;
BEGIN
    FOREACH tabla IN ARRAY ARRAY['clientes', 'movimientos_cuenta'] LOOP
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

-- Un cliente no se borra, y `deuda` y `ultima_vez` no se escriben a mano. El libro no se cambia ni
-- se borra, y cuándo se anotó lo dice la base. `mb_plataforma` no lee ninguna de las dos.
GRANT SELECT, INSERT (bodega_id, id, nombre, celular, version),
      UPDATE (nombre, celular, version, edicion)
    ON clientes TO mb_tienda;
GRANT SELECT, INSERT (bodega_id, cliente_id, tipo, venta_id, cambio, hora, version, usuario_id)
    ON movimientos_cuenta TO mb_tienda;

-- Igual que `mover_stock` (spec 005): después de agregar la fila y con los permisos del dueño de las
-- tablas. La versión sube para que la deuda nueva llegue a los celulares.
CREATE FUNCTION mover_deuda() RETURNS trigger LANGUAGE plpgsql
    SECURITY DEFINER SET search_path = '' AS $$
BEGIN
    UPDATE public.clientes
       SET deuda = deuda + NEW.cambio, version = NEW.version,
           ultima_vez = greatest(ultima_vez, NEW.hora)
     WHERE bodega_id = NEW.bodega_id AND id = NEW.cliente_id;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'el movimiento no es de un cliente de la bodega';
    END IF;
    RETURN NULL;
END
$$;
CREATE TRIGGER mover_deuda AFTER INSERT ON movimientos_cuenta
    FOR EACH ROW EXECUTE FUNCTION mover_deuda();

-- Nadie más la usa: con SQL inyectado movería una deuda sin dejar fila en el libro.
REVOKE EXECUTE ON FUNCTION mover_deuda() FROM PUBLIC;

-- El dueño de las tablas tampoco se salta la seguridad por fila: ve solo la bodega fijada.
CREATE POLICY libro_de_cuenta ON clientes TO CURRENT_USER
    USING (bodega_id = nullif(current_setting('app.bodega_id', true), '')::uuid);
