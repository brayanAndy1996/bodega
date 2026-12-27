# 016 · Plan

Ninguna dependencia nueva.

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/`, `api/crates/datos/migrations/0014_gastos.sql`, `api/crates/servidor/src/fallo.rs` | Vienen enteros en el esqueleto |
| `api/crates/dominio/src/` | `gasto.rs`, nuevo; `dia.rs`: `Mes` |
| `api/crates/datos/src/` | `gastos.rs`, nuevo; `resumen.rs`: `gastado` |
| `api/crates/servidor/src/gastos.rs` | Nuevo: las cuatro rutas |
| `cliente/src/acceso.ts` | Cuatro funciones, los seis códigos, y `gastos` al comprobar la ganancia |
| `app/src/gastos/` | Nuevo: `gastos.ts`, `useMes.ts`, `textos.ts`, `HojaGasto.tsx`, `PreguntaQuitar.tsx`, `TarjetaGastos.tsx` |
| `app/src/app/` | `gastos.tsx`, nueva; `resumen.tsx` |
| `app/src/ventas/` | Sacar de «Ventas» las flechas del día, para el mes y la hoja |
| `app/src/resumen/Piezas.tsx` | `Periodos` recibe sus opciones, para «Gastos» y «Compras» |

Las pruebas anteriores que cambian están al final de `tasks.md`.

## Contratos

`contrato/openapi.json` trae **solo lo nuevo**, y `Ganancia` entera. `esqueleto.patch`, sobre `33200bb`, trae tipos, rutas, tabla, dos índices y estas firmas:

```rust
// dominio/src/gasto.rs
pub struct Concepto(String);          // limpio; sin `Debug`, como `NombreCliente`
pub fn monto_de_gasto(centimos: i64) -> Option<Dinero>;
pub fn fecha_de_gasto_vale(fecha: Dia, hoy: Dia) -> bool;
// dominio/src/dia.rs: `Dia` y `Mes` se comparan
impl Mes { pub fn leer(texto: &str) -> Option<Self>; pub fn de(dia: Dia) -> Self; }
// datos/src/gastos.rs
pub enum Anotado { Nuevo(Gasto), Repetido(Gasto), YaGuardado, FechaInvalida }
pub enum Quitado { Ahora(Gasto), Antes(Gasto), NoExiste }
impl Escritura {
    pub async fn hoy(&mut self) -> Result<Dia, sqlx::Error>;
    pub async fn anotar_gasto(&mut self, quien: Quien, hoy: Dia, gasto: GastoNuevo<'_>) -> Result<Anotado, sqlx::Error>;
    pub async fn quitar_gasto(&mut self, quien: Quien, id: Uuid) -> Result<Quitado, sqlx::Error>;
}
impl Lectura {                        // `None`: `despues_de` no es de la bodega
    pub async fn gastos_del_mes(&mut self, hoy: Dia, mes: Mes, despues_de: Option<Uuid>) -> Result<Option<GastosDelMes>, sqlx::Error>;
    pub async fn compras_del_mes(&mut self, hoy: Dia, mes: Mes, despues_de: Option<Uuid>) -> Result<Option<ComprasDelMes>, sqlx::Error>;
}
// datos/src/resumen.rs, junto a `ganancias`
impl Lectura { pub async fn gastado(&mut self, hoy: Dia) -> Result<Gastado, sqlx::Error>; }
```

```ts
// cliente/src/acceso.ts
anotarGasto(url, token, id, datos: DatosGasto): Promise<Resultado<Gasto>>
quitarGasto(url, token, id): Promise<Resultado<Gasto>>
verGastos(url, token, mes?, despuesDe?): Promise<Resultado<GastosDelMes>>
verCompras(url, token, mes?, despuesDe?): Promise<Resultado<ComprasDelMes>>
```

Como en la 015, `hoy` va aparte: así se prueba el 1 de enero. Las dos listas corren en `en_fila_de_resumen(&sesion, true, …)`, que mira otra vez sesión y rol; anotar y quitar, en `en_su_turno`.

**Ojo: esto compila y dice mentira.**
- Filtrar las compras por `en::date` usa la zona de la conexión: una llegada de las 8 p. m. cae en el día siguiente.
- Sumar los gastos unidos a las ventas los cuenta una vez por venta. Van en su propia suma.
- `gastado` usa `dias_de` y `desdes`, no otra cuenta de días.

## Pantallas

Con el estilo de P16, 16b, 25 y 12c. Por revisar por el usuario.

**Resumen** (16c): la tarjeta «Gastos» va entre «Lo que más vendiste» y «Para cuadrar tu caja», y usa el periodo elegido. Sin internet y sin cifras, no sale.

**Gastos y compras** (35, `/gastos`): atrás, título, «Gastos» y «Compras» como los periodos de P16, el mes con flechas como el día de 25, la tarjeta de la suma y las filas. «Anotar gasto» queda fijo abajo, solo en «Gastos». Cambiar de lado conserva el mes. Tocar un gasto abre la pregunta; tocar una compra, su producto. No lleva barra.

**Anotar gasto** (36, hoja): concepto con seis para tocar, monto, día con flechas y botón fijo.

**¿Quitar este gasto?** (37): como la pregunta de 26.

## Decisiones y alternativas descartadas

- **En la ruta, `gastos` va dentro de `Ganancia`**: la misma respuesta y el mismo instante. **En `datos`, aparte**: `ganancias` no se toca.
- **La fecha que vale se decide en `dominio`**, con el `hoy` de la base: se prueba sin base.
- **Una columna `quitado_en`, no una tabla de anulaciones**: no mueve ningún saldo.
- **Dos listas, no una mezclada**: sumarlas juntas haría ver la mercadería como gasto.
- **Anotar y quitar no miran otra vez el rol en su turno**, como las demás rutas del dueño que escriben. Lo ve la 023 para todas.

## Listo para lo que sigue

- **022**: en «solo ver» se miran y no se anotan. **023**: anular una compra y completar lo pagado. **025**: una hoja de gastos sin los quitados, y el proveedor de cada compra; un concepto que empieza en `=` es un ataque del catálogo.
- **Publicación**: el servidor se actualiza antes que la app. Con uno anterior, «Resumen» diría que falta internet.

## Riesgos

- Una compra mal escrita se ve en la lista y no se puede quitar hasta la 023.

## Checklist de la fábrica

- [x] ¿Acceso nuevo a datos de bodegas? CA-6 y CA-7, con prueba propia. ¿Sin internet? CA-15. ¿Dinero? CA-1 y CA-8.
- [x] ¿Espera algo de afuera? Los límites de siempre: base, 3 s; fila, 5 s; app, 10 s.
- [x] ¿Texto de una persona? 40 y limpio. ¿Secretos? El concepto puede nombrar a alguien: CA-7 y CA-16.
- [x] ¿Enlace? Abre la lista y no anota ni quita nada. ¿Qué crece? Una fila por gasto; listas de 50.
- [x] ¿Versión anterior? CA-10; el celular no guarda nada. ¿Permisos propios? No. ¿Dato que cambia? No.
