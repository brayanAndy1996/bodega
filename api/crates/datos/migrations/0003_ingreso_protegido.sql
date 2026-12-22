-- Intentos con tope, cambio de PIN y registro de acciones (spec 003, ADR 0008).

-- Un celular es «conocido» si trae el token de una sesión de esa cuenta, abierta o cerrada.
-- Al cambiar el PIN, los demás celulares dejan de serlo.
ALTER TABLE sesiones ADD COLUMN conocido boolean NOT NULL DEFAULT true;
GRANT UPDATE (conocido) ON sesiones TO mb_plataforma;
GRANT UPDATE (pin_hash) ON usuarios TO mb_plataforma;

-- `clave` es una huella hecha con la clave del servidor: aquí no hay celulares ni direcciones.
CREATE TABLE intentos_ingreso (
    clave bytea PRIMARY KEY CHECK (octet_length(clave) = 32),
    fallos timestamptz[] NOT NULL,
    bloqueado_hasta timestamptz
);
GRANT SELECT, INSERT, UPDATE ON intentos_ingreso TO mb_plataforma;

-- Quién hizo qué. `antes` y `despues` son números (céntimos, gramos, unidades) y `objeto` es un
-- identificador: no hay dónde escribir un nombre. Una acción nueva no necesita migración.
CREATE TABLE bitacora (
    bodega_id uuid NOT NULL REFERENCES bodegas ON DELETE CASCADE,
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    en timestamptz NOT NULL DEFAULT now(),
    usuario_id uuid NOT NULL,
    dispositivo uuid,
    accion text NOT NULL CHECK (accion ~ '^[a-z_]{3,40}$'),
    objeto uuid,
    antes bigint,
    despues bigint,
    PRIMARY KEY (bodega_id, id),
    FOREIGN KEY (bodega_id, usuario_id) REFERENCES usuarios
);
ALTER TABLE bitacora ENABLE ROW LEVEL SECURITY;
ALTER TABLE bitacora FORCE ROW LEVEL SECURITY;
CREATE POLICY bodega_fijada ON bitacora TO mb_tienda
    USING (bodega_id = nullif(current_setting('app.bodega_id', true), '')::uuid)
    WITH CHECK (bodega_id = nullif(current_setting('app.bodega_id', true), '')::uuid);
CREATE POLICY solo_agrega ON bitacora FOR INSERT TO mb_plataforma WITH CHECK (true);
-- Sin permiso para cambiar ni borrar. La hora la pone la base: tampoco se puede escribir.
GRANT SELECT, INSERT (bodega_id, usuario_id, dispositivo, accion, objeto, antes, despues)
    ON bitacora TO mb_tienda;
GRANT INSERT (bodega_id, usuario_id, dispositivo, accion, objeto, antes, despues)
    ON bitacora TO mb_plataforma;

-- Tampoco la edita el dueño de las tablas. Solo se borra lo de más de 2 años (RNF-11), o todo
-- junto con su bodega.
CREATE FUNCTION bitacora_intacta() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        IF OLD.en < now() - interval '2 years'
            OR NOT EXISTS (SELECT FROM public.bodegas WHERE id = OLD.bodega_id) THEN
            RETURN OLD;
        END IF;
    END IF;
    RAISE EXCEPTION 'la bitácora no se cambia ni se borra';
END
$$;
CREATE TRIGGER bitacora_intacta BEFORE UPDATE OR DELETE ON bitacora
    FOR EACH ROW EXECUTE FUNCTION bitacora_intacta();
CREATE TRIGGER bitacora_no_se_vacia BEFORE TRUNCATE ON bitacora
    FOR EACH STATEMENT EXECUTE FUNCTION bitacora_intacta();
