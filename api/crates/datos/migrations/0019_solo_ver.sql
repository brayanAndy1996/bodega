-- Desde cuándo una bodega está en «Solo ver», y las ventas hechas estando así (spec 022; RF-005 y RF-087;
-- ADR 0016).

-- La última vez que el administrador movió el plan. En las que ya estaban, cuándo se instaló esto.
ALTER TABLE bodegas ADD COLUMN suscripcion_en timestamptz NOT NULL DEFAULT now();

-- Las 00:00 de Lima que siguen al último día de gracia, o `suscripcion_en` si fue después: al deshacer un
-- pago no se rechaza lo que se vendió con derecho. Los 5 días son `DIAS_DE_GRACIA`, de `dominio`. Se suman
-- en UTC porque la base solo guarda lo que no depende de la zona de nadie; en Lima un día dura siempre 24
-- horas.
ALTER TABLE bodegas ADD COLUMN solo_ver_desde timestamptz NOT NULL GENERATED ALWAYS AS (greatest(
    (greatest(prueba_hasta, pago_hasta) AT TIME ZONE 'UTC' + interval '5 days') AT TIME ZONE 'UTC',
    suscripcion_en)) STORED;

-- La de la 0017, que ahora anota además cuándo se movió. Todo lo que no se repite aquí se pierde. El
-- disparador y quién puede usarla siguen como estaban.
CREATE OR REPLACE FUNCTION mover_suscripcion() RETURNS trigger LANGUAGE plpgsql
    SECURITY DEFINER SET search_path = '' AS $$
BEGIN
    UPDATE public.bodegas SET plan = NEW.plan, pago_hasta = NEW.hasta, suscripcion_en = now()
     WHERE id = NEW.bodega_id
       AND (plan, pago_hasta) IS NOT DISTINCT FROM (NEW.plan_antes, NEW.hasta_antes);
    IF NOT FOUND THEN
        RAISE EXCEPTION 'el pago no parte de cómo está la bodega';
    END IF;
    RETURN NULL;
END
$$;

ALTER TABLE ventas
    DROP CONSTRAINT ventas_marcas_check,
    ADD CONSTRAINT ventas_marcas_check CHECK (
        marcas <@ ARRAY['total_distinto', 'precio_distinto', 'forma_cambiada', 'hora_corregida',
                        'tras_un_cierre', 'llego_tras_contar', 'en_solo_ver']
    );

-- Ningún permiso nuevo: `mb_tienda` ya lee toda la fila de su bodega, y nadie escribe estas dos columnas.
