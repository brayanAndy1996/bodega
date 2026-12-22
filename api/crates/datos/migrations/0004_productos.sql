-- Código, cambios por versión y edición de productos (spec 004, ADR 0006, 0007 y 0010).

-- Hasta aquí ninguna ruta crea productos: solo existe la «Leche de ejemplo» de desarrollo. Si
-- quedara alguna fila, las columnas obligatorias de abajo hacen fallar la migración entera.
DELETE FROM productos;

-- `version` es la de la bodega en la escritura que tocó la fila por última vez: ordena los cambios
-- que baja el celular. `edicion` cuenta las veces que alguien guardó sus datos: vender no la sube.
ALTER TABLE productos
    ADD COLUMN codigo text NOT NULL CHECK (codigo ~ '^([0-9]{8}|[0-9]{13})$'),
    ADD COLUMN version bigint NOT NULL,
    ADD COLUMN edicion integer NOT NULL DEFAULT 1,
    ADD CONSTRAINT productos_codigo UNIQUE (bodega_id, codigo);
CREATE INDEX productos_version ON productos (bodega_id, version);

-- El último número usado en un código propio. Nunca baja: una etiqueta vieja no pasa a otro
-- producto.
ALTER TABLE bodegas
    ADD COLUMN codigos_propios integer NOT NULL DEFAULT 0
        CHECK (codigos_propios BETWEEN 0 AND 999999);

GRANT UPDATE (codigos_propios) ON bodegas TO mb_tienda;
GRANT UPDATE (codigo, nombre, se_vende_por, precio, version, edicion) ON productos TO mb_tienda;
