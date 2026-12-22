# 005 · Stock y costo

Nivel: A · Estado: aprobada (2026-12-22, por el orquestador; ver «Autonomía» en la skill) · Requerimientos: RF-010 (stock), RF-012 (costo y stock), RF-016, RF-017, RF-044 (compras), RF-061 y RNF-06 (en el servidor), RF-062 (anotar), RF-095 (cantidades), HU-05; S7, S8; ADR 0002, 0005, 0006, 0007, 0008

## Objetivo

El bodeguero anota lo que llegó y lo que pagó, corrige lo que no cuadra, y ve cuánto le queda y cuánto gana con cada producto.

## Alcance

- Servidor: libro de stock, costos, compras con proveedor, y rutas aparte para el dueño.
- App: P10, P11 y P12 completas menos foto y etiqueta, «Corregir el stock» (nueva), y el stock en la lista y al escanear. Textos en `plan.md`, «Pantallas».
- Dos controles que la 001 dejó pendientes: costos solo en `/v1/dueno/` y stock igual a su libro.

## Fuera de alcance

- Mover stock al vender o anular: 006 y 009. Aviso al vender sin stock: 006. Mínimo y vencimiento: 017. Lista de compras y anular una: 016. Ver el historial de un producto: 024. Pantallas del vendedor y completar lo pagado de lo que él anotó: 023.

## Nivel de riesgo

1. Dinero o stock: sí, el costo decide la ganancia de cada venta futura.
2. Costos al vendedor: sí, nacen las rutas del dueño.
3. Nadie lo notaría: sí.
4. Combinaciones: sí, dos celulares y pedidos repetidos.

## Criterios de aceptación

Mensajes, topes y tablas exactas: `contrato/valores.md`.

**Costo**

- CA-1: Todos los casos de `vectores/calculo.json`, regla `costo`, dan lo mismo en Rust y en TypeScript. Los que no tienen resultado, según `valores.md`.
- CA-2: 3 gaseosas por S/ 10.00 a S/ 3.50 se guardan como 1000 y 3; se ve «S/ 3.33» y «S/ 0.17», y las tres juntas cuestan S/ 10.00. Toda la tabla «Costo» se cumple en pantalla.
- CA-3: Con costo 3.80 llegan 10 leches por S/ 42.00: el costo pasa a 4.20. Una llegada posterior sin lo pagado no lo cambia.

**Llegadas**

- CA-4: Con 46 panes, recibir 50 por S/ 10.00 da 201, stock 96, una fila en el libro, una en compras y una en costos. Repetirlo da 200 y el stock de ahora, también después de otra llegada. Veinte a la vez: un 201, diecinueve 200 y un solo movimiento.
- CA-5: El mismo identificador con otra cantidad, producto, pago, proveedor o precio da 409 `ya_guardado` y nada cambia.
- CA-6: Dos celulares reciben a la vez 10 y 5 sobre 46: quedan 61. Con stock −2 llegan 10: quedan 8 (CO-08).
- CA-7: Un precio nuevo cambia el producto, sube `edicion` y se anota; se acepta aunque quede bajo el costo. Editar con la `edicion` de antes da 409, salvo que solo se haya movido el stock. Escribir un costo viendo uno que ya no es el de ahora da 409 y sigue valiendo el de la compra.

**Corregir**

- CA-8: Hay 46 y se cuentan 40: 201, movimiento de −6 con su motivo, y bitácora 46 y 40. Repetirlo da 200 aunque el stock ya sea otro.
- CA-9: Si mientras tanto llegaron 5, da 409 `stock_cambiado` con 51 y nada cambia; con `habia` 51 queda en 40. Sin motivo da 201 solo si nadie lo había contado; si ya estaba contado, también en 0, 409 `stock_cambiado`. Dos celulares corrigen a la vez desde 46: un 201 y un 409.

**Producto**

- CA-10: Crear con stock 60 y costo 0.55 deja un movimiento `al_crear` de 60 y su costo, todo o nada. Repetirlo da 200; con stock 50 o sin stock, 409 `producto_cambiado`.
- CA-11: Editar solo el nombre no toca el costo exacto: 1000 entre 12 sigue así aunque se envíe 0.83.
- CA-12: Un producto con 24 unidades y costo pasa a kilo: sin contar, con un movimiento de −24, y sin costo hasta escribirlo. Al volver a unidad reaparece el costo, no el stock. Una llegada en la forma vieja da 409 `forma_cambiada`.
- CA-13: Cantidades, montos y proveedores fuera de `valores.md` dan su 422 en el orden dicho; un decimal, un motivo inventado o un campo de más, 400; un producto ajeno o inexistente, 404. Nada se guarda.

- CA-25: `contado` cumple la tabla «Sin contar». Crear sin stock lo deja en «no»; con 0, en «sí». Vender 2 sin contar da −2 y «no»; anularlo, 0 y «no»; contar 10 da «sí», y venderlos todos, 0 y «sí». Enviar `contado` en un pedido da 400.

**Libro y permisos**

- CA-14: Después de **cada** prueba con base se comprueba que el stock de todo producto es la suma de su libro, en la forma en que se vende hoy, y que `contado` es lo que dice ese libro; hay una prueba de que cada descuadre la hace fallar. `mb_tienda` no puede escribir `stock` ni `contado`, ni cambiar o borrar el libro, los costos y las compras; `mb_plataforma` no los lee.
- CA-15: Un control recorre el contrato: fuera de `/v1/dueno/` nada lleva `Costo`, `costo`, `pagado`, `proveedor` ni `ganancia`; lo detecta si se siembra uno. Un vendedor recibe 403 en toda ruta de `/v1/dueno/`, igual exista o no el producto o su costo. Enviar un costo por la ruta de todos da 400. Por esa ruta sí recibe mercadería y corrige.
- CA-16: Mientras un celular anota 500 llegadas de 500 productos, otro guarda en 1 segundo o menos. Quien baja desde antes recibe los 500, sin faltar ninguno.
- CA-17: Migrar una base de la 004 deja cada producto igual, sin contar y sin costo; las sesiones siguen. Cada acción deja sus filas en la bitácora, y ninguna lleva un costo.

**App**

- CA-18: Cada cantidad escrita da lo de la tabla o su aviso. Debajo se lee en palabras si va por kilo.
- CA-19: Detalle, lista y escáner muestran el stock como la tabla «Cómo se dice», también 0, negativo y sin contar. Un 0 sin contar nunca sale en rojo ni dice «Agotado». Sin costo invita a escribirlo; perdiendo dinero lo dice en rojo y deja guardar.
- CA-20: «Llegó mercadería», «Corregir el stock» y el formulario tienen los textos y estados del plan. Sin internet lo dicen al abrir y el botón está apagado. Tocar dos veces envía uno.
- CA-21: Sin respuesta, cerrar la hoja y volver a abrirla conserva lo escrito y el identificador. Si ya se había guardado, el aviso lo dice en vez de «Listo.» Con `ya_guardado` se ve lo que hay ahora y no se vuelve a sumar.
- CA-22: Si el stock cambia mientras se escribe, la hoja no lo cambia en silencio: el servidor responde 409 y la persona decide. En uno sin contar no se compara con nada ni se pide motivo; si otro celular lo contó antes, la hoja lo dice y entonces lo pide.
- CA-23: Tras anotar, editar y ver costos, ni `catalogo.db` ni `expo-secure-store` contienen un costo, un pago o un proveedor. Tras «Salir», tampoco la memoria.
- CA-24: Un catálogo guardado por la app anterior, sin `stock` ni `contado`, se rehace solo al abrir.

Se mantienen los límites anteriores: aislamiento por rutas, 503 en 3 segundos, tamaños de botón y letra, mutantes en 80 %.

## Ataques que cubre

De `ATAQUES.md`: «Se corrige el stock mientras entra una venta», aquí con una llegada; que la segunda gaseosa deje el stock en −1 lo hace la 006 sobre este libro. De «Vendedores y permisos»: llamar a compras, enviar un costo al editar, revisar lo que recibe y guarda el celular, y que otro entre en el mismo celular. De «Acceso», identificadores ajenos en las rutas nuevas.

## Casos de oro que aplican

CO-05 (costo) y CO-08 (la llegada). CO-02, solo su costo: 677 g cuestan S/ 1.69. Lo demás es de la 006 y la 008.

## Preguntas abiertas

Ninguna.

## Decisiones del equipo (2026-12-22, reversibles)

- **El costo se guarda sin dividir**, y la ganancia que se ve es precio menos costo ya redondeado, para que cuadre a la vista.
- **Si el stock se movió mientras contaban, se pregunta** en vez de adivinar si contaron antes o después.
- **Cambiar entre unidad y kilo lo deja sin contar**, con aviso. Prohibirlo obligaría a crear otro producto, y el código de barras seguiría tomado.
- **Una llegada mal escrita no se anula aquí**: el stock se arregla con «Corregir» y el costo en «Editar». Anular la compra va con su lista, en la 016.
- **El vendedor anota la cantidad y puede cambiar el precio; no escribe lo pagado** (S8).
- «2,500» en kilos son 2 kilos y medio, y se lee en palabras. «medio» no se acepta: el aviso enseña 0.5.
- Lo pagado no puede ser 0. En una promoción de 13 por 12 se anotan los 13 y lo pagado.
- **«Sin contar» lo sabe una columna que solo mueve el libro**, no el celular ni una cuenta en cada consulta. Pedido por el orquestador: decir «Agotado» sería falso.
- El primer conteo no pide motivo: no hay nada que explicar. El servidor lo anota aparte. Las demás correcciones exigen uno de cinco, sin texto libre.
- Una llegada cuenta el producto, aunque ya hubiera algunos sin anotar: la hoja lo recuerda.
- El historial por producto espera a la 024; desde hoy se guarda todo lo que necesita.
- Tras el ataque (A1): al editar el costo, la app dice cuál veía (`costo_visto`). Subir `edicion` con cada compra lo habría resuelto, pero le avisaría al vendedor y chocaría con quien solo cambia el nombre.
