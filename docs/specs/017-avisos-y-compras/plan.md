# 017 · Plan

Ninguna dependencia nueva.

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/`, `api/crates/datos/migrations/0015_avisos.sql`, `servidor/src/fallo.rs` | Vienen enteros en el esqueleto |
| `api/crates/dominio/src/` | `vencimiento.rs`, nuevo; `stock.rs`: `cantidad_de_aviso` |
| `api/crates/{datos,servidor}/src/` | `{productos,stock}.rs` |
| `cliente/src/acceso.ts` | Los dos datos en `esProducto`, y los dos códigos |
| `app/src/avisos/` | Nuevo: `avisos.ts`, `fecha.ts`, `useAvisos.ts`, `textos.ts`, `CampoFecha.tsx`, `Campana.tsx` |
| `app/src/mensajes/` | `textos.ts`: `listaDeCompras`; `BotonWhatsapp` recibe su dibujo |
| `app/src/acceso/` | `Iconos.tsx`: compartir; `BotonRedondo`, de 46, también de 48 |
| `app/src/productos/` | `Formulario`, `TarjetaProducto`, `Barra`, `textos.ts` y los filtros |
| `app/src/app/` | `avisos.tsx`, nueva; `inicio`, `productos`, `llegada/[id]`, `producto/[id]` |

Las pruebas de antes que cambian: al final de `tasks.md`.

## Contratos

`contrato/openapi.json` trae enteros los tres tipos que cambian. `esqueleto.patch`, sobre `ad5c763`, trae tipos, códigos, migración, la lectura de los dos datos con su `.sqlx`, y estas firmas:

```rust
// dominio/src/vencimiento.rs y stock.rs · puras. `habia` es el stock antes de sumar
pub fn vencimiento_vale(vence: Dia) -> bool;
pub fn queda(vencia: Option<Dia>, nueva: Option<Dia>, habia: i64, contado: bool) -> Option<Dia>;
pub fn cantidad_de_aviso(minimo: i64, por_kilo: bool) -> Option<i64>;
// datos: `Producto` suma `minimo: Option<i64>` y `vence: Option<String>`.
// `DatosProducto` suma `minimo: Option<i64>` y `vence: Option<Dia>`; `Llegada`, `vence: Option<Dia>`
```

```ts
// app/src/avisos/avisos.ts · puras; `productos` lleva el stock que se ve
diasParaVencer(vence: string, hoy: string): number
seAcaba(p: Producto): boolean
porVencer(p: Producto, hoy: string): boolean
losAvisos(productos: Producto[], hoy: string): { seAcaban: Producto[]; vencen: Producto[]; cuantos: number; sinContar: number }
// app/src/avisos/fecha.ts
leerFecha(dia: string, mes: string, anio: string): { fecha: string | null } | { aviso: string }
// app/src/avisos/useAvisos.ts · recibe los de `useCatalogo`: no lo abre otra vez
useAvisos(productos: Producto[]): ReturnType<typeof losAvisos> & { hoy: string }
// app/src/mensajes/textos.ts
listaDeCompras(bodega: string, hoy: string, nombres: string[]): string
```

Guardar y recibir siguen en `en_su_turno`, la fila de la bodega. No miran otra vez el rol, como lo demás que escribe: lo ve la 023.

**Ojo: esto compila y dice mentira.**
- La fecha que queda sale del producto de **antes** de sumar. Leída después, nunca hay 0; y `al_recibir` deja en 0 uno sin contar.
- El precio y la fecha van en un solo cambio, o `edicion` sube dos veces.
- Sin los dos datos en `mismo_producto`, editar solo el mínimo responde «ya estaba» y no guarda.
- `new Date('2026-12-24')` es el 23 en Lima. «Hoy» es `hoyDelCelular`, y los días se restan entre fechas.

## Pantallas

P17, P9 y P2 mandan. Los textos, en `valores.md`. Por revisar por el usuario.

**Avisos** (17b, `/avisos`): igual a P17. El botón es `BotonWhatsapp` (012) con el dibujo de compartir. Sin productos o sin poder cerrar la sesión, `SinTarjetas`: con la lista vacía, «No se está acabando nada» mentiría. La barra marca «Inicio», y tocarlo vuelve sin abrir otro.
- Estados: con todo; hasta abajo; nada que avisar; sin internet; 360×640.

**Inicio** (02j): la campana de P2, en su lugar, y «Ajustes» a su izquierda, las dos de 48. Las notas de antes (sin señal, por revisar) siguen igual y no cuentan en ella. Un nombre de más de 16 letras, o de 13 con menos de 390 de ancho, va en dos renglones, de 16 y sin la tienda.
- Estados: con 4; sin avisos; 360×640 con un nombre de 40 letras.

**Productos** (09f): los tres filtros de P9 bajo la búsqueda; no son `Periodos`, que reparte el ancho. A 360 se deslizan de lado.
- Estados: Todos; Por vencer; Se acaban, vacío.

**Producto nuevo y Editar** (11e): mínimo y fecha van al final. Con la fecha mal, el cursor va a su casilla: así la pantalla llega hasta ella con el teclado abierto. Estados: llenos; con aviso en la fecha y teclado, a 360×640.

**Llegó mercadería** (12d): la fecha va entre el proveedor y el precio. Estados: con fecha anterior; se acabó lo de antes, a 360×640.

**Detalle** (10e): la fecha, bajo «Se vende por unidad».

## Decisiones y alternativas descartadas

- **Se calcula en el celular**: ya tiene la lista, funciona sin internet y cuenta lo que falta enviar.
- **La fecha que queda la decide el servidor**: el celular puede tener un stock viejo.
- **Tres casillas y no un calendario**: un calendario pide otra dependencia.

## Listo para lo que sigue

- **018**: sus cambios en «Producto nuevo» van arriba. **023**: un vendedor ve los avisos igual. **025**: dos columnas más en productos. **026**: uno oculto no avisa.
- **«Productos»**: aquí se cambia `gap` por un separador (009).
- **Publicación**: el servidor se actualiza antes que la app: con uno anterior, guardar un mínimo o una fecha daría 400. Una app anterior que edita un producto le borra los dos datos.

## Riesgos

- Con el celular en otra fecha, los vencimientos salen corridos. Nada se guarda con eso.
- Si casi nada está contado, casi nada avisa. La línea de sin contar lo dice.

## Checklist de la fábrica

- [x] ¿Acceso nuevo a datos de bodegas? No: CA-5. ¿Sin internet? CA-10 y CA-12. ¿Dinero? No.
- [x] ¿Texto de una persona? No hay nuevo. ¿Secretos? El mensaje lleva solo nombres de productos: CA-11.
- [x] ¿Enlace? Abre la lista y no envía nada. ¿Qué crece? Nada: tres columnas.
- [x] ¿Versión anterior? CA-6 y CA-15. ¿Dato que cambia? `edicion`, y CA-3 bajo el candado.
- [x] ¿Espera algo de afuera? ¿Permisos propios? Nada nuevo.
