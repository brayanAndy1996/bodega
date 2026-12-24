-- Pagos de lo fiado, y anular un pago o una venta fiada (spec 011, RF-026, RF-032, RF-093, RF-096 y
-- RF-097, ADR 0007).

-- Todo sigue en el mismo libro, que solo se agrega: `deuda` es la suma de sus `cambio`. Lo que se
-- anula no se toca: una fila `anulacion` lo devuelve entero.
ALTER TABLE movimientos_cuenta
    -- Con qué pagó.
    ADD COLUMN medio text CHECK (medio IN ('efectivo', 'yape_plin', 'tarjeta')),
    -- El pago al que se le perdonaron estos céntimos.
    ADD COLUMN de_pago uuid,
    -- El fiado, el pago o el redondeo que devuelve esta fila. Lleva la `hora` de lo que devuelve;
    -- cuándo se anuló lo dice `en`.
    ADD COLUMN anula uuid,
    -- Desde qué celular: lo lee el dueño (spec 024). El de un fiado está en su venta.
    ADD COLUMN dispositivo uuid,
    DROP CONSTRAINT movimientos_cuenta_tipo_check,
    ADD CONSTRAINT movimientos_cuenta_tipo_check
        CHECK (tipo IN ('fiado', 'pago', 'redondeo', 'anulacion')),
    ADD CONSTRAINT movimientos_cuenta_de_pago_fkey
        FOREIGN KEY (bodega_id, de_pago) REFERENCES movimientos_cuenta ON DELETE CASCADE,
    ADD CONSTRAINT movimientos_cuenta_anula_fkey
        FOREIGN KEY (bodega_id, anula) REFERENCES movimientos_cuenta ON DELETE CASCADE,
    ADD CONSTRAINT movimientos_cuenta_con_medio_check
        CHECK ((tipo = 'pago') = (medio IS NOT NULL)),
    ADD CONSTRAINT movimientos_cuenta_de_pago_check
        CHECK ((tipo = 'redondeo') = (de_pago IS NOT NULL)),
    ADD CONSTRAINT movimientos_cuenta_anula_check CHECK ((tipo = 'anulacion') = (anula IS NOT NULL)),
    ADD CONSTRAINT movimientos_cuenta_dispositivo_check
        CHECK ((tipo = 'fiado') = (dispositivo IS NULL)),
    -- En efectivo no hay monedas de menos de 10 céntimos.
    ADD CONSTRAINT movimientos_cuenta_pago_check
        CHECK (tipo <> 'pago' OR (cambio <= -1 AND (medio <> 'efectivo' OR cambio % 10 = 0))),
    ADD CONSTRAINT movimientos_cuenta_redondeo_check
        CHECK (tipo <> 'redondeo' OR cambio BETWEEN -9 AND -1);
-- Un pago tiene un redondeo como máximo, y nada se devuelve dos veces.
CREATE UNIQUE INDEX movimientos_cuenta_de_pago ON movimientos_cuenta (bodega_id, de_pago)
    WHERE de_pago IS NOT NULL;
CREATE UNIQUE INDEX movimientos_cuenta_anula ON movimientos_cuenta (bodega_id, anula)
    WHERE anula IS NOT NULL;

-- El identificador de un pago nace en el celular: repetir el pedido no anota otro.
GRANT INSERT (id, medio, de_pago, anula, dispositivo) ON movimientos_cuenta TO mb_tienda;

-- Lo de la 010, y además lo que un pago y una anulación no pueden hacer, entren por donde entren.
-- Reemplazarla conserva su permiso retirado.
CREATE OR REPLACE FUNCTION mover_deuda() RETURNS trigger LANGUAGE plpgsql
    SECURITY DEFINER SET search_path = '' AS $$
DECLARE
    queda bigint;
BEGIN
    UPDATE public.clientes
       SET deuda = deuda + NEW.cambio, version = NEW.version,
           ultima_vez = greatest(ultima_vez, NEW.hora)
     WHERE bodega_id = NEW.bodega_id AND id = NEW.cliente_id
    RETURNING deuda INTO queda;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'el movimiento no es de un cliente de la bodega';
    END IF;
    IF NEW.tipo = 'pago' AND queda < 0 THEN
        RAISE EXCEPTION 'el pago es mayor que la deuda';
    END IF;
    IF NEW.tipo = 'redondeo' AND (queda <> 0 OR NOT EXISTS (
        SELECT FROM public.movimientos_cuenta
         WHERE bodega_id = NEW.bodega_id AND id = NEW.de_pago AND cliente_id = NEW.cliente_id
           AND medio = 'efectivo' AND version = NEW.version)) THEN
        RAISE EXCEPTION 'solo se redondea el pago en efectivo que deja la cuenta en cero';
    END IF;
    IF NEW.tipo = 'anulacion' AND NOT EXISTS (
        SELECT FROM public.movimientos_cuenta
         WHERE bodega_id = NEW.bodega_id AND id = NEW.anula AND cliente_id = NEW.cliente_id
           AND tipo <> 'anulacion' AND cambio = -NEW.cambio) THEN
        RAISE EXCEPTION 'una anulación devuelve entero un movimiento de ese cliente';
    END IF;
    RETURN NULL;
END
$$;

-- La función ve el libro de la bodega fijada, igual que ya ve sus clientes.
CREATE POLICY libro_de_cuenta ON movimientos_cuenta FOR SELECT TO CURRENT_USER
    USING (bodega_id = nullif(current_setting('app.bodega_id', true), '')::uuid);
