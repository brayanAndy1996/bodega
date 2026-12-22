-- Cuentas, sesiones y la primera tabla de tienda (spec 002, ADR 0002 y 0008).

-- La prueba vale 15 días completos: termina a las 00:00 de Lima del día 16.
ALTER TABLE bodegas
    ADD COLUMN plan text NOT NULL DEFAULT 'negocio' CHECK (plan IN ('basico', 'negocio')),
    ADD COLUMN prueba_hasta timestamptz NOT NULL
        DEFAULT (((now() AT TIME ZONE 'America/Lima')::date + 16)::timestamp AT TIME ZONE 'America/Lima'),
    ADD COLUMN pago_hasta timestamptz;

CREATE TABLE usuarios (
    bodega_id uuid NOT NULL REFERENCES bodegas ON DELETE CASCADE,
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    celular text NOT NULL CHECK (celular ~ '^9[0-9]{8}$'),
    rol text NOT NULL CHECK (rol IN ('dueno', 'vendedor')),
    pin_hash text NOT NULL,
    activo boolean NOT NULL DEFAULT true,
    creado_en timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (bodega_id, id)
);
-- Un celular pertenece a una sola bodega (RF-002) y queda libre al retirar a la persona (RF-101).
CREATE UNIQUE INDEX usuarios_celular_activo ON usuarios (celular) WHERE activo;

-- Se guarda la huella del token, nunca el token. Un celular que ya entró tiene aquí su fila.
CREATE TABLE sesiones (
    bodega_id uuid NOT NULL,
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    usuario_id uuid NOT NULL,
    dispositivo uuid NOT NULL,
    huella bytea NOT NULL UNIQUE CHECK (octet_length(huella) = 32),
    creada_en timestamptz NOT NULL DEFAULT now(),
    usada_en timestamptz NOT NULL DEFAULT now(),
    cerrada_en timestamptz,
    motivo_cierre text,
    PRIMARY KEY (bodega_id, id),
    FOREIGN KEY (bodega_id, usuario_id) REFERENCES usuarios ON DELETE CASCADE,
    CHECK ((cerrada_en IS NULL) = (motivo_cierre IS NULL))
);
CREATE INDEX sesiones_usuario ON sesiones (bodega_id, usuario_id, dispositivo);

-- El precio va en céntimos: hasta S/ 99 999.99 (RF-095).
CREATE TABLE productos (
    bodega_id uuid NOT NULL REFERENCES bodegas ON DELETE CASCADE,
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    nombre text NOT NULL,
    se_vende_por text NOT NULL CHECK (se_vende_por IN ('unidad', 'kilo')),
    precio bigint NOT NULL CHECK (precio BETWEEN 1 AND 9999999),
    PRIMARY KEY (bodega_id, id)
);

DO $$
DECLARE
    tabla text;
BEGIN
    FOREACH tabla IN ARRAY ARRAY['usuarios', 'sesiones', 'productos'] LOOP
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

CREATE POLICY todas_las_bodegas ON usuarios TO mb_plataforma USING (true) WITH CHECK (true);
CREATE POLICY todas_las_bodegas ON sesiones TO mb_plataforma USING (true) WITH CHECK (true);

-- mb_tienda aún no necesita cuentas ni sesiones; mb_plataforma nunca ve productos.
GRANT SELECT, INSERT ON usuarios TO mb_plataforma;
GRANT SELECT, INSERT, UPDATE (usada_en, cerrada_en, motivo_cierre) ON sesiones TO mb_plataforma;
GRANT SELECT, INSERT ON productos TO mb_tienda;
