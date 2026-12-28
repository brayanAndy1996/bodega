-- La foto de cada producto (spec 019, RF-012; ADR 0010 y 0013). La imagen va en el disco; aquí, solo
-- su identificador.

-- Nace vacía, y ninguna `version` cambia: el celular ya la trata como vacía si le falta.
ALTER TABLE productos ADD COLUMN foto uuid;

-- Dos productos de una bodega nunca comparten una foto: al cambiar uno se borraría la del otro.
CREATE UNIQUE INDEX productos_foto ON productos (bodega_id, foto) WHERE foto IS NOT NULL;

-- Sin INSERT: ningún producto nace con foto.
GRANT UPDATE (foto) ON productos TO mb_tienda;
