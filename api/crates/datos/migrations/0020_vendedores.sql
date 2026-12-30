-- Los vendedores: su nombre, su acceso y quién entregó una venta (spec 023; RF-060, RF-061 y RF-099 a RF-102;
-- ADR 0017).

ALTER TABLE usuarios
    -- El de un vendedor. El dueño no tiene.
    ADD COLUMN nombre text CHECK (char_length(nombre) BETWEEN 1 AND 40),
    -- Perdió el acceso porque la bodega bajó de plan, y no porque lo quitaron: lo que ya vendió no se marca.
    ADD COLUMN por_plan boolean NOT NULL DEFAULT false,
    -- Vacío hasta que un vendedor use su primer código.
    ALTER COLUMN pin_hash DROP NOT NULL,
    -- Solo un vendedor puede no tener PIN, y entonces lleva nombre: así nacen todos. Los puestos a mano antes
    -- de esto tienen PIN y siguen valiendo.
    ADD CONSTRAINT usuarios_sin_pin
        CHECK (pin_hash IS NOT NULL OR (rol = 'vendedor' AND nombre IS NOT NULL)),
    ADD CONSTRAINT usuarios_por_plan CHECK (NOT (activo AND por_plan));

-- `rol` y `nombre` siguen sin permiso para cambiarse: nadie cambia de rol.
GRANT UPDATE (por_plan) ON usuarios TO mb_plataforma;

-- Quién puede guardar, mirado con el candado de la bodega, y el nombre de quien hizo algo. Nunca `pin_hash`
-- ni `celular`. La seguridad por fila de la 0002 ya deja ver solo la bodega fijada.
GRANT SELECT (bodega_id, id, rol, activo, nombre) ON usuarios TO mb_tienda;

-- Quién envió una venta que hizo otra persona en ese celular. Vacío: la misma. Las de antes quedan vacías.
ALTER TABLE ventas
    ADD COLUMN entrego_id uuid,
    ADD CONSTRAINT ventas_entrego_fkey FOREIGN KEY (bodega_id, entrego_id) REFERENCES usuarios,
    ADD CONSTRAINT ventas_entrego_check CHECK (entrego_id <> usuario_id);
GRANT INSERT (entrego_id) ON ventas TO mb_tienda;
