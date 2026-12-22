-- Roles en ejecución y tabla de bodegas (ADR 0002).

-- Los roles son de todo el servidor, no de una base: se crean solo si faltan.
-- Las pruebas migran varias bases a la vez y dos pueden intentarlo juntas.
DO $$
DECLARE
    rol text;
BEGIN
    FOREACH rol IN ARRAY ARRAY['mb_tienda', 'mb_plataforma'] LOOP
        IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = rol) THEN
            BEGIN
                EXECUTE format('CREATE ROLE %I LOGIN NOSUPERUSER NOBYPASSRLS', rol);
            EXCEPTION
                WHEN duplicate_object OR unique_violation THEN NULL;
            END;
        END IF;
    END LOOP;
END
$$;

CREATE TABLE bodegas (
    id uuid PRIMARY KEY,
    nombre text NOT NULL,
    version bigint NOT NULL DEFAULT 0,
    creada_en timestamptz NOT NULL DEFAULT now()
);

ALTER TABLE bodegas ENABLE ROW LEVEL SECURITY;
ALTER TABLE bodegas FORCE ROW LEVEL SECURITY;

-- Sin bodega fijada la variable está vacía, no nula: de ahí el nullif.
CREATE POLICY bodega_fijada ON bodegas TO mb_tienda
    USING (id = nullif(current_setting('app.bodega_id', true), '')::uuid)
    WITH CHECK (id = nullif(current_setting('app.bodega_id', true), '')::uuid);

CREATE POLICY todas_las_bodegas ON bodegas TO mb_plataforma
    USING (true)
    WITH CHECK (true);

GRANT USAGE ON SCHEMA public TO mb_tienda, mb_plataforma;
GRANT SELECT, UPDATE (version) ON bodegas TO mb_tienda;
GRANT SELECT, INSERT ON bodegas TO mb_plataforma;
