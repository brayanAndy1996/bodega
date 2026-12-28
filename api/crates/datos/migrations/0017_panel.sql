-- El panel del administrador: quién entra, qué hizo, y el libro que mueve el plan de una bodega
-- (spec 020; RF-071, RF-104 y RF-105; ADR 0014).

-- Las crea y las renueva solo `mb_migra`, con una orden en el servidor. `sal` da la clave de los
-- códigos junto con la clave del servidor, que no está aquí. `ultimo_paso`: el del último código
-- usado; solo entra uno mayor.
CREATE TABLE administradores (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    usuario text NOT NULL UNIQUE CHECK (usuario ~ '^[a-z0-9]{3,20}$'),
    clave_hash text NOT NULL,
    sal bytea NOT NULL CHECK (octet_length(sal) = 16),
    ultimo_paso bigint NOT NULL,
    creado_en timestamptz NOT NULL DEFAULT now()
);

-- Aparte de `sesiones`: el token de una bodega nunca sirve en el panel, ni al revés.
CREATE TABLE sesiones_admin (
    huella bytea PRIMARY KEY CHECK (octet_length(huella) = 32),
    administrador_id uuid NOT NULL REFERENCES administradores,
    creada_en timestamptz NOT NULL DEFAULT now(),
    usada_en timestamptz NOT NULL DEFAULT now(),
    cerrada_en timestamptz
);
CREATE INDEX sesiones_admin_de ON sesiones_admin (administrador_id, creada_en);

-- Quién hizo qué desde el panel. Como en `bitacora`, no hay dónde escribir un nombre. `bodega_id` no
-- es una referencia: lo hecho queda aunque la bodega se borre.
CREATE TABLE bitacora_admin (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    en timestamptz NOT NULL DEFAULT now(),
    administrador_id uuid NOT NULL REFERENCES administradores,
    accion text NOT NULL CHECK (accion ~ '^[a-z_]{3,40}$'),
    bodega_id uuid,
    objeto uuid,
    antes bigint,
    despues bigint
);

-- Tampoco la edita el dueño de las tablas. Solo se borra lo de más de 2 años (RNF-11).
CREATE FUNCTION bitacora_admin_intacta() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        IF OLD.en < now() - interval '2 years' THEN
            RETURN OLD;
        END IF;
    END IF;
    RAISE EXCEPTION 'la bitácora no se cambia ni se borra';
END
$$;
CREATE TRIGGER bitacora_admin_intacta BEFORE UPDATE OR DELETE ON bitacora_admin
    FOR EACH ROW EXECUTE FUNCTION bitacora_admin_intacta();
CREATE TRIGGER bitacora_admin_no_se_vacia BEFORE TRUNCATE ON bitacora_admin
    FOR EACH STATEMENT EXECUTE FUNCTION bitacora_admin_intacta();

-- El libro de la suscripción. Una fila activa, con sus meses y su monto en céntimos, o deshace otra.
-- `plan` y `hasta` dicen cómo queda la bodega; los de `antes` los pone el disparador.
CREATE TABLE pagos_suscripcion (
    bodega_id uuid NOT NULL REFERENCES bodegas ON DELETE CASCADE,
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    -- Cuál es la última: dos filas pueden tener la misma hora.
    numero bigint GENERATED ALWAYS AS IDENTITY,
    administrador_id uuid NOT NULL REFERENCES administradores,
    en timestamptz NOT NULL DEFAULT now(),
    deshace uuid,
    meses smallint CHECK (meses BETWEEN 1 AND 12),
    monto bigint CHECK (monto BETWEEN 0 AND 9999999),
    plan text NOT NULL CHECK (plan IN ('basico', 'negocio')),
    hasta timestamptz,
    plan_antes text NOT NULL,
    hasta_antes timestamptz,
    PRIMARY KEY (bodega_id, id),
    -- Una activación se deshace una sola vez.
    UNIQUE (bodega_id, deshace),
    FOREIGN KEY (bodega_id, deshace) REFERENCES pagos_suscripcion ON DELETE CASCADE,
    CHECK (deshace <> id),
    CHECK (CASE WHEN deshace IS NULL THEN num_nonnulls(meses, monto, hasta) = 3
                ELSE num_nonnulls(meses, monto) = 0 END)
);
ALTER TABLE pagos_suscripcion ENABLE ROW LEVEL SECURITY;
ALTER TABLE pagos_suscripcion FORCE ROW LEVEL SECURITY;
CREATE POLICY todas_las_bodegas ON pagos_suscripcion TO mb_plataforma USING (true) WITH CHECK (true);

-- `bodegas.plan` y `bodegas.pago_hasta` son los de la última fila porque solo se mueven aquí. Corre
-- antes de agregar la fila, para copiar cómo estaba. Una fila que choca con otra también lo mueve:
-- quien agrega no usa `ON CONFLICT`, y así el error deshace las dos cosas.
CREATE FUNCTION mover_suscripcion() RETURNS trigger LANGUAGE plpgsql
    SECURITY DEFINER SET search_path = '' AS $$
BEGIN
    SELECT plan, pago_hasta INTO NEW.plan_antes, NEW.hasta_antes
      FROM public.bodegas WHERE id = NEW.bodega_id FOR NO KEY UPDATE;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'la bodega del pago no existe';
    END IF;
    UPDATE public.bodegas SET plan = NEW.plan, pago_hasta = NEW.hasta WHERE id = NEW.bodega_id;
    RETURN NEW;
END
$$;
CREATE TRIGGER mover_suscripcion BEFORE INSERT ON pagos_suscripcion
    FOR EACH ROW EXECUTE FUNCTION mover_suscripcion();

-- Nadie más la usa, como `mover_stock`. El disparador no necesita este permiso.
REVOKE EXECUTE ON FUNCTION mover_suscripcion() FROM PUBLIC;

-- La función corre como el dueño de las tablas, que tampoco se salta la seguridad por fila si no
-- es superusuario. El panel no fija ninguna bodega.
CREATE POLICY libro_de_suscripcion ON bodegas TO CURRENT_USER USING (true);

-- Sin nada para `mb_tienda`. La hora y lo de antes los pone la base: tampoco se pueden escribir.
GRANT SELECT, UPDATE (ultimo_paso) ON administradores TO mb_plataforma;
GRANT SELECT, INSERT (huella, administrador_id), UPDATE (usada_en, cerrada_en)
    ON sesiones_admin TO mb_plataforma;
GRANT INSERT (administrador_id, accion, bodega_id, objeto, antes, despues)
    ON bitacora_admin TO mb_plataforma;
GRANT SELECT, INSERT (bodega_id, id, administrador_id, deshace, meses, monto, plan, hasta)
    ON pagos_suscripcion TO mb_plataforma;

-- Podía registrar una bodega ya pagada, sin pasar por el libro.
REVOKE INSERT ON bodegas FROM mb_plataforma;
GRANT INSERT (id, nombre) ON bodegas TO mb_plataforma;
