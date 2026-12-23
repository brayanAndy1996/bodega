# 008 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/src/ventas.rs` | `Peso`, `Monto` y `Otro` en `LineaDeVenta` (en el esqueleto) |
| `api/crates/dominio/src/ventas.rs` | `linea_por_peso`, `linea_por_monto`, `monto_pedido` (firmas en el esqueleto) |
| `api/crates/datos/` | `migrations/0007_por_kilo.sql` y los tipos de línea (en el esqueleto); `src/ventas.rs` |
| `api/crates/servidor/src/ventas.rs` | `revisar`, con los modos nuevos |
| `vectores/calculo.json` | 224 casos (en el esqueleto) |
| `app/src/calculo/` | `calculo.ts` (monto y precio 0), `cantidad.ts` (leer un peso y atajos), `cobro.ts` (topes) |
| `app/src/ventas/` | `lineas.ts`, nuevo: importe, gramos y cómo se lee una línea; `ventas.ts`; `HojaPorKilo.tsx` y `HojaOtroMonto.tsx`, nuevas |
| `app/src/productos/` | `Hoja.tsx`: lo que se ve, separado de lo que envía; `useCatalogo.ts`: stock que se ve |
| `app/src/app/` | `inicio`, `escanear`, `venta`; `corregir/[id]` solo si no compila |

**De la 006 cambian estas pruebas.** Ningún monto por unidad cambia; si uno cambia, es un error.

| Archivo | Qué | Tarea |
| --- | --- | --- |
| `datos/tests/comun/ventas.rs` | `LineaVendida` lleva `de`. En `DESCUADRES`, dos condiciones: `sin_mover` no cuenta `otro`, y el movimiento es por kilo según el modo | T1 |
| `dominio/tests/{comun/vectores,vectores}.rs` | Los casos nuevos y el `esperado` nulo | T1 |
| `servidor/tests/comun/mod.rs` | Las mismas dos condiciones en `VENTAS_QUE_NO_CUADRAN` | T2 |
| `app/src/calculo/calculo.test.ts` | `esperado` nulo y la regla `venta_mixta` | T3 |
| `app/src/acceso/tests/{ventas,apoyo}.ts` | El servidor simulado vende los cuatro modos | T3 |
| `app/src/ventas/*.test.ts`, `ventas/tests/` | Las líneas llevan `modo` y `clave` | T3 |
| `app/src/tests/valores-venta.ts` | `topeLineas` y `pasoAKilo` | T3 |
| `ventas/{inicio,escanear-vender,pantallas}.test.tsx` | Por kilo ya no dice «Todavía no se puede…»; «Sin código de barras» sale siempre que haya productos | T4 |

## Contratos

`contrato/esqueleto.patch` se aplica con `git apply --3way`. Su OpenAPI es igual a `contrato/openapi.json`. La respuesta, los códigos y los permisos no cambian.

```ts
// app/src/calculo
porMonto(monto, precioKilo): Gramos                    // monto o precio 0: RangeError
lineaPorPeso(gramos: Gramos, precio: Centimos): Centimos | 'cero' | 'alto'
lineaPorMonto(monto: Centimos, precio: Centimos): Gramos | 'cero' | 'alto'
leerPeso(texto: string): Gramos | { gramos: Gramos; kilos: Gramos } | 'vacio' | 'forma' | 'cero' | 'alto'
conAtajo(habia: Gramos, atajo: Gramos): Gramos         // «Por peso: atajos»
// app/src/ventas/lineas.ts
type DeProducto = { clave: string; producto_id: string; nombre: string; precio: Centimos }
type Linea =
  | (DeProducto & { modo: 'unidad'; cantidad: number })     // clave = producto_id
  | (DeProducto & { modo: 'peso'; gramos: Gramos })
  | (DeProducto & { modo: 'monto'; monto: Centimos })
  | { clave: string; modo: 'otro'; monto: Centimos }
importeDe(linea: Linea): Centimos
gramosDe(linea: Linea): Gramos | null                       // null: no pesa
// app/src/ventas/ventas.ts · lo de la 006 no cambia de firma
type Cuanto = { modo: 'peso'; gramos: Gramos } | { modo: 'monto'; monto: Centimos }
type Falla = 'olvidada' | 'tope_lineas' | 'tope_total' | 'tope_peso' | 'en_cero'
agregar(producto): … | 'por_kilo'                           // como hoy: la pantalla abre la hoja
guardarPesada(clave: string, producto: Producto, cuanto: Cuanto): 'listo' | 'por_unidad' | Falla
guardarOtroMonto(clave: string, monto: Centimos): 'listo' | Falla
quitarLinea(clave: string): void
usarPrecio(producto): … | 'tope_peso' | 'en_cero'
```

- **`guardarPesada` y `guardarOtroMonto` agregan si la `clave` es nueva y cambian esa línea si ya está.** La hoja crea la clave al abrirse, una por apertura. Por eso dos toques no hacen dos líneas, y cambiar usa el mismo camino. Al cambiar, el precio es el de la línea y no se mira la forma.
- Se guarda el dato que dio la persona; importe y gramos se calculan al mostrarlos y nunca se escriben en `ventas.db`.
- `cambiarCantidad` sigue siendo solo de las líneas por unidad.
- **Pasado de tope**: `guardarPesada` contesta `tope_peso`, y `guardarOtroMonto`, `tope_total`. La hoja lo dice antes, al leer lo escrito; esto es por si no lo hizo.
- **Cambiar una línea** no mira si la venta es de hace rato ni el permiso, igual que `cambiarCantidad`. Agregar, sí.
- `usarPrecio` cambia solo las líneas de la forma en que se vende hoy el producto. Si no hay ninguna: `por_kilo` si pasó a kilo, como en la 006; si pasó a unidad, `listo` y nada cambia.

**Con la 007.** Las dos cambian `ventas.ts`, `inicio`, `escanear` y `cobrar`: las partes de app van una después de la otra. La que llegue segunda agrega: `guardarPesada` y `guardarOtroMonto` responden `sin_permiso` si la venta está vacía y vencieron los 3 días; en «Ventas por enviar», una línea se lee «0.571 kg · Papa amarilla» u «Otro monto»; y pasar de kilo a unidad espera la cola igual que pasar a kilo. El servidor de esta spec no toca nada de la 007.

## Pantallas

Con el estilo de P4, 02b, 03d y 05b. Las dibuja otra persona antes de F2, marcadas «por revisar por el usuario», con la letra que siga libre. Un monto dentro de una frase no se parte.

**Hoja «Por kilo o monto»** (P4), sobre la pantalla desde donde se abre, que se ve detrás oscurecida.
- Cabeza: ilustración, nombre, «S/ 3.50 el kilo · quedan 2.5 kg» y la «X». La segunda parte es el stock que se ve: «sin contar», «agotado», «faltan registrar 0.5 kg».
- «Por peso» y «Por monto». Abre siempre en «Por monto». Cambiar de lado conserva lo escrito en cada uno.
- **Por monto**: «¿Cuántos soles quiere?»; la cifra grande, que es la casilla («S/ 0.00» en gris si está vacía) y abre el teclado de números al tocarla; debajo, en verde, «Pesa 0.571 kg». Atajos de P4: «S/ 1», «S/ 2», «S/ 3», «S/ 5» y «S/ 10»; tocar uno lo pone en la casilla y lo ilumina.
- **Por peso**: «¿Cuánto pesa?»; la casilla grande con «kilos» al lado («0» en gris); debajo, en palabras y en verde, «1 kilo y 250 gramos · S/ 4.38». Las dos filas de atajos de `valores.md`.
  - Número dudoso: en lugar del resultado, «¿677 gramos o 677 kilos?» y sus dos botones. El elegido se ilumina y sale su resultado. Cambiar la casilla borra lo elegido.
- Botón «Agregar a la venta», siempre encendido. Al tocarlo agrega y cierra, o dice sobre él el aviso de `valores.md`. No pide internet.
- Con el teclado abierto se ven la casilla, el resultado y el botón; los atajos pueden quedar debajo.
- La «X», tocar fuera y el botón de atrás cierran sin agregar ni preguntar. Al cerrarse, lo de atrás no responde por 0.3 segundos: el segundo de dos toques seguidos caía ahí.
- Pedir que elija gramos o kilos cierra el teclado, y elegir también: si no, en un celular bajo el aviso o el botón los taparía.
- Si el producto pasa a unidad con la hoja abierta, lo dice apenas llega el cambio.
- **Al cambiar una línea**: abre en el lado en que se hizo, con su dato puesto; dice el precio de la línea y el botón es «Guardar cambio». Un peso de 10 kilos o más, sin decimales, abre con «kilos» ya elegido: no se pregunta lo que ya se contestó.
- Estados por dibujar: por monto con S/ 2 elegido; por peso con «1 kilo» y «¼ kilo»; la pregunta de «677»; un aviso.

**Hoja «Otro monto»**: la misma, sin elegir lado. Título «Otro monto» y «Para cobrar algo que no está en tu lista. No cambia el stock.» «¿Cuánto vas a cobrar?», la cifra grande y los mismos cinco atajos. Botón «Agregar a la venta».

**Inicio** (02b)
- «Sin código de barras» suma los productos por kilo con código de la app, por nombre junto a los demás. Tocarlos abre la hoja. El número de la esquina dice cuántas pesadas van.
- Última celda, siempre: «Otro monto», con borde punteado y «+», como en P2. Si no hay ninguno con código de la app, la sección tiene solo esa celda. Sin productos, sigue lo de 09b.
- Buscando: tocar la tarjeta o el «+» de uno por kilo abre la hoja. Al agregar se cierra la hoja y la búsqueda queda como estaba, igual que al agregar por unidad.

**Escanear** (03d)
- Uno por kilo abre la hoja; ya no hay recuadro «Todavía no se puede…». Al agregar, la tarjeta verde: ✓, nombre, «0.571 kg · S/ 3.50 el kilo», «Va S/ 2.00» y el botón «Quitar», que quita esa línea y cierra la tarjeta. Tocar el resto abre el detalle. Debajo, el aviso de stock si toca.
- Cerrada sin agregar, la pantalla queda como estaba.
- «En esta venta»: por kilo, «0.571 kg · S/ 3.50 el kilo» y su importe; «Otro monto», «Sin producto» y su importe.

**Venta actual** (05b)
- Línea por kilo: nombre, «0.571 kg · S/ 3.50 el kilo», «S/ 2.00» y, en el lugar de «− 1 +», «Cambiar» y un tacho, «Quitar». «Cambiar» abre la hoja.
- «Otro monto»: su nombre, «Sin producto», el importe, «Cambiar» y el tacho.
- Si un producto cambió de forma, «Cobrar» se apaga y encima dice «Para cobrar, quita Papa amarilla: ahora se vende por unidad.» (o «por kilo»): en un celular bajo su línea puede no estar a la vista.
- Dos pesadas son dos tarjetas, en el orden en que entraron. Con lector de pantalla: «Cambiar Papa amarilla, 0.15 kg, S/ 0.53».
- Avisos de precio, de forma y de stock, como dice `valores.md`.
- Estado por dibujar: leche, dos pesadas de papa con el aviso de stock y «Otro monto».

**Cobrar y Venta lista**: iguales. «4 productos» cuenta líneas.

## Decisiones y alternativas descartadas

- **Una columna, `cantidad`, para unidades y gramos**, como en el libro y en `costos`. Una columna `gramos` aparte dejaría dos vacíos por fila y dos caminos para anular.
- **«Otro monto» se guarda con su nombre**: la lista (009), WhatsApp (012) y el Excel (025) lo muestran sin preguntar por el modo.
- **La base comprueba también el redondeo.** Es una tercera copia de las reglas 2 y 3, de una línea cada una, y ninguna cifra mal hecha puede quedar en un libro que no se corrige.
- **Los vacíos se cuentan con `num_nulls`**: en PostgreSQL una regla con un vacío no falla, y una línea por peso sin producto habría entrado.
- **La hoja es parte de la pantalla, no otra ruta**: así la cámara sigue viendo la etiqueta y no la abre de nuevo al cerrar, y ningún enlace puede abrirla con un monto puesto.
- **Reutilizar el teclado del celular** y no hacer uno propio: ya se usa en 12c y en «Cobrar».
- **Los datos inválidos van en los vectores** y no solo en pruebas de cada lado: así apareció la diferencia de la 001.
- **Un número de línea no sirve de `clave`**: al quitar la primera, las demás cambiarían de nombre con la hoja abierta.

## Lo que enseñó la sonda (PostgreSQL 16)

- Con la implementación completa en un clon, las pruebas de la 006 de `dominio`, `datos` y `servidor` pasan, sin correr las pesadas, cambiando solo una función de ayuda y las dos condiciones de «Siempre cuadra».
- Por la ruta: CO-01 a CO-04, las dos de 157 g, azafrán, «Otro monto» solo y mezclado, las repetidas, el 409 por `modo`, los 16 rechazos de CA-7 y las dos formas en una venta dieron lo escrito.
- 200 pesadas del mismo producto: 38 ms; repetida, 12 ms.
- La base rechazó las ocho filas mal hechas y aceptó la buena.
- Migrar 199 000 líneas: 0.08 s y ninguna fila cambió.
- Los 224 casos coinciden con Python. El TypeScript de hoy falla en uno solo: monto 0.
- Con el esqueleto puesto, clippy de `servidor` y las 41 pruebas de vender, costos y aislamiento del servidor siguen en verde.
- `git apply` no se corrió: el control de carpetas no se lo permite al arquitecto. Se comprobó que cada fragmento calza con HEAD y da los archivos que se compilaron.

## Tamaño y corte

Cabe en una spec: el servidor son unas 120 líneas y la app reusa la hoja de la 005. Si F2 se alarga, se separa «Otro monto» como una B aparte: es la única parte que se entiende sola. Partir peso y monto no ahorra nada: son la misma hoja y la misma consulta.

Mutantes: unos 40 en el cambio.

## Listo para lo que sigue

- 009: anular devuelve lo de `movimiento_id`; `otro` no tiene. La lista muestra `nombre` y, si es por kilo, los gramos de `cantidad`.
- 010 y 012: nada nuevo. 012 escribe «0.571 kg de Papa amarilla».
- 014: `forma_cambiada` ya va en los dos sentidos; la frase de la 007 sirve al revés: «Se vendió por kilo cuando ya se vendía por unidad…».
- 015: lo vendido sin costo es la suma de importes con `costo` vacío, con la frase de `valores.md`. En «más vendidos», kilos y unidades no se comparan: van por soles. «Otro monto» no es un producto.
- 018: nada. 026: una línea de un producto oculto conserva su nombre.
- **Publicación**: el servidor se actualiza antes que la app.

## Riesgos

- **App nueva contra un servidor viejo**: responde 400 a una venta por kilo y la app la da por no aceptada. Solo pasa si se actualiza la app primero; el README lo dirá.
- «Otro monto» sirve para no descontar stock. Se nota al contar, y la 015 dirá cuánto se vendió así.
- ¿Se usan «¼» y «100 g» como atajos? Es una suposición: se ajusta con una bodega.
- Una balanza que calcula el precio puede redondear distinto. Vale el de la app.

## Checklist de la fábrica

- [x] ¿Acceso nuevo a datos de bodegas? No hay tabla ni ruta nueva; la línea amplía una que lleva costos: CA-7 y CA-11.
- [x] ¿Sin internet? Funciona igual: CA-28.
- [x] ¿Dinero? Céntimos y gramos enteros, vectores y CO-01 a CO-04: CA-1 a CA-3.
- [x] ¿Espera algo de afuera? Nada nuevo.
- [x] ¿Texto de una persona? Ninguno: «Otro monto» no pide nombre.
- [x] ¿Secretos? No.
- [x] ¿Datos en la dirección? No: la hoja no es una ruta.
- [x] ¿Qué crece? Las líneas, con el tope de 200 por venta: CA-13.
- [x] ¿Quien viene de la versión anterior? Base y app de la 006 contra lo nuevo: CA-12. `ventas.db`: CA-24.
- [x] ¿Función con permisos propios? Ninguna nueva; `mover_stock` no cambia.
- [x] ¿Alguien escribe mirando un dato que puede cambiar? El precio y la forma: la venta lleva los suyos y el servidor compara, CA-8. Con la hoja abierta: CA-22.
