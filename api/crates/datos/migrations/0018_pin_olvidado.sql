-- El código con que el dueño crea un PIN nuevo, y liberar un número (spec 021; RF-003, RF-073 y RF-106;
-- ADR 0015).

-- Uno por persona: crear otro reemplaza la fila, y usarlo la borra. Se guarda su huella, hecha con la
-- clave del servidor, nunca el código. Vale 24 horas desde `creado_en`.
CREATE TABLE codigos_de_pin (
    bodega_id uuid NOT NULL,
    usuario_id uuid NOT NULL,
    huella bytea NOT NULL CHECK (octet_length(huella) = 32),
    creado_en timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (bodega_id, usuario_id),
    FOREIGN KEY (bodega_id, usuario_id) REFERENCES usuarios ON DELETE CASCADE
);
ALTER TABLE codigos_de_pin ENABLE ROW LEVEL SECURITY;
ALTER TABLE codigos_de_pin FORCE ROW LEVEL SECURITY;
CREATE POLICY todas_las_bodegas ON codigos_de_pin TO mb_plataforma USING (true) WITH CHECK (true);
-- Renovar al administrador los borra todos, como el dueño de las tablas. Si no es superusuario, sin esta
-- regla no borraría ninguno, y sin avisar.
CREATE POLICY al_renovar ON codigos_de_pin FOR DELETE TO CURRENT_USER USING (true);

-- Sin nada para `mb_tienda`.
GRANT SELECT, INSERT (bodega_id, usuario_id, huella), UPDATE (huella, creado_en), DELETE
    ON codigos_de_pin TO mb_plataforma;

-- Liberar un número desactiva a las personas de esa bodega; no borra nada.
GRANT UPDATE (activo) ON usuarios TO mb_plataforma;
