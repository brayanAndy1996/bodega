-- Cuántos celulares usa una bodega a la vez, y cómo se llama cada uno (spec 013, RF-085 y RF-086,
-- ADR 0008).

-- La marca y el modelo que dice el celular, para reconocerlo en la lista. No prueba nada. Lo que
-- entró antes de esta migración queda vacío.
ALTER TABLE sesiones
    ADD COLUMN modelo text CHECK (char_length(modelo) BETWEEN 1 AND 40);

-- Contar y listar los abiertos sin recorrer todo lo que ya se cerró.
CREATE INDEX sesiones_abiertas ON sesiones (bodega_id, dispositivo) WHERE cerrada_en IS NULL;

-- Entrar, cerrar un celular y cambiar el PIN toman el candado de la bodega (ADR 0007), y para
-- bloquear su fila hace falta poder cambiar una columna. Cambiar el plan (spec 020) bloquea la misma.
GRANT UPDATE (version) ON bodegas TO mb_plataforma;
