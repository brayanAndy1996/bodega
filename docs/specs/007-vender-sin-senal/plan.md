# 007 · Plan

El servidor, la base, el contrato y `vectores/` no cambian.

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `app/src/productos/catalogo.ts` | Tabla `conexion`; anota cada intento; quita `fallo` con la primera respuesta, antes de enviar la cola |
| `app/src/ventas/permiso.ts` | Nuevo: la regla de 3 días y la del reloj, sin tocar nada más |
| `app/src/ventas/ventas.ts` | `permiso`, más datos en `porEnviar` y `noAceptadas`, `probarOtraVez`, `yaLaAnote` |
| `app/src/productos/useSinInternet.ts` | Nuevo: lo que usan Ajustes y Cambiar PIN; al abrir comprueba, como las hojas |
| `app/src/app/por-enviar.tsx` · `app/src/ventas/` | La pantalla nueva · la tarjeta de bloqueo y las notas, que usan varias |
| `app/src/app/` | `inicio`, `escanear`, `cobrar`, `venta-lista`, `productos`, `ajustes`, `cambiar-pin`, `ingreso`, `registro` |
| `app/src/productos/Formulario.tsx` | Aviso arriba; esperar la cola al pasar a kilo |

**De specs anteriores cambian estas pruebas**, por textos o datos nuevos:

| Archivo | Qué | Tarea |
| --- | --- | --- |
| `ventas/venta-actual.test.ts`, «sin nada, la venta está vacía» | Se suma `permiso` | T1 |
| `ventas/inicio.test.tsx`, CA-28 | El aviso de no aceptadas lleva el monto | T2 |
| `ventas/venta-lista.test.tsx`, `GUARDADA` | El texto nuevo | T2 |
| `productos/tests/pantallas.ts`, `notaSinInternet` | La nota con la fecha de la lista | T2 |
| Las de «Salir» sin internet, en `acceso/` | Si ya se sabe que no hay, está apagado | T2 |

## Contratos (solo dentro de la app)

```ts
// app/src/productos/catalogo.ts · en Catalogo
conexion: Conexion | null            // null: todavía no se sabe
type Conexion = { lista: number | null; contacto: number; visto: number }   // horas del celular, en ms
// app/src/ventas/permiso.ts
type Permiso = { estado: 'puede'; hasta: number | null }   // hasta: solo desde las 48 horas
  | { estado: 'sin_contacto' } | { estado: 'reloj' }
permisoDe(conexion: Conexion | null, sinInternet: boolean, ahora: number): Permiso
// app/src/ventas/ventas.ts
type PorEnviar = { id: string; lineas: Linea[]; pago: Pago; total: Centimos; hora: number; trabada: boolean }
type NoAceptada = Omit<PorEnviar, 'trabada'> & { mensaje: string; anotada: boolean }
// en Ventas: permiso: Permiso; porEnviar: PorEnviar[]; noAceptadas: NoAceptada[]
agregar(producto): … | 'sin_permiso'                       // solo con la venta vacía
probarOtraVez(id: string): Promise<'listo' | 'fallo'>      // nunca lanza. «listo»: ya se probó; con un envío en curso puede salir en ese o en el siguiente. «fallo»: no salió, el celular no pudo guardarlo o ya estaba anotada
yaLaAnote(id: string): Promise<'listo' | 'fallo'>          // «fallo» también si esa venta falta enviar: no puede quedar en el cuaderno y en las cuentas
```

`permiso` se calcula en `revisarVenta`, que ya es el único lugar de las 3 horas, y también con cada cambio del catálogo. `confirmar` y `seguirConLaVenta` no lo miran nunca.

## Valores exactos

**`catalogo.db`** suma `conexion (bodega TEXT PRIMARY KEY, lista INTEGER, contacto INTEGER NOT NULL, visto INTEGER NOT NULL)`, con `CREATE TABLE IF NOT EXISTS`: no hay que migrar. Se va con el catálogo, al salir o al cambiar de bodega. Se escribe una vez por intento de bajada, o dos si sale bien: `contacto` y `visto` al llegar la primera respuesta, `lista` cuando lo bajado ya se ve. Si no se puede escribir, vale lo que hay en memoria.

| Termina un intento de bajada | `lista` | `contacto` | `visto` |
| --- | --- | --- | --- |
| Bien | ahora | ahora | ahora |
| Rechazado, también 503 | igual | ahora | ahora |
| Sin respuesta, o fuera del contrato | igual | igual; si no había, ahora | el mayor entre el que había y ahora |
| El servidor contesta a una venta mientras la lista no baja | igual | ahora | ahora |

**Permiso**, lo primero que se cumpla:

1. El último intento no falló por conexión, o no hay ninguno: puede.
2. Desde `contacto` pasaron 72 horas o más: `sin_contacto`.
3. `visto` − ahora es más de 10 minutos: `reloj`.
4. Puede. Desde las 48 horas, con `hasta` = `contacto` + 72 horas.

**La cola.** «Anotada» se guarda dentro de `datos`, como `"anotada": true`: `ventas.db` conserva sus columnas. «Probar otra vez» pone `rechazo` en `NULL` y empieza un recorrido. `trabada` vive en memoria: la última vez hubo respuesta y no fue de aceptarla ni de rechazarla.

**Cuánto tarda.** 500 ventas a 0.15 a 0.30 segundos por viaje: de 1 minuto 20 a 2 minutos 35, una sola vez. La app se usa mientras tanto. Si se cierra, sigue donde iba.

**Fechas.** Como en la 006: «hoy, 10:42 a. m.», «ayer, 6:40 p. m.», «20 de diciembre, 6:40 p. m.»; el límite usa «hoy» y «mañana». «Llevas 3 días» son días enteros de 24 horas desde el contacto.

## Sin señal, pantalla por pantalla

| Pantalla | Se puede | No se puede, y cómo lo dice |
| --- | --- | --- |
| Inicio, Escanear, Venta actual, Cobrar, Venta lista | Vender | Un código que no está guardado: «Para buscarlo o crearlo necesitas internet.» (ya está) |
| Ventas por enviar | Ver, «Ya la anoté» | «Enviar ahora» y «Probar otra vez» dicen que no hay conexión |
| Productos | Ver y buscar | «+» abre el formulario, que lo dice |
| Detalle | Precio, stock y barras | Costo y ganancia (ya está). Los demás botones abren su hoja, que lo dice |
| Producto nuevo, Editar | Mirar | **Nuevo**: el aviso va arriba, antes de los campos |
| Llegó mercadería, Corregir, Contar | Mirar | «Necesitas internet para guardar.» y botón apagado (ya está) |
| Ajustes | Ver | **Nuevo**: «Salir» apagado, con el motivo en su segunda línea |
| Cambiar mi PIN | — | **Nuevo**: aviso arriba y botón apagado |
| Ingreso, Registro | — | **Nuevo**: frase fija sobre el botón |
| Bienvenida, Celular bloqueado | Ver | Nada: no piden nada nuevo al servidor |

## Pantallas

Con el estilo de 02b, 08b, 09b y 18b. Las dibuja otra persona antes de F2, «por revisar por el usuario». Letra y número: el siguiente libre, porque la 008 dibuja a la vez. Ninguna nota de esta spec va en rojo, salvo las no aceptadas. «Falta enviar 1 venta» y «Faltan enviar 3 ventas».

**Ventas por enviar** (nueva, `/por-enviar`)
- «Volver» y «Ventas por enviar».
- **No aceptadas**, si hay sin anotar, arriba y en rojo: «1 venta de S/ 12.00 no entró a tus cuentas» (o «2 ventas, S/ 30.00, no entraron a tus cuentas») y «Anótala en tu cuaderno.» («Anótalas…»). Cada una: «hoy, 10:42 a. m. · 3 productos», «S/ 12.00 · Efectivo», sus líneas siempre abiertas («3 × Gaseosa 500 ml» y «S/ 9.00»), el mensaje del servidor y dos botones, «Probar otra vez» y «Ya la anoté».
  - «Probar otra vez» dice «Enviando…» mientras tanto, y los dos botones quedan apagados. Si el celular no pudo guardarlo: «Tu celular no pudo guardarlo. Toca otra vez.» Sin red, «Todavía no hay conexión…» sale en la tarjeta de abajo y, si queda otra no aceptada, también arriba, donde se tocó. Si no entra: «Tampoco entró esta vez. Anótala en tu cuaderno y toca «Ya la anoté».»
  - «Ya la anoté» cambia los dos botones por «¿Ya está en tu cuaderno?», «Sí, ya la anoté» y «No». Si no se pudo guardar: «Tu celular no pudo guardarlo. Toca otra vez.»
- **Por enviar**: tarjeta con «Faltan enviar 3 ventas», «S/ 45.50» y «Están guardadas en tu celular. Se envían solas cuando hay internet y la app está abierta.» Botón «Enviar ahora»; mientras envía, «Enviando…».
  - Sin conexión, debajo: «Todavía no hay conexión. Prende los datos o acércate a un wifi.» Si quedaron trabadas: «No todas entraron. La app sigue probando sola.»
  - Filas: «hoy, 10:42 a. m. · 3 productos» y «S/ 17.00 · Yape / Plin». Se toca para ver sus líneas. Trabada: «El servidor todavía no pudo recibirla. La app sigue probando.» De hace 24 horas o más, además: «Avísale a quien te alquila la app.»
  - Al final: «No borres la app ni sus datos: estas ventas se perderían.»
- **Anotadas aparte**, si hay, al final y en gris: «1 venta · S/ 12.00», con sus filas y sin botones.
- Vacía: «No falta enviar ninguna venta.»

**Inicio** · una sola nota de conexión, la primera que se cumpla. Con ventas por enviar se toca y abre la lista.

| Cuándo | Texto |
| --- | --- |
| Bloqueado y con venta a medias | Termina esta venta. Para empezar otra, conéctate a internet. |
| Sin internet desde hace 48 horas o más | Llevas 2 días sin internet. Tienes hasta mañana, 4:15 p. m., para conectarte. Después no podrás empezar otra venta. |
| Sin internet, sin ventas por enviar | la de la 006 |
| Sin internet, con ventas | Sin internet. Puedes seguir vendiendo. / Faltan enviar 3 ventas. |
| Con internet, la más antigua de hace 60 segundos o más | Faltan enviar 120 ventas. Deja la app abierta hasta que terminen. |
| Lo mismo, y todas trabadas | Falta enviar 1 venta. La app sigue probando. |

- La de no aceptadas reemplaza a la de la 006, cuenta solo las sin anotar y se toca: «1 venta de S/ 12.00 no entró a tus cuentas. Toca para verla.» · «2 ventas, S/ 30.00, no entraron a tus cuentas. Toca para verlas.» La del archivo dañado no cambia.
- **Bloqueado y sin venta a medias**: bajo el encabezado, en lugar de todo lo demás, una tarjeta como la de «venta a medias de hace rato». Si hay una de hace rato, primero sale esa pregunta.

| | 3 días | Reloj |
| --- | --- | --- |
| Título | Conéctate para seguir vendiendo | La hora de tu celular cambió |
| Texto | Llevas 3 días sin internet. Tus ventas están guardadas en tu celular. | Está más atrasada que antes. Ponla bien, o conéctate a internet, para seguir vendiendo. Tus ventas están guardadas. |
| Dato | Según tu celular, hoy es 24 de diciembre de 2026, 4:15 p. m. | igual |
| Botones | «Probar de nuevo» | «Arreglar la hora» y «Probar de nuevo» |

- «Probar de nuevo» gira mientras prueba. Si no hay: «Todavía no hay conexión. Prende los datos o acércate a un wifi.» Al conectarse, la tarjeta se va sola.
- «Arreglar la hora» abre la fecha y hora de Android con `Linking.sendIntent('android.settings.DATE_SETTINGS')`; si no se puede, los ajustes de la app con `Linking.openSettings()`. Al volver se revisa sola.
- Debajo de la tarjeta, si hay ventas por enviar, «Faltan enviar 120 ventas», que abre la lista. La barra de abajo sigue.

**Escanear**: bloqueado y sin venta a medias, la misma tarjeta en el lugar de la cámara, que no se enciende. Con venta a medias, igual que siempre. Abierta desde un formulario, no se bloquea.

**Cobrar**: si guardar falla por segunda vez seguida: «Tu celular no puede guardar la venta. Quizá está lleno: borra fotos o videos y toca «Confirmar venta» otra vez. Si no puedes, anótala en tu cuaderno.»

**Venta lista**: «Guardada en tu celular. Se enviará sola cuando haya internet y la app esté abierta.» Desde las 48 horas: «Guardada en tu celular. Tienes hasta mañana, 4:15 p. m., para conectarte.»

**Productos**: «Sin internet. Precios y stock de ayer, 6:40 p. m.» Si no se sabe la fecha, la nota de antes.

**Producto nuevo y Editar**: «Necesitas internet para guardar.» pasa arriba, bajo el encabezado. Al pasar a kilo con ventas por enviar: «Una venta de este producto todavía se está guardando. Espera un momento y toca el botón otra vez.»

**Ajustes**: con ventas por enviar y la misma regla de «Inicio», la tarjeta de la nube dice «Faltan enviar 3 ventas» y «Lo demás ya está guardado en internet. No borres la app ni sus datos hasta que se envíen.», y abre la lista. Si hay no aceptadas, anotadas o no, una fila: «Ventas que no entraron a tus cuentas» y «1 venta · S/ 12.00». Sin internet, «Salir» apagado: «Necesitas internet para salir». Con internet, «Salir» envía 3 segundos como máximo y luego dice lo de la 006.

**Cambiar mi PIN**: arriba, «Necesitas internet para cambiar tu PIN.» **Ingreso**: «Para entrar necesitas internet.» **Registro**: «Para crear tu cuenta necesitas internet.» Estas dos, siempre, en gris y sobre el botón.

## Decisiones y alternativas descartadas

- **`fallo` se quita con la primera respuesta.** Hoy se quita al terminar la cola: con 500 ventas la app diría «Sin internet» dos minutos mientras las envía, y seguiría bloqueada. Los productos bajados sí esperan al final, como en la 006, salvo la primera lista (CA-24). Por lo mismo, el contacto se guarda con esa primera respuesta: si la app muere mientras envía, vale.
- **La cuenta de 3 días va en `catalogo.db`.** Es «desde cuándo tengo esta lista»; sin lista no hay qué vender. En `ventas.db` sobreviviría a la sesión, y el almacén seguro es lento para escribirlo cada 30 segundos.
- **Se guarda la mayor hora vista, no cuánto lleva prendido el celular**: eso pide un paquete nuevo y se pierde al reiniciar.
- **Un reloj del servidor en la respuesta**: descartado. Cambiaría el contrato para algo que el celular ya resuelve.
- **No se distingue «sin internet» de «servidor caído»**: haría falta otro paquete. Los textos dicen «conexión».
- **Enviar de a varias o en paralelo**: descartado. Ahorra unos segundos una vez y rompe el orden.
- **Sin tope de ventas en cola**: 500 es lo que se prueba, no un límite.

## Lo que enseñó la sonda

- **Servidor de hoy, PostgreSQL 16**: una bodega envió 500 ventas de 3 líneas en 3.6 s (7 ms cada una, 17 la peor). Con 20 bodegas enviando 500 a la vez y sin demora de red, otra vendió 103 veces: 25 ms, 73 la peor, ninguna falló. No estorba.
- CO-10 por la ruta: 201 y 201, 900 céntimos, stock −1. Una venta de antes de contar bajó de 40 a 38, y con lo ya guardado se distingue de una normal: la 014 no necesita otra marca.
- **App de hoy, 500 ventas y 2 000 productos**: 501 pedidos, 500 guardadas, 5 a 10 ms por venta en esta máquina. «Sin internet» se quitaba cuando quedaban 0; con el cambio, cuando quedan 499.
- **Prototipo del permiso**, desechado: los límites de CA-9 y CA-14 dan lo escrito; 10 días cerrada y con internet, nunca se bloqueó; una página web no desbloquea y un 503 sí. De 634 pruebas anteriores de catálogo y ventas solo cambia una.
- `Linking.sendIntent` existe en esta versión de React Native. Que abra la hora solo se ve en un celular.

## Listo para lo que sigue

- **008**: las líneas de la lista salen de una sola función: ahí agrega kilo y monto. 010: el medio «Fiado», con su cliente.
- **014**: un código nuevo de rechazo entra solo en «no aceptadas». Al cerrarse la sesión la cola queda en el celular: falta decirlo en Ingreso. Tres frases para el dueño:
  - Kilo: «Se vendió por unidad cuando ya se vendía por kilo. Se cobró, pero no se restó del stock. Cuenta ese producto.»
  - Tarde: «Esta venta de 2 leches se hizo antes de que contaras y llegó después: se restó de lo contado. Si ya las habías descontado, corrige el stock.» Sale de comparar `ventas.hora` y `version` con la última corrección; el conteo con que se crea un producto no cuenta.
- **023**: con vendedores, cada venta por enviar debe decir quién la hizo.
- **Publicación**: Android puede preguntar al desinstalar si se conservan los datos (`hasFragileUserData`).

## Riesgos

- **Desinstalar o «Borrar datos» con ventas por enviar las pierde.** Android no avisa a la app: solo se puede decir antes.
- Si el servidor se cae del todo más de 3 días, nadie puede empezar una venta. Va en los controles de la publicación.
- Quien deja la app cerrada unos días con la hora atrasada vende después más días reales de los 3. El servidor corrige la hora y la marca; la 014 pone el límite que vale.
- Un celular con la fecha muy atrasada que se corrige sin internet se ve como más de 3 días. Se sale conectándose.

## Checklist de la fábrica

- [x] ¿Acceso nuevo a datos de bodegas? No: ninguna ruta ni tabla del servidor.
- [x] ¿Sin internet? Es la spec: CA-16.
- [x] ¿Dinero? Solo sumas de totales ya cobrados, en `calculo/`. CO-10.
- [x] ¿Espera algo de afuera? 10 s por pedido, como hoy, sin que la persona espere. Pasar a kilo: 3 s, CA-22.
- [x] ¿Texto de una persona? Ninguno.
- [x] ¿Secretos? No. `conexion` guarda horas: CA-23.
- [x] ¿Datos en la dirección? `/por-enviar` no recibe ninguno.
- [x] ¿Qué crece? La cola, una fila por venta real. Las no aceptadas quedan para siempre: son raras y es dinero. `conexion`, una fila.
- [x] ¿Quien viene de la versión anterior? CA-23.
- [x] ¿Función con permisos propios? No.
- [x] ¿Alguien escribe mirando un dato que puede cambiar? Pasar a kilo con ventas en camino: CA-22.
