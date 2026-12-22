# 008 · Por kilo y por monto

Nivel: A · Estado: aprobada · Requerimientos: RF-021, RF-022, RF-094 y RF-095 (peso y montos), RF-025 y RF-090 (por kilo), RF-061, HU-03; S5 a S8; ADR 0002, 0005 a 0007

## Objetivo

Atender «dame 2 soles de papa», «medio kilo de queso» y «cóbrame 1.50 por esto» sin sacar cuentas y sin que el cliente espere.

## Alcance

- Servidor: tres modos de línea nuevos en `PUT /v1/ventas/{venta_id}`: `peso`, `monto` y `otro`. Una migración que amplía `venta_lineas`.
- App: la hoja «Por kilo o monto» (P4) y la de «Otro monto» (P2), desde «Inicio», «Escanear» y «Venta actual». Textos en `plan.md`, «Pantallas».
- Los vectores suman 224 casos y cierran lo pendiente de la 001: con monto 0, Rust y TypeScript dicen lo mismo.

## Fuera de alcance

- Balanzas conectadas y etiquetas de balanza con el peso en el código. Foto en la hoja: 019. Fiar por kilo: sale solo con la 010. Anular: 009. Que el dueño vea lo vendido sin costo: 015.

## Nivel de riesgo

1. Dinero o stock: sí, importes, gramos y costo.
2. Costos al vendedor: sí, la línea guarda su costo y la ruta es de todos.
3. Nadie lo notaría: sí, un gramo o un céntimo de más por venta.
4. Combinaciones: sí, cuatro modos, dos formas de venta y ventas en camino.

## Criterios de aceptación

Mensajes, topes y tablas exactas: `contrato/valores.md`. La papa cuesta S/ 3.50 el kilo y el queso, S/ 22.00.

**Servidor**

- CA-1: Los 224 casos nuevos de `vectores/calculo.json` dan lo mismo en Rust y en TypeScript, y los 1 031 de antes no cambian. Monto 0 o precio 0 en `por_monto`: sin resultado en los dos.
- CA-2 (CO-01): con 24 leches y 3 kilos de papa, CO-01 completo pagando con S/ 20 da 201 y total 1700. La línea de papa guarda modo `monto`, 571 g, precio 350 e importe 200. Quedan 23 leches y 2 429 g.
- CA-3 (CO-02, CO-03 y CO-04): 677 g cobran 230 en efectivo y 237 con Yape; dos pesadas de 150 g son dos líneas de 53 y cobran 100; S/ 5.00 de queso con 3 kilos guardan 227 g, cobran 500 y dejan 2 773 g.
- CA-4: Repetir cualquiera da 200 y no mueve nada. Con el mismo identificador y 571 g en lugar de «2 soles», que dan los mismos números: 409, y queda la primera.
- CA-5: «Otro monto» de 3.05 en efectivo cobra 300, sin producto, movimiento ni costo, y responde `productos` vacío. En una venta con otras líneas no cambia las suyas.
- CA-6: El costo sale de la última compra contada como se vendió. Las ganancias son las de la tabla «Costo y ganancia», y una compra posterior no cambia ninguna. Una compra por unidad nunca da costo a una pesada, ni al revés.
- CA-7: No entra y no guarda nada: 0 g, −5 g, 1 000 000 g, 1 g de papa (S/ 0.00), monto 0 o −5, un monto que pasa de 999 999 g, y «Otro monto» de S/ 100 000.00 (422); un `otro` con producto, un `monto` con gramos o gramos con decimales (400); un producto ajeno (404). S/ 0.10 de azafrán a S/ 9 000 entra con 1 g.
- CA-8: Pesada de algo que ya va por unidad, o unidades de algo que ya va por kilo: entra, se cobra, no mueve stock y queda marcada `forma_cambiada`. En una misma venta con las dos, la que coincide sí mueve. Si el producto volvió a su forma, mueve y no se marca por eso.
- CA-9: Después de **cada** prueba con base se comprueba lo de «Siempre cuadra», y hay una prueba de que cada descuadre nuevo la hace fallar.
- CA-10: La base rechaza por sí sola un `otro` con producto o costo, una línea con producto, cantidad o precio vacíos, un importe que no sale de su peso y unos gramos que no salen de su monto.
- CA-11: Dos bodegas iguales, una con costo por kilo y otra sin, reciben respuestas iguales. Un vendedor vende por kilo como el dueño. Los permisos no cambian.
- CA-12: Migrar una base de la 006 con ventas no cambia ninguna fila. La app de la 006 sigue vendiendo contra el servidor nuevo: sus pedidos dan las mismas respuestas.
- CA-13: 200 pesadas del mismo producto entran en 1 segundo o menos y su stock es la suma de su libro.

**App**

- CA-14: «2 soles de papa» toma 3 toques desde «Inicio» (papa, S/ 2, «Agregar a la venta») y 2 después de escanear. Antes de agregar se lee «Pesa 0.571 kg».
- CA-15: Los atajos de peso cumplen su tabla. Después de escanear, medio kilo son 3 toques y 1 kilo y cuarto, 4.
- CA-16: Lo escrito por peso se entiende como dice su tabla. «677» sin punto no se agrega hasta elegir gramos o kilos, y cada opción muestra su precio.
- CA-17: «Otro monto» está siempre al final de «Sin código de barras» y agrega S/ 2.00 en 3 toques. La línea dice «Otro monto».
- CA-18: Dos pesadas del mismo producto son dos líneas. Cambiar o quitar una deja la otra igual. Cambiar una conserva su lugar y su precio. Dos toques seguidos en «Agregar a la venta» agregan una sola.
- CA-19: Fuera de tope, vacío, mal escrito o en S/ 0.00 sale el aviso de su tabla, lo escrito sigue ahí y la venta no cambia. S/ 0.05 de papa en efectivo se agrega, y «Cobrar» ofrece otro medio, como en la 006.
- CA-20: El aviso de stock suma todas las pesadas del producto, sale una vez y nunca en uno sin contar.
- CA-21: Si sube el precio del kilo con la venta abierta, nada cambia hasta que la persona toca el aviso. Entonces cambian todas las líneas de ese producto: la pesada, su importe; la de «2 soles», sus gramos.
- CA-22: Si el producto cambia de forma, su línea lo dice y «Cobrar» se apaga hasta quitarla; agregarlo otra vez usa la forma nueva. Si cambia con la hoja abierta, no se agrega y se dice.
- CA-23: Con 3 kilos en el servidor y «2 soles» por enviar se ve 2.429 kg, y no salta al llegar la respuesta. «Corregir» espera también a las pesadas de ese producto. «Otro monto» no cambia ningún stock.
- CA-24: Al actualizar desde la app de la 006, la venta a medias sigue y se le agrega papa; las ventas en cola se envían con el mismo cuerpo, y una que ya había entrado recibe 200 y no se repite. Una fila de esta app no la entiende la de la 006: la guarda y no la envía.
- CA-25: CA-24 de la 006, con una venta de los cuatro modos: si la app muere tras cualquier operación de `ventas.db`, está a medias o confirmada, y entra una vez.
- CA-26: Con la hoja abierta, nada de lo que lee la cámara entra ni abre otra hoja. Al cerrarla con la etiqueta todavía delante, no se abre de nuevo; retirada 1 segundo y vuelta a mostrar, sí.
- CA-27: Con una venta a medias de hace 3 horas o más, tocar o escanear papa muestra la pregunta y no la hoja. Si se cumplen con la hoja abierta, no se agrega y sale la pregunta.
- CA-28: Sin internet todo lo anterior funciona igual. En `ventas.db` no hay costos. El botón de atrás cierra la hoja, no la pantalla.

Se mantienen los límites anteriores: aislamiento por rutas, botones de 48 puntos o más, letra de 14 o más y mutantes en 80 %.

## Ataques que cubre

De `ATAQUES.md`, «Vender y cobrar»: dos pesadas de 157 g, que cobran S/ 1.10 y no S/ 1.00; 1 g de papa; S/ 0.10 de azafrán; peso 0 g y «Otro monto» de 0 o −5; topes. «Cola»: repetir con un dato cambiado y precio que subió antes de enviar. «Vendedores»: dos bodegas iguales, una con costos.

Agrega: repetir con los mismos números y otro `modo`; los gramos de un `monto` puestos por el celular; vacíos en la base, que no incumplen una regla; dos pesadas idénticas en una venta y a la vez en dos ventas; pasar de kilo a unidad y volver con pesadas en camino; dos formas del mismo producto en una venta; recibir y vender por kilo a la vez; «677» como kilos; dos toques en «Agregar»; una fila de esta app leída por la anterior; y vender todo como «Otro monto» para que no baje el stock: entra, y queda a la vista porque lleva su nombre.

## Casos de oro que aplican

CO-01 a CO-04, enteros. CO-05, CO-08 y CO-09 se repiten por kilo.

## Preguntas abiertas

Ninguna.

## Decisiones del equipo (2026-12-22, reversibles)

- **El celular no envía los gramos de un monto.** Dos cifras que deben coincidir son una más que puede fallar. Las reglas y los vectores son los mismos en los dos lados.
- **La hoja abre siempre en «Por monto»**, como en P4. Recordar lo último usado ahorraría un toque, pero quien escribe «2» sin mirar cobraría 2 kilos.
- **Un número sin punto, de 10 a 999, se pregunta.** Adivinar «677» como kilos cobraría S/ 2369.50; adivinar «25» como gramos regalaría un saco.
- **Los atajos de peso se suman**: «1 kilo y cuarto» son dos toques y no hay que escribir.
- **Ningún atajo agrega solo.** Quien vende necesita leer cuánto pesar antes de cerrar la hoja.
- **«Otro monto» no pide nombre.** Escribirlo toma más que la venta. Siempre se llama así, y su ganancia no se sabe.
- **Se cuentan líneas**: dos pesadas de papa son «2 productos», porque es lo que se ve en la lista. Por unidad no cambia nada.
- **El precio de una pesada es el que tenía al agregarla**, también si después se cambia el peso.
- **El peso no se escribe en gramos por defecto**, aunque sea entero: la llegada y el conteo ya se escriben en kilos.
- **Vender por kilo algo que ahora va por unidad entra marcado**, igual que al revés: se cobró.
- **Un producto por kilo sin código de fábrica sale en «Sin código de barras»** junto a los demás, por nombre.
- **Tres detalles se apartan de P4**, por revisar por el usuario: «¿Cuántos soles quiere?» en lugar de «Dame 2 soles de papa», que solo servía de ejemplo; el stock junto al precio; y atajos de 48 puntos, no de 44 (RNF-09).
