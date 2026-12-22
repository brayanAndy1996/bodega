# 005 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/src/` | nuevo `stock.rs`; `stock` y `contado` en `Producto`, `stock` en `DatosProducto`; 7 códigos (en el esqueleto) |
| `api/crates/dominio/src/stock.rs` | costo de una cantidad, topes y proveedor (firmas en el esqueleto) |
| `api/crates/datos/` | `migrations/0005_stock.sql` (en el esqueleto); `src/stock.rs`, `src/permisos.rs`; cambia `productos.rs` |
| `api/crates/servidor/src/` | nuevo `stock.rs`; `Dueno` en `sesion.rs`; `productos.rs` |
| `vectores/calculo.json` | regla `costo`, 211 casos (en el esqueleto) |
| `cliente/src/acceso.ts` | cuatro funciones |
| `app/src/calculo/` · `app/src/productos/` | `costo.ts`, `cantidad.ts` · formulario, tarjeta, catálogo, hojas |
| `app/src/app/` | `llegada/[id]`, `corregir/[id]`; cambian `producto/[id]`, `editar/[id]`, `escanear` |
| `infra/ci/` | `mutantes.sh`, `pruebas-lentas.txt` |

## Contratos

`contrato/esqueleto.patch` se aplica con `git apply --3way`. Su OpenAPI es igual a `contrato/openapi.json`. Rutas nuevas:

| Ruta | Quién | Responde |
| --- | --- | --- |
| `GET` y `PUT /v1/dueno/productos/{producto_id}` | dueño | `ProductoDueno` |
| `PUT /v1/dueno/llegadas/{llegada_id}` | dueño | `ProductoDueno` |
| `PUT /v1/llegadas/{llegada_id}` | cualquiera, sin lo pagado | `Producto` |
| `PUT /v1/correcciones/{correccion_id}` | cualquiera | `Producto` |

Hoy la app usa las del dueño y la de corregir. La de recibir sin lo pagado queda probada para la 023.

```ts
// app/src/calculo/
costoDe(cantidad: number, costo: Costo): Centimos                  // vectores, regla `costo`
uno(forma: Forma): number                                          // 1 o 1000
ganancia(precio: Centimos, costo: Centimos): { tipo: 'gana' | 'pierde' | 'igual'; monto: Centimos }
leerCantidad(texto: string, forma: Forma, para: 'llega' | 'hay'): number | 'vacio' | 'forma' | 'cero' | 'alto'
escribirCantidad(cantidad: number, forma: Forma): string           // «46», «2.5 kg»
enPalabras(gramos: number): string
textoDeStock(p: Pick<Producto, 'stock' | 'contado' | 'se_vende_por'>): { texto: string; tono: 'normal' | 'alerta' | 'gris' }
// cliente/src/acceso.ts; todas dan Promise<Resultado<…>> y sus 409 llevan `producto`
verProductoDueno(url, token, id): ProductoDueno
guardarProductoDueno(url, token, id, datos: DatosProductoDueno): ProductoDueno
recibirMercaderia(url, token, id, datos: DatosLlegadaDueno): ProductoDueno
corregirStock(url, token, id, datos: DatosCorreccion): Producto
```

## Pantallas

Con el estilo de P9 a P12 y 11b. Las dibuja otra persona antes de F2, marcadas «por revisar por el usuario». «Uno» es «kilo» si va por kilo.

**09c Productos** y **03c Escanear**: el stock con los textos de `valores.md` reemplaza «Por unidad» y «Por kilo».

**10c Detalle**
- Tres cuadros de P10: «46 / en stock», «S/ 0.20 / te cuesta», «S/ 0.10 / ganas c/u». Por kilo: «2.5 kg», «te cuesta el kilo», «ganas por kilo».
- Perdiendo: monto en rojo, «pierdes c/u» o «pierdes por kilo», y debajo «Lo vendes a menos de lo que te cuesta.»
- Stock negativo, contado o no: «2 / faltan registrar» o «1 / falta registrar», en rojo, y «Vendiste más de lo que tenías anotado. Toca «Llegó más» o «Corregir».»
- Sin contar: «— / sin contar» en gris, y el botón «Corregir» dice «Contar». Vale también si el stock es negativo; ahí la nota termina en «Toca «Llegó más» o «Contar».»
- Sin costo: en vez de los dos cuadros, uno que se toca: «Falta lo que te costó», «Escríbelo y verás cuánto ganas.» Abre Editar.
- Buscando el costo: «…». Sin internet o si falla: «Para ver lo que te cuesta y lo que ganas necesitas internet.» El stock se ve igual.
- «Llegó más» abre 12c; «Corregir», 23. Sin «Imprimir etiqueta».
- Al volver, aviso verde: «Listo. Ahora hay 96.» Si sigue negativo: «Listo. Todavía faltan registrar 2.»

**11c Producto nuevo · Editar producto**
- «Precio de venta» y «Te costó» lado a lado; por kilo, «Precio del kilo» y «Te costó el kilo». Debajo: «Ganas S/ 0.15 por unidad.», «No ganas ni pierdes.» o, en rojo, «Pierdes S/ 0.05 por unidad.» Sin costo, nada.
- Solo al crear: «¿Cuántos tienes ahora?» con «unidades»; por kilo, «¿Cuántos kilos tienes ahora?» con «kilos» y las palabras debajo. Ayuda: «Si no lo sabes, déjalo vacío y cuéntalo después. Si no queda nada, escribe 0.»
- Al editar, «Te costó» trae el de ahora («Buscando…» mientras llega) y se envía solo si la persona lo cambió. Si lo borra: «Escribe cuánto te costó.» Si no se pudo traer: «No pudimos ver lo que te costó. Si lo dejas vacío, queda igual.» Al enviarlo va también `costo_visto`.
- Tras un `producto_cambiado`, la app vuelve a pedir el costo y lo suma al aviso: «Ahora está así: Leche Gloria 400 g, por unidad, S/ 4.80. Te cuesta S/ 4.20.» o, por kilo, «Te cuesta S/ 2.25 el kilo.» El segundo toque envía ese como `costo_visto`.
- Al cambiar la forma de uno contado: «Hay 24 unidades anotadas. Al guardar, queda sin contar. Después toca «Contar» y escribe cuántos kilos hay.» y «Te costó» se vacía. Al revés: «Hay 2.5 kg anotados. Al guardar, queda sin contar. Después toca «Contar» y escribe cuántas unidades hay.» Con stock negativo no se dice nada.
- Al reintentar un producto que ya se había creado, el aviso de «cambió» suma «, hay 60» (o «, sin contar»), y la casilla del stock deja su lugar a «Para cambiar cuánto hay, guarda y toca «Corregir».»

**12c Llegó mercadería** (`/llegada/[id]`, hoja sobre el detalle)
- Título, «Pan francés · hay 46» y cerrar. Sin contar: «Pan francés · sin contar», y bajo la cantidad «Nadie lo ha contado. Si ya tenías algunos, corrígelo después.» «¿Cuánto llegó?», con «unidades» o «kilos» y las palabras debajo.
- «¿Cuánto pagaste por todo? (opcional)». «¿A quién le compraste? (opcional)».
- Nota verde: «Cada uno te costó S/ 0.20 y ganas S/ 0.10.»; «Cada uno te costó S/ 0.30. No ganas ni pierdes.»; en rojo, «Cada uno te costó S/ 0.35 y lo vendes a S/ 0.30: pierdes S/ 0.05.» Sin lo pagado: «Si no escribes cuánto pagaste, queda lo que te costaba: S/ 0.20 cada uno.» o, si no se sabe, «Escribe cuánto pagaste para saber cuánto ganas.»
- «Precio de venta» o, por kilo, «Precio del kilo», con el de ahora; se envía solo si cambió. Con stock negativo, el encabezado dice «Pan francés · faltan registrar 2».
- Botón «Sumar 50 al stock», «Sumar 2.5 kg al stock» o, sin cantidad, «Sumar al stock».

**23 Corregir el stock** (`/corregir/[id]`, hoja)
- Título, «Pan francés · la app dice 46» y cerrar. «¿Cuánto hay de verdad?».
- Debajo: «Son 6 menos de lo que dice la app.», «Son 4 más de lo que dice la app.» («Es 1 menos…», «Son 0.5 kg más…») o «Es lo mismo que dice la app. No hay nada que corregir.», con el botón apagado.
- «¿Por qué?», las cinco opciones de `valores.md`, ninguna marcada. Falta elegir: «Elige por qué cambió.»
- Botón «Guardar: hay 40», o «Guardar».
- `stock_cambiado`: su mensaje y «La app decía 46 y ahora dice 44.» Conserva lo escrito.
- **Sin contar**, la misma hoja se llama «Contar»: «Pan francés · sin contar» (o «· faltan registrar 2»), «¿Cuánto hay?», sin comparar ni preguntar por qué, y «Guardar: hay 40». 0 también vale. Si otro celular lo contó antes: el mensaje de `stock_cambiado`, «Ahora la app dice 46.» y aparece «¿Por qué?».

**Las dos hojas**
- Sin internet: «Necesitas internet para guardar.» y botón apagado; se comprueba cada 5 segundos, como en 11b.
- Mientras se envía no se puede cerrar. Sin respuesta: «No hay conexión con el servidor. Toca el botón otra vez: no se va a repetir.» Si se cierra y se abre, vuelve con lo escrito y ese aviso.
- Si al tocar otra vez el servidor responde 200, no fue una suma nueva y el detalle lo dice: «Ya estaba guardado de antes. Ahora hay 96.» En una llegada sigue: «Si llegó más, toca «Llegó más» otra vez.» (R1)
- `forma_cambiada`: su mensaje, la casilla vacía y la forma nueva. `ya_guardado`: su mensaje, «Ahora hay 96.» y un solo botón, «Entendido», que cierra.
- Producto que no está en el celular: el mismo aviso que Detalle.

## Decisiones y alternativas descartadas

- **El stock lo mueve la base**, con un disparador del libro, y el servidor no tiene permiso de escribirlo. Sumar en cada ruta obligaría a la 006, la 009 y las que sigan a no olvidarlo.
- **`contado` es una columna** que mueve el mismo disparador. Buscar en el libro si hubo un conteo costaría en cada bajada de la lista; un stock vacío obligaría a decidir qué es vacío menos 2.
- **El disparador va después de agregar la fila**: antes, una fila repetida con `ON CONFLICT` movería el stock.
- **Corregir da un valor final y comprueba el que se veía.** Sumar la diferencia, o pisar el stock, acierta solo si se contó en cierto momento.
- **Una llegada es de un producto**, como en P12: 500 son 500 escrituras cortas y las demás entran en medio.
- **El costo se pide al abrir cada pantalla** y otra vez si cambia la `version`; no va en la lista.
- **`Dueno` es un tipo**: una ruta del dueño que no lo pida se nota, y la prueba de CA-15 las recorre todas.

## Lo que enseñó la sonda (PostgreSQL 16)

- 2 000 llegadas desde 4 conexiones: 4.9 ms cada una, ningún descuadre. Dos líneas del mismo producto en una orden suman bien, y una repetida no mueve nada.
- Sin la referencia directa a `bodegas`, borrar una bodega con movimientos falla; está corregido en la migración. También funciona si el dueño de las tablas no es superusuario.
- `contado` sigue su tabla en diez pasos seguidos: vender, anular, contar, vender todo, cambiar de forma y recibir. `mb_tienda` no puede ponerlo ni al crear ni al editar.
- La comprobación de saldos cabe en `Drop` de `Prueba`, en un hilo con su propia conexión: 9 ms por prueba, y hace fallar una sembrada.
- El recorrido del contrato encuentra `Costo` solo en `/v1/dueno/`.
- La regla `costo` escrita en TypeScript da los 211 casos; Python los confirma.

## El control de mutantes

La 004 tardó 35 minutos con 111 mutantes, y la suite sola, 94 s. La mitad de ese tiempo son 14 pruebas de ingreso y avalancha que corren antes que las de productos y no tocan nada de esto. D1 las lista en `pruebas-lentas.txt` y `mutantes.sh` las salta (`-- -- --skip …`, comprobado), salvo que el cambio toque `acceso`, `intentos`, `pines`, `filas`, `conexion` o `main`. Con unos 160 mutantes serían cerca de 50 minutos; así, estimo 35. Si pasa de 50, se parte en dos trabajos con `--shard`.

Prueba pesada nueva, solo una: CA-16, unos 3 s. Las de «a la vez» van con 20 pedidos y sin Argon2: la sesión se siembra.

## Listo para lo que sigue

- 006 y 009: agregan una fila `venta` o `anulacion` al libro y listo; el costo de la línea es `costo_de`. Una venta contada en la forma vieja (unidad o kilo) la rechaza la base: la 007 decide qué hacer con las que esperan en cola.
- 006: «Agotado» y su aviso solo valen si `contado`; en uno sin contar, el aviso no puede decir que se acabó. Al bajar el stock en el celular, `contado` no se toca. 017: uno sin contar no «se acaba».
- 010: la deuda entra en la misma comprobación de saldos.
- 016: lista de compras y anular una. 023: completar lo pagado de una llegada de un vendedor, con la `version` de esa llegada para no pisar una compra posterior; la sesión debe decir el rol.
- 024: `costo_cambiado` no lleva montos; una pantalla que los muestre va en `/v1/dueno/`.

## Riesgos

- Si otro celular tiene ventas sin enviar (desde la 006), al corregir se cuenta lo que ya no está y luego se resta otra vez. La hoja lo avisará en la 007.
- Si se cierra la app entera tras un corte, se pierde lo pendiente: la persona ve el stock en Detalle antes de repetir.
- La hoja sobre el detalle, con teclado, solo se ve bien del todo en un celular.

## Checklist de la fábrica

- [x] ¿Acceso nuevo a datos de bodegas? Sí: tres tablas y cinco operaciones. CA-13, CA-14, CA-15 y sus casos en la prueba de aislamiento.
- [x] ¿Sin internet? Se ve el stock guardado; anotar avisa al abrir: CA-20.
- [x] ¿Dinero? Céntimos y pareja sin dividir; vectores y CO-05: CA-1 a CA-3.
- [x] ¿Espera algo de afuera? Base: 503 en 3 s. Servidor: 10 s.
- [x] ¿Texto de una persona? Proveedor: 60 caracteres, sin marcas invisibles.
- [x] ¿Secretos? No. Los costos no van en registros ni en la bitácora.
- [x] ¿Datos en la dirección? Solo el identificador, que se busca en el celular.
- [x] ¿Qué crece? Libro, costos, compras y bitácora, una fila por acción real; repetidos y rechazados, ninguna. El tope de escrituras por bodega sigue pendiente para la publicación (hallazgo de la 003).
- [x] ¿Quien viene de la versión anterior? Productos: CA-17. Catálogo guardado: CA-24.
