-- Los gastos del dueño y la lista de sus compras (spec 016, RF-044).

-- Dinero que sale y no es mercadería. No se resta de la ganancia (S7) y no mueve ningún saldo. El
-- concepto puede nombrar a alguien: no va a registros, errores ni bitácora.
CREATE TABLE gastos (
    -- La referencia directa hace que, al borrar la bodega, esto se vaya antes que las personas.
    bodega_id uuid NOT NULL REFERENCES bodegas ON DELETE CASCADE,
    -- Nace en el celular: repetir el pedido no anota otro.
    id uuid NOT NULL,
    concepto text NOT NULL CHECK (char_length(concepto) BETWEEN 1 AND 40),
    -- En céntimos.
    monto bigint NOT NULL CHECK (monto BETWEEN 1 AND 9999999),
    -- El día del gasto, no el de cuando se anotó.
    fecha date NOT NULL,
    -- Quién y cuándo lo anotó.
    usuario_id uuid NOT NULL,
    en timestamptz NOT NULL DEFAULT now(),
    -- Quitarlo no lo borra: deja de salir y de sumar.
    quitado_en timestamptz,
    quitado_por uuid,
    PRIMARY KEY (bodega_id, id),
    FOREIGN KEY (bodega_id, usuario_id) REFERENCES usuarios,
    FOREIGN KEY (bodega_id, quitado_por) REFERENCES usuarios,
    CHECK ((quitado_en IS NULL) = (quitado_por IS NULL))
);

ALTER TABLE gastos ENABLE ROW LEVEL SECURITY;
ALTER TABLE gastos FORCE ROW LEVEL SECURITY;
CREATE POLICY bodega_fijada ON gastos TO mb_tienda
    USING (bodega_id = nullif(current_setting('app.bodega_id', true), '')::uuid)
    WITH CHECK (bodega_id = nullif(current_setting('app.bodega_id', true), '')::uuid);

-- Lo anotado no se cambia ni se borra: solo se quita. Nace sin quitar, y cuándo se anotó lo dice la
-- base. `mb_plataforma` no la lee.
GRANT SELECT, INSERT (bodega_id, id, concepto, monto, fecha, usuario_id),
      UPDATE (quitado_en, quitado_por)
    ON gastos TO mb_tienda;

-- La lista de un mes, los meses vecinos y la suma de un periodo.
CREATE INDEX gastos_fecha ON gastos (bodega_id, fecha, en, id);

-- Lo mismo con las llegadas, por la hora en que se anotaron.
CREATE INDEX movimientos_stock_llegadas ON movimientos_stock (bodega_id, en, id)
    WHERE tipo = 'llegada';
