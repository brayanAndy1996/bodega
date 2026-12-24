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

`contrato/openapi.json` trae **solo lo nuevo**: `ver_resumen` y `ver_resumen_dueno`. El esqueleto se hace al empezar (K0), sobre la 014 ya programada. Con estas firmas:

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

P16 y P2 mandan. Lo que cambia lo dibuja otra persona antes de T3, «por revisar por el usuario», con los textos de `valores.md` y las cifras del martes.

**Resumen** (16, `/resumen`)
- Igual a P16 hasta «Lo que más vendiste». Un nombre largo ocupa dos renglones como máximo.
- Bajo los cuadros, la nota de costo, con el color de las de sin internet. Bajo «Vendiste», la fila de por enviar de «Ventas» (25).
- Al final, «Para cuadrar tu caja»: un renglón por cosa, de 15.
- Quien no es dueño ve dos cuadros.
- Sin ventas: el texto en lugar de los productos, con la canasta. Las barras siguen.
- Estados: hoy; hoy, bajado hasta el final; 7 días; sin ningún costo; pérdida; sin ventas hoy; sin internet, con cifras y 2 por enviar; sin internet y sin cifras; sin ganancia; y **a 360×640**, hoy.

**Inicio** (02h, 02)
- La tarjeta de P2, con «Ver resumen» y «Ver ventas» en una fila, de 48 de alto cada uno.
- «Lo más vendido» de P2, debajo de la cuadrícula, con «Ver todos», que abre «Productos». Se toca la tarjeta entera.
- Estados: con «Lo más vendido» a la vista; con una venta a medias y 2 por enviar; y **a 360×640**.

**Barra**: como en P16, en todas las pantallas que ya la tienen.

## Decisiones y alternativas descartadas

- **Dos rutas**: así el control del contrato ve que la ganancia solo sale por `/v1/dueno/`.
- **Los tres periodos en una respuesta** de unos 2 KB. Uno por pedido dejaría «Este mes» en blanco al tocarlo sin señal.
- **Contar cada vez** y no guardar totales por día: una venta atrasada o anulada los cambiaría.
- **Se suma en la base y no en `dominio`**: lo guardado ya está redondeado.
- **Una fila propia para los resúmenes**: en la de vender, frenarían la caja.

## Lo que enseñó la sonda (PostgreSQL 16)

Un prototipo en SQL, ya descartado, sobre las migraciones de hoy y las de los esqueletos de la 011, la 013 y la 014:

- El martes y los casos sueltos dieron lo escrito. En 150 bodegas al azar dio lo mismo que una segunda implementación en Python.
- Con 200 000 ventas y 15 462 en el mes, todo junto tomó 0.27 segundos; con 62 205, unas 2 000 al día, 1.1.
- `SET LOCAL jit = off` bajó la ganancia de 122 a 71 ms. El día de hoy va como parámetro, igual que en la 009.
- **No se probó** el código Rust ni nada de la app.

## Tamaño y corte

Unas 200 líneas de servidor y una pantalla. Si se alarga, el corte es «Lo más vendido» en «Inicio». Mutantes: unos 25.

## Listo para lo que sigue

- **016**: los gastos van en «Resumen», aparte y sin restar (S7).
- **022**: en «solo ver» se mira igual.
- **023**: la app ya sirve sin ganancia; falta el rol en la sesión, para no pedir primero la ruta del dueño. Completar lo pagado no cambia ventas viejas.
- **025**: costo y ganancia, con esta misma cuenta.
- **026**: un producto oculto sigue en «Lo que más vendiste», y no en «Inicio».

## Riesgos

- Los primeros días casi nada tendrá costo y la ganancia dirá poco. El aviso lo explica.
- Un día ya mirado puede cambiar, por una venta atrasada o anulada (RF-026).

## Checklist de la fábrica

- [x] ¿Acceso nuevo a datos de bodegas? Dos rutas, por el envoltorio: CA-7, CA-8 y su caso en aislamiento.
- [x] ¿Sin internet? CA-18.
- [x] ¿Dinero? Solo se lee: CA-1 a CA-5 y CA-10.
- [x] ¿Espera algo de afuera? Base, 3 s; fila, 5 s: CA-11. App, 10 s por pedido.
- [x] ¿Secretos? La ganancia: CA-7 y CA-21.
- [x] ¿Quien viene de la versión anterior? CA-12. Con un servidor viejo, «Inicio» queda como hoy.
- [x] Texto de una persona, datos en la dirección, algo que crece, permisos propios, dato que puede cambiar: nada. No se escribe.
