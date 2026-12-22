# 006 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/src/` | nuevo `ventas.rs`; 2 códigos (en el esqueleto) |
| `api/crates/dominio/src/ventas.rs` | importe y cuenta (firmas en el esqueleto) |
| `api/crates/datos/` | `migrations/0006_ventas.sql` y motivo `al_recibir` (en el esqueleto); `src/ventas.rs`; `recibir` en `src/stock.rs` |
| `api/crates/servidor/src/` | nuevo `ventas.rs`; una fila por bodega en `filas.rs`; 32 KB para esta ruta en `lib.rs` |
| `vectores/calculo.json` | regla `venta`, 209 casos (en el esqueleto) |
| `cliente/src/acceso.ts` | `vender` |
| `app/src/calculo/cobro.ts` · `app/src/ventas/` | cuentas, vuelto y billetes · venta actual, archivo, envío y piezas |
| `app/src/app/` | `inicio`, `venta`, `cobrar`, `venta-lista`; cambian `escanear`, `index`, `ingreso`, `registro`, `ajustes`, `corregir/[id]` |
| `app/src/productos/` | `Barra.tsx`; `catalogo.ts` y `useCatalogo.ts` (stock que se ve) |

**De la 005 cambian estos**, por las reglas de «Cambia de la 005» en `valores.md`:

| Archivo | Qué | Tarea |
| --- | --- | --- |
| `datos/tests/base_stock.rs` · `servidor/tests/base_stock.rs` | `ca_06_co_08_con_menos_2_llegan_10…`: contado queda 8; sin contar, 10 | T1 · T2 |
| `servidor/tests/base_escenarios_005.rs` | Simula la venta con una fila suelta en el libro: pasa a vender por la ruta | T2 |
| `app/src/tests/valores-stock.ts` · `calculo/stock.test.ts` | Los casos sin contar en −2, −1 y −500 g dicen «Sin contar» | T3 |
| `app/src/acceso/tests/stock.ts` | El servidor simulado recibe con la regla nueva | T3 |
| `app/src/productos/stock-detalle.test.tsx` · `corregir.test.tsx` · `tests/stock.ts` | Sin contar en −2: «—», sin nota; «· sin contar» en la hoja; sobra `negativoContar` | T4 |
| `datos/src/stock.rs` | `recibir` agrega la corrección | B1 |
| `app/src/calculo/cantidad.ts` | `textoDeStock` mira `contado` primero; lista, escáner y hojas salen de ahí | F1 |
| `app/src/app/producto/[id].tsx` · `corregir/[id].tsx` | El cuadro y su nota; el aviso de `stock_cambiado` | F3 |
| `app/src/calculo/soles.ts` · `productos/textos.ts` | «S/» y la cifra van con un espacio que no corta (`\u00a0`), también en los montos fijos | F1 |
| Las pruebas que comparan textos con montos | Unas 48. Se cambia en un solo lugar: lo esperado se arma con `escribirSoles`, o se lee la pantalla con ese espacio como uno común | T3 · T4 |

## Contratos

`contrato/esqueleto.patch` se aplica con `git apply --3way`. Su OpenAPI es igual a `contrato/openapi.json`.

`PUT /v1/ventas/{venta_id}`, cualquiera de la bodega: `DatosVenta { lineas, pago, total, hora, reloj }` → `VentaGuardada { id, total, productos }`. `lineas` y `pago` son uniones con `modo` y `medio`: la 008 agrega modos y la 010 el medio `fiado` con su cliente, sin cambiar lo que ya hay.

```ts
// cliente/src/acceso.ts
vender(url, token, id, datos: DatosVenta): Promise<Resultado<VentaGuardada> | { estado: 'inesperada' }>
// inesperada: contestó algo fuera del contrato. Las demás funciones siguen dando 'sin_conexion'
// app/src/calculo/cobro.ts
type Medio = 'efectivo' | 'yape_plin' | 'tarjeta'
porUnidad(cantidad: number, precio: Centimos): Centimos
cuentaDe(importes: Centimos[], medio: Medio): { montoExacto: Centimos; redondeo: Centimos; total: Centimos }
vuelto(total: Centimos, pagaCon: Centimos): { tipo: 'vuelto' | 'falta'; monto: Centimos }
billetesPara(total: Centimos): Centimos[]
// app/src/ventas/ventas.ts · todo de la sesión abierta
type Linea = { producto_id: string; nombre: string; precio: Centimos; cantidad: number }
type Ventas = { lineas: Linea[]; ultima: { total: Centimos; vuelto: Centimos; hora: number } | null;
  olvidada: { desde: number; productos: number; total: Centimos } | null;
  porEnviar: { id: string; lineas: Linea[] }[]; noAceptadas: { id: string; mensaje: string }[];
  ilegible: boolean }
verVentas(): Ventas                                      // la misma referencia si nada cambia
suscribirVentas(avisar: () => void): () => void
abrirVentas(sesion: SesionAbierta): Promise<void>
agregar(producto: Producto): 'listo' | 'por_kilo' | 'olvidada' | 'tope_cantidad' | 'tope_lineas' | 'tope_total'
revisarVenta(): void                                     // al volver y al mostrar una pantalla de venta
seguirConLaVenta(): void
cambiarCantidad(productoId: string, cantidad: number): 'listo' | 'tope_cantidad' | 'tope_total'  // 0 quita
usarPrecio(producto: Producto): 'listo' | 'por_kilo' | 'tope_cantidad' | 'tope_total'
vaciar(): void
confirmar(pago: DatosVenta['pago']): Promise<{ id: string } | 'fallo'>
enviarPendientes(): Promise<void>                        // nunca lanza
olvidarVentaActual(): Promise<void>                      // «Salir»: la cola queda
cerrarVentas(): void                                     // sin sesión: deja de enviar y olvida la memoria; el archivo queda
// app/src/ventas/lector.ts
crearLector(ahora: () => number): (codigo: string) => boolean   // ¿cuenta esta lectura?
```

`cuentaDe` devuelve también un total de 0: la pantalla necesita mostrarlo. `guardarEnCatalogo` acepta varios productos.

## Pantallas

Con el estilo de P2, P3, P5, P6 y P8. Las dibuja otra persona antes de F2, marcadas «por revisar por el usuario». Lo que se usa vendiendo queda abajo, al alcance del pulgar. Un monto dentro de una frase no se parte: «S/» y el número van con un espacio que no corta.

**Barra de abajo**: «Inicio», el botón redondo «Escanear» y «Productos». Sale de una lista: la 010 agrega «Fiados» y la 015 «Resumen». Va en Inicio, Productos y Detalle. «Ajustes» pasa a un botón redondo arriba a la derecha de Inicio, donde la 017 pondrá la campana a su lado.

**02b Inicio** (`/inicio`, la primera al entrar)
- Saludo, nombre de la bodega y «Ajustes». Casilla «Buscar por nombre o código».
- «Última venta»: «S/ 17.00 · 10:42 a. m.» y, si hubo, «Vuelto S/ 3.00». Solo si es de hoy en Lima. No se toca. Es el lugar de «Hoy vendiste» (015).
- «Sin código de barras» y «Toca para agregar»: cuadrícula de P2 con los productos por unidad cuyo código creó la app, por nombre. Tocar suma 1 y muestra cuántos van. Sin ninguno, no sale la sección.
- Con texto en la casilla, en vez de lo anterior, las tarjetas de «Productos» con «+». Tocar la tarjeta o el «+» suma 1. Por kilo: «Papa amarilla se vende por kilo. Todavía no se puede vender así desde la app.»
- Con una venta a medias, sobre la barra: «Ver venta · S/ 15.00». Sin ella y sin sección: «Escanea o busca lo que se lleva tu cliente.»
- Notas: «Sin internet. Puedes seguir vendiendo: las ventas se guardan en tu celular.»; «Hay 1 venta que no se pudo guardar en internet. Sigue en tu celular.» (o «Hay 2 ventas que no se pudieron… Siguen…»); y la del archivo dañado. Sin productos, sin lista o bajándola: lo mismo que 09b.
- **Venta a medias de hace rato**: bajo el encabezado, en lugar de todo lo demás, una tarjeta con la pregunta de `valores.md`, «Seguir con esta venta» y «Empezar otra», con el mismo peso: ninguno se toca por costumbre. Al responder se queda en Inicio.
- Sin campana, «Ver resumen», «Otro monto», «Lo más vendido» ni «Ver todos».

**03d Escanear**
- Encabezado, rayo, cámara y permisos de 03b. Con algo en la venta, la cámara mide 250 y lleva dentro «Escribir el número», en lugar de la ayuda.
- Entró: tarjeta verde con ✓, nombre, «S/ 4.50 · quedan 24», «Van 2» y el botón «Quitar uno». Tocar el resto abre el detalle. Debajo, el aviso de stock si toca.
- No existe, de otra tienda, buscando y sin internet: los recuadros de 03b; la venta sigue abajo. «Crear producto» vuelve luego a Escanear, y hay que escanearlo.
- Por kilo: el recuadro con el nombre, «Se vende por kilo. Todavía no se puede vender así desde la app.» y «Ver producto».
- «En esta venta» y «3 productos», con las líneas: la última arriba, «3 × S/ 3.00» y «S/ 9.00». Tocarlas abre «Venta actual».
- Abajo, «Ver venta · S/ 15.00». Con la venta vacía no está. «Escribir el número» queda siempre.
- **Venta a medias de hace rato**: la misma tarjeta, sola, en el lugar de la cámara, que no se enciende. Al responder, se enciende.
- Abierta desde el formulario, igual que antes: el código vuelve a él y no se vende.

**05b Venta actual** (`/venta`)
- «Volver», «Venta actual» y «Vaciar». Líneas en el orden en que entraron: nombre, «S/ 3.00 c/u», «S/ 9.00» y «−», cantidad, «+». La cantidad se toca para escribirla. En 1, el «−» es un tacho: «Quitar».
- Bajo la línea, sus avisos de `valores.md`. Subir un precio: el aviso se toca y lo cambia. Si con ese precio la venta pasa del tope, no cambia y sale el aviso del tope.
- «Agregar otro producto» lleva a Inicio. «Total S/ 15.00» es el monto exacto. Botón «Cobrar», apagado si algo pasó a kilo; encima, qué hay que quitar, porque en un celular bajo esa línea puede no estar a la vista.
- «Vaciar» cambia el pie: «¿Vaciar la venta?», «Sí, vaciar» y «No».
- Si al volver a la app la venta ya es de hace rato, «Venta actual» y «Cobrar» llevan a Inicio, que pregunta.
- Vacía: «Tu venta está vacía.», «Escanea o busca lo que se lleva tu cliente.» y «Escanear».

**06b Cobrar** (`/cobrar`)
- «Total a cobrar S/ 15.00». Con redondeo, encima: «Suma S/ 2.37» y «Redondeo − S/ 0.07».
- «¿Cómo paga?»: «Efectivo» («Calcula el vuelto»), elegido; «Yape / Plin» («Pago con el celular»); «Tarjeta» («Débito o crédito»). Sin «Fiado». Con menos de 750 de alto van los tres en una fila, sin su detalle: los billetes tienen que verse sin desplazar.
- Efectivo: «¿Con cuánto paga?», «Justo», elegido, los billetes de la tabla y «Otro», que abre la casilla «¿Cuánto te da?». Pie: «Vuelto S/ 5.00», «Sin vuelto» o, en rojo, «Falta S/ 3.00», con el botón apagado.
- Yape: sin eso; «Mira en tu Yape o Plin que llegó el pago.» Tarjeta: nada más.
- Total 0 en efectivo: «En efectivo quedaría en S/ 0.00. Cobra con Yape o Plin, o agrega algo más.», botón apagado.
- Botón «Confirmar venta». Mientras guarda no se puede volver.

**08b Venta lista** (`/venta-lista`)
- «Venta registrada». Efectivo: «Dale de vuelto S/ 5.00» o «Sin vuelto». Otro medio: «Cobraste S/ 15.00».
- Filas: «3 productos S/ 15.00»; con redondeo, «Redondeo − S/ 0.07» y «Cobraste S/ 2.30»; «Pagó en efectivo S/ 20.00», «Pagó con Yape o Plin» o «Pagó con tarjeta»; «Hora 10:42 a. m.»
- Si a los 3 segundos no llegó la respuesta, o antes si falló: «Guardada en tu celular. Se enviará sola cuando haya internet.» Desaparece al llegar. No aceptada, en rojo: «El servidor no aceptó esta venta. Anótala aparte.» y su mensaje.
- «Nueva venta» abre la cámara. Debajo, «Volver al inicio». El botón de atrás hace lo mismo. Sin WhatsApp ni «Anular venta».

**Ajustes**: con ventas por enviar, «Salir» primero las envía. Si queda alguna: «Hay ventas que todavía no se enviaron. Si sales, se enviarán cuando vuelvas a entrar con esta cuenta. Toca «Salir» otra vez para salir.»
**10d Detalle**: sin contar es siempre «— / sin contar», en gris y sin nota, y el botón dice «Contar».
**12c y 23**: sin contar, «Vela misionera · sin contar» aunque esté bajo cero.

## Decisiones y alternativas descartadas

- **Una fila por bodega antes de la base, para todo lo que guarda.** Sin ella, lo que escribe una bodega ocupa todas las conexiones esperando su candado y las demás reciben 503. Al principio cubría solo las ventas: el ataque mostró que las llegadas hacían lo mismo. Se descartó dar varios puestos a cada una: la base igual las pasa de una en una.
- **Con el reloj del celular bien, vale su hora**, no la calculada: la calculada suma lo que tarda el pedido.
- **Movimientos y líneas en una sola orden SQL**, enlazados por `movimiento_id`: la 009 anula sin adivinar cuál fue. Un disparador más escondería el cálculo.
- **Al recibir bajo cero, una corrección y no una llegada de 64**: el libro dice lo que pasó, y el costo sale de los 50 que llegaron.
- **«Corregir» espera a las ventas por enviar de ese producto.** Se descartó sumarlas a los dos números: si una ya entró y su respuesta se perdió, se cuenta dos veces y el stock queda mal sin aviso (lo vio R1 de la 005). Una venta que siempre da 503 deja ese producto sin corregir: es raro, y la app lo dice.
- **`confirmar` también revisa** que el total no sea 0 y que en efectivo no falte dinero, aunque la pantalla ya apague el botón.
- **Los fallos se cuentan en memoria**: basta para que las trabadas no vayan primero, y no agrega nada al archivo.
- **`precio_catalogo` se guarda**: después cambia y no habría cómo explicar la marca.
- **El nombre lo pone el servidor**: el celular no envía textos.
- **El stock que se ve se calcula**, no se escribe en el catálogo: así una bajada en medio no lo estropea.
- **El total distinto se registra sin la versión de la app**, que pedía el ADR 0005: aún no viaja. Va con «versiones viejas», en la publicación.

## Lo que enseñó la sonda (PostgreSQL 16)

- La ruta completa funcionó: CO-01 por unidad, CO-09 con 20 envíos a la vez, un stock que baja a −1, las cuatro marcas y borrar una bodega con ventas.
- 3 líneas: 5 ms; 200 líneas: 27 ms, 58 la peor. El cuerpo de 200 no cabía en los 16 KB de hoy.
- Con 100 ventas de 200 líneas a la vez en una bodega, la otra recibía 503 tras 2.6 s y 24 fallaban. Con la fila: ninguna falla, y la otra tarda 7 ms, 113 la peor.
- `mb_tienda` no puede cambiar, borrar ni escribir `recibida_en`; `mb_plataforma` no lee; una hora futura o un redondeo falso los rechaza la base.
- Recibir 50 en −14 sin contar: 50, y repetido, 50. Una llegada sin confirmar no deja nada. 191 carreras de recibir y vender 2, cada pedido tres veces: 94 quedaron en 48 y 97 en 50, ningún descuadre y una sola corrección en cada una. La migración 0006 no cambió: el motivo es texto.
- El recorrido simulado: con las dos más antiguas trabadas y siempre por antigüedad, no llega ninguna otra nunca; si van al final, llegan todas en el segundo.
- El cliente generado distingue los medios: Yape con `paga_con` no compila.
- Expo ya trae el permiso de vibrar, no respalda los archivos de la app en Google, y su SQLite espera al disco en cada venta.

## Tamaño y corte

Cabe en una spec, algo mayor que la 005 por el frontend. Si F2 se alarga, se separa «Inicio» como una D aparte: sin él se vende igual lo que tiene código, y lo demás escribiendo su número. Lo demás no se parte: media venta no se puede probar.

Mutantes: 95 en el cambio. En GitHub la 005 tardó 71 minutos con 182, así que ahora se reparten en tres máquinas y se suman al final (`mutantes.sh 0/3`). Tocar `filas.rs` hace correr también las pruebas lentas. Prueba pesada nueva, solo una: CA-11, unos 4 s.

## Listo para lo que sigue

- 007: pausas crecientes, contar `porEnviar`, decir cuáles están trabadas, 3 días, reloj que retrocede, y lo que hacen las demás pantallas sin señal. No cambia `ventas.db` ni el envío.
- 008: modos `peso`, `monto` y `otro`; quita `NOT NULL` a `producto_id`, amplía dos `CHECK` y agrega «Otro monto» a la cuadrícula. 009: anular es una fila aparte; devuelve lo de `movimiento_id`. Lista por `version` u `hora`, con su índice.
- 010: medio `fiado`, con su cliente. 012 y 009: sus botones en 08b.
- 014: marca `tras_un_cierre`, límites de `hora` por sesión, y las no aceptadas en su pantalla. 015: `dia`, `costo` y la cuenta de ganancia.
- 023: hoy cada bodega tiene una sola persona. Con vendedores, cada venta por enviar debe decir quién la hizo: agregar la persona a `SesionAbierta` y a `cola`.

## Riesgos

- Hasta la 009, una venta equivocada no se anula: el stock se arregla con «Corregir», el dinero no.
- Una venta de otro celular que llega tarde resta de lo recién recibido o contado. La 007 decide si avisa.
- 1 segundo entre dos lecturas del mismo código es una estimación: se ajusta con un celular.
- Desinstalar la app o borrar sus datos pierde lo que falte enviar.

## Checklist de la fábrica

- [x] ¿Acceso nuevo a datos de bodegas? Sí, dos tablas y una ruta: CA-6, CA-10 y su caso en la prueba de aislamiento.
- [x] ¿Sin internet? Se vende igual y se dice: CA-25.
- [x] ¿Dinero? Céntimos, vectores y casos de oro: CA-1 a CA-4.
- [x] ¿Espera algo de afuera? Base: 503 en 3 s. Turno: 5 s. Servidor: 10 s, sin que la persona espere.
- [x] ¿Texto de una persona? Ninguno nuevo.
- [x] ¿Secretos? No. `ventas.db` no guarda el token ni costos.
- [x] ¿Datos en la dirección? No: CA-30.
- [x] ¿Qué crece? Ventas y líneas, una vez por venta real; repetidas y rechazadas, nada. El tope de escrituras por bodega sigue pendiente para la publicación. La cola solo crece sin señal.
- [x] ¿Quien viene de la versión anterior? Base: CA-13. El celular no tiene `ventas.db` y se crea; el catálogo no cambia.
- [x] ¿Función con permisos propios? Ninguna nueva; `mover_stock` no cambia.
- [x] ¿Alguien escribe mirando un dato que puede cambiar? Sí. El precio: la venta lleva el cobrado y el servidor compara. El stock al corregir: espera a que entren las ventas de ese producto, y el servidor compara, CA-27.
