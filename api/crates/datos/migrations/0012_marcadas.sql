-- Ventas hechas tras un cierre, y las que el dueño tiene que mirar (spec 014, RF-087, RF-088 y
-- RF-091, ADR 0006).

ALTER TABLE ventas
    -- Cuándo se cerró la sesión por la que va marcada `tras_un_cierre`.
    ADD COLUMN cierre timestamptz,
    DROP CONSTRAINT ventas_marcas_check,
    ADD CONSTRAINT ventas_marcas_check CHECK (
        marcas <@ ARRAY['total_distinto', 'precio_distinto', 'forma_cambiada', 'hora_corregida',
                        'tras_un_cierre', 'llego_tras_contar']
    ),
    ADD CONSTRAINT ventas_cierre_check
        CHECK ((cierre IS NOT NULL) = ('tras_un_cierre' = ANY (marcas)));
GRANT INSERT (cierre) ON ventas TO mb_tienda;

-- Las marcadas son pocas: se listan y se cuentan sin recorrer las demás.
CREATE INDEX ventas_marcadas ON ventas (bodega_id, version) WHERE marcas <> '{}';

-- Hasta qué `version` miró el dueño sus ventas marcadas. Lo que llega después es nuevo.
ALTER TABLE bodegas ADD COLUMN revisadas_hasta bigint NOT NULL DEFAULT 0;
GRANT UPDATE (revisadas_hasta) ON bodegas TO mb_tienda;

-- Con qué sesión de ese celular se hizo una venta que llega con otra.
CREATE INDEX sesiones_dispositivo ON sesiones (bodega_id, dispositivo, creada_en);

-- Cuándo el dueño le quitó el acceso al celular de esa sesión. También en las que ya estaban cerradas:
-- si no, con el token de una salida anterior se entregaría sin marca.
ALTER TABLE sesiones ADD COLUMN apartada_en timestamptz;
GRANT UPDATE (apartada_en) ON sesiones TO mb_plataforma;
