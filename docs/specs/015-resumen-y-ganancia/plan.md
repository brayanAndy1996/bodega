# 015 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/{contratos,datos,servidor}/src/resumen.rs`, `migrations/0013_resumen.sql` | Vienen en el esqueleto |
| `api/crates/servidor/src/{filas,sesion}.rs` | La fila de los resúmenes; `Sesion::ya_no_puede` |
| `cliente/src/acceso.ts` | Dos funciones |
| `app/src/calculo/`, `app/src/resumen/` | Nuevos: `calculo/resumen.ts`; `resumen.ts`, `useResumen.ts`, `textos.ts`, `Piezas.tsx`, `TarjetaHoy.tsx`, `LoMasVendido.tsx` |
| `app/src/app/` | `resumen.tsx`, nueva; `inicio.tsx`; `ventas/index.tsx`: prestar `PorEnviar` |
| `app/src/ventas/` | `PorEnviar.tsx`, sacada de «Ventas»; `ventas.ts`: `suscribirEntradas` y `envioEnCurso` |
| `app/src/clientes/pagos.ts` | `algoCambio`, con un pago anotado o anulado |

## Contratos

`openapi.json` trae **solo lo nuevo**; `esqueleto.patch`, sobre `586ccd2`, tipos, rutas, dos índices y estas firmas:

```rust
// datos/src/resumen.rs · las dos se leen en la misma `Lectura`, que ve un solo instante
impl Lectura {
    pub async fn hoy(&mut self) -> Result<Dia, sqlx::Error>;                          // el de la base
    pub async fn resumen(&mut self, hoy: Dia) -> Result<Resumen, sqlx::Error>;       // sin costos
    pub async fn ganancias(&mut self, hoy: Dia) -> Result<Ganancias, sqlx::Error>;   // solo la ruta del dueño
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
algoCambio(): void                               // lo llama quien no avisa: pagos
// app/src/resumen/useResumen.ts
useResumen(): { cifras: Cifras | null; estado: 'cargando' | 'listo' | 'sin_conexion'; refrescar(): void }
```

`hoy` va aparte para poder probar el mes y el 1 de enero. `resumen.ts` y `useResumen.ts` siguen a `marcadas.ts` y `useMarcadas.ts` (014): sesión, minuto, señal, anuladas y lo que llega tarde.

**Ojo: esto compila y dice mentira.**
- Un redondeo puede quitarse sin que se anule su pago (011): «vale» se mira fila por fila.
- `coalesce` convierte en 0 una ganancia que no se sabe: CA-3.
- Unir ventas con líneas y sumar `total` o `redondeo` los cuenta una vez por línea: CA-1.
- Sin tope en `hoy`, la venta de la medianoche entra en ayer.
- `Envia` acepta un token cerrado: aquí van `Sesion` y `Dueno`.

## Pantallas

**Resumen** (16b, `/resumen`)
- Igual a P16 hasta «Lo que más vendiste». Un nombre lleva dos renglones como máximo; la cantidad no se parte.
- Bajo «Vendiste», la nota de sin internet y la fila de por enviar (25). Bajo los cuadros, la de costo.
- Al final, «Para cuadrar tu caja».
- «Vendiste» mide 128; 100 en un celular bajo o con los dos avisos. Un monto largo quita la moneda; en los cuadros achica la letra, hasta 14.
- Quien no es dueño ve dos cuadros. Sin cifras, sin periodos.
- Sin ventas: su texto y la canasta en lugar de los productos.

**Inicio** (02i)
- La tarjeta mide 148, como «Última venta». «Ver resumen» y «Ver ventas» van en una fila, de 48 de alto; el dibujo, encima.
- «Ventas por revisar» (014) y las demás notas siguen arriba.
- «Lo más vendido», debajo de la cuadrícula. Se toca la tarjeta entera; el «+» va arriba: junto a S/ 22.00 no cabe. «Ver todos» abre «Productos».
- Entre piezas, 12 en lugar de 16: sin notas, se ve sin desplazar.
- A 360, «Sin código de barras» y «Toca para agregar» van en un renglón.

**Barra** (`productos/Barra.tsx`): «Resumen» en lugar de `hueco`, y el fondo, `blanco` entero.

## Decisiones y alternativas descartadas

- **Dos rutas**: una máquina ve que la ganancia solo sale por `/v1/dueno/`.
- **Los tres periodos juntos**: por separado, «Este mes» saldría vacío sin señal.
- **No se guardan totales por día**: una atrasada o anulada los cambiaría.
- **Se suma en la base**: lo guardado ya está redondeado.
- **Una fila propia**: en la de vender, frenarían la caja. Al tomar el turno se miran otra vez sesión y rol.

## Lo que enseñó la sonda (PostgreSQL 16)

Consultas descartadas, sobre las 13 migraciones:

- Dieron todas las cifras de `valores.md`.
- Con 200 000 ventas, 15 000 en el mes: **una pasada que agrupa por día, y sumar después los periodos, 0.2 segundos. Una consulta por periodo, 1.5.**
- `SET LOCAL jit = off` bajó la ganancia de 119 a 82 ms; no se usa. Los días van como parámetros (009).

## Tamaño y corte

Corte: «Lo más vendido» en «Inicio». Mutantes: unos 25.

## Listo para lo que sigue

En `04-backlog.md`, «Lo que la 015 deja listo».

## Riesgos

- Al principio casi nada tendrá costo. El aviso lo explica.
- Un día ya mirado puede cambiar: anuladas (RF-026) y atrasadas (014).
- **Aceptado**: una venta sin respuesta sale sumada y «por enviar» hasta 30 s. Enviarla desde el resumen cambiaría su orden y abriría la ventana del cierre.
- **Aceptado**: si el rol cambia cuando el pedido ya lee, termina con lo que vio. Uno por bodega, 2.5 s como máximo.

## Checklist de la fábrica

- [x] ¿Datos de bodegas? CA-7, CA-8 y su caso en aislamiento. ¿Sin internet? CA-18. ¿Dinero? CA-1 a CA-5 y CA-10.
- [x] ¿Espera algo de afuera? Base, 3 s; fila, 5 s: CA-11. App, 10 s por pedido.
- [x] ¿Secretos? CA-7 y CA-21. ¿Versión anterior? CA-12. Con un servidor viejo, «Inicio» queda como hoy.
- [x] Lo demás: nada. No se escribe.
