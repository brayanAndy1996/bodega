# 017 · Plan

Ninguna dependencia nueva.

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/src/` | `productos.rs`, `stock.rs` y `errores.rs` |
| `api/crates/dominio/src/vencimiento.rs` | Nuevo: qué fecha queda |
| `api/crates/datos/` | `migrations/0015_avisos.sql`; `src/{productos,stock}.rs` |
| `api/crates/servidor/src/` | `{productos,stock}.rs` |
| `cliente/src/acceso.ts` | Los dos datos en `esProducto` |
| `app/src/avisos/` | Nuevo: `avisos.ts`, `fecha.ts`, `useAvisos.ts`, `textos.ts`, `CampoFecha.tsx`, `Campana.tsx` |
| `app/src/mensajes/textos.ts` | `listaDeCompras` |
| `app/src/productos/` | `Formulario.tsx`, `textos.ts`, y los filtros |
| `app/src/app/` | `avisos.tsx`, nueva; `inicio`, `productos`, `llegada/[id]`, `producto/[id]` |

**Cambian estas pruebas anteriores**: las que comparan un `Producto` o una llegada enteros, en Rust y en TypeScript, por los dos campos; las que cuentan botones de «Inicio» o casillas del formulario; y las de «Productos» que leen «Quedan», solo si ese producto ahora se acaba. Ningún monto ni stock cambia.

## Contratos

`contrato/openapi.json` trae los tres tipos que cambian, enteros. El esqueleto se hace en K0, sobre lo ya programado, con esto:

```sql
ALTER TABLE productos
    ADD COLUMN minimo bigint CHECK (minimo BETWEEN 1 AND 9999999),
    ADD COLUMN vence date CHECK (vence BETWEEN '2020-01-01' AND '2099-12-31');
-- La fecha que se escribió al recibir. No mueve nada: sirve para reconocer el pedido repetido.
ALTER TABLE movimientos_stock ADD COLUMN vence date,
    ADD CONSTRAINT movimientos_stock_vence_check CHECK (vence IS NULL OR tipo = 'llegada');
GRANT INSERT (minimo, vence), UPDATE (minimo, vence) ON productos TO mb_tienda;
GRANT INSERT (vence) ON movimientos_stock TO mb_tienda;
```

```rust
// dominio/src/vencimiento.rs · pura. `habia` es el stock antes de sumar
pub fn queda(vencia: Option<Dia>, nueva: Option<Dia>, habia: i64, contado: bool) -> Option<Dia>;
// datos: `Producto` y lo que se guarda de él suman `minimo: Option<i64>` y `vence: Option<Dia>`;
// `Llegada` suma `vence: Option<Dia>`
```

```ts
// app/src/avisos/avisos.ts · puras; `productos` lleva el stock que se ve
diasParaVencer(vence: string, hoy: string): number
seAcaba(p: Producto): boolean
porVencer(p: Producto, hoy: string): boolean
losAvisos(productos: Producto[], hoy: string): { seAcaban: Producto[]; vencen: Producto[]; cuantos: number; sinContar: number }
// app/src/avisos/fecha.ts
leerFecha(dia: string, mes: string, anio: string): { fecha: string | null } | { aviso: string }
// app/src/avisos/useAvisos.ts
useAvisos(): ReturnType<typeof losAvisos> & { hoy: string }
// app/src/mensajes/textos.ts
listaDeCompras(bodega: string, hoy: string, nombres: string[]): string
```

**Ojo: esto compila y dice mentira.**
- La fecha que queda depende de lo que había **antes** de sumar. Leída después de mover el libro, nunca hay 0 y la fecha vieja se queda para siempre.
- `al_recibir` lleva a 0 uno sin contar antes de sumar: ese caso se mira con el producto de antes.
- `new Date('2026-12-24')` es medianoche en UTC, el 23 en Lima. Los días se restan entre fechas, sin horas.

## Pantallas

P17, P9 y P2 mandan. Los textos, en `valores.md`. Por revisar por el usuario.

**Avisos** (17b, `/avisos`): igual a P17, con la línea de sin contar bajo el botón. «Enviar lista de compras» es `BotonWhatsapp` (012) con el dibujo de P17. La barra queda, con «Inicio» marcado.
- Estados: con todo; nada que avisar; sin internet; 360×640.

**Inicio** (02j): la campana de P2, en su lugar, y «Ajustes» a su izquierda, las dos de 48. Un nombre de bodega largo va en dos renglones, de 16 y sin la tienda.
- Estados: con 4; sin avisos; 360×640 con un nombre de 40 letras.

**Productos** (09f): los tres filtros de P9 bajo la búsqueda. A 360 de ancho se deslizan de lado.
- Estados: Todos; Por vencer; Se acaban, vacío.

**Producto nuevo y Editar** (11e): mínimo y fecha van al final, después de «¿Cuántos tienes ahora?». Estados: llenos; con aviso en la fecha y teclado, a 360×640.

**Llegó mercadería** (12d): la fecha va entre el proveedor y el precio. Estados: con fecha anterior; se acabó lo de antes, a 360×640.

**Detalle** (10e): la fecha, bajo «Se vende por unidad».

## Decisiones y alternativas descartadas

- **Se calcula en el celular**: ya tiene la lista, funciona sin internet y cuenta lo que falta enviar. Una ruta diría otra cosa que la pantalla.
- **La fecha que queda la decide el servidor**: el celular puede tener un stock viejo.
- **Tres casillas y no un calendario**: el envase ya dice la fecha, y un calendario pide otra dependencia.

## Listo para lo que sigue

- **018**: sus cambios en «Producto nuevo» van arriba, con el código y el nombre. **023**: un vendedor ve los avisos igual. **025**: dos columnas más en productos. **026**: uno oculto no avisa.
- **Quien toque «Productos»**: aquí se cambia `gap` por un separador entre filas (009).
- **Publicación**: el servidor se actualiza antes que la app: con uno anterior, guardar un producto daría 400. Una app anterior que edita un producto le borra los dos datos.

## Riesgos

- Con el celular en otra fecha, los vencimientos salen corridos. Aceptado: nada se guarda con eso.
- Si casi nada está contado, casi nada avisa. La línea de sin contar lo explica.

## Checklist de la fábrica

- [x] ¿Acceso nuevo a datos de bodegas? No: CA-5. ¿Sin internet? CA-10 y CA-12. ¿Dinero? No.
- [x] ¿Texto de una persona? No hay nuevo. ¿Secretos? El mensaje lleva solo nombres de productos: CA-11.
- [x] ¿Enlace? Abre la lista y no envía nada. ¿Qué crece? Nada: tres columnas.
- [x] ¿Versión anterior? CA-6 y CA-15. ¿Dato que cambia? `edicion`, y CA-3 bajo el candado.
- [x] ¿Espera algo de afuera? ¿Permisos propios? Nada nuevo.
