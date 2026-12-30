# 04 · Backlog

Estado: **vigente** · 2026-12-22. Revisado por el orquestador: los 84 RF y los 11 RNF tienen spec. El mismo día se agregó la 028, que pidió el usuario.

## Qué verás y cuándo

La app crece en seis etapas. Cada una termina en algo que abres en tu celular, conectado al servidor de tu computadora. Hasta la publicación, todo se prueba con datos inventados.

| Etapa | Al terminar, en tu celular |
| --- | --- |
| 1 · Tu bodega y tus productos | Registras tu bodega, escaneas un producto y ves su precio, cuánto queda y cuánto ganas |
| 2 · Vender y cobrar | Vendes por unidad, por kilo o «2 soles de papa» y cobras, también en modo avión. Con internet, ves las ventas de cada día y anulas una. Las imprimes en tu tiquetera |
| 3 · Fiados | Le fías a una clienta, recibes parte del pago y le recuerdas el resto por WhatsApp |
| 4 · Tu negocio al día | Ves cuánto ganaste hoy, qué se acaba y qué vence; imprimes etiquetas y usas dos celulares |
| 5 · Alquiler y vendedores | Activas una bodega desde tu panel web, y un vendedor vende sin ver tus ganancias |
| 6 · Tus datos | Descargas todo en Excel y puedes borrar tu cuenta |

Pruebas cada etapa cuando quieras: el desarrollo no espera por ti.

## Specs

`*` = la spec cubre solo una parte; el resto está en otra. «P5» = pantalla aprobada 5. ✎ = falta diseñar algo (ver «Pantallas por diseñar»).

| Spec | Etapa | Nivel | Qué entrega | RF | RNF | Depende de | Pantallas |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 002 Registro e ingreso | 1 | A | Una bodega se registra, entra y ve un producto de ejemplo que viene del servidor | 001, 002, 083 | 05, 07*, 09 | 001 | P1, P9 ✎ |
| 003 Ingreso protegido | 1 | A | Bloqueo por PIN errado, cambio de PIN y registro de acciones | 080, 081, 082, 084 | 07*, 11* | 002 | P18 ✎ |
| 004 Productos y códigos | 1 | B | Crear, buscar y escanear; el catálogo queda guardado en el celular | 010, 011*, 012*, 013, 014, 050*, 098 | 01 | 003 | P3, P9, P10, P11 |
| 005 Stock y costo | 1 | A | Llega mercadería, se corrige el stock y se ve la ganancia por unidad | 012*, 016, 017, 044* | — | 004 | P10, P11, P12 ✎ |
| 006 Vender y cobrar | 2 | A | Vender por unidad en efectivo, Yape/Plin o tarjeta | 020, 023*, 024, 025, 051*, 053, 090 | 02, 03, 10* | 005 | P2, P3, P5, P6, P8 ✎ |
| 007 Vender sin señal | 2 | A | Vender sin internet hasta 3 días y ver cuántas ventas faltan enviar | 050*, 051*, 052, 089, 092 | 04 | 006 | ✎ |
| 008 Por kilo y por monto | 2 | A | «2 soles de papa», otro monto y topes | 021, 022, 094, 095 | — | 006 | P2, P4 ✎ |
| 009 Lista y anulación | 2 | A | Ver las ventas y anular una | 026*, 027 | — | 006 | P8 ✎ |
| 028 Tiquetera | 2 | B | Imprimir una venta por Bluetooth, en papel de 58 u 80 mm | 114 a 118 | — | 009 | P8, P18, 26, 27 ✎ |
| 010 Fiar | 3 | A | Crear clientes, corregirlos, fiarles y ver cuánto deben | 023*, 030, 031, 108 | — | 007 | P7, P14, P15 ✎ |
| 011 Pagos de fiados | 3 | A | Recibir y anular pagos; anular una venta fiada | 026*, 032, 093, 096, 097 | — | 009, 010 | P15 ✎ |
| 012 Mensajes por WhatsApp | 3 | C | Enviar el detalle de una venta y recordar una deuda | 028, 033, 113 | — | 011 | P8, P15 ✎ |
| 013 Varios celulares | 4 | A | Uno en Básico, cinco en Negocio; ver y cerrar cualquiera | 085, 086 | — | 003 | ✎ |
| 014 Ventas marcadas | 4 | A | Corrige horas, recibe ventas atrasadas y avisa al dueño de lo raro | 006, 087, 088, 091 | — | 007, 013 | ✎ |
| 015 Resumen y ganancia | 4 | B | Vendido, ganancia, efectivo y más vendidos | 043 | 10* | 011, 014 | P2, P16 |
| 016 Gastos | 4 | C | Anotar gastos y verlos junto al resumen | 044* | — | 015 | P16 ✎ |
| 017 Avisos y compras | 4 | C | Lo que se acaba, lo que vence y la lista de compras | 011*, 040, 041, 042 | — | 005 | P9, P11, P12, P17 ✎ |
| 018 Etiquetas y nombres | 4 | C | PDF de etiquetas y nombres automáticos | 015, 018 | — | 004 | P9, P10, P11, P13, P18 ✎ |
| 019 Fotos | 4 | A | Foto del producto, visible solo para su bodega | 012* | — | 018 | P2, P3, P9, P10, P11 ✎ |
| 020 Panel: activar bodegas | 5 | A | Entras a tu panel, ves las bodegas y las activas | 070, 071, 104, 105 | 11* | 003 | ✎ |
| 021 PIN olvidado | 5 | A | Restableces un PIN y liberas un número ajeno | 003, 072, 073, 106 | — | 020 | ✎ |
| 022 Suscripción | 5 | B | El dueño ve su plan; sin pago, solo ve sus datos | 004, 005* | — | 014, 021 | P18 ✎ |
| 023 Vendedores | 5 | A | Crear y quitar vendedores, que nunca reciben costos; completar lo pagado y anular una compra | 060, 061, 099, 100, 101, 102 | 06, 08 | 013, 015, 020, 021, 022 | P2, P10, P11, P12, P16 ✎ |
| 024 Quién hizo qué | 5 | A | Historial y aviso de anulaciones y bajas de precio | 062, 103 | — | 009, 023 | ✎ |
| 025 Descargar mis datos | 6 | A | Excel con productos, ventas, fiados y gastos | 005*, 007 | — | 011, 016, 022 | P18 ✎ |
| 026 Ocultar y corregir | 6 | A | Ocultar productos y clientes; anonimizar o entregar los datos de un cliente | 107, 109, 110 | — | 011, 025 | P10, P15 ✎ |
| 027 Privacidad y borrar cuenta | 6 | A | Aviso de privacidad y borrado de cuenta desde la app o la web; soltar un número ajeno que ocupa una bodega | 111, 112 | — | 019, 022, 023 | P18 ✎ |

**Casos de oro**: 005, 008 y 009 en la spec 006; 010 en la 007; 001 a 004 en la 008; 006 y 007 en la 011.

### Por qué este orden

- **El esqueleto se partió en 002 y 003.** Juntos no caben en una spec A. El aislamiento y las sesiones nacen en la 002; el registro de acciones, en la 003, antes de la primera escritura de productos. Cada spec anota ahí lo suyo y la 024 solo lo muestra.
- **Vender y la cola se separan, pero no por la señal.** La 006 ya guarda cada venta en el celular, la envía y la acepta una sola vez. Su contrato incluye desde el inicio la hora, el reloj del celular, el total declarado y las marcas. La 007 agrega reintentos, límite de 3 días y cortes; la 014, las ventas atrasadas. Nada se rehace.
- **La 028 va después de la 009**, aunque su número sea mayor: el papel lleva líneas por kilo (008) y se imprime también desde la lista (009). La 010 le agrega el fiado, y decide si lleva el nombre del cliente. La 018 revisa si la misma tiquetera sirve para etiquetas.
- **Stock antes que vender**: cada venta guarda su costo y mueve stock.
- **013 y 014 antes del resumen**: una hora sin corregir pone la venta en otro día.
- **Panel antes que vendedores**: bajar de plan desactiva vendedores.
- **Fotos aparte**, no en la 002 como pedía el ADR 0010: su ruta es nivel A y primero debe haber productos.

### Hallazgos y controles pendientes

- `por_monto` con monto 0: cerrado en la 008. Con monto o precio 0 los dos dicen «sin resultado», y está en los vectores.
- Avisos de `npm audit` → 002, al confirmar Expo SDK 58.
- Controles que la 001 dejó pendientes: todos cerrados. Rutas con identificadores ajenos y mutantes, en la 002; `Costo` fuera de `/dueno/` y stock igual a su libro, en la 005. La 010 sumó la deuda a esa misma comprobación.
- ¿Pide el PIN al abrirse? → 003. Etiquetera real → 018. Cómo instalar la app sin Expo Go: cerrado en la 028. Tiquetera real → `POR-PROBAR.md`. Consulta legal sobre el borrado → 027. Que un contador revise la leyenda del papel de la tiquetera → publicación.

### Lo que la 005 deja listo, y para quién

- **006 y 009**: vender o anular agrega una fila `venta` o `anulacion` al libro, y el stock se mueve solo. El costo de la línea sale de `costo_de`.
- **007**: qué hacer con una venta en cola de un producto que pasó de unidad a kilo.
- **016**: la lista de compras. Anular una pasó a la 023: mueve stock y costo, es nivel A, y la 016 es C. Hasta entonces, una llegada mal escrita se arregla con «Corregir» y «Editar».
- **017**: un producto sin contar no «se acaba».
- **023 · Completar lo pagado**: el dueño escribe lo que costó una llegada que anotó un vendedor.
  - Agrega su fila en `compras` y otra en `costos` con la `version` de esa llegada, para no pisar una compra posterior.
  - Desde ese momento, si el vendedor repite su pedido por mala señal, hoy recibe 409 `ya_guardado` en lugar de 200. La ruta del vendedor no debe mirar si hay compra: además, ese 409 le diría que el dueño ya escribió el costo.
- **023 · Anular una compra**, que la 016 dejó pasar: su fila devuelve el stock, y el costo vuelve al de la compra anterior si ninguna otra lo cambió después. Es dinero: entra en el nivel A de la 023, junto a «Completar lo pagado». Si la 023 no cabe, las dos son su corte natural, como spec aparte.
- **023 · Dejar de ser dueño con un pedido en espera**: hoy el rol se mira antes de pedir el candado de la bodega. Si lo pierde mientras su compra espera, la compra entra y la respuesta trae el costo. Vale igual para `/v1/dueno/pagos/{id}/anulacion`: la anulación de quien ya no es dueño puede entrar.
  - Decisión del equipo: quitar o cambiar un rol toma el mismo candado, y las rutas del dueño miran el rol otra vez ya con el candado. Si ya no lo es, 403 y no se guarda nada.
  - El rol de tienda no puede leer `usuarios`: necesita permiso solo para rol y activo, nunca para `pin_hash`.
  - Hoy no puede pasar: ninguna ruta cambia un rol.
- **023**: la sesión debe decir el rol, para que la app no pida costos.
- **024**: `costo_cambiado` no lleva montos. Una pantalla que los muestre va en `/v1/dueno/`.
- **Publicación**: quien migra debe ser dueño de la base (ADR 0007), y falta un tope de escrituras por bodega.

### Lo que la 006 deja listo, y para quién

- **007**: la cola, su orden y las no aceptadas ya existen. Falta contarlas, decir cuáles están trabadas, los 3 días y el reloj.
  - `ventas.db` conserva sus tablas: lo nuevo va dentro de `datos`.
  - Tres arreglos chicos que salieron de la revisión, con su fila en `HALLAZGOS.md`: la primera lista no espera a la cola, lo que aparece tarde al escanear entra, y «Salir» borra siempre la venta a medias.
- **008**: `lineas` y `pago` son uniones. Los modos nuevos amplían dos `CHECK` y dejan vacío `producto_id`.
- **009**: cada línea dice qué movimiento hizo (`movimiento_id`): anular lo devuelve sin adivinar. `version` y `hora` ordenan la lista; falta su índice. Los 32 KB valen hoy para todo lo que empieza en `/v1/ventas/`: su ruta de anular vuelve a 16.
- **010**: el medio `fiado`, con su cliente, y su pestaña en la barra, que sale de una lista.
- **014**: las marcas ya se guardan y nadie las muestra. Una nueva, como la de vender tras un cierre, se agrega al `CHECK` de `ventas.marcas`.
  - Un celular que se prende con la fecha muy atrasada y se corrige al volver la señal deja la venta en el día en que se creó la bodega, marcada. El límite por sesión lo acerca.
- **015**: `dia`, `costo` y la cuenta de la ganancia, con el redondeo restado una vez. «Hoy vendiste» va donde hoy está «Última venta».
- **023**: con vendedores, cada venta por enviar debe decir quién la hizo: hoy entra a nombre de quien tenga la sesión al enviarla.
- **024**: vender no anota nada en la bitácora: quién, cuándo y desde qué celular están en `ventas`.
- **Publicación**: la versión de la app en cada pedido (ADR 0005), y actualizar siempre primero el servidor.

### Lo que la 007 deja listo, y para quién

- **009**: abrir una venta que sigue en la cola, `enviarConPlazo` para enviarla antes de anular, y sus líneas escritas por `resumenDe`. Los nombres de los medios viven dentro de `por-enviar.tsx`: hay que sacarlos de ahí para no escribirlos dos veces.
- **010**: «Ventas por enviar» no compila hasta darle nombre al medio «Fiado». `cliente_no_existe` se agrega a mano a `DEFINITIVOS`, en `ventas.ts`.
- **Un rechazo nuevo en la cola**: cerrado en la 014. Un código que la app no conoce vale como `venta_invalida`, con su mensaje. Una app anterior a la 014 no lo hace: a esa conviene contestarle con un código que ya conozca.
- **014 · Sesión cerrada con ventas en cola**: la cola queda en el celular. Falta decirlo en «Ingreso».
- **014 · Tres frases para el dueño**, en el plan de la 007, «Listo para lo que sigue»: lo vendido con otra forma y lo que llegó después de contar.
- **014 · El límite que vale**: quien cierra y abre la app en cada venta, con un wifi que no contesta, vende más de 3 días.
- **023**: con vendedores, cada venta por enviar debe decir quién la hizo. «Salir» deja la cola de quien se va, y sale a nombre de quien entre.
- **Publicación**: Android puede preguntar al desinstalar si se conservan los datos (`hasFragileUserData`). Si el servidor cae más de 3 días, nadie puede empezar una venta: va en los controles.

### Lo que la 008 deja listo, y para quién

- **009**: cada línea dice su modo y, si es por kilo, sus gramos en `cantidad`. Anular devuelve lo de `movimiento_id`; «Otro monto» no tiene. La migración 0008 entra sobre una base con ventas de los cuatro modos: comprobado.
- **028**: los importes salen de `importeDe`. El peso solo («0.571 kg») lo escribe `pesoDe`, en `lineas.ts`, que hoy no se puede usar desde fuera: falta exportarla.
- **010**: nada nuevo. Una pesada se fía igual, sin redondeo. La migración 0009 entra después de la 0008: comprobado.
- **012**: escribe «0.571 kg de Papa amarilla» y «Otro monto».
- **014**: `forma_cambiada` va en los dos sentidos: «Se vendió por kilo cuando ya se vendía por unidad…».
- **015**: lo vendido sin costo es la suma de importes con `costo` vacío; su frase está en `valores.md` de la 008. «Otro monto» no es un producto, y kilos y unidades se comparan por soles.
- **018**: nada. **026**: la línea de un producto oculto conserva su nombre.
- **Publicación**: el servidor se actualiza antes que la app. Con un servidor viejo, una venta por kilo recibe 400 y queda como no aceptada; al actualizarlo, «Probar otra vez» la envía.

### Lo que la 009 deja listo, y para quién

- **028**: `verVenta` y `VentaDetalle` traen todo lo que lleva el papel, también si está anulada. Los medios están en `MEDIOS`, en `textos.ts`. `pesoDe` sigue sin exportarse.
- **010**:
  - Con el medio nuevo no compilan `el_detalle` ni `la_lista` en el servidor, ni `devuelve`, `habiaQueDevolver` y `MEDIOS` en la app. **`anular` sí compila, y dejaría la deuda sin corregir**: responde un 409 suyo hasta la 011.
  - Una app anterior muestra «undefined» como medio de una venta fiada en la lista, y al abrirla dice que falta internet: `esPago` rechaza un medio que no conoce.
  - La 0008 lleva un índice más que su contrato, `movimientos_stock_conteos`. La migración 0009 entra después.
- **011**: anular un fiado agrega su fila en `movimientos_cuenta`, en la misma transacción de `anular`. `Dinero`, en `PreguntaAnular.tsx`, pone siempre el total en grande: si no hay que devolver nada, esa pieza cambia.
- **012**: el botón va en «Venta» y en «Venta lista». Una anulada no se envía.
- **014**: una venta marcada también se anula. Le interesa una anulada con `total_distinto`: se devolvió el total del servidor. La no aceptada que ya estaba en las cuentas lleva `enCuentas`: «Venta» muestra la del servidor, pero «Ventas por enviar» todavía pide anotarla en el cuaderno.
- **015**: lo vendido es `suma.vendido`. La ganancia y los más vendidos salen de las mismas ventas, sin las que tienen fila en `anulaciones`, con el índice `ventas_dia`. «Hoy vendiste» reemplaza a «Última venta» y conserva «Ver ventas».
  - Por decidir ahí: el dinero devuelto hoy por una venta de ayer sale de la caja de hoy, no de lo vendido hoy. `anulaciones.en` permite decirlo aparte.
- **022**: en «solo ver» se mira la lista y no se anula.
- **023**: se reconoce una anulación repetida por persona y celular. Con vendedores, si otro la repite desde el mismo celular recibe 409.
- **024**: quién, cuándo y cuánto salen de `anulaciones` y `ventas`, por `/v1/dueno/`. Conviene decir cuánto tiempo pasó entre vender y anular. Anular no anota nada en la bitácora.
- **025**: una columna «Anulada» con su fecha; la venta sigue en el archivo.
- **026**: anular la venta de un producto oculto le devuelve su stock.
- **Quien toque «Productos» o «Ventas por enviar»**: cambiar `gap` por un separador entre filas, como en «Ventas». Con `gap`, la versión web calcula mal una lista larga.
- **Publicación**: el servidor se actualiza antes que la app. Con uno anterior, «Ventas» dice que falta internet.

### Lo que la 028 deja listo, y para quién

- **010**: `Pago` suma `fiado` y `papel.ts` no compila hasta tratarlo, en `comoPago`. Agrega sus renglones y decide si lleva el nombre del cliente.
- **011**: el papel de un pago usa `Renglon`, `aBytes` y la fila; escribe solo su función de renglones. `imprimir` guarda el total de la venta para sus avisos: un pago necesita su propio texto.
- **012**: `VentaDePapel`, de `deEsteCelular` o `delServidor`, trae todo lo que dice el mensaje. No necesita `limpiar`. En «Venta registrada», el recuadro rojo va antes que la nota de la cola, y con los dos la pantalla se aprieta: otro botón ahí se mide a 360×640.
- **018**: `nativo`, `elegida` y la fila sirven igual. Las barras piden una orden nueva (`1D 6B`) y rollo adhesivo; el PDF sigue siendo lo principal.
- **023**: un vendedor imprime igual que el dueño. La tiquetera es del celular, no de la cuenta.
- **Quien cambie una venta ya impresa** llama a `olvidarAviso`, como anular: el «Enviado» de antes ya no vale.
- **Quien toque el módulo**: cambiarlo obliga a instalar la app otra vez, y a decirlo en el README. `TROZO` está en el Kotlin y en `imprimir.ts`: `modulo.test.ts` comprueba el del Kotlin.
- **El archivo de GitHub vence**, a los 90 días si nadie lo cambió ◐. Para tener otro se corre «App para instalar» a mano, en **Actions**.
- **Publicación**: clave propia, fuera del repositorio; `android.package` definitivo, y mirar que `expo-dev-client` no vaya en la app publicada. Desde 2027 Google pide que quien hace una app esté registrado: es una cuenta del usuario y se le pregunta.

### Lo que la 010 deja listo, y para quién

Corregir a un cliente (RF-108) ya está: a la 026 le quedan ocultar, anonimizar y entregar los datos.

- **Quien reciba la copia de un cliente**: `guardarClientes` la muestra en el acto. `recibirCliente` espera a que salgan sus fiados por enviar, para no sumarlos dos veces.
- **011**: su esqueleto ya se rehízo sobre esto. Lo que cambia, en su `plan.md`.
- **012**: el celular ya está limpio. El mensaje usa la deuda del servidor, no la que se ve con fiados por enviar.
- **014**: un fiado de alguien oculto o anonimizado merece su marca. «Hecha tras un cierre» vale igual para un fiado.
- **015**: un fiado cuenta en lo vendido y no en el efectivo. «Resumen» ocupa el lugar libre de la barra.
- **023**: el vendedor no ve el lápiz; el servidor ya le responde 403.
- **024**: quién fió sale de `movimientos_cuenta.usuario_id`.
- **025**: clientes y movimientos; un nombre que empieza en `=` es un ataque del catálogo.
- **026**: `mover_deuda` debe volver a mostrar a un cliente oculto al que se le suma un fiado atrasado. Anonimizar sube `version`, para que llegue a los celulares, y `edicion`: si no, quien tenía abierto «Corregir cliente» devolvería el nombre sin aviso.
- **027**: borrar la bodega se lleva clientes y cuentas. Con 250 000 ventas, 200 000 de ellas fiadas, 4.5 segundos.
- **Publicación**: `log_error_verbosity = terse`, y los respaldos con nombres (`03b`). El servidor se actualiza antes que la app: con uno anterior, un fiado queda como no aceptado.

### Lo que la 011 deja listo, y para quién

- **Quien cambie la consulta `devolver`** (`datos/src/pagos.rs`): los mutantes no tocan SQL. Se le ponen errores a mano y se ve que alguna prueba falle (ADR 0007).
- **012**: «Recordar por WhatsApp» va debajo de «Registrar pago», con `deudaGuardada`. Con un pago sin confirmar no se recuerda. La espera de 600 milisegundos es `useSinApuro`, en `ventas/`.
- **013**: «Salir» y una sesión cerrada olvidan el pago sin confirmar: vive en memoria, en `pendientes`.
- **015**: efectivo recibido = ventas y pagos en efectivo que valen, por el día de Lima de su `hora`. El redondeo de un pago baja la ganancia del día del pago (S5), y puede quitarse sin que se anule su pago: «vale» se mira fila por fila. El índice por día y el pago anulado otro día ya están en su plan.
- **022**: en «solo ver» no se anotan ni se anulan pagos.
- **023**: el vendedor no ve «Anular pago»; el servidor ya le responde 403, igual si el pago no existe.
- **024**: quién recibió, quién anuló, desde qué celular y cuándo salen de `movimientos_cuenta`: `usuario_id`, `dispositivo` y `en`. Conviene avisar de un fiado anulado por un vendedor: borra una deuda.
- **025**: una hoja de fiados con pagos, redondeos y anulados.
- **026**: anular el fiado de un cliente oculto le deja saldo a favor: `mover_deuda` debe volver a mostrarlo. Anonimizar a quien tiene saldo a favor también merece aviso.
- **Publicación**: el servidor se actualiza antes que la app, y pronto la app: la de la 010 muestra un pago como «Se llevó fiado», aunque la deuda está bien.

### Lo que la 012 deja listo, y para quién

- **017**: `abrirWhatsapp(null, texto)` y `BotonWhatsapp` sirven para la lista de compras.
- **023**: un vendedor sin lápiz no puede agregar el celular; su texto debe decir que lo pida.
- **026**: anonimizar quita el celular, y con eso el recordatorio.
- **Publicación**: consultar si el horario restringido para cobrar alcanza a un mensaje de WhatsApp que envía el bodeguero, y revisar los feriados del año: están escritos en `app/src/mensajes/horario.ts`, con Semana Santa hasta 2030.

### Lo que la 013 deja listo, y para quién

- **Quien cambie las consultas de `datos/src/celulares.rs`**: los mutantes no tocan SQL. Se les ponen errores a mano y se ve que alguna prueba falle.
- **Quien escriba con `mb_plataforma` en datos de una bodega** empieza con `con_candado` y va en `en_su_turno`, en `en_turno_de_accesos` si corta un acceso, o en `en_turno_del_panel` si lo pide el administrador. «Qué es un celular abierto» vive en un solo lugar: `abiertos`.
- **014**: `cerrada_en` y `motivo_cierre` dicen desde cuándo contar los 3 días, y el token cerrado prueba quién era. Con eso cambia la frase «Si le faltan ventas por enviar…».
- **020**: activar Básico cierra todos menos el último celular del dueño, en la misma transacción que cambia el plan. Hecho: `dejar_uno`, en `celulares.rs`. No hizo falta permiso para el plan: lo mueve su libro (ADR 0014). Un plan nuevo se agrega en `Plan`: uno que no se conoce da 503.
- **021**: hecho. Usar el código toma el candado, cierra todo y quita `conocido`, en la fila de accesos; crearlo no cambia nada (ADR 0015).
- **021 · Requisito antes de publicar**: hecho. Se entra cerrando los demás celulares en el mismo paso (`cerrar_los_demas`), y la app lo ofrece a quien acaban de sacar. Cierra la fila media de la 013 en `HALLAZGOS.md`.
- **022**: el tope sale de `Plan`.
- **023 · La fila de Ajustes**: un vendedor no la ve. Hoy la vería, y adentro leería «Eso solo lo puede ver el dueño.» con un «Probar de nuevo» que no sirve.
- **023 · Quitar a alguien** cierra sus sesiones en la misma transacción, o al reactivarlo reviven. Quitarlo o cambiarle el rol toma el candado, y `cerrar_celular` vuelve a mirar el rol con él.
- **023 · Celular compartido**: la lista dice de quién es cada uno, y en Básico un vendedor no debe sacar al dueño.
- **023 · «Salir» deja abierto el celular** si antes se perdió la respuesta de un ingreso: cierra solo la sesión de su token. Con vendedores que entran y salen a diario, ocupa lugares.
  - Cerrar también las otras de esa persona en ese celular, con el candado y en su turno.
  - Lo mismo deja quien entra con otra cuenta por un enlace, sin salir antes, y el celular que no pudo guardar la sesión recién abierta.
  - Cuidado: la app envía «Salir» con el token de un ingreso que llegó tarde. Ese no debe cerrar la sesión buena.
- **024**: `celular_cerrado` lleva una sesión en `objeto`: su modelo se busca ahí.
- **Publicación**: una app que no conoce un código de error dice que no hay conexión, aunque el servidor contestó. Antes de publicar, que muestre el `mensaje` que llega. En la cola de ventas ya está: desde la 014 vale como `venta_invalida`. La app de la 012 no lo hace: con la bodega llena no dice por qué no entra.

### Lo que la 014 deja listo, y para quién

- **Quien cambie las consultas de `datos/src/{entregas,marcadas}.rs`**: los mutantes no tocan SQL. Se les ponen errores a mano y se ve que alguna prueba falle.
- **015**: `dia` ya es confiable, y una marcada cuenta como las demás.
- **022**: hecho, de otra forma: no entra a `situar` como un cierre. Tiene su regla, `en_solo_ver`, y su marca; con la sesión abierta, vender recibe `productos` como siempre.
- **023 · Retirar a alguien** cierra sus sesiones con motivo `retirado` y pone `apartada_en` en todas, también en las ya cerradas: así siguen marcando si lo reactivan, y con la hora buena.
- **023 · Quién hizo la venta** ya lo dice el servidor, por celular y hora. Conviene guardar también quién la entregó: una app alterada puede elegir la hora de otro.
- **024**: `ventas.dispositivo` y `sesiones.modelo` dicen de qué celular vino una marcada.
- **026**: un fiado a un cliente oculto o anonimizado merece su marca. Se agrega al `CHECK` y a `Motivo`; una app anterior dice «Revísala: la app no sabe decir por qué. Actualiza la app.»
- **Publicación**: un token cerrado escribe ventas hasta 90 días y cuenta para el tope de escrituras por bodega. El servidor se actualiza antes que la app.

### Lo que la 015 deja listo, y para quién

- **Quien cambie las consultas de `datos/src/resumen.rs`**: los mutantes no tocan SQL. Se les ponen errores a mano y se ve que alguna prueba falle.
- **016**: los gastos se muestran en «Resumen», aparte y sin restar (S7). Al anotar o quitar uno, la app llama a `algoCambio`.
- **Quien cambie las cuentas desde el celular** avisa al resumen: las ventas lo hacen solas, con `suscribirEntradas`; los pagos llaman a `algoCambio`.
- **Quien toque el envío de la cola**: el resumen espera el envío en curso y no empieza otro. Por eso una venta sin respuesta puede salir sumada y por enviar hasta 30 segundos.
- **022**: en «solo ver» el resumen se mira igual.
- **023**: la app ya sirve sin ganancia. Con el rol en la sesión no pedirá primero la ruta del dueño.
  - El resumen ya mira otra vez el rol al tomar su turno, con `Sesion::ya_no_puede`: sirve para las rutas del dueño que escriben. Quien ya está leyendo cuando le cambian el rol termina con lo que vio.
- **025**: las cifras salen de la misma cuenta.
- **026**: un producto oculto sigue en «Lo que más vendiste», y no en «Inicio».
- **Publicación**: el servidor se actualiza antes que la app. Con uno anterior, «Inicio» queda como antes de la 015.

### Lo que la 016 deja listo, y para quién

- **022**: en «solo ver» los gastos y las compras se miran y no se anotan.
- **023**: anular una compra y completar lo pagado. Una compra mal escrita se ve en la lista y no se puede quitar hasta entonces.
- **025**: una hoja de gastos sin los quitados, y el proveedor de cada compra. Un concepto que empieza en `=` es un ataque del catálogo.
- **Publicación**: el servidor se actualiza antes que la app. Con uno anterior, «Resumen» diría que falta internet.

### Lo que la 017 deja listo, y para quién

- **018**: sus cambios en «Producto nuevo» van arriba; el mínimo y la fecha, al final.
- **023**: un vendedor ve los avisos igual que el dueño: no llevan costos.
- **025**: dos columnas más en productos.
- **026**: un producto oculto no avisa ni entra en la lista de compras.
- **Quien ponga algo al lado de un nombre**: que baje de renglón si no entra, como la etiqueta de «Avisos».
- **Publicación**: el servidor se actualiza antes que la app. Con uno anterior, guardar un mínimo o una fecha da error. Una app anterior que edita un producto le borra los dos datos: todos los celulares se actualizan a la vez.

### Lo que la 018 deja listo, y para quién

- **019**: la foto va arriba en «Producto nuevo». Una sola instalación de la app sirve para las dos.
- **023**: un vendedor hace etiquetas igual que el dueño.
- **026**: un producto oculto no sale en «Etiquetas».
- **Quien cargue un módulo nativo nuevo**: con `import()` al usarlo, para que una app ya instalada siga abriendo.
- **Etiquetas en la tiquetera**: no entró. Falta saber si una real encuentra dónde empieza cada adhesivo (orden `1D 6B` y rollo adhesivo).
- **Publicación**: poner `NOMBRES_CONTACTO`, llenar el formulario de uso de Open Food Facts a nombre del usuario, y la consulta legal de `plan.md`, «Licencia». Con muchas bodegas, 12 preguntas por minuto no alcanzan: toca bajar su lista (ADR 0012).

### Lo que la 019 deja listo, y para quién

- **Quien cambie las consultas de `datos/src/fotos.rs`**: los mutantes no tocan SQL. Se les ponen errores a mano y se ve que alguna prueba falle.
- **022**: en «solo ver» las fotos se miran, y no se ponen ni se quitan.
- **023**: un vendedor pone, cambia y quita fotos. Al retirarlo, su sesión cerrada ya no las ve, tampoco si su pedido esperaba en la fila.
- **026**: un producto oculto conserva su foto, que cuenta en el tope de 3 000 y vuelve con él.
- **027**: borrar la bodega en la base y después su carpeta.
  - La orden de mantenimiento borra las carpetas sin bodega y lo que sobra en las demás. Corre fuera del servidor y no ve su fila: que solo toque archivos de más de un día, o borraría una foto que se está poniendo.
  - El aviso de privacidad dice dónde están las fotos y cuándo se borran (`03b`).
- **Publicación · Respaldo**: base y fotos juntas, primero la base y enseguida `FOTOS_CARPETA`. Se restauran también juntas: con una base más vieja que las fotos, el siguiente «poner» borra las que ella no conoce.
- **Publicación · Un solo servidor a la vez**, también al actualizar: se apaga el viejo antes de encender el nuevo (ADR 0013).
- **Publicación · `restart` del servidor**: `docker-compose.yml` no lo tiene. Si el proceso muere, por memoria u otra cosa, nadie lo levanta. También un tope de memoria, para que no se lleve la base.
- **Publicación · El proxy** deja pasar 200 KB por pedido y espera los 10 segundos que puede tardar en subir una foto.
- **Publicación · El disco**: vigilarlo. Con menos de 5 GB libres nadie pone fotos, y los respaldos y registros ocupan el mismo. Más espacio cuesta dinero: se pregunta.
- **Publicación**: el servidor se actualiza antes que la app. Con uno anterior, el producto se guarda y la foto no, y la app dice «Actualiza la app», cuando lo atrasado es el servidor.
- **iPhone**: falta escribir en español el permiso de la galería, `photosPermission` en `app.json`.

### Lo que la 020 deja listo, y para quién

- **Quien cambie las consultas de `datos/src/{suscripcion,administradores}.rs` o la 0017**: los mutantes no tocan SQL. Se les ponen errores a mano y se ve que alguna prueba falle.
- **Quien agregue una ruta al panel**: pide `Administra` y corre en `en_turno_del_panel`, que hace las filas y mira otra vez la sesión. Si cambia una bodega, su función de `datos` recibe `DesdeElPanel` y empieza con `con_candado_del_panel` (021). Si desde el panel no se deshace, va con `con_tope`. Un campo más de una bodega es un cambio de la spec: lo frena una prueba.
- **021**: hecho. «Nunca se activó» es no tener ninguna fila en `pagos_suscripcion`.
- **022**: `Plazo` sirve al dueño y `mb_tienda` ya lee `plan`, `prueba_hasta` y `pago_hasta`. Su migración cambia `mover_suscripcion`: parte de la definitiva, no de la del esqueleto.
- **023**: a Básico se llega por dos lados, `activar` y `deshacer`, y los dos llaman a `dejar_uno`. Los vendedores se quitan **antes**: si el dueño no tiene ningún celular abierto, el que queda puede ser de uno. Las dos preguntas del panel llevan la frase de los vendedores.
- **024**: lo del administrador está en `bitacora_admin`, que ningún rol del servidor lee. Si el dueño debe ver que le cambiaron el plan, sale de `pagos_suscripcion`, sin el usuario.
- **027**: borrar una bodega se lleva sus pagos, y `bitacora_admin` queda. Qué conservar de lo cobrado: consulta legal.
- **Publicación · Dónde se sirve**: `npm run build` en `panel/` da archivos sueltos. Van en la raíz de su propio nombre, y `/v1/` de ese mismo nombre pasa al servidor: la política `connect-src 'self'` no deja llamar a otro, y bajo `/panel/` faltaría `base` en Vite.
- **Publicación · Cabeceras**: el servidor web pone las cuatro de `panel/cabeceras.ts`, también en `index.html` y en los errores, y obliga HTTPS. Se comprueban contra la página publicada: `vite preview` no va a internet.
- **Publicación · Quién llega al panel**: hoy, cualquiera que llegue a la API. Lo más firme es una red privada o una lista de direcciones, y cubre la página **y** `/v1/panel/`: tapar solo la página no protege nada. La API de los celulares sigue abierta. Cómo, es pregunta para el usuario.
- **Publicación · `PROXY_DE_CONFIANZA`** es obligatoria. Sin ella todo internet parece una sola conexión: 10 errores de cualquiera dejan al administrador una hora afuera.
- **Publicación · La orden en el VPS**: `servidor administrador USUARIO`, por SSH, con la clave de los PIN y la de `mb_migra`. Esa segunda clave la recibe solo esa orden y `migrar`; el servidor nunca. En Docker va con `--rm` y `logging: none`: si no, la contraseña queda en su registro mientras exista el contenedor. La cuenta de verdad se crea allá; la de pruebas no se copia.
- **Publicación · Reloj**: sincronizado (NTP) y vigilado. Con más de 30 segundos de error ningún código entra. Si estuvo adelantado y se corrige, se corre la orden otra vez.
- **Publicación · Bitácora**: nadie la mira todavía. `codigo_bloqueado` quiere decir que alguien sabe la contraseña: conviene un aviso. La purga a los 2 años incluye `bitacora_admin`, y falta una para `sesiones_admin`.
- **Más adelante**: quitar a un administrador, y la llave de acceso, que sí resiste una página falsa (ADR 0009).

### Lo que la 021 deja listo, y para quién

- **Quien cambie las consultas de `datos/src/codigos_de_pin.rs` o la 0018**: los mutantes no tocan SQL. Se les ponen errores a mano y se ve que alguna prueba falle.
- **Quien corte accesos con `mb_plataforma`** toma primero el candado de la bodega, después la sesión del panel, si viene de ahí, y los topes al final. Otro orden puede trabarse.
- **022**: restablecer y liberar no miran la suscripción: en «solo ver» también se puede.
- **023 · PIN de un vendedor** (RF-100): el dueño crea el código con la misma tabla, `codigos_de_pin`. «Olvidé mi PIN» debe decirle al vendedor que se lo pida a su dueño. Renovar al administrador borra también esos códigos: el dueño da otro.
- **023 · Bodega liberada con vendedores**: el mensaje de `numero_liberado` habla del dueño del número. Un vendedor necesita otro.
- **023 · Entrar sin salir**: «Crear mi PIN nuevo» se abre también con una cuenta adentro. Si la nueva es otra, la de antes queda abierta en el servidor. Ya está en el `valores.md` de la 023, «Salir».
- **023 · Reactivar**: nadie reactiva a una persona de una bodega liberada (`motivo_cierre` `numero_liberado`): su número ya puede ser de otra.
- **024**: `pin_restablecido` y `celular_cerrado` salen en el historial.
- **027**: una bodega liberada queda sin dueño y con sus datos, también los de sus clientes: es de las primeras por borrar, y nadie puede pedirlo desde la app (`03b`, «Bodegas sin dueño»).
- **Quien active una bodega** mira con el candado que tenga dueño: 409 `bodega_sin_dueno`.
- **Publicación**: poner `CONTACTO_WHATSAPP`, que verá cualquiera. El servidor se actualiza antes que la app.
- **Publicación · Si alguien tomó el panel**: escribir los pasos. Renovar la cuenta corta lo que sigue, no lo que ya pasó: en `bitacora_admin`, con `mb_migra`, se ve a qué bodegas les creó un código (se les da otro) y qué números liberó. Devolver uno liberado es a mano, en la base, y solo si nadie más registró ese número.

### Lo que la 022 deja listo, y para quién

Cierra lo que le dejaron la 009, 011, 013, 014, 015, 016, 019, 020 y 021; la tabla es «Qué se puede en «Solo ver»», en su `valores.md`.

- **Quien agregue una ruta que guarda**: `confirmar` ya la frena en «Solo ver» (ADR 0016). Una prueba pide clasificarla. Si debe seguir, usa `confirmar_aunque_solo_ver` y se decide en su spec. Lo que escribe con `mb_plataforma` no pasa por ahí: se mira a mano.
- **Quien agregue un botón que anota**: se apaga con `NoSeAnota`, donde se apaga sin internet.
- **Quien cambie las consultas de `datos/src/{solo_ver,ventas}.rs` o la 0019**: los mutantes no tocan SQL. Se les ponen errores a mano y se ve que alguna prueba falle.
- **023**:
  - En «Solo ver» no se crea un vendedor; quitarle el acceso o restablecerle el PIN, sí.
  - Un vendedor recibe solo `solo_ver`. Con el rol en la sesión, no ve la fila «Mi plan».
  - La tarjeta de «Solo ver» debe saber desde el ingreso si es el dueño. Hoy lo sabe recién con el 403 de «Mi plan»; mientras tanto, o sin internet, dice lo del dueño.
  - La sesión que queda abierta al crear el PIN de otra cuenta: en «Lo que la 021 deja listo».
  - «Mi plan» suma lo de los vendedores en Negocio y, en Básico, que quedan desactivados.
- **025**: descargar solo lee: sirve en «Solo ver» sin hacer nada, y se ofrece en la tarjeta y en «Mi plan».
- **026**: en «Solo ver» sí se anonimiza y se entregan los datos de un cliente; ocultar, no. Falta la consulta legal sobre corregirlos.
- **027**: borrar la cuenta no mira el plan. Cuánto se guardan los datos de quien no renueva: pregunta al usuario y consulta legal.
- **Publicación · Tiendas**: preguntar al usuario por las reglas de Google Play sobre pagos; quizá haya que quitar el botón de WhatsApp de «Mi plan».
- **Publicación · Reloj**: si el del servidor se adelanta, todas las bodegas quedan en «Solo ver»: vigilarlo.
- **Publicación**: el tope de escrituras de una bodega que sí paga sigue pendiente; el de «Solo ver» ya está. El servidor se actualiza antes que la app.

### Lo que la 023 deja listo, y para quién

Programada entera, con sus dos partes, Vendedores y Compras. Resolvió todo lo marcado «**023**» más arriba; dónde quedó cada cosa, en su `tasks.md`, «Lo que otras specs dejaron para esta».

- **Quien agregue una ruta que guarda** dice quién puede: `escribir_como`. Mira a la persona ya con el candado (ADR 0017). `escribir` queda solo para vender: lo exige una prueba, no el compilador.
- **Quien cambie las consultas de `datos/src/{vendedores,permisos,entregas,compras}.rs`, la 0020 o la 0021**: los mutantes no tocan SQL. Se les ponen errores a mano.
- **Quien tome el candado con `con_candado`** (`mb_plataforma`) no pasa por `escribir_como` ni por «Solo ver»: mira a mano quién pide y si puede.
- **Quien agregue una pantalla o un dato del dueño**: la ruta va en `/v1/dueno/` y en la app se esconde con `esDueno`.
- **Quien lea `costos`**: la base ya esconde los de una compra anulada, pero solo a `mb_tienda`.
- **024**:
  - El nombre sale de `usuarios.nombre`, también el de quien ya no tiene acceso. El dueño no tiene nombre: decir «Tú».
  - `ventas.entrego_id` dice quién envió una venta que hizo otra persona. Desde aquí se guarda; las de antes quedan vacías.
  - En la bitácora: `vendedor_creado`, `vendedor_con_codigo`, `vendedor_quitado`, `compra_completada` y `compra_anulada`.
- **025**: las compras sin las anuladas (`compras_anuladas`), también las de un vendedor, con quién las anotó. Un nombre de vendedor que empieza en `=` es un ataque del catálogo.
- **026**: ocultar y anonimizar, solo el dueño.
- **027**:
  - **Antes de publicar · Un número ajeno ocupado por una bodega** (lo vio A1): alguien lo agrega como vendedor y usa él mismo el código; su dueña ya no puede registrarse. El panel busca también por el número de un vendedor y suelta solo a esa persona, con la prueba de que el número es de quien lo reclama. Hoy no lo encuentra, y «Liberar» saca a toda la bodega y no vale si ya pagó.
  - Un vendedor que quiere irse o borrar sus datos: hoy solo su dueño libera su número. Google Play pide poder borrar la cuenta desde la app.
  - Cuánto se guardan el nombre y el celular de quien ya no trabaja: pregunta al usuario y consulta legal.
- **Publicación**: el servidor se actualiza antes que la app. Una app anterior a la 023 no conoce el rol y a un vendedor le mostraría errores al guardar un producto.
- **Publicación · Migrar con el programa anterior apagado.** Una llegada con costo que él anote sobre la base ya migrada no queda unida a su costo, y al anularla el costo no vuelve. Si pasó, o si se volvió a la versión anterior, se corre otra vez el `UPDATE costos` de la 0021, con sus cuatro `ALTER`. Probado: repetirlo no cambia lo ya unido, y arregla también la que ya se anuló.
- **Corregir el monto de una compra sin anularla** (lo vio A2c de la 023): hoy se anula y se anota otra vez; tras un conteo suma dos veces, y el costo de una compra vieja pasa a ser el de hoy. La app lo avisa. Sin spec: decidir si hace falta cuando haya uso real.

## Qué puede ir en paralelo

Dos a la vez como máximo, con el contrato de ambas ya subido:

- 007 con 008.
- 012 con 013.
- 016 con 017, 018 o 019. Estas tres, entre sí no: cambian «Producto nuevo».
- 024 con 025.

## Pantallas por diseñar

Se diseñan dentro de cada spec, con el estilo aprobado, y quedan marcadas para que el usuario las revise.

| Spec | Pantallas |
| --- | --- |
| 002 | Registro, ingreso; P1 corregida |
| 003 | Celular bloqueado, cambiar PIN; P18 corregida |
| 005 | Corregir stock con motivo; proveedor en P12 |
| 006 | Redondeo y «Otro» en P6 y P8; aviso de stock; «Faltan registrar 2» en P3 y P9 |
| 007 | Ventas por enviar, «Necesita internet», «Conéctate para seguir vendiendo» |
| 008 | Otro monto |
| 009 | Lista de ventas, confirmar anulación |
| 028 | Tiquetera en Ajustes, «Imprimir» en P8 y 26, y el papel |
| 010 | Formulario «Cliente nuevo», que también corrige |
| 011 | Registrar pago, anular pago, saldo a favor |
| 012 | Aviso de horario restringido |
| 013 | Celulares con sesión, tope alcanzado |
| 014 | Ventas marcadas, ventas no aceptadas |
| 016 | Gastos |
| 017 | Vencimiento y mínimo en P11 y P12 |
| 020 | Panel: ingreso, bodegas, bodega, activar |
| 021 | Panel: restablecer PIN, liberar número. App: crear PIN nuevo |
| 022 | Mi plan; avisos y «Solo ver» en Inicio; lo que se apaga en Escanear, Productos, Detalle, Cuenta y Venta |
| 023 | Vendedores, agregar, código y quitar; P10, P11, P12 y P16 sin costos; compra por completar y anular. P2 no cambia: ya no muestra costos |
| 024 | Historial, aviso al abrir |
| 025 | Descargar mis datos |
| 026 | Ocultar y anonimizar cliente; ocultar producto |
| 027 | Aviso de privacidad y borrar cuenta, en app y web |

## Para el final o fuera

- **Publicación**, con specs propias al cerrar la 027: VPS, HTTPS, respaldos, versiones viejas de la app, Google Play, trámites de datos personales, borrado programado a los 30 días, medir de nuevo RNF-03 en el VPS y piloto en bodegas reales.
- **Versión 2.0**: facturación electrónica SUNAT.
- **Después**: iPhone y cobro automático de la suscripción.
