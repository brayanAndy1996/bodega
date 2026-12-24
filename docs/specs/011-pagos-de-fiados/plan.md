# 011 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/src/` | `pagos.rs`, nuevo; `clientes.rs`: el movimiento suma `medio`, `redondeo` y `anulado`; `ventas.rs`: `cliente` al anular; `errores.rs`: 4 códigos más y uno menos (en el esqueleto) |
| `api/crates/dominio/src/pagos.rs` | `monto_de_pago` y `pagar` (firmas en el esqueleto) |
| `api/crates/datos/` | `migrations/0010_pagos.sql` (en el esqueleto); `src/pagos.rs`, nuevo; `clientes.rs`: la cuenta; `hechas.rs`: anular un fiado |
| `api/crates/servidor/src/` | `pagos.rs`, las dos rutas; `clientes.rs`, `hechas.rs`; mensajes en `fallo.rs` (en el esqueleto) |
| `vectores/calculo.json` | 24 casos (en el esqueleto) |
| `cliente/src/acceso.ts` | Los códigos y dos funciones |
| `app/src/calculo/deuda.ts` | Pagar, y el saldo a favor |
| `app/src/clientes/` | `pagos.ts`, nuevo; `HojaPago.tsx`, nuevo; `useClientes.ts`, `useCuenta.ts`, `textos.ts` |
| `app/src/ventas/` | `hechas.ts`, `textos.ts`, `PreguntaAnular.tsx`; `FilaDeCliente.tsx`: el saldo a favor en «Cobrar» y en su hoja |
| `app/src/tiquetera/papel.ts` | El renglón del fiado |
| `app/src/app/` | Nueva: `pagar/[cliente]`. Cambian: `cuenta/[id]`, `fiados`, `cobrar`, `venta-lista`, `ventas/[id]` |

**De specs anteriores cambian estas pruebas.** Ningún monto cambia.

| Qué | Por qué | Tarea |
| --- | --- | --- |
| `dominio/tests/comun/vectores.rs` y las que cuentan casos o reglas | La regla `pago` | T1 |
| `datos`: catálogo de tablas y permisos exactos | Cinco columnas que se pueden agregar | T1 |
| `datos` y `servidor`: fotos de `movimientos_cuenta` al migrar | Cuatro columnas más, vacías | T1 y T2 |
| `datos/tests/base_fiar.rs`, las dos `ca_12_un_fiado_…` · `servidor/tests/base_fiados.rs`, `ca_12_un_fiado_no_se_anula` | Se van: ahora es CA-9 y CA-11 | T1 y T2 |
| `servidor/tests/base_escenarios_010.rs`, `NO_SE_ANULA` · `adversarial_fiar.rs`, su 409 al anular un fiado | Ahora se anula y la deuda baja. Se cambia solo ese paso y lo que sigue de él | T2 |
| `DESCUADRES`, en `datos/tests/comun/clientes.rs` y `hechas.rs` · `VENTAS_QUE_NO_CUADRAN`, en `servidor/tests/comun/mod.rs`, que además nombra `fiado_no_se_anula` | Cae «ninguna venta fiada anulada»; entran los nuevos | T1 y T2 |
| `servidor/tests/base_aislamiento.rs` | Dos rutas sin caso | T2 |
| Las que arman un `MovimientoDeCuenta` o un `DeCuenta` a mano | Tres datos más | T1 a T3 |
| `app/src/calculo/calculo.test.ts` y el servidor simulado | La regla nueva; paga y anula | T3 |
| `servidor-simulado.test.ts`, en `clientes/` · `acceso/tests/{ventas,clientes}.ts` | El simulado contesta `fiado_no_se_anula` y arma movimientos | T3 |
| `ventas/fiado-pantallas.test.tsx` · `tiquetera/fiado.test.tsx` y `papel-fiado.test.ts` | Un fiado sí ofrece «Anular venta»; otro renglón | T4 |

## Contratos

`contrato/esqueleto.patch` se aplica con `git apply --3way` sobre la 010, ya programada. Su OpenAPI es igual a `contrato/openapi.json`.

```ts
// cliente/src/acceso.ts
registrarPago(url, token, clienteId, pagoId, datos: DatosPago): Promise<Resultado<PagoGuardado>>  // comprueba que sean ese pago y ese cliente
anularPago(url, token, pagoId): Promise<Resultado<PagoGuardado>>
// anularVenta: si la venta es fiada, exige que venga su `cliente`. Los dos 409 nuevos traen `cliente`
// app/src/calculo/deuda.ts
paraQuedarEnCero(deuda: Saldo, medio: MedioDeCobro): Centimos      // 0: con ese medio no hay qué cobrar
pagoDe(deuda: Saldo, monto: Centimos, medio: Medio): { redondeo: Centimos; queda: Centimos } | null   // la de los vectores
vueltoDePago(deuda: Saldo, entrega: Centimos): Centimos            // en efectivo: entrega menos paraQuedarEnCero
aFavor(deuda: Saldo): Centimos                                     // 0 si debe
loQueVuelve(movimiento: MovimientoDeCuenta): Centimos              // lo que entregó más su redondeo
// app/src/clientes/pagos.ts · nunca lanzan
type PagoPorAnotar = { id: string; cliente: string; monto: Centimos; medio: MedioDeCobro }
enviarSusFiados(cliente: string): Promise<void>                    // 3 s como máximo entre todos
anotarPago(pago: PagoPorAnotar): Promise<
  | { estado: 'anotado' | 'ya_anulado'; pago: MovimientoDeCuenta; cliente: Cliente }
  | { estado: 'debe_menos' | 'ya_habia'; cliente: Cliente; mensaje: string }
  | { estado: 'fallo'; mensaje: string } | { estado: 'sin_conexion' } | { estado: 'cerrada' }>
pagoEnDuda(cliente: string): PagoPorAnotar | null                  // se pidió y nadie contestó
anularUnPago(id: string): Promise<
  | { estado: 'anulado'; pago: MovimientoDeCuenta; cliente: Cliente }
  | { estado: 'fallo'; mensaje: string } | { estado: 'sin_conexion' } | { estado: 'cerrada' }>
// app/src/clientes/useClientes.ts · en ClienteQueSeVe
deudaGuardada: Saldo                                               // la del servidor: contra ella se paga
// app/src/clientes/useCuenta.ts
refrescar(): void                                                  // la primera página otra vez
// app/src/ventas/hechas.ts · en Anulada
{ estado: 'anulada'; venta: VentaDetalle; cliente?: Cliente }
```

- `anotarPago` y `anularUnPago` hacen todo: piden, y con la respuesta llaman a `guardarClientes`. **No a `recibirCliente`**, de la 010, que espera a que salgan sus fiados por enviar: con uno trabado, la deuda no cambiaría y se cobraría otra vez (CA-24). Lo mismo con el `cliente` de los 409 y el de anular una venta. Si ese fiado ya estaba en el servidor y se perdió su respuesta, se suma dos veces hasta el reenvío, como ya acepta la 010. La pantalla solo muestra. Dos toques hacen un solo pedido.
- `enviarSusFiados` usa `enviarEsta`, de `ventas.ts`, con lo que quede de los 3 segundos.
- El identificador del pago nace al abrir la pantalla. Si hay uno en duda de esa persona, la pantalla abre con ese: mismo identificador, monto y medio. Si se cambia el monto, el 409 `pago_ya_guardado` dice que el primero entró.
- Deja de estar en duda con cualquier respuesta del contrato que no sea 503, o cuando su `id` aparece en la cuenta. Vive en `pendientes`, de `recados.ts`, y se olvida al salir.
- `useCuenta` ya pide la primera página al volver a la pantalla; falta entregar `refrescar`, para anotar y anular. **La lista empieza de nuevo si cambió la `version` del cliente**, no solo si cambió la primera página: anular algo de la tercera no toca la primera, y se vería como si valiera.

**Ojo: esto compila y dice mentira.**
- En `PreguntaAnular`, `Dinero` pone el monto en grande: «Devuelve S/ 17.00» en un fiado es plata que se pierde. T4 lo prueba en cada pantalla.
- `Anulada` no cambia en Rust. Si la ruta no pide el cliente después de anular, la respuesta sale sin `cliente` y nada se queja. T2 lo prueba en 200 y en 201.
- Un `match` de `tipo` con `_ =>` mostraría un redondeo como pago. `TipoDeCuenta::leer`, en `datos/src/clientes.rs`, compila sin conocer `pago`, y ver una cuenta con un pago daría 503. Al leer la cuenta, solo `fiado` y `pago`; otro es un error.

**Un pago en duda manda** (del ataque a la lógica):

- Se guarda uno por cliente y pago. `pagoEnDuda` da el más antiguo; anotar otro no lo borra. Un 422 con otro monto o medio tampoco borra la duda que ya había: el servidor lo contesta sin mirar el identificador. Con el mismo sí: ese pago nunca pudo anotarse.
- «Registrar pago» mira `pagoEnDuda` al abrirse y al volver a ella, y dos toques en el botón de «Cuenta» abren una sola.
- Con el mismo monto en duda, la pantalla no lo valida contra la deuda ni habla de vuelto, aunque la bajada ya traiga la deuda restada: el botón sigue encendido y solo lo repite.
- `cliente` es el `id` de la lista, no el de la dirección, que puede venir en mayúsculas.

## Pantallas

Con el estilo de P15, 06b, 15b, 26 y 26c. Las dibuja otra persona antes de F2 y F3, «por revisar por el usuario», con la letra o el número que siga libre. Todo texto está en `valores.md`. Un monto dentro de una frase no se parte. Un nombre largo ocupa hasta dos renglones; en un botón, uno.

**Cuenta** (15b)
- Debajo de la tarjeta, donde P15 lo tiene, «Registrar pago», verde y lleno. Sin deuda, no sale. Sin internet, apagado y debajo «Necesita internet». «Recordar por WhatsApp» sigue sin salir: es de la 012.
- Saldo a favor: la tarjeta dice «Tiene a favor» y «S/ 10.00» en verde; debajo, «Se descuenta solo en su próximo fiado.»
- Movimientos como en P15: «Pagó en efectivo», la hora, y a la derecha «− S/ 10.00» en verde con «›». Con redondeo, un tercer renglón en gris.
- Anulado, fiado o pago: en gris, el monto tachado y «Anulado». Con lector: «Pago anulado, S/ 10.00».
- Arriba de los movimientos, si toca, la nota del pago sin confirmar; sin internet, antes que todo, o en un celular bajo quedaría detrás de la barra. Al volver de anular un pago, el aviso verde.
- Estados: como P15, con un pago parcial; a favor; con uno pagado con redondeo y uno anulado; pago sin confirmar, sin internet.

**Registrar pago** (nueva, `/pagar/{cliente}`)
- «Volver» y «Registrar pago».
- Tarjeta de una fila: inicial, nombre y, a la derecha, «Te debe» y «S/ 29.50».
- «¿Cómo te paga?»: «Efectivo», «Yape / Plin» y «Tarjeta», en una fila, como 06b en pantallas bajas. «Efectivo» viene elegido, igual que en «Cobrar».
- «¿Cuánto te paga?»: el atajo «Todo: S/ 29.50», de 56 de alto y ancho entero; debajo, «o escribe una parte» y la casilla con «S/» y teclado de números. Tocar uno borra el otro. Cambiar de medio conserva lo escrito y rehace «Todo».
- Resumen en una tarjeta, solo con un monto que sirve: «Redondeo» si hay, y «Quedará debiendo S/ 19.50» o «Quedará en cero».
- Fijos abajo: el aviso, si hay, y el botón. Se ven con el teclado abierto.
- **Al terminar**, la misma pantalla: el visto verde, «Pago anotado», «Sra. Carmen te pagó» y «S/ 10.00» grande; filas «En efectivo», «Redondeo» si hubo, y «Ahora debe S/ 19.50»; «Listo», que vuelve a «Cuenta». Atrás hace lo mismo.
- Estados: recién abierta; todo en efectivo con redondeo (debe 8.57); una parte; de más, con el vuelto; falta enviar un fiado; anotado; sin respuesta; y **a 360×640**, una parte con el teclado abierto.

**Pago** (hoja sobre «Cuenta»)
- «Pago», «X», «S/ 10.00» grande, «En efectivo · ayer, 6:15 p. m.» y su redondeo, si hubo. Abajo del todo, «Anular pago» en texto rojo de 48 de alto.
- **La pregunta** reemplaza el pie: el título, «Vuelven S/ 10.00 a su deuda.» con el monto en grande, el aviso, y los botones como en 26: **«No» ocupa el lugar que tenía «Anular pago»**, verde y lleno; «Sí, anular» encima, con borde rojo. Mientras: «Anulando…», y no se cierra.
- Al terminar se cierra y «Cuenta» muestra el aviso verde.
- Anulado: «Anulado hoy, 11:05 a. m.», tachado y sin botón. Sin internet: el botón apagado y su texto.
- Estados: normal; la pregunta, con redondeo; anulado.

**Venta** (26c): vuelve «Anular venta» debajo de «Imprimir», como en 26b. La pregunta, recién anulada y anulada de antes, con los textos de un fiado; en recién anulada, una fila con lo que debe ahora. Estados: normal; la pregunta, con «Ya te pagó una parte»; recién anulada, a favor; anulada de antes.

**Venta lista** (08f): «Anular venta» abajo, como en 08e. **Cobrar** (07b) y su hoja: «Tiene a favor S/ 10.00» en verde, y lo que quedará. **Fiados** (14b): la fila a favor. Estados: uno de cada una; «Venta lista» también a 360×640 con «Guardada en tu celular…».

## Decisiones y alternativas descartadas

- **Todo en el mismo libro.** Una tabla `pagos` aparte obligaría a dos sumas para saber una deuda, y a mantenerlas iguales.
- **El redondeo es una fila propia** y no parte del pago: al anular el fiado hay que devolver solo esos céntimos, y una fila se devuelve entera o no se devuelve.
- **La anulación lleva la `hora` de lo que anula**: así `ultima_vez` no sube por corregir un error, y `mover_deuda` no necesita saberlo.
- **`mover_deuda` rechaza un pago mayor que la deuda** y una anulación que no cuadra. Es una búsqueda por clave en cada fila, y protege aunque falle la ruta.
- **`dispositivo` en el libro** y no en la bitácora: quién, cuándo, cuánto y desde dónde quedan en un solo lugar para la 024.
- **La cuenta no muestra redondeos ni anulaciones sueltos**: «+ S/ 0.07 · Anulación de redondeo» no se entiende.
- **El pedido no lleva la deuda que se veía.** Si subió, el pago vale igual; si bajó, el 409 trae la de ahora.
- **Un pago no espera en una cola** como las ventas: diría «no debe nada» en un celular mientras el otro todavía cobra.
- **El identificador del cliente va en la ruta de pagar y no en la de anular**: al pagar dice a quién; al anular, el pago ya lo sabe.

## Lo que enseñó la sonda (PostgreSQL 16)

- El prototipo en SQL y una segunda implementación en Python dieron lo mismo en 5 731 operaciones al azar sobre 400 cuentas, sin ningún descuadre. También migrando con un dueño de tablas que no es superusuario: por eso `movimientos_cuenta` suma la regla `libro_de_cuenta`.
- En 20 000 cuentas al azar, solo en Python: ningún saldo a favor pasó de lo pagado y, al anular todo, todas quedaron en 0. Anular dos cosas en otro orden dio distinto en 58 de 16 763, por 9 céntimos como máximo: es aceptado.
- Dos pagos de 15.00 a la vez contra 20.00: uno entró. Veinte iguales a la vez: uno anotó.
- La base rechazó los 20 intentos que se probaron.
- Con 300 000 movimientos, 150 000 de una persona: página de la cuenta, 2 ms; anular su venta más vieja, 0.75 s; su último pago, 0.87 s; en una persona con unos 30, 13 ms. Si un día molesta, basta sumar solo desde la `version` de lo anulado.
- Migrar 200 000 fiados: 0.3 s. Borrar la bodega de 300 000 movimientos y 100 000 ventas: 6.3 s.
- El nombre que PostgreSQL le pone solo a una regla de columna chocó con el de una regla de tabla: por eso `…_con_medio_check`.
- El papel: el mismo programa reproduce los tres del fiado de la 010, y de ahí salen los nuevos.
- El esqueleto se rehízo al cerrar la 010, sobre `1dee9c9`: calza entero y ningún renglón suyo cambió. Con K2 hecho en una copia, clippy de `servidor` está limpio y el OpenAPI sale igual.
- **No se probó la app ni el código Rust de las rutas**: sus contratos son papel, revisados contra el código de la 010.

La consulta que devuelve, en una sola orden, lo anulado y su redondeo:

```sql
WITH anulado AS (SELECT id, cliente_id, version FROM movimientos_cuenta WHERE bodega_id = $1 AND id = $2),
vigentes AS (                                  -- fiados, pagos y redondeos sin su `anulacion`
    SELECT m.*, sum(m.cambio) OVER (ORDER BY m.version) AS queda FROM movimientos_cuenta m … ),
cierre AS (SELECT min(v.version) AS version FROM vigentes v, anulado a WHERE v.version >= a.version AND v.queda <= 0)
INSERT INTO movimientos_cuenta (…) SELECT …, 'anulacion', v.id, -v.cambio, v.hora, …
  FROM vigentes v, anulado a, cierre c
 WHERE v.id = a.id OR v.de_pago = a.id OR (v.tipo = 'redondeo' AND v.version = c.version)
```

**`cierre` va `AS MATERIALIZED`**: sin eso PostgreSQL lo recalcula por cada fila, y anular en una cuenta de 150 000 movimientos toma medio segundo en vez de 15 ms.

**A esa consulta le falta la segunda regla de «Qué redondeo se quita»**, que apareció al escribir las pruebas. De los redondeos que sigan valiendo, en orden de `version`, se devuelven también los que hacen que su suma acumulada pase de los fiados que valen sin el anulado: `sum(-cambio) OVER (ORDER BY version) > fiados`. En 60 000 cuentas al azar, sin ella fallan 26; con ella, ninguna, y al anular todo quedan en 0. En 28 de 89 710 anulaciones quitó algo, y a veces dos.

## Tamaño y corte

Menor que la 010: unas 200 líneas de servidor y, en la app, una pantalla y una hoja. Si se alarga, el corte es anular un pago (su ruta y su hoja), como una A aparte. Anular un fiado no se separa: sin él, un error al fiar no tiene arreglo.

Mutantes: unos 40 en el cambio.

## Listo para lo que sigue

- **012**: «Recordar por WhatsApp» va debajo de «Registrar pago». Usa `deudaGuardada`. Con saldo a favor o sin deuda, no sale. Enviar «Recibí tu pago de…» no lo pide nadie.
- **015**: efectivo recibido = ventas en efectivo que valen, más pagos en efectivo que valen, por el día de Lima de su `hora`. El redondeo de un pago baja la ganancia del día del pago (S5). Decide qué hacer con un pago anulado otro día. Falta un índice por día en `movimientos_cuenta`.
- **022**: en «solo ver» no se anotan ni se anulan pagos.
- **023**: el vendedor no ve «Anular pago»; el servidor ya le responde 403.
- **024**: quién recibió y quién anuló salen de `movimientos_cuenta`: `usuario_id`, `dispositivo` y `en`. Conviene avisar al dueño de un fiado anulado por un vendedor: borra una deuda.
- **025**: una hoja de fiados con pagos, redondeos y anulados.
- **026**: anular el fiado de un cliente oculto le deja saldo a favor: `mover_deuda` debe volver a mostrarlo. Anonimizar a quien tiene saldo a favor también merece aviso.

## Riesgos

- **Anotar menos de lo que el cliente entregó**, o nada, no lo ve la app. El cliente tiene su cuaderno; la 012 le deja un mensaje.
- **Anular un fiado de verdad para perdonarle la deuda a un amigo** es posible. Queda quién y cuándo, y el dueño no lo ve hasta la 024.
- Un pago en la cuenta equivocada se arregla en dos pasos: el dueño lo anula y se anota en la otra. Un vendedor solo no puede.
- El saldo a favor de quien no vuelve se queda ahí para siempre. Si en el piloto piden devolverlo, es un tipo de fila más.

## Checklist de la fábrica

- [x] ¿Acceso nuevo a datos de bodegas? Sí, dos rutas: CA-7, CA-13 y su caso en aislamiento.
- [x] ¿Sin internet? No funciona y lo dice antes: CA-23.
- [x] ¿Dinero? Céntimos enteros, vectores, CO-06 y CO-07: CA-1 a CA-3, CA-9 y CA-10.
- [x] ¿Espera algo de afuera? Base: 503 en 3 s, CA-18. Turno: 5 s. App: 10 s por pedido y 3 s para la cola, CA-22.
- [x] ¿Texto de una persona? Ninguno: no hay motivo ni nota.
- [x] ¿Secretos? No. Datos personales sí: CA-17 y CA-31.
- [x] ¿Datos en la dirección? Solo el identificador del cliente: CA-30.
- [x] ¿Qué crece? Hasta 2 filas por pago y otras tantas al anularlo. Repetidos y rechazados, nada.
- [x] ¿Quien viene de la versión anterior? Base: CA-18. Celular: CA-31.
- [x] ¿Función con permisos propios? `mover_deuda` cambia: se comprueba otra vez que nadie la ejecuta ni la engancha, CA-13.
- [x] ¿Alguien escribe mirando un dato que puede cambiar? El pago: decide el servidor con el candado, CA-5 y CA-6.
