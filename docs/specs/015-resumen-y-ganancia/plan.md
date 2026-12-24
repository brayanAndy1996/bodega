# 015 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/src/resumen.rs` | Los tipos de `openapi.json` (en el esqueleto) |
| `api/crates/datos/` | `migrations/0013_resumen.sql` (en el esqueleto); `src/resumen.rs`, nuevo |
| `api/crates/servidor/src/` | `resumen.rs`, nuevo; `filas.rs`: la fila de los resúmenes |
| `cliente/src/acceso.ts` | Dos funciones |
| `app/src/calculo/resumen.ts` | `alturas` |
| `app/src/resumen/` | Nuevo: `resumen.ts`, `useResumen.ts`, `textos.ts`, `Barras.tsx`, `Cuadros.tsx`, `ParaCuadrar.tsx`, `HoyVendiste.tsx`, `LoMasVendido.tsx` |
| `app/src/app/` | `resumen.tsx`, nueva; `inicio.tsx` |
| `app/src/productos/Barra.tsx` | «Resumen», donde está `hueco` |
| `app/src/ventas/` y `app/src/clientes/pagos.ts` | Avisar que algo entró |

## Contratos

`contrato/openapi.json` trae **solo lo nuevo**. El esqueleto se hace en K0, sobre la 014 ya programada, con estas firmas:

```rust
// datos/src/resumen.rs · las dos se leen en la misma `Lectura`, que ve un solo instante
impl Lectura {
    pub async fn resumen(&mut self) -> Result<Resumen, sqlx::Error>;       // sin costos
    pub async fn ganancias(&mut self) -> Result<Ganancias, sqlx::Error>;   // solo la llama la ruta del dueño
}
pub struct Ganancia { pub ganancia: Option<Dinero>, pub sin_costo: Dinero }   // `ganancia` puede ser negativa
```

```ts
// cliente/src/acceso.ts · comprueban la forma: siete `dias`, tres periodos
verResumen(url, token): Promise<Resultado<Resumen>>
verResumenDueno(url, token): Promise<Resultado<ResumenDueno>>
// app/src/calculo/resumen.ts
alturas(vendidos: Centimos[]): number[]
// app/src/resumen/resumen.ts · en memoria; nunca lanza
type Cifras = { resumen: Resumen; ganancias: Omit<ResumenDueno, 'resumen'> | null }   // null: no es el dueño
algoCambio(): void                               // entró una venta, un pago o una anulación
// app/src/resumen/useResumen.ts
useResumen(): { cifras: Cifras | null; estado: 'cargando' | 'listo' | 'sin_conexion'; refrescar(): void }
```

La migración son dos índices: `movimientos_cuenta (bodega_id, hora)`, solo de pagos y redondeos, y `anulaciones (bodega_id, en)`.

**Ojo: esto compila y dice mentira.**
- Un redondeo puede quitarse sin que se anule su pago (011): «vale» se mira fila por fila.
- `coalesce` convierte en 0 una ganancia que no se sabe: CA-3.
- Unir ventas con líneas y sumar `total` o `redondeo` los cuenta una vez por línea: CA-1.

## Pantallas

P16 y P2 mandan. Están en `docs/diseno`, por revisar por el usuario.

**Resumen** (16b, `/resumen`)
- Igual a P16 hasta «Lo que más vendiste», con letra de 14 o más. Un nombre, dos renglones como máximo; la cantidad no se parte.
- Bajo «Vendiste», la nota de sin internet y la fila de por enviar de «Ventas» (25). Bajo los cuadros, la de costo, sin dibujo.
- Al final, «Para cuadrar tu caja»: un renglón por cosa, de 15.
- «Vendiste» mide 128; 100 en un celular bajo o con los dos avisos. Un monto largo quita la moneda; en los cuadros achica la letra, hasta 14.
- Quien no es dueño ve dos cuadros. Sin cifras, sin periodos.
- Sin ventas: su texto y la canasta en lugar de los productos.

**Inicio** (02i)
- La tarjeta mide 148, como «Última venta». «Ver resumen» y «Ver ventas» van en una fila, de 48 de alto; el dibujo, encima.
- «Lo más vendido», debajo de la cuadrícula. Se toca la tarjeta entera; el «+» va arriba: junto a S/ 22.00 no cabe. «Ver todos» abre «Productos».
- Entre piezas, 12 en lugar de 16: así se ve sin desplazar.
- A 360, «Sin código de barras» y «Toca para agregar» van en un renglón.

**Barra**: como en P16, en todas las pantallas que ya la tienen. Su fondo pasa a `blanco` entero: lo de abajo no se trasluce.

## Decisiones y alternativas descartadas

- **Dos rutas**: el control del contrato ve que la ganancia solo sale por `/v1/dueno/`.
- **Los tres periodos juntos**: por separado, «Este mes» saldría vacío sin señal.
- **No se guardan totales por día**: una venta atrasada o anulada los cambiaría.
- **Se suma en la base**: lo guardado ya está redondeado.
- **Una fila propia**: en la de vender, frenarían la caja.

## Lo que enseñó la sonda (PostgreSQL 16)

Un prototipo en SQL, ya descartado:

- El martes, los casos sueltos y 150 bodegas al azar cuadraron con otra cuenta.
- Con 200 000 ventas y 15 462 en el mes, 0.27 segundos; con 62 205 en el mes, 1.1.
- `SET LOCAL jit = off` bajó la ganancia de 122 a 71 ms. El día va como parámetro (009).
- **No se probó** Rust ni la app.

## Tamaño y corte

Unas 200 líneas de servidor y una pantalla. Corte: «Lo más vendido» en «Inicio». Mutantes: unos 25.

## Listo para lo que sigue

- **016**: los gastos van en «Resumen», aparte y sin restar (S7). **022**: en «solo ver» se mira igual. **025**: usa esta misma cuenta.
- **023**: la app ya sirve sin ganancia; falta el rol en la sesión, para no pedir primero la del dueño.
- **026**: un producto oculto sigue en «Lo que más vendiste», y no en «Inicio».

## Riesgos

- Al principio casi nada tendrá costo y la ganancia dirá poco. El aviso lo explica.
- Un día ya mirado puede cambiar (RF-026).

## Checklist de la fábrica

- [x] ¿Datos de bodegas? CA-7, CA-8 y su caso en aislamiento. ¿Sin internet? CA-18. ¿Dinero? CA-1 a CA-5 y CA-10.
- [x] ¿Espera algo de afuera? Base, 3 s; fila, 5 s: CA-11. App, 10 s por pedido.
- [x] ¿Secretos? CA-7 y CA-21. ¿Versión anterior? CA-12. Con un servidor viejo, «Inicio» queda como hoy.
- [x] Lo demás de la lista: nada. No se escribe.
