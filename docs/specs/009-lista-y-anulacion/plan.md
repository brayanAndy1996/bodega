# 009 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/src/` | `ventas.rs`: lista, detalle y anulación; `errores.rs`: 2 códigos (en el esqueleto) |
| `api/crates/dominio/src/dia.rs` | Leer un día que exista (firma en el esqueleto) |
| `api/crates/datos/` | `migrations/0008_anulaciones.sql` y los tipos (en el esqueleto); `src/hechas.rs` |
| `api/crates/servidor/src/` | `hechas.rs`, las tres rutas; mensajes en `fallo.rs` y el tope de 32 KB solo para vender en `lib.rs` (en el esqueleto) |
| `cliente/src/acceso.ts` | 2 códigos, `ventasDelDia`, `verVenta`, `anularVenta` |
| `app/src/ventas/hechas.ts` · `useVentasDelDia.ts` | Nuevos: abrir y anular una venta · páginas y días |
| `app/src/ventas/` | `ventas.ts` (`ultima`), `textos.ts` (días, dinero por devolver, avisos), `PreguntaAnular.tsx` |
| `app/src/app/ventas/index.tsx` · `ventas/[id].tsx` | «Ventas» y «Venta», nuevas |
| `app/src/app/` | `inicio`, `venta-lista` |

**De specs anteriores cambian estas pruebas.** La lista de Rust sale de la sonda. Las que ponían una fila `anulacion` suelta como «algo que no cuenta» ya no pueden: usan una venta de verdad (desde la 008 también por kilo) o una corrección `cambio_de_forma`, que deja sin contar.

| Archivo | Qué | Tarea |
| --- | --- | --- |
| `datos/tests/base_catalogo.rs` | La tabla nueva en `TIENDA`: fallan sus tres pruebas | T1 |
| `datos/tests/base_migracion.rs` · `ca_13_…_005…` | La foto del libro tiene una columna más, vacía | T1 |
| `datos/tests/adversarial_permisos.rs` · `los_permisos_son_exactamente_estos` | La tabla nueva (lo vio la sonda de la 010) | T1 |
| `datos/tests/base_migracion.rs` y `servidor/tests/base_por_kilo.rs` · `ca_12_migrar…006` | La foto del libro, igual que arriba | T1 y T2 |
| `datos/tests/base_stock.rs` · `ca_25_vender_y_anular_no_cuentan` | Anulaciones sueltas | T1 |
| `datos/tests/base_ventas.rs` · `ca_09_cada_descuadre…`, `ca_31_solo_se_corrige…` | Lo mismo; `DESCUADRES` en `comun/ventas.rs` | T1 |
| `servidor/tests/base_aislamiento.rs` | Tres rutas sin caso; y en `ca_08_una_ruta_o_un_identificador_nuevos…`, el ejemplo de ruta nueva es justo `GET /v1/ventas/{venta_id}`: usa otro | T2 |
| `servidor/tests/base_stock.rs` · `ca_25_sin_contar` | Anulaciones sueltas | T2 |
| `servidor/tests/base_ventas.rs` · `ca_09_cada_descuadre…`, `ca_13_migrar…`, `ca_31_lo_que_llega…` | Lo mismo; `VENTAS_QUE_NO_CUADRAN` en `comun` | T2 |
| `servidor/tests/base_escenarios_005.rs` · `se_va_por_kilo` | Vende por la ruta | T2 |
| `servidor/tests/costos.rs` · `ca_10_…`, `ca_15_un_costo_sembrado…` | Las rutas nuevas también usan `Pago` y `Producto` | T2 |
| `app/src/acceso/tests/ventas.ts` | El servidor simulado lista y anula | T3 |
| `app/src/ventas/venta-lista.test.tsx` · `inicio.test.tsx` | El botón «Anular venta»; la tarjeta que se toca | T4 |

## Contratos

`contrato/esqueleto.patch` se aplica con `git apply --3way` sobre la 008. Su OpenAPI es igual a `contrato/openapi.json`. Vender no cambia.

```ts
// cliente/src/acceso.ts
ventasDelDia(url, token, pagina: { dia?: string; despuesDe?: string }): Promise<Resultado<VentasDelDia>>
verVenta(url, token, id): Promise<Resultado<VentaDetalle>>
anularVenta(url, token, id, hora: number): Promise<Resultado<VentaAnulada>>   // comprueba que sea la de `id`
// app/src/ventas/hechas.ts · nunca lanzan
type Abierta =
  | { estado: 'guardada'; venta: VentaDetalle }
  | { estado: 'por_enviar'; venta: PorEnviar } | { estado: 'no_aceptada'; venta: NoAceptada }
  | { estado: 'no_existe'; mensaje: string } | { estado: 'sin_conexion' } | { estado: 'cerrada' }
abrirVenta(id: string): Promise<Abierta>            // si está en la cola, primero la envía: 3 s como máximo
anular(id: string): Promise<
  | { estado: 'anulada'; venta: VentaDetalle }
  | { estado: 'ya_anulada' | 'fallo'; mensaje: string } | { estado: 'sin_conexion' } | { estado: 'cerrada' }>
// app/src/ventas/useVentasDelDia.ts
useVentasDelDia(): { pagina: VentasDelDia | null; ventas: VentaDeLista[]; estado: 'cargando' | 'lista' | 'sin_conexion';
  masFallo: boolean;   // falló traer la página siguiente; `estado` no cambia por eso
  irA(dia: string): void; traerMas(): void; refrescar(): void }
// app/src/ventas/ventas.ts · en Ventas
ultima: { id?: string; anulada?: true; total: Centimos; vuelto: Centimos; hora: number } | null
marcarAnulada(id: string): void                     // solo si es la última
```

- `anular` hace todo: pide, guarda los productos en el catálogo y llama a `marcarAnulada`. La pantalla solo muestra.
- Dos toques en «Sí, anular» hacen un solo pedido a la vez.
- La app no suma dinero: totales y sumas vienen del servidor.
- Una respuesta tardía de otro día o de otra cuenta se descarta.

- En `textos.ts`: `devuelve(venta)`, `habiaQueDevolver(venta)` y `nombreDelDia(dia, hoy)` dan `string`; `avisosAlPreguntar(venta)` y `avisosAlTerminar(venta)`, `string[]`.
- Un enlace que no es un identificador da `no_existe` con «Esa venta no está en tus cuentas.», sin pedir nada. Un 503 al abrir o al listar es `sin_conexion`.
- Con varios productos: «Se contaron A y B después de esta venta. Cuando anules, revisa cuánto queda.» y «Revisa cuánto queda de A y B: se contaron después de esta venta.»
- En la pregunta, «ayer» sale del reloj del celular, porque el detalle no trae `hoy`; no decide nada. De otro año: «… el 20 de diciembre de 2025.»
- `abrirVenta` llama a `marcarAnulada` si la venta llega anulada: así «Última venta» se pone al día aunque la app haya muerto al anular.

## Pantallas

Con el estilo de 02b, 08b, 09b y 24. Las dibuja otra persona antes de F2, «por revisar por el usuario», con el número o la letra que siga libre. Un monto dentro de una frase no se parte. Los textos de la pregunta y de cada caso están en `valores.md`, «Mensajes».

**Ventas** (nueva, `/ventas`)
- «Volver» y «Ventas».
- Selector de día: «‹», «Hoy» y «›», de 48 o más. Va en una sola pieza al centro: si no, «‹» se confunde con «Volver». Con lector: «Día anterior con ventas» y «Día siguiente». Dice «Hoy», «Ayer» o «20 de diciembre»; de otro año, «20 de diciembre de 2025». Sin nada a un lado, ese botón se apaga.
- Tarjeta de la suma: «Vendiste», «S/ 18.50» grande y «2 ventas». Con anuladas, en gris: «1 anulada de S/ 2.30, no suma» o «3 anuladas, S/ 40.00, no suman».
- Con ventas por enviar de este celular, nota verde: «Falta enviar 1 venta. No está en esta suma.» o «Faltan enviar 3 ventas. No están en esta suma.» Se toca y abre «Ventas por enviar».
- Filas, de la más nueva a la más antigua: «Leche Gloria 400 g y 3 más» en un renglón que se corta; debajo, «10:42 a. m. · Efectivo»; a la derecha, «S/ 17.00» y «›». Medios: «Efectivo», «Yape / Plin», «Tarjeta». Tocar abre «Venta».
- **Anulada**: en gris, el monto tachado y la palabra «Anulada» en lugar de la hora de su derecha. Con lector: «Venta anulada, S/ 2.30, 10:40 a. m.».
- Al llegar al final trae más; abajo gira. Si falla: «No se pudieron traer más. Toca para probar otra vez.»
- Cargando, sin ventas y sin internet, como 09b, con los textos de `valores.md` y «Probar de nuevo».
- Estados por dibujar: hoy con 4 ventas, una anulada; otro día con la nota de por enviar; sin internet; día sin ventas.

**Venta** (nueva, `/ventas/{id}`)
- «Volver» y «Venta». Debajo, «hoy, 10:42 a. m.».
- Tarjeta con el total: «Cobraste» y «S/ 17.00».
- Líneas como en «Ventas por enviar»: «3 × Gaseosa 500 ml», «0.571 kg · Papa amarilla», «Otro monto», y su importe.
- Filas de 08b: «Suma» y «Redondeo − S/ 0.07» si lo hubo; «Pagó en efectivo S/ 20.00» y «Vuelto S/ 3.00» si alcanza; «Pagó con Yape o Plin»; «Pagó con tarjeta».
- Pie: «Anular venta», en texto rojo de 48 de alto, solo y abajo del todo, como en P8.
- **La pregunta** reemplaza el pie y sube sobre las líneas: título, el dinero en grande, los avisos y los botones. **«No» ocupa el lugar que tenía «Anular venta»**, en verde y lleno; «Sí, anular» va encima, con borde rojo. Mientras se envía: «Anulando…», y no se puede volver.
- **Recién anulada**: un aviso verde con «Venta anulada» y, grande, lo que hay que devolver; los avisos de stock; «Listo». «Listo» y atrás van a «Ventas», o a «Inicio» si se llegó desde «Venta lista».
- **Anulada de antes**: arriba, en gris, «Anulada hoy, 11:05 a. m.» y «Había que devolver S/ 2.30 en efectivo.» El total, tachado. Sin botón.
- **En la cola** y **no aceptada**: sus líneas y su total desde el celular, el aviso en lugar del botón y «Ver ventas por enviar».
- Estados por dibujar: normal con redondeo; la pregunta en efectivo de hoy; la pregunta con Yape, de ayer y con un producto contado; recién anulada; anulada de antes; por enviar.

**Venta lista** (08b): debajo de «Volver al inicio», «Anular venta» en texto rojo. Abre «Venta» con la pregunta puesta. Sin internet, apagado y debajo «Necesita internet». No aceptada: no sale.

**Inicio** (02b): la tarjeta «Última venta» se toca y abre «Ventas»; abajo a la izquierda dice «Ver ventas ›». Anulada: el monto tachado, «Anulada» en lugar del vuelto. Sin venta de hoy, en su lugar una fila: «Ver ventas» y «›». Cuando la 015 ponga «Hoy vendiste», el enlace queda ahí.

## Decisiones y alternativas descartadas

- **La fila del libro dice cuál devuelve (`anula`), con índice único.** Así la base impide devolver dos veces, aunque falle todo lo demás. Una tabla `anulacion_lineas` diría lo mismo con más filas. Una columna en `ventas` obligaría a dar permiso de cambiarla.
- **La anulación no lleva identificador propio**: su clave es la venta. Persona y celular bastan para saber si es una repetición.
- **`al_anular` viene del servidor.** El celular no sabe si alguien contó después ni qué línea movió stock.
- **`anterior` y `siguiente` en vez de sumar días en la app**: una bodega que cierra los domingos no pasa por listas vacías, y nadie retrocede para siempre.
- **Páginas por la última venta y no por número**: una que entra en medio no corre a las demás.
- **La suma viaja en cada página**: siempre está al día y son 7 milisegundos.
- **La lista no se guarda en el celular.** Serviría para mirar sin internet y poco más; ocuparía espacio y habría que mantenerla al día con las anulaciones de otros.
- **«Última venta» abre la lista y no esa venta**: ahorraría un toque, pero la persona busca «la de la señora de hace rato», que casi nunca es la última.
- **La pregunta va en la pantalla y no en un cuadro de Android**: tiene que decir el dinero en grande, y se prueba.

## Lo que enseñó la sonda (PostgreSQL 16)

- Con las tres rutas y la 008 implementadas en un clon: vender CO-01, 677 g, «Otro monto» y 14 velas sin contar, y anular cada una, dio la tabla «Qué vuelve» entera, también con cambio de forma, ida y vuelta, conteo y llegada en medio. 20 a la vez: un 201 y diecinueve 200. Otro celular: 409. Reenviar la venta anulada: 200 y el stock quieto.
- La base rechazó una segunda anulación, devolver dos veces, una fila suelta, cambiar, borrar y escribir `en`.
- **Con 200 000 ventas, la consulta de los días vecinos leía la bodega entera** si calculaba «hoy» en la misma orden: 54 ms solo ella, y 195 la peor página. Con «hoy» resuelto antes, la peor de 40 páginas tardó 93 ms, sin optimizar y con otras pruebas corriendo. La página sola, 2 ms; la suma de 2 000, 7 ms.
- 2 000 ventas en 40 páginas: cada una una vez. Anular 200 líneas: 43 ms. El detalle de 200 líneas, 20 KB.
- Migrar 200 000 filas del libro y 200 000 ventas: 0.34 s, y ninguna cambió. Borrar una bodega con ventas anuladas se lleva todo.
- El esqueleto calza con HEAD tras la 008, compila y clippy de `servidor` está limpio. De `servidor` y `datos` se corrieron los archivos de prueba de ventas, stock, costos, aislamiento, catálogo y migración; no las pesadas ni las adversariales. `cuerpos.rs` falló porque la ruta nueva aceptaba 32 KB; el esqueleto ya lo corrige, y no se volvió a correr.
- **No se probó la app**: los contratos de `app/` son papel.

## Si llega antes que la 007 o la 008

| Sin | Qué cambia |
| --- | --- |
| 008 | No conviene: comparten `ventas.rs` y la migración. Si pasa, el arquitecto rehace el esqueleto con `LineaVendida` por unidad, la migración toma el 0007 y `LineaGuardada` conserva sus cuatro modos sin usar tres. CA-1, CA-3 y CA-5 se prueban por unidad, y la 008 los completa |
| 007 | Servidor, nada. En la app: la nota de por enviar cuenta pero no se toca; en «Venta», lo que está en la cola muestra sus líneas y su aviso, sin total ni enlace; la función que escribe una línea nace aquí y la 007 la usa. Las 48 y 72 horas no tocan nada: anular ya pide internet |

## Tamaño y corte

Cabe en una spec: el servidor son unas 250 líneas y la app, dos pantallas. Si se alarga, el corte es la lista de otros días (el selector y las páginas) como una C aparte. Anular no se separa del detalle: sin él no se puede decir cuánto devolver.

Mutantes: unos 60 en el cambio.

## Listo para lo que sigue

- **010 y 011**: anular un fiado suma su fila en `movimientos_cuenta`, en la misma transacción de `anular`. El dinero dirá «No devuelvas dinero: se resta de su deuda.» **Ojo con la 010, que va antes**: con el medio nuevo el detalle no compila hasta tratarlo, pero `anular` sí, y dejaría la deuda sin corregir. La 010 responde ahí un 409 suyo hasta que llegue la 011.
- **012**: el botón de WhatsApp va en «Venta» y en «Venta lista»; `VentaDetalle` ya trae todo. Una anulada no se envía.
- **014**: la marca se muestra por una ruta del dueño. Una venta marcada también se anula. Le interesa una anulada con `total_distinto`: se devolvió el total del servidor.
- **015**: vendido es `suma.vendido`; ganancia y más vendidos, las mismas ventas sin fila en `anulaciones`, con el índice `ventas_dia`. **Por decidir ahí**: el efectivo devuelto hoy por una venta de ayer sale de la caja de hoy y no de lo vendido hoy. `anulaciones.en` permite decirlo aparte.
- **022**: en «solo ver» se mira la lista y no se anula.
- **024**: quién, cuándo y cuánto salen de `anulaciones` y `ventas`; va en `/v1/dueno/`. Conviene decir cuánto tiempo pasó entre vender y anular.
- **025**: una columna «Anulada» con su fecha; la venta sigue en el archivo.
- **026**: anular la venta de un producto oculto le devuelve su stock.

## Riesgos

- **Anular para quedarse el dinero** es posible. Queda escrito desde ahora, pero el dueño no lo ve hasta la 024. Hoy cada bodega tiene una sola persona.
- Sin internet, quien devuelve el dinero tiene que acordarse de anular después. La pantalla lo dice; nadie se lo recuerda.
- Si se anula una venta que nunca salió del mostrador y ya se contó, el stock queda de más. Se avisa y se arregla con «Corregir».
- Buscar una venta de hace un mes son muchos toques de «‹». Si pasa seguido, se agrega un calendario.

## Checklist de la fábrica

- [x] ¿Acceso nuevo a datos de bodegas? Sí, una tabla y tres rutas: CA-8 a CA-10 y su caso en aislamiento.
- [x] ¿Sin internet? No funciona y lo dice antes: CA-18.
- [x] ¿Dinero? Céntimos enteros y sumas del servidor. CO-01, CO-02 y CO-05: CA-1, CA-4, CA-5 y CA-16.
- [x] ¿Espera algo de afuera? Base: 503 en 3 s, CA-14. Turno: 5 s. App: 10 s por pedido y 3 s para la cola, CA-17.
- [x] ¿Texto de una persona? Ninguno: no hay motivo.
- [x] ¿Secretos? No. Nada va al registro.
- [x] ¿Datos en la dirección? El identificador de la venta. No anula ni abre la pregunta: CA-25.
- [x] ¿Qué crece? Una fila por venta anulada y una por línea, nunca más que las ventas. Repetidas y rechazadas, nada. La lista en memoria, hasta que se cierra.
- [x] ¿Quien viene de la versión anterior? Base: CA-14. `ventas.db`: CA-24. Contra un servidor viejo, «Ventas» dice que no hay conexión: se actualiza antes el servidor.
- [x] ¿Función con permisos propios? Ninguna nueva; `mover_stock` no cambia.
- [x] ¿Alguien escribe mirando un dato que puede cambiar? Si ya estaba anulada: 409, CA-21. Lo que vuelve se decide con el candado, y la respuesta dice qué pasó de verdad.
