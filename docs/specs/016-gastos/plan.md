# 016 · Plan

Ninguna dependencia nueva.

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/src/` | `gastos.rs`, nuevo; `resumen.rs`: `gastos` en `Ganancia`; `errores.rs` |
| `api/crates/dominio/src/` | `gasto.rs`, nuevo: `Concepto`; `dia.rs`: `Mes` |
| `api/crates/datos/` | `migrations/0014_gastos.sql`; `src/gastos.rs`, nuevo; `src/resumen.rs` |
| `api/crates/servidor/src/gastos.rs` | Nuevo: las cuatro rutas |
| `cliente/src/acceso.ts` | Cuatro funciones, y `gastos` al comprobar la ganancia |
| `app/src/gastos/` | Nuevo: `gastos.ts`, `useMes.ts`, `textos.ts`, `HojaGasto.tsx`, `PreguntaQuitar.tsx`, `TarjetaGastos.tsx` |
| `app/src/app/` | `gastos.tsx`, nueva; `resumen.tsx` |
| `app/src/ventas/` | Sacar de «Ventas» las flechas del día, para usarlas también en el mes y en la hoja |

**Cambian estas pruebas anteriores**: `servidor/tests/costos.rs`, cuyo control suma `gasto` y `gastos` a los nombres que solo salen por `/v1/dueno/`; `base_aislamiento.rs`, cuatro rutas sin caso; las de `ganancias` y «Siempre cuadra» de la 015, por el campo nuevo; y las de «Resumen», por la tarjeta.

## Contratos

`contrato/openapi.json` trae **solo lo nuevo**, y `Ganancia` entera. El esqueleto se hace en K0, sobre lo ya programado, con esto:

```sql
CREATE TABLE gastos (
    bodega_id uuid NOT NULL REFERENCES bodegas ON DELETE CASCADE,
    id uuid NOT NULL,                       -- nace en el celular
    concepto text NOT NULL CHECK (char_length(concepto) BETWEEN 1 AND 40),
    monto bigint NOT NULL CHECK (monto BETWEEN 1 AND 9999999),
    fecha date NOT NULL,
    usuario_id uuid NOT NULL,
    en timestamptz NOT NULL DEFAULT now(),
    quitado_en timestamptz,
    quitado_por uuid,
    PRIMARY KEY (bodega_id, id),
    FOREIGN KEY (bodega_id, usuario_id) REFERENCES usuarios,
    FOREIGN KEY (bodega_id, quitado_por) REFERENCES usuarios,
    CHECK ((quitado_en IS NULL) = (quitado_por IS NULL))
);
-- Más su seguridad por fila y sus permisos, como `clientes`, y dos índices:
-- gastos (bodega_id, fecha, en, id), y movimientos_stock (bodega_id, en, id) WHERE tipo = 'llegada'
```

```rust
// dominio/src/gasto.rs
pub struct Concepto(String);          // limpio; su Debug lo calla
// datos/src/gastos.rs
pub enum Anotado { Nuevo(Gasto), Repetido(Gasto), YaGuardado, FechaInvalida }
impl Escritura {
    pub async fn anotar_gasto(&mut self, quien: Quien, gasto: &GastoNuevo) -> Result<Anotado, sqlx::Error>;
    pub async fn quitar_gasto(&mut self, quien: Quien, id: Uuid) -> Result<Option<Gasto>, sqlx::Error>;
}
impl Lectura {                        // `None`: `despues_de` no es de la bodega
    pub async fn gastos_del_mes(&mut self, mes: Option<Mes>, despues_de: Option<Uuid>) -> Result<Option<GastosDelMes>, sqlx::Error>;
    pub async fn compras_del_mes(&mut self, mes: Option<Mes>, despues_de: Option<Uuid>) -> Result<Option<ComprasDelMes>, sqlx::Error>;
}
// datos/src/resumen.rs: `Ganancia` suma `gastos: Dinero`
```

```ts
// cliente/src/acceso.ts
anotarGasto(url, token, id, datos: DatosGasto): Promise<Resultado<Gasto>>
quitarGasto(url, token, id): Promise<Resultado<Gasto>>
verGastos(url, token, mes?, despuesDe?): Promise<Resultado<GastosDelMes>>
verCompras(url, token, mes?, despuesDe?): Promise<Resultado<ComprasDelMes>>
```

Las dos listas hacen la fila de los resúmenes (015); anotar y quitar, la de lo que guarda la bodega. La fecha que vale y el día de una compra los calcula la base, como los demás días de Lima.

**Ojo: esto compila y dice mentira.**
- Filtrar las compras por `en::date` usa la zona de la conexión: una llegada de las 8 p. m. cae en el día siguiente.
- Sumar los gastos unidos a las ventas del periodo los cuenta una vez por venta. Van en su propia suma.

## Pantallas

Con el estilo de P16, 16b, 25 y 12c. Por revisar por el usuario.

**Resumen** (16c): la tarjeta «Gastos» va entre «Lo que más vendiste» y «Para cuadrar tu caja», y usa el periodo elegido. Sin internet y sin cifras, no sale.

**Gastos y compras** (35, `/gastos`): atrás, título, «Gastos» y «Compras» como los periodos de P16, el mes con flechas como el día de 25, la tarjeta de la suma y las filas. «Anotar gasto» queda fijo abajo, solo en «Gastos». Cambiar de lado conserva el mes. Tocar un gasto abre la pregunta; tocar una compra, su producto. No lleva barra.
- Estados: gastos; compras; sin gastos; sin internet y sin lista; 360×640.

**Anotar gasto** (36, hoja): concepto con seis para tocar, monto, día con flechas y botón fijo.
- Estados: llena; sin respuesta; 360×640 con el teclado abierto.

**¿Quitar este gasto?** (37): como la pregunta de 26.

## Decisiones y alternativas descartadas

- **`gastos` va dentro de `Ganancia`**: la misma respuesta, el mismo instante y la misma regla de cuándo pedir.
- **Una columna `quitado_en`, no una tabla de anulaciones**: no mueve ningún saldo.
- **Dos listas, no una mezclada**: sumarlas juntas haría ver la mercadería como gasto.

## Listo para lo que sigue

- **022**: en «solo ver» se miran y no se anotan. **023**: anular una compra y completar lo pagado; al vendedor no le sale la tarjeta. **025**: una hoja de gastos sin los quitados, y el proveedor de cada compra; un concepto que empieza en `=` es un ataque del catálogo.
- **Publicación**: el servidor se actualiza antes que la app. Con uno anterior, «Resumen» diría que falta internet.

## Riesgos

- Una compra mal escrita se ve en la lista y no se puede quitar hasta la 023.

## Checklist de la fábrica

- [x] ¿Acceso nuevo a datos de bodegas? CA-6 y CA-7, con prueba propia. ¿Sin internet? CA-15. ¿Dinero? CA-1 y CA-8.
- [x] ¿Espera algo de afuera? Los límites de siempre: base, 3 s; fila, 5 s; app, 10 s.
- [x] ¿Texto de una persona? 40 y limpio. ¿Secretos? El concepto puede nombrar a alguien: CA-7 y CA-16.
- [x] ¿Enlace? Abre la lista y no anota ni quita nada. ¿Qué crece? Una fila por gasto; listas de 50.
- [x] ¿Versión anterior? CA-10; el celular no guarda nada. ¿Permisos propios? No. ¿Dato que cambia? No.
