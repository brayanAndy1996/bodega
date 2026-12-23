# 008 · Resultados

## Escenarios reservados

6 escenarios escritos antes del código, fuera del repositorio. SHA-256 del paquete: `218b34ccf85e81bbde397f5eb331d77336fa4a201d70227579cadc56f2487ced`. Quien los escribió comprobó que fallan sin implementación, que se pueden cumplir y que detectan 31 errores puestos a propósito. No cubren la app, los vectores, lo que la base rechaza por sí sola ni el plazo de CA-13.

En la verificación el SHA-256 es el mismo. Tal como se escribieron pasan los 6, tres veces de tres. Ninguno necesitó adaptarse, aunque el contrato precisó después qué se contesta fuera de tope. Los originales no se tocaron.

## Verificación

2026-12-23, sobre `477dc9d`. Verificó un tester que no escribió ni el código ni las pruebas. Durante la verificación entraron commits que solo tocan `docs/`.

**Los 28 criterios se cumplen.** Una frase de `plan.md` no se cumple siempre: lo que debe verse con el teclado abierto en un celular chico («Problemas», 1).

| Corrida | Comando | Salida |
| --- | --- | --- |
| Rust | en `api/`: `scripts/con-postgres.sh cargo test --workspace --locked --no-fail-fast`, dos veces | 559 pasan, 0 fallan, las dos veces |
| Orden | `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo fmt --all --check`, `scripts/preparar-sql.sh --check`, `infra/ci/generados.sh` | Limpio; «Generados al día.» |
| TypeScript | `npm run lint`, `npm run tipos`, `npm test` | Sin avisos; 4830 pasan, 0 fallan |
| Android | en `app/`: `npx expo export --platform android` | Termina |
| Mutantes | `infra/ci/mutantes.sh` | 100 %, 31 de 31; abajo |
| Hoja, casos de oro, avisos y teclado | `con-postgres.sh bash app.sh kilo1.cjs`, a 390×844 y a 360×640 | 123 y 139 comprobaciones. Fallan 1 y 9, todas de lo que se ve con el teclado abierto: «Problemas», 1 |
| Red cortada, precio, forma y plazos | `… app.sh kilo2.cjs`, dos veces | 95 en cada tamaño, 0 fallas |
| Cámara | `… app.sh kilo3.cjs` | 32 en cada tamaño, 0 fallas |
| Avisos y botón fijos abajo | `… app.sh fotos.cjs` | 49 y 67; fallan 1 y 5, todas algo que pide desplazarse: «Diferencias con el diseño» |
| Actualizar desde la 006 | `… app.sh antes.cjs`: app de `5ebea1d` contra el servidor de hoy, y después la de hoy | 49 en cada tamaño, 0 fallas |
| Base de la 006 | `… python3 antes.py`: programa de `5ebea1d` y después el de hoy | 17, 0 fallas |
| Topes y segundo toque | `… app.sh resto.cjs` (solo 390×844) y `doble.cjs` | 22 y 2, 0 fallas; «Problemas», 2 |

Desde «Hoja» son guiones temporales de esta verificación: la app exportada para web contra el programa real y PostgreSQL 16 temporal, con Playwright. No quedan en el repositorio. Las primeras corridas tuvieron fallas del propio guion (cómo leía el botón iluminado, cambiar el video de la cámara a mitad, el reloj fingido); se corrigieron y se repitió entero.

**Cómo se probó la app en la web.** Como en la 006 y la 007: `expo-sqlite` de verdad y, solo en la copia, el almacén seguro en `localStorage`. La cámara es la del navegador, con un video de la etiqueta que creó la app. Un intermediario corta la red, pierde respuestas o contesta 503, y anota cada pedido. El reloj se mueve cambiando `Date.now`. «Matar la app» es matar el navegador con SIGKILL. El teclado se imita dejando a la app el alto que queda; la ventana mide lo mismo.

**El dinero y los gramos.** Cada venta se anotó aparte, con las reglas de `valores.md` escritas otra vez con enteros, y se comparó con lo que mostró la app y con la base: exacto, redondeo, total, medio, con cuánto pagó, marcas, y cada línea en su orden con gramos, precio e importe. En cada tamaño, 39 ventas por S/ 2529.29 y 700 213 gramos: ni un céntimo ni un gramo de diferencia. Aparte, a 390×844, una venta de S/ 999 999.99 y una de 200 pesadas. El stock de cada producto coincide en la base, en la app y en la cuenta aparte, y es la suma de su libro.

En la tabla, «app real» son esos guiones, los nombres `ca_…` son pruebas de Rust y los `.test.ts`, de la app.

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 Vectores | `ca_01_*` de `dominio`; `calculo.test.ts`, `peso.test.ts`. Los 224 se recalcularon aparte con Python: 0 distintos, 7 sin resultado. Los 1 031 de antes, iguales y en su sitio | Cumplido |
| CA-2 CO-01 | App real: total S/ 17.00, vuelto S/ 3.00; en la base, `monto`, 571 g, 350 y 200; 23 leches y 2 429 g. `ca_02_*` | Cumplido |
| CA-3 CO-02 a CO-04 | App real: 230 y vuelto 2.70; 237 con Yape; dos líneas de 53 y cobra 100; 227 g, 500 y 2 773 g. `ca_03_*` | Cumplido |
| CA-4 Repetir | App real: respuesta perdida, 201 y luego 200, una venta; los mismos números con otro `modo`, 409. `ca_04_*` | Cumplido |
| CA-5 «Otro monto» | App real: 3.05 cobra 3.00, sin producto, movimiento, costo, cantidad ni precio. `ca_05_*` | Cumplido |
| CA-6 Costo y ganancia | App real: 61, 68 y 159 céntimos. Con el costo de una base de la 006: 128. La tabla entera y las dos formas, `ca_06_*` | Cumplido |
| CA-7 Rechazos | Programa real: 14 pedidos malos con su 422, 400 o 404, y ninguna venta de más. App real: azafrán, 1 g. `ca_07_*` | Cumplido |
| CA-8 Forma cambiada | App real: una pesada de algo que ya va por unidad, y al revés: entran, no mueven, marcadas; la otra línea sí mueve. Volver a su forma y las carreras, `ca_08_*` | Cumplido |
| CA-9 Siempre cuadra | Corre al terminar cada prueba con base; `ca_09_cada_descuadre_*`. App real: 0 descuadres | Cumplido |
| CA-10 La base sola | Programa real: diez filas mal hechas rechazadas y la buena, aceptada. `ca_10_*` | Cumplido |
| CA-11 Nada delata el costo | `ca_11_nada_delata_lo_que_cuesta_un_kilo`, `base_aislamiento.rs`. App real: ningún costo en 359 pedidos con su respuesta fuera de `/v1/dueno/` | Cumplido |
| CA-12 Versión anterior | Abajo, «Quien tenía la versión anterior». `ca_12_*` | Cumplido |
| CA-13 200 pesadas | Programa real: 27 ms, y el stock es la suma de su libro. App real: 200 pesadas en una venta. `ca_13_*` | Cumplido |
| CA-14 «2 soles de papa» | App real: 3 toques desde «Inicio» y 2 con la cámara; antes, «Pesa 0.571 kg» | Cumplido |
| CA-15 Atajos | App real: las seis filas de la tabla y cuatro más; medio kilo, 3 toques tras escanear, y 1 kilo y cuarto, 4 | Cumplido |
| CA-16 Lo escrito | App real: doce textos y los de preguntar; «677» no se agrega sin elegir; elegido, S/ 2.37 y S/ 2369.50 | Cumplido; ver «Problemas», 1 |
| CA-17 «Otro monto» | App real: última celda, 3 toques, y la línea lo dice. `otro-monto.test.tsx` | Cumplido |
| CA-18 Dos pesadas | App real: cambiar una conserva lugar y precio, y la otra sigue igual; quitar, también; dos toques, de tres maneras, una línea. `kilo.test.ts` | Cumplido; ver «Problemas», 2 |
| CA-19 Avisos | App real: 24 avisos, con lo escrito en su sitio y la venta igual; S/ 0.05 ofrece otro medio | Cumplido |
| CA-20 Aviso de stock | App real: toda la tabla, una vez y bajo la última; sin contar, ninguno | Cumplido |
| CA-21 Sube el precio | App real: nada cambia hasta tocar; entonces 0.3 kg pasa a S/ 7.50 y «S/ 5» a 0.2 kg; si una queda en S/ 0.00, ninguna cambia | Cumplido |
| CA-22 Cambia la forma | App real: en los dos sentidos, con la venta a medias y con la hoja abierta (de kilo a unidad) | Cumplido; ver «Problemas», 3 |
| CA-23 Stock que se ve | App real: 2.429 kg, y mirado en cada cuadro no salta; «Corregir» espera a la pesada | Cumplido |
| CA-24 Actualizar | Abajo. `desde-la-007.test.ts`, `kilo-envio.test.ts` | Cumplido |
| CA-25 Morir a mitad | `kilo-envio.test.ts` corta tras cada operación. App real: muerta con dos por enviar y otra a medias; siguen, y entran una vez | Cumplido; el corte a mitad, solo en la prueba |
| CA-26 La cámara | App real: 4 s con la hoja abierta y 6 s después de agregar, nada; cerrada con la «X», tampoco; retirada y vuelta a mostrar, sí; una leche delante no entra | Cumplido; retirada 4 segundos, no 1: ese segundo justo, en `lector.test.ts` |
| CA-27 Hace 3 horas | App real: tocar, «Otro monto» y escanear preguntan; si se cumplen con la hoja abierta, no se agrega | Cumplido |
| CA-28 Sin internet | App real: todo se vende igual; ningún costo en OPFS, `localStorage`, `sessionStorage`, cookies ni direcciones | Cumplido; el botón de atrás, solo en `kilo-escanear.test.tsx`: la web no lo tiene |
| Con la 007 | App real: 3 días vencidos con la hoja abierta, no se agrega y sale el bloqueo; pasar de kilo a unidad espera a la cola; «Ventas por enviar» lee cada modo | Cumplido |
| Límites anteriores | App real: letra de 14 o más y nada se sale de ancho en ninguna captura. Miden menos de 48: «Por peso» y «Por monto», 44 con 2 más de toque arriba y abajo, y los botones redondos, 46, como antes | Cumplido |

## Problemas

Ninguno pierde dinero, gramos, stock ni ventas.

1. **Con el teclado abierto en un celular chico, el aviso tapa lo que pide tocar** (media; `plan.md`: «Con el teclado abierto se ven la casilla, el resultado y el botón»). A 360×640 y con 400 puntos libres o menos: escribir «677» y tocar «Agregar a la venta» dice «Toca si son gramos o kilos.» y detrás del aviso esos dos botones pierden una orilla (400 libres), quedan casi escondidos (380) o no se ven (356). En «Corregir» pasa igual y es más claro: «Elige por qué cambió.» tapa «¿Por qué?» y sus cinco opciones, y nada indica que hay que desplazarse. Tocar no cierra el teclado. También: elegido gramos o kilos, el resultado en verde queda detrás del botón, aunque el elegido lo repite; a 390×844 se corta igual. Con 356 libres, un aviso de dos renglones corta la cifra. Pasos: a 360×640, abrir la papa, «Por peso», escribir 677 y tocar el botón sin cerrar el teclado; y «Corregir», escribir una cantidad y tocar «Guardar».
2. **El segundo toque cae en la pantalla de atrás** (baja). Dos toques seguidos en la hoja guardan una sola línea, pero la hoja ya se cerró y el segundo toca lo que quedó debajo: desde «Inicio» abre «Escanear», desde «Escanear» abre «Venta actual», y con «Guardar cambio» abre «Cobrar». Pasó igual de 0 a 300 ms entre toques, en los dos tamaños. No cobra nada, pero saca a la persona de donde estaba.
3. **Si el producto pasa a unidad con la hoja abierta, la hoja sigue hablando de kilos** (baja). Con zanahoria a S/ 0.60 cada una, dice «S/ 0.60 el kilo» y «Pesa 3.333 kg» hasta que se toca el botón; ahí avisa bien y no agrega. Pasos: abrir la hoja, pasar el producto a unidad en otro celular y esperar 30 segundos.
4. **«Editar» a 360×640 corta la nota de cambiar de forma** (baja). «Hay 2.5 kg anotados. Al guardar, queda sin contar…» pierde su último renglón detrás del botón, que ahora está fijo. Pasos: editar un producto por kilo contado y tocar «Por unidad».
5. **`HojaOtroMonto.tsx` queda bajo el 90 % de cobertura** (baja): 82 %. Ninguna prueba toca el botón de «Otro monto» con la venta llena, pasada del tope, de hace 3 horas o con los 3 días vencidos. En la app real se probaron el tope del total y los 3 días, y van bien.

## Mutantes

En esta máquina, sin nada más corriendo: 43 mutantes, 12 no compilan, mueren 31 de 31 (100 %). Ningún tiempo agotado. Se saltaron las 14 pruebas lentas, porque la spec no toca acceso, intentos, PIN, filas ni conexión. Tardó 17 minutos.

**Los 3 de `por_peso` que dejó la 001 mueren**, pero esa corrida no los prueba: están en `dominio/src/lib.rs`, que no cambió, y `mutantes.sh` mira solo lo que cambia. Se corrieron aparte los de `por_peso` y `por_monto`, solo con las pruebas de `dominio`: 28, 2 no compilan, mueren 26 de 26, entre ellos los de 0 gramos, precio negativo y precio 0.

## Quien tenía la versión anterior

**Servidor.** Con el programa de `5ebea1d`: dos bodegas, 65 productos, 56 ventas con 114 líneas (una con marcas), 179 movimientos, 4 costos, una compra y cuatro sesiones, una cerrada. Tras migrar, las once tablas son idénticas en todas sus filas y columnas, y las líneas ni se reescribieron. Migrar otra vez no cambia nada. Las sesiones abiertas sirven y la cerrada no. Las 41 ventas de una bodega, repetidas con el cuerpo de la 006, dan 200 y el mismo total. Lo migrado se vende por monto con su costo de antes. Borrar una bodega con ventas de los cuatro modos no toca a la otra.

**App.** La app de la 006 vendió contra el servidor de hoy, con efectivo, Yape y tarjeta: 201 cada una y sin marcas. Después quedó con tres ventas en cola, una de ellas ya en el servidor con la respuesta perdida, y otra a medias. Se cambió por la de hoy sin red: misma sesión, y `ventas.db` igual byte por byte. A la venta a medias se le agregó papa y otro huevo. Al volver la red, la que ya había entrado recibió 200 con el mismo cuerpo, letra por letra salvo `reloj`, y las otras dos, 201. Al volver a poner la app de la 006, una venta por kilo en cola no se envió: avisó «Tu celular no pudo leer algunas ventas que faltaba enviar.» y la guardó igual. Con la de hoy otra vez, entró una sola vez.

## Nada secreto

En `ventas.db` cada línea lleva solo el dato que dio la persona: ni importes, ni gramos calculados, ni costos. Al servidor no viajan `clave`, el nombre ni los gramos de un monto. Las direcciones de la app no llevan montos. En el registro del programa solo están «Escuchando en el puerto …» y un «Total distinto en céntimos», del pedido de 200 pesadas con un total puesto mal a propósito.

## Errores puestos a propósito

Los mutantes cubren solo Rust. En la app, en una copia temporal, se pusieron 31 de a uno en las líneas, las ventas, la hoja y las pantallas: se detectan 30. Al que pasó las pruebas de `ventas`, `calculo` y las hojas se le corrieron también todas las de la app.

| Qué se rompió | Pruebas que fallan |
| --- | --- |
| Un `monto` muestra el importe recalculado de sus gramos (S/ 4.99) | 19 |
| El celular envía también los gramos de un monto | 311 |
| Las unidades de algo que ya va por kilo restan de su stock | 28 |
| Una línea con un `modo` que no se conoce se toma por unidad | 1 |
| Al cambiar una pesada toma el precio de hoy | 4 |
| Cambiar una pesada la manda al final | 55 |
| Se agrega aunque haya pasado a unidad | 2 |
| Agregar con la hoja no mira las 3 horas ni los 3 días | 34 |
| El precio nuevo cambia solo la primera pesada | 5 |
| La hoja abre en «Por peso» | 96 |
| «677» se toma como gramos sin preguntar | 1 |
| Cambiar la casilla no borra «gramos o kilos» | 1 |
| Al cambiar, la hoja calcula con el precio de hoy | 1 |
| Una línea de 25 kilos abre preguntando | 2 |
| Una clave distinta en cada toque: dos toques, dos líneas | 8 |
| Un atajo de la misma fila se suma en lugar de reemplazar | 19 |
| «1000» sin punto son kilos | 3 |
| «10» se toma por 10 kilos sin preguntar | 3 |
| Con la hoja abierta, lo que lee la cámara entra | 2 |
| Con la hoja abierta la cámara no anota lo que ve | 3 |
| «Quitar» en Escanear quita la primera pesada y no la última | 1 |
| El aviso de stock sale bajo cada pesada | 3 |
| «Cobrar» sigue encendido si cambió la forma | 3 |
| Tocar «Cambiar» abre la hoja vacía | 9 |
| «Otro monto» abre la hoja con una venta de hace 3 horas | 2 |
| «Otro monto» no sale si no hay sueltos | 2 |
| El botón de atrás cierra la pantalla y no la hoja | 2 |
| El stock que se ve no resta lo pesado por enviar | 13 |
| Pasar de kilo a unidad no espera a la cola | 2 |
| Una venta de una sola línea por kilo no hace esperar a «Corregir» | 3 |
| El aviso no se borra al escribir | **Ninguna** |

- **El aviso.** `cambiar` en `HojaPorKilo.tsx` borra el aviso al escribir, tocar un atajo o cambiar de lado, y ninguna prueba lo mira. En la app real se vio que se borra. Sin eso, «Escribe cuánto pesa.» seguiría en rojo con el peso ya puesto.

## Cobertura por archivo

Líneas. Rust con `-C instrument-coverage`; TypeScript con `jest --coverage`.

- Rust, de los que cambió la spec: 100 % en `dominio/src/ventas.rs`, `datos/src/ventas.rs` y `servidor/src/ventas.rs`; `datos/src/lib.rs`, 92 %. El de `contratos` son solo tipos.
- App, de los que cambió la spec: 100 % en `calculo.ts`, `cantidad.ts`, `cobro.ts`, `lineas.ts`, `ventas.ts`, `textos.ts`, `HojaPorKilo.tsx`, `HojaDeVenta.tsx`, `ConHoja.tsx`, `useCatalogo.ts`, `Formulario.tsx`, `escanear.tsx` y `venta.tsx`; `Hoja.tsx`, 98 %; `inicio.tsx`, 96 %. **La excepción es `HojaOtroMonto.tsx`, 82 %**: «Problemas», 5.
- Con el código instrumentado fallan 22 pruebas de ingreso, registro y cambio de PIN, por lentitud, como en la 006. Sin instrumentar pasan todas, dos de dos.

## Diferencias con el diseño

Comparadas a 390×844 las nueve imágenes de 02d, 03f, 04b, 04c y 05c. Los textos son iguales y ninguna diferencia impide usar la app.

- La hoja por monto y la de «Otro monto» empiezan entre 14 y 19 puntos más arriba. Lo demás queda a 6 o menos.
- «Bolsa chica» sale con la canasta y no con su bolsa, como en la 006.
- **A 360×640** se miraron las capturas una por una. Sin teclado, en las hojas se ven siempre la casilla, el resultado, los atajos, el aviso y el botón. «677 gramos · S/ 2.37» y «677 kilos · S/ 2369.50» van a la par y en dos renglones. En «Inicio», con ocho productos sin código o más y una venta a medias, «Otro monto» pide desplazarse; en «Venta actual», desde la tercera línea.
- **Con teclado** (400, 380 y 356 puntos libres a 360×640, y 544 a 390×844): por monto y por peso se ven la casilla, el resultado y el botón en los cuatro. Lo que no, en «Problemas», 1.
- **«Producto nuevo», «Editar», «Llegó mercadería», «Corregir» y «Contar»**, con el aviso y el botón fijos abajo: el botón y el aviso se ven siempre, con teclado y sin él, y guardan bien. El aviso de «Ese código ya es de…», de 120 puntos, tapa «Nombre» con el teclado abierto. En «Llegó mercadería», «hay 2.5 kg» se parte entre el número y «kg», como antes.
- **Textos.** De los 66 textos de `plan.md` y `valores.md` buscados letra por letra, la app real mostró los 66.

## Solo en un celular real

El teclado de verdad y cuánto deja libre; si el segundo toque alcanza a pasar a la pantalla de atrás; el botón de atrás de Android; la vibración; la cámara con una etiqueta impresa y 1 segundo de retiro; que el lector diga «un cuarto de kilo» y «medio kilo»; la letra grande; el modo avión; el almacén seguro; y si alcanza el pulgar. Están en la tabla «Para `POR-PROBAR.md`» de `tasks.md`, salvo el segundo toque, el botón de atrás y el almacén seguro.
