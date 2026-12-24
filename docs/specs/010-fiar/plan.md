# 010 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/src/` | `clientes.rs`, nuevo; `ventas.rs`: `fiado` y `cliente` en la respuesta; `errores.rs`: 5 códigos (en el esqueleto) |
| `api/crates/dominio/src/` | `clientes.rs`: `NombreCliente`; `ventas.rs`: `Medio::Fiado` (en el esqueleto) |
| `api/crates/datos/` | `migrations/0009_fiados.sql` y los tipos (en el esqueleto); `src/clientes.rs`, `ventas.rs`, `hechas.rs` |
| `api/crates/servidor/src/` | `clientes.rs`, las cuatro rutas; `ventas.rs`, `hechas.rs`; mensajes en `fallo.rs` (en el esqueleto) |
| `vectores/calculo.json` | 5 casos (en el esqueleto) |
| `cliente/src/acceso.ts` | 5 códigos y cuatro funciones |
| `app/src/calculo/deuda.ts` | Sumar deudas, con signo |
| `app/src/productos/catalogo.ts` | Guarda y baja también los clientes |
| `app/src/clientes/` | Nuevo: `clientes.ts`, `useClientes.ts`, `useCuenta.ts`, `textos.ts`, `FormularioCliente.tsx` |
| `app/src/ventas/` | Nuevo: `useAQuien.ts`, `AQuien.tsx`, `FilaDeCliente.tsx`, `HojaClientes.tsx` |
| `app/src/ventas/ventas.ts` | `fiado` al confirmar, al enviar y en `ultima` |
| `app/src/tiquetera/papel.ts` | El renglón del fiado |
| `app/src/app/` | Nuevas: `fiados`, `cuenta/[id]`, `cliente/nuevo`, `cliente/[id]`. Cambian: `cobrar`, `venta-lista`, `inicio`, `por-enviar`, `ventas/index`, `ventas/[id]` |
| `app/src/productos/Barra.tsx` · `app/app.json` | La pestaña · `android.allowBackup: false` |

**De specs anteriores cambian estas pruebas.** Salen de correrlas con el prototipo. Ningún monto cambia.

| Archivo | Qué | Tarea |
| --- | --- | --- |
| `dominio/tests/comun/vectores.rs` · `vectores.rs` | No compila sin `Medio::Fiado`; los 5 casos | T1 |
| `datos/tests/comun/ventas.rs` | Lo mismo con `Pago::Fiado`; `DESCUADRES` | T1 |
| `datos/tests/base_catalogo.rs` · `adversarial_permisos.rs`, `los_permisos_son_exactamente_estos` | Las dos tablas nuevas | T1 |
| `datos/tests/base_migracion.rs` · `ca_12_…006…`, `ca_13_…005…` | La foto de `ventas` tiene una columna más, vacía | T1 |
| `servidor/tests/base_por_kilo.rs` · `ca_12_migrar_una_base_de_la_006` | Lo mismo | T2 |
| `servidor/tests/base_aislamiento.rs` | Cuatro rutas sin caso, y `cliente_id` al vender | T2 |
| `servidor/tests/costos.rs` · `ca_10_vender…` | La respuesta suma `cliente` | T2 |
| `servidor/tests/comun/mod.rs` | `VENTAS_QUE_NO_CUADRAN` | T2 |
| `app/src/acceso/tests/ventas.ts` · `ventas/kilo-envio.test.ts` | El servidor simulado fía; un `pago` que no compila | T3 |
| `app/src/calculo/calculo.test.ts` | El medio nuevo en los vectores, y cuántos casos hay | T3 |
| Las de la barra, «Inicio» y «Cobrar» que cuentan secciones o medios | Hay uno más | T4 |

## Contratos

`contrato/esqueleto.patch` se aplica sobre HEAD con el de la 009. Su OpenAPI es igual a `contrato/openapi.json`.

```ts
// cliente/src/acceso.ts · «crearCliente» ya es otra cosa
bajarClientes(url, token, desde?: number): Promise<Resultado<ListaClientes>>
guardarCliente(url, token, id, datos: DatosCliente): Promise<Resultado<Cliente>>
corregirCliente(url, token, id, datos: DatosClienteDueno): Promise<Resultado<Cliente>>
verCuenta(url, token, id, despuesDe?: string): Promise<Resultado<CuentaCliente>>   // comprueba que sea la de `id`
// Resultado 'rechazado' suma `cliente?: Cliente` en los 409 que lo traen
// app/src/calculo/deuda.ts
type Saldo = number & marca                                  // céntimos con signo
saldo(valor: number): Saldo
masFiados(deuda: Saldo, fiados: Centimos[]): Saldo
loQueDebe(deuda: Saldo): Centimos                            // 0 si no debe o tiene a favor
// app/src/productos/catalogo.ts · en Catalogo
clientes: Cliente[];  clientesCompletos: boolean
guardarClientes(token: string, ...clientes: Cliente[]): Promise<void>
// app/src/clientes/useClientes.ts
type ClienteQueSeVe = { id: string; nombre: string; celular: string | null; deuda: Saldo; ultimaVez: number | null
  edicion: number; porEnviar: PorEnviar[] }                  // deuda y ultimaVez ya cuentan lo por enviar
useClientes(): { clientes: ClienteQueSeVe[]; estado: 'cargando' | 'lista' | 'sin_lista'; teDeben: Centimos
  sinInternet: boolean; de(id: string): ClienteQueSeVe | undefined }
// app/src/clientes/clientes.ts · nunca lanzan
paraCobrar(clientes): ClienteQueSeVe[];  paraFiados(clientes): ClienteQueSeVe[]
buscarClientes(clientes, texto: string): ClienteQueSeVe[]    // conserva el orden
parecidoA(datos: DatosCliente, clientes, menos?: string): { cliente; por: 'nombre' | 'celular' } | null
guardarNuevo(id: string, datos: DatosCliente) · corregir(id: string, datos: DatosClienteDueno): Promise<
  | { estado: 'listo'; cliente: Cliente } | { estado: 'ya_estaba' | 'cambiado'; cliente: Cliente; mensaje: string }
  | { estado: 'fallo'; mensaje: string } | { estado: 'sin_conexion' } | { estado: 'cerrada' }>
// app/src/clientes/useCuenta.ts
useCuenta(id: string): { cliente: ClienteQueSeVe | null; movimientos: (MovimientoDeCuenta | { porEnviar: PorEnviar })[]
  estado: 'cargando' | 'lista' | 'sin_conexion' | 'no_existe'; hayMas: boolean; trayendoMas: boolean; masFallo: boolean   // como en useVentasDelDia
  traerMas(): void }
// app/src/ventas/ventas.ts
confirmar(pago)                                              // 'fallo' también si ese cliente no está en la lista
ultima: { …; fiado?: true }
// app/src/productos/recados.ts
elegido?: string;  nombreEscrito?: string                    // entre «Cobrar», su hoja y «Cliente nuevo»
```

- Al enviar, `cliente_no_existe` es definitivo: queda como no aceptada.
- Con 200 o 201, la venta sale de la cola y se llama a `guardarEnCatalogo` y `guardarClientes` en el mismo instante. Una respuesta con otro cliente se trata como la de otra venta.
- El identificador de «Cliente nuevo» nace al abrir la pantalla.
- «Cobrar» deja siempre `nombreEscrito` al abrir «Cliente nuevo», aunque vacío: así sabe que vino de ahí. Sin él, vino de «Fiados».
- En «Fiados», como en el dibujo: primero la nota de sin internet y luego la de por enviar.
- `DatosVenta.pago` es lo que se guarda en la cola: `cliente_id` y nada más.
- Un fiado respondido sin `cliente` es una respuesta rota: se reintenta.
- `parecidoA` no mira espacios de sobra ni cómo se escribió el celular. El cliente de `ya_estaba` entra a la lista.
- Un fiado que se envía con «Cuenta» abierta sigue a la vista. Si alguien elegido deja de estar en la lista, «Cobrar» queda sin nadie elegido: nunca se llega a `confirmar` con él.
- Una página de clientes vacía no vuelve a mover la cola: una venta trabada se prueba una vez por bajada (CA-32 de la 006).

**Ojo: esto compila y dice mentira.** En `venta-lista.tsx`, un medio que no es efectivo ni tarjeta dice «Pagó con Yape o Plin». Lo mismo puede pasar en `datos/src/hechas.rs` si lee el medio con un `_ =>`. T2 y T4 lo prueban.

## Pantallas

Con el estilo de P7, P14, P15, 06b y 11b. Las dibuja otra persona antes de F2 y F3, «por revisar por el usuario», con la letra o el número que siga libre. Todo texto y mensaje está en `valores.md`, «Textos». Un monto dentro de una frase no se parte, ni una hora («6:40 p. m.»). Un nombre largo ocupa hasta dos renglones; en un botón, uno, cortado con «…», y el lector lo dice entero.

**Cobrar, con «Fiado»** (07)
- Cuarto medio: «Fiado», «Se anota en su cuenta», con el cuaderno. Sin redondeo ni vuelto.
- «¿A quién le fías?» y, a la derecha, «+ Cliente nuevo», de 48 de alto.
- Tarjeta con filas de P7: inicial en un círculo, nombre, su deuda y el redondel. Se ven **3 personas, o 2 con menos de 750 de alto o sin internet**, en el orden de `valores.md`. La última fila, si hay más: lupa y «Buscar otro cliente». Si se eligió a otra por ahí, va primero.
- El elegido suma su segundo renglón: «Con esta deberá S/ 29.50».
- Pie: solo el botón. Tocar otro medio y volver conserva a quién se eligió.
- Con menos de 750 de alto, los cuatro medios en una fila, como los tres de 06b.
- Estados por dibujar: Carmen elegida; nadie elegido; sin internet; sin clientes; y **a 360×640**, con Carmen elegida y sin internet a la vez.

**Hoja «¿A quién le fías?»**: sobre «Cobrar», alta. Título, «X», la casilla «Buscar cliente» con el teclado abierto y las mismas filas, sin redondel. Tocar a alguien la cierra y queda elegido. Sin resultado: el texto y «Agregar cliente nuevo», que lleva lo escrito al formulario. Atrás la cierra. Estados: buscando «car» con dos Carmen; sin resultado.

**Cliente nuevo** (`/cliente/nuevo`)
- «Volver» y «Cliente nuevo».
- «¿Cómo se llama?», y debajo, en gris, «Como tú le dices: Sra. Carmen, Don Julio del 302.»
- «Celular (opcional)», con teclado de números; debajo, «Solo si te lo dio.»
- Fijos abajo: el aviso, si hay, con su botón, y «Guardar cliente»; mientras tanto, «Guardando…». Se ven con el teclado abierto.
- Con menos de 750 de alto, las dos ayudas en gris no salen: con el teclado abierto taparían la casilla.
- Sin internet: el aviso arriba y el botón apagado; lo escrito sigue.
- Al guardar: desde «Cobrar», vuelve con esa persona elegida; desde «Fiados», abre su cuenta.
- Estados: vacío; nombre repetido, desde «Cobrar»; sin internet; 360×640 con teclado y un aviso.

**Corregir cliente** (`/cliente/{id}`): la misma, llena, con «Corregir cliente» y «Guardar cambios».

**Venta lista** (08e): en la tarjeta, «Le fiaste a Sra. Carmen» y «S/ 17.00». Filas: «4 productos», «Ahora debe» y «Hora». Los botones de 08e, con tiquetera o sin ella, menos «Anular venta». Estados: con internet; a 360×640 con «Guardada en tu celular…».

**Fiados** (14, `/fiados`)
- Título y «+». Tarjeta del total con el cuaderno, y debajo «3 clientes te deben».
- Las notas de por enviar, que abre «Ventas por enviar», y de sin internet, entre la tarjeta y la casilla.
- «Buscar cliente», «Clientes» y las filas de P14. En rojo lo que debe; «Al día» en verde. Tocar abre «Cuenta».
- Vacía: el texto y «Agregar cliente». Sin lista: el texto y «Probar de nuevo».
- Estados: como P14 con la barra nueva; sin internet y con un fiado por enviar; vacía.

**Cuenta** (15, `/cuenta/{id}`)
- «Volver», «Cuenta» y el lápiz, «Corregir a Sra. Carmen» para el lector.
- Tarjeta de P15. Su celular debajo del nombre, si tiene: «987 654 321».
- **Sin «Registrar pago» ni «Recordar por WhatsApp»**: llegan con la 011 y la 012. La tarjeta de movimientos sube a su lugar.
- «Movimientos»: filas de P15 con «›», que abren «Venta». Lo por enviar, primero y con la palabra en verde. Al final trae más; si falla, como en «Ventas».
- No existe: «Ese cliente no está en tu bodega.» y «Ver mis fiados».
- Estados: como P15 sin sus dos botones; sin internet, con uno por enviar; sin deuda ni movimientos; no existe.

**Barra** (14): «Inicio», «Productos», escanear y «Fiados». Queda libre el lugar de «Resumen» (015), para que escanear no se corra.

**Venta** (26b): «Fiaste» sobre el total, la fila «Fiado a Sra. Carmen» y, donde iba «Anular venta», el texto en gris. **Inicio** (02e): «Fiado» en lugar del vuelto. **Ventas** (25) y **Ventas por enviar** (24): solo el medio.

## Decisiones y alternativas descartadas

- **La deuda la mueve un disparador**, igual que el stock (ADR 0007). Sumarla en la ruta obligaría a la 011 a recordarlo tres veces más.
- **La fila del libro se copia de la venta con una sola orden**, y no con los datos del pedido: cliente, monto y hora no pueden diferir.
- **`cliente_id` también en `ventas`**: hace falta para reconocer una repetida, y la base exige que todo fiado lo tenga.
- **`tipo` admite solo `fiado`.** La 005 dejó `anulacion` permitida antes de tiempo y la 009 tuvo que arreglar pruebas que la usaban suelta.
- **Una lista por `version` y no una ruta que ordene y busque**: sirve sin internet y es el camino ya probado de los productos.
- **En la misma `catalogo.db`** y no en un archivo nuevo: ya se borra en los tres casos en que debe borrarse.
- **La respuesta de vender trae al cliente**: sin él, entre la respuesta y la siguiente bajada la deuda bajaría y volvería a subir.
- **`cliente` no viaja vacío en las demás ventas**: así la respuesta de siempre no cambia ni una letra.
- **`Cliente` escribe a mano su `Debug`**, sin nombre ni celular, y lo que escribe una persona no tiene. Es una regla que comprueba el compilador.
- **Cifrar `catalogo.db`**: descartado por ahora. Pide otra compilación de SQLite y su clave viviría en el mismo celular. Android ya separa los archivos de cada app.
- **Un cliente «sin nombre» para fiar sin internet a alguien nuevo**: descartado. Es lo que S3 dice que no.

## Lo que enseñó la sonda (PostgreSQL 16)

- Con HEAD, el prototipo de la 009 y las cuatro rutas en un clon: todas las tablas de «Crear», «Corregir» y «Vender fiado» dieron lo escrito. 20 iguales a la vez: un 201 y diecinueve 200. 40 distintas desde dos celulares: S/ 40.00 justos. «Siempre cuadra», vacío.
- La base rechazó 17 intentos por SQL, y a `mb_plataforma`, leer las dos tablas: escribir `deuda`, cambiar o borrar el libro, repetir una fila, un `pago`, un cliente de otra bodega, usar `mover_deuda`, una tabla temporal y un fiado redondeado, entre otros.
- Con 200 000 fiados y 5 000 clientes, sin optimizar: página de clientes, 9 ms la peor; de una cuenta de 198 000, 11 ms; fiar, 12 ms.
- **Borrar esa bodega tardaba 26.7 s**, porque por cada cliente se miraban todas las ventas. Con el índice parcial `ventas_cliente`, 4.5 s, con 250 000 ventas.
- Migrar 200 000 ventas: 0.18 s, y ninguna cambió.
- El papel: el prototipo reproduce los cuatro CO-01 de `papel.md`, y de ahí salen los del fiado.
- El esqueleto calza en un clon limpio de `cfdda7e` con el de la 009, compila y clippy de `servidor` está limpio. También calza sobre la 009 programada en su prototipo.
- Con el contrato nuevo, de la app dejan de compilar `cobrar.tsx`, `por-enviar.tsx`, `kilo-envio.test.ts` y `acceso.ts`.
- **No se probó la app**: sus contratos son papel, y ninguna pantalla se midió.

## Tamaño y corte

Es de las grandes, como la 006: unas 300 líneas de servidor y, en la app, cuatro pantallas y una hoja. Cabe porque la lista, el envío, la cola y el disparador copian lo que ya existe. **Si F3 se alarga, el corte es «Cuenta» con su ruta**, como una C aparte: «Fiados» ya dice cuánto debe cada uno. Fiar no se separa de crear clientes ni de la lista guardada.

Mutantes: unos 60 en el cambio.

## Listo para lo que sigue

- **011**: amplía el `CHECK` de `tipo` con `pago`, `redondeo` y `anulacion`; agrega `anula`, `medio` y permiso de escribir `id`, que nace en el celular. `mover_deuda` y `deuda` ya aceptan bajo cero. Quita `Anulada::Fiada`, `fiado_no_se_anula` y su frase de «Siempre cuadra». Un pago sube `ultima_vez`: decide si «Última vez» lo cuenta. «Registrar pago» va en el hueco de «Cuenta».
- **012**: el celular ya está limpio y no se repite en la app. El mensaje necesita la deuda del servidor, no la que se ve con fiados por enviar.
- **014**: un fiado de alguien ya oculto o anonimizado merece su marca. «Hecha tras un cierre» vale igual para un fiado.
- **015**: un fiado cuenta en lo vendido y no en el efectivo. «Resumen» ocupa el lugar libre de la barra.
- **023**: el vendedor no ve el lápiz; el servidor ya le responde 403.
- **024**: quién fió sale de `movimientos_cuenta.usuario_id`.
- **025**: clientes y movimientos; un nombre que empieza en `=` es un ataque del catálogo.
- **026**: queda ocultar, anonimizar y entregar los datos. `mover_deuda` debe volver a mostrar a un cliente oculto al que se le suma un fiado atrasado: con deuda no puede estar oculto (RF-107). Anonimizar cambia `nombre` y `celular` y sube `version`: así llega a los celulares y se borra de ellos. Con `secure_delete`, no quedan en el archivo.
- **027**: borrar la bodega se lleva todo, medido arriba.
- **Publicación**: `log_error_verbosity = terse` importa más ahora: si una regla rechaza una fila, PostgreSQL escribe el nombre en su registro.

## Riesgos

- **Fiarle a la persona equivocada** no tiene arreglo en la app hasta la 011. Con datos inventados no daña a nadie, pero la 011 debe ir enseguida.
- **Antes de usar nombres reales** faltan la 026 y la 027, y la consulta legal que `03b` ya pide.
- Dos celulares que crean a la misma persona a la vez dejan dos cuentas. Se distinguen, pero no se pueden juntar.
- Quien tiene el celular desbloqueado ve los nombres y las deudas. Cerrar esa sesión desde otro es la 013.
- App nueva contra un servidor viejo: un fiado queda como no aceptado. Se actualiza antes el servidor.
- ¿Tres personas a la vista bastan, o siempre hay que buscar? Se ajusta con una bodega.

## Checklist de la fábrica

- [x] ¿Acceso nuevo a datos de bodegas? Sí, dos tablas y cuatro rutas: CA-6, CA-10, CA-13 y su caso en aislamiento.
- [x] ¿Sin internet? Se fía a quien ya está; crear, corregir y los movimientos lo dicen antes: CA-21, CA-24.
- [x] ¿Dinero? Céntimos enteros, vectores y CO-06: CA-1, CA-2, CA-22.
- [x] ¿Espera algo de afuera? Base: 503 en 3 s, CA-15. Turno: 5 s. App: 10 s, y la venta no espera.
- [x] ¿Texto de una persona? El nombre: 40 letras, sin marcas invisibles, CA-7.
- [x] ¿Secretos? No. Datos personales sí: CA-13, CA-26 y CA-27.
- [x] ¿Datos en la dirección? Solo identificadores: CA-29.
- [x] ¿Qué crece? Un cliente por persona escrita a mano, sin tope, como los productos; una fila por fiado. Repetidos y rechazados, nada.
- [x] ¿Quien viene de la versión anterior? Base: CA-15. Celular: CA-33.
- [x] ¿Función con permisos propios? `mover_deuda`: nadie la ejecuta ni la engancha, CA-10.
- [x] ¿Alguien escribe mirando un dato que puede cambiar? Al corregir, `edicion`: CA-7 y CA-25. La deuda que se muestra al fiar puede estar atrasada y no decide nada: S3.
