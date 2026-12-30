# 014 · Valores exactos

Lo que aquí no aparece sigue como en `valores.md` de la 006 a la 013. Si algo choca con el de la 013, vale este. Horas de los ejemplos, en Lima.

## Errores

No hay códigos nuevos. Fuera de plazo, vender da 422 `venta_invalida`, que toda app ya conoce, con otro `mensaje`:

> Esta venta se hizo más de 3 días después de cerrarse la sesión de este celular.

## Quién puede enviar una venta

Solo `PUT /v1/ventas/{venta_id}`. Toda otra ruta, también anular, sigue pidiendo una sesión abierta.

| Token | Vender |
| --- | --- |
| Abierto | como hasta ahora |
| Cerrado, por el motivo que sea, usado en los últimos 90 días y todavía `conocido` | entrega: 200 o 201 con `productos: []` y sin `cliente`, también en un fiado |
| De antes de un cambio de PIN (`conocido = false`), vencido, inventado, o de una persona inactiva con la sesión sin cerrar | 401, con el mensaje de la 013 |

Los demás errores son los de siempre. El orden también: 400, 401, 422 por la forma y, con el candado, ya guardada (200 o 409), **fuera de plazo (422)**, `producto_no_existe`, `cliente_no_existe`, 201. Repetir una venta que ya entró da 200 aunque el plazo haya pasado.

Entregar no anota el uso de la sesión, no la abre ni ocupa un lugar del tope (013).

Al vender ya no se sabe que la sesión se cerró: lo dice el 401 de las listas, que la app pide después de cada venta y cada 30 segundos.

## De qué sesión es una venta

Hora calculada = ahora − (`reloj` − `hora`), y nunca después de ahora. «Ahora» es el de la base al llegar el pedido, antes de hacer fila.

1. Si es igual o posterior al inicio de la sesión que envía, es de esa.
2. Si no, de una sesión de **ese mismo celular, en esa bodega**, que empezó antes o en ese momento: la que a esa hora seguía abierta (también si se cerró en ese mismo milisegundo) y, si eran varias, la última en empezar. Si ninguna seguía abierta, la última en cerrarse. Si varias se cerraron a la vez, como cuando el dueño cierra un celular que usan dos personas, la última en empezar.
3. Si no hay, de la que envía. También si ninguna seguía abierta, la de la regla 2 se había cerrado **más de 5 minutos antes** de la venta, y a la que envía le faltaban **5 minutos o menos** para empezar.

Lo segundo es por el reloj: un celular 40 segundos atrasado que corrige su hora recién entrado pone la venta un poco antes de su propio ingreso. Solo actúa donde la otra la dejaría marcada o fuera de plazo: una venta que iba a entrar sin marca nunca cambia de nombre.

Un celular puede tener varias a la vez (013). La de un ingreso que llegó tarde se cierra sola a los pocos segundos con motivo `salir`: sin la regla 2 así escrita, sus 3 días contarían para lo vendido con la buena.

| Sesiones de ese celular | La venta, enviada con una nueva | Es de |
| --- | --- | --- |
| A, del 1 al 21 a las 6:00 p. m. · B, descartada: el 1, abierta 3 segundos después de A y cerrada a los 3 segundos | el 21 a las 3:00 p. m. | A, sin marca |
| las mismas | el 21 a las 6:30 p. m. | A, marcada |

La que envía, B, empezó el 21 a las 8:00:00 a. m. A es de otra persona, y se cerró:

| A se cerró | La venta | Es de |
| --- | --- | --- |
| el 20, 6:00:00 p. m. | el 20, 6:05:00 p. m. | A, sin marca |
| | el 21, 7:54:59 a. m. | A, marcada |
| | el 21, 7:55:00 a. m. | B, a las 8:00:00, sin marca |
| el 21, 7:57:00 a. m. | el 21, 7:59:20 a. m. | A, sin marca |
| el 1, 6:00:00 p. m. | el 21, 7:54:59 a. m. | 422 |
| | el 21, 7:59:20 a. m. | B, a las 8:00:00, sin marca |
| sigue abierta | el 21, 7:59:20 a. m. | A, sin marca |

La venta, sus movimientos y su fiado quedan a nombre de la persona de esa sesión.

## Qué hora vale

La regla de la 006, con un límite más cerca: nunca antes del **inicio de esa sesión**, en lugar de cuando se creó la bodega. La tolerancia sigue en 5 minutos.

Sesión desde el 21 de diciembre, 8:00 a. m.:

| Celular | Venta y envío, según él | Llega | Queda |
| --- | --- | --- | --- |
| Bien | 10:42 y 10:52 | 10:52 | 10:42, sin marca |
| 4 minutos atrasado | 10:38 y 10:48 | 10:52 | 10:38, sin marca |
| 3 minutos atrasado, recién entró | 7:58 y 8:00 | 8:03 | 8:00, sin marca |
| 40 segundos atrasado, y se corrige antes de enviar | 7:59:30 y 8:00:30 | 8:00:30 | 8:00:00, sin marca |
| Adelantado 2 años | 10:42 y 10:52 de 2028 | 10:52 | 10:42, marcada |
| Corregido entre los dos | 2028 y 10:52 | 10:52 | 10:52, marcada |
| Prendido en 1970 y corregido después, sin otra sesión antes | 1970 y 10:52 | 10:52 | 8:00, marcada |

`hora_celular` guarda siempre la original.

Una venta hecha más de 5 minutos después del cierre de su sesión («Tras un cierre») queda con la hora calculada, aunque el celular difiera menos de 5 minutos, y sin `hora_corregida` si solo es por eso. Así `despues` sale bien al compararla con `cierre`.

## Tras un cierre

La hora calculada se compara con el cierre de la sesión de la que es la venta. Cierre: lunes 21, 6:00 p. m.

| Se hizo | `salir`, `otro_celular`, `pin_cambiado` | Le quitaron el acceso y la envía con el token cerrado |
| --- | --- | --- |
| Lunes, 5:00 p. m. | entra, sin marca | entra, marcada |
| Lunes, 6:05 p. m. | entra, sin marca | entra, marcada |
| Lunes, 6:05:01 p. m. | entra, marcada | entra, marcada |
| Martes, 10:00 a. m. | entra, marcada | entra, marcada |
| Jueves 24, 6:00 p. m. | entra, marcada | entra, marcada |
| Jueves 24, 6:00:01 p. m. | 422 | 422 |

- **«Le quitaron el acceso»** se mira en la sesión que envía, si está cerrada. Vale con una de estas:
  - `sesiones.apartada_en` tiene hora. La pone el dueño al cerrar ese celular (013: desde la lista, o al ingresar con el tope lleno) en **todas** las sesiones de ese celular que hubo hasta entonces, de cualquier persona. También en las que ya estaban cerradas, que conservan su cierre y su motivo, y aunque ninguna siguiera abierta. Si ya tenía hora, no cambia.
  - `motivo_cierre` es `cerrado_por_el_dueno` o `retirado`.
  - Su persona ya no está activa.
- Si después vuelve a entrar con su PIN y envía con la sesión nueva, vale la columna del medio: ya probó quién es.
- El plazo es para **hacer** la venta, no para que llegue: una del lunes a las 5:00 entra también dos semanas después.
- **Si `reloj` es menor que `hora`, el plazo no se mira.** El celular iba adelantado y corrigió su hora antes de enviar: no se sabe cuándo se hizo la venta, y no se rechaza por eso. Vale la hora en que llega y va marcada como hecha tras el cierre, si llega más de 5 minutos después de él. Lo demás no cambia. Con `reloj` igual a `hora`, el plazo sí se mira.

| Mismo cierre, un celular 2 años adelantado. Llega el sábado 26, 10:00 a. m. | `hora` | `reloj` | Queda |
| --- | --- | --- | --- |
| La hizo el lunes 21 a las 5:00 p. m. y corrigió su hora antes de enviar | 21 de diciembre de 2028, 5:00 p. m. | 26 de diciembre de 2026, 10:00 a. m. | sábado 26, 10:00 a. m.; `tras_un_cierre`, con `cierre` el lunes a las 6:00 p. m. y `despues`, y `hora_corregida` |
| La misma, sin corregir la hora | 21 de diciembre de 2028, 5:00 p. m. | 26 de diciembre de 2028, 10:00 a. m. | lunes 21, 5:00 p. m.; solo `hora_corregida` |
| La hizo el sábado a las 10:00 a. m., con la hora bien | 26 de diciembre de 2026, 10:00 a. m. | la misma | 422 |

- Con una sesión abierta no hay plazo: llevar más de 3 días sin conexión no marca ni rechaza.
- `ventas.cierre` guarda, solo en las marcadas, cuándo se cerró la sesión de la que es la venta, si se hizo más de 5 minutos después de ese cierre. Si va marcada solo porque a la que envía le quitaron el acceso, su `apartada_en`; sin ella, cuándo se cerró la que envía.

| La sesión que envía | Qué pasó antes | Una venta de antes de cerrarse |
| --- | --- | --- |
| cerrada con «Salir» el 10 | el mismo celular volvió a entrar, y el dueño lo cerró el 21 a las 6:00 p. m. | marcada, `cierre` el 21 a las 6:00 p. m. |
| cerrada con «Salir» el 21 a las 5:59 p. m. | el dueño, con la lista ya abierta, tocó «Cerrar» a las 6:00 p. m. | marcada, `cierre` el 21 a las 6:00 p. m. |
| cerrada con «Salir» el 10, en otro celular | retiraron a su persona el 21 | marcada, `cierre` el 10 |
| nueva, de quien volvió a entrar en el celular que cerró el dueño | | sin marca, también si después toca «Salir» |
| cerrada con «Salir», y nadie más tocó nada | | sin marca |
| cerrada por `otro_celular`, al alternar dos en Básico | | sin marca |

**El bloqueo por pago** (RF-006 y RF-087) usa esta misma regla: el fin de la gracia hace de cierre. La enciende la 022; hasta entonces ninguna bodega se bloquea.

## Marcas

| `marcas` | Cuándo | `motivo` lleva |
| --- | --- | --- |
| `tras_un_cierre` | la tabla de arriba | `cierre` y `despues` |
| `hora_corregida` | como en la 006 | `hora_celular` |
| `total_distinto` | como en la 006 | `declarado` |
| `precio_distinto` | como en la 006 | por producto: `cobrado` y `catalogo` |
| `forma_cambiada` | como en la 008 | por producto: `se_vendio_por` |
| `llego_tras_contar` | una línea restó del stock y, **antes de que llegara**, alguien contó o corrigió ese producto, y **la última vez** fue más de 5 minutos después de la hora de la venta | por producto: cuánto restó, sumando sus líneas |

Los motivos salen en ese orden. `despues` es verdadero si la hora de la venta pasa de `cierre` por más de 5 minutos; dentro de la tolerancia se dice «antes». `llego_tras_contar` se pone al vender: las ventas de antes de esta spec no la reciben. En `llego_tras_contar` no cuentan `al_recibir`, `cambio_de_forma` ni el conteo con el que se crea un producto. Productos: sin repetir, en el orden de las líneas, 3 como máximo; `mas` dice cuántos no salen. Si un producto va en varias líneas, en `precio_distinto` cuenta la primera cuyo precio no es el de la lista: da su lugar y su `cobrado`. En `llego_tras_contar` se mira solo el último conteo que había, el de mayor `version`, aunque entre medio haya cambiado de forma y vuelto. Al vender y al listar se busca igual: así, contar mil veces un producto no hace más lenta la lista.

## Las marcadas

`GET /v1/dueno/ventas-marcadas?despues_de=`. 400, 401, 403, 404 si la bodega no tiene esa venta, 200.

- 20 por página, por `version`, de mayor a menor: primero la última que **llegó**. Salen también las anuladas y las ya revisadas.
- `nuevas`: cuántas tienen `version` mayor que `bodegas.revisadas_hasta`, entre todas.
- `hasta`: la `version` de la última marcada, o 0.
- Las que ya había al actualizar salen como nuevas.

`PUT /v1/dueno/ventas-marcadas/revision` con `{ "hasta": … }`, entero de 0 o más: 400, 401, 403, 200 con `nuevas`. `revisadas_hasta` pasa a `hasta`, sin volver atrás ni pasar de la `version` de ahora. Lo que llegó después de lo que vio el dueño sigue nuevo.

## Textos en la app

Las horas son de `escribirCuando`, y si empiezan con el día en número llevan «el» delante («que fue el 20 de diciembre…»); las del celular en `hora_corregida`, de `escribirFechaEntera`.

**Cada motivo**

| `motivo` | Texto |
| --- | --- |
| `tras_un_cierre`, después | Se hizo después de cerrarse la sesión de ese celular, que fue ayer, 6:00 p. m. Si no la conoces, anúlala. |
| `tras_un_cierre`, antes | Llegó de un celular al que le quitaste el acceso ayer, 6:00 p. m. Según ese celular, se hizo antes. Si no la conoces, anúlala. |
| `hora_corregida` | La hora de ese celular estaba mal: decía 20 de diciembre de 2028, 10:42 a. m. La app puso hoy, 10:42 a. m. |
| `total_distinto` | El celular dijo S/ 1.00 y la cuenta da S/ 17.00. En tus cuentas vale S/ 17.00. |
| `total_distinto`, anulada | … Al anularla, la app dijo devolver S/ 17.00. |
| `total_distinto`, un fiado anulado | … Al anularla, se restaron S/ 17.00 de su deuda. |
| `precio_distinto`, por unidad | Se cobró Leche Gloria 400 g a S/ 0.50 y en tu lista estaba a S/ 4.50. |
| `precio_distinto`, por kilo | Se cobró Papa amarilla a S/ 3.50 el kilo y en tu lista estaba a S/ 4.00. |
| `forma_cambiada` | Pan francés se vendió por unidad cuando ya se vendía por kilo. Se cobró, pero no se restó del stock. Cuéntalo. |
| `llego_tras_contar` | Se hizo antes de que contaras y llegó después: restó 2 de Leche Gloria 400 g. Si al contar ya no estaban, corrige el stock. |
| `llego_tras_contar`, anulada | Se hizo antes de que contaras y llegó después: restó 2 de Leche Gloria 400 g. Ya está anulada. |

- Una frase por producto en `precio_distinto` y `forma_cambiada`; lo de cobrar y contar va una vez, al final: «… Cuéntalos.» si son varios. Con `mas`: «Y 1 producto más.» o «Y 2 productos más.»
- En un fiado, «Se cobró» se escribe «Se fió».
- Cantidades, como en «Venta»: «2 de Leche Gloria 400 g y 0.571 kg de Papa amarilla». Con `mas`, «… y 2 productos más».
- Con `anulada`, los de `tras_un_cierre` no dicen «Si no la conoces, anúlala.»
- Un motivo que la app no conoce: «Revísala: la app no sabe decir por qué. Actualiza la app.»

**La pantalla y sus avisos**

| Dónde | Pasa | Texto |
| --- | --- | --- |
| Inicio | hay nuevas | 1 venta por revisar. Toca para verla. · 3 ventas por revisar. Toca para verlas. |
| Ventas | hay alguna marcada | Ventas por revisar · 3 nuevas (1: «1 nueva»; 0: «Ya las revisaste») |
| Ventas por revisar | partes | Nuevas · Ya las revisaste |
| | botón fijo, con nuevas | Ya la revisé · Ya revisé las 3 |
| | mientras | Guardando… |
| | sin respuesta | No hay conexión con el servidor. Toca «Ya revisé las 3» otra vez. (nombra el botón como está ahora: si después llegó otra, «Ya revisé las 4») |
| | ninguna | No hay ventas por revisar. Si una llega tarde o con algo raro, la verás aquí. |
| | sin internet | Para ver estas ventas necesitas internet. · «Probar de nuevo» |
| | sin internet, con la lista ya en pantalla | Sin internet. Puede haber más ventas por revisar. Para marcarlas necesitas internet. · el botón, apagado |
| | 403 | el mensaje del servidor |

El número del botón es `nuevas`, no cuántas se ven.

**Lo que revisa un toque** es lo que se veía un segundo antes. Si la lista cambió hace menos de 1 segundo (llegó otro `hasta`), se envía el `hasta` que se veía un segundo antes, aunque haya cambiado dos veces; si antes no había lista, el de ahora. Con 3 a la vista, llega la cuarta y el dedo baja 0.9 segundos después: se revisan 3 y queda «1 nueva». A 1 segundo o más, se revisan 4.

**Ingreso y bienvenida, con ventas en el celular**

| Pasa | Texto |
| --- | --- |
| Está enviando | Enviando 6 ventas… Deja la app abierta. (1: «Enviando 1 venta…») |
| Sin conexión, o el servidor no pudo recibirlas | Faltan enviar 6 ventas. Se enviarán solas cuando haya internet. No borres la app. (1: «Falta enviar 1 venta. Se enviará sola cuando haya internet. No borres la app.») |
| 401 | Faltan enviar 6 ventas. Se enviarán cuando vuelvas a entrar. No borres la app. (1: «Falta enviar 1 venta. Se enviará cuando vuelvas a entrar. No borres la app.») |
| Entraron todas | Listo. Se enviaron las 6 ventas que faltaban. (1: «Listo. Se envió la venta que faltaba.») |
| Alguna no aceptada | la de «Inicio»: 1 venta de S/ 12.00 no entró a tus cuentas. Toca para verla. |
| Una fila o todo `ventas.db` no se pudo leer, o el celular no pudo leer si hay sesión o sus pases | además de lo de arriba, el aviso de «Inicio»: Tu celular no pudo leer algunas ventas que faltaba enviar. |

- **De arriba abajo**: por qué se cerró (solo en «Ingreso»), la tarjeta, la no aceptada o la que ya estaba, y lo que no se pudo leer. Con cualquiera de ellas se van el dibujo y, en «Ingreso», el saludo.
- **Una venta sin pase que diga su bodega** cuenta en «Faltan enviar…». Si quedan solo de esas, vale el texto del 401: «Se enviarán cuando vuelvas a entrar». Nunca sale con el token de otra bodega.
- **Si unas pueden salir y otras no** (sin pase, o su bodega ya recibió un 401), se dice cada parte. Enviando: «Enviando 6 ventas… Deja la app abierta. Otras 2 se enviarán cuando vuelvas a entrar.» (1: «Otra se enviará cuando vuelvas a entrar.»). Sin conexión: «Faltan enviar 8 ventas: 6 se enviarán solas cuando haya internet y 2, cuando vuelvas a entrar. No borres la app.» (1: «1 se enviará sola cuando haya internet y 1, cuando vuelvas a entrar.»). Cuando salen las que podían, queda el texto del 401 con las demás.
- «Listo» y el aviso de lo que no se pudo leer salen juntos: las seis entraron y quedó una.

**Ajustes**, al tocar «Salir» con ventas por enviar: «Hay ventas que todavía no se enviaron. Si sales, se enviarán solas cuando haya internet. No borres la app. Toca «Salir» otra vez para salir.»

**Ventas de otra bodega**, con una sesión abierta. No se envían: esperan a que alguien salga, o entre a su bodega. Cuentan las que no tienen rechazo.

| Dónde | Texto |
| --- | --- |
| «Ventas por enviar», en gris, debajo de lo demás; en lugar de «No falta enviar ninguna venta.» si no hay nada más | En este celular faltan enviar 6 ventas de otra bodega. Se enviarán cuando alguien entre a ella. No borres la app. (1: «En este celular falta enviar 1 venta de otra bodega. Se enviará cuando alguien entre a ella. No borres la app.») |
| «Ajustes», una fila como «Ventas que no entraron a tus cuentas», que abre la anterior | Ventas de otra bodega · 6 ventas por enviar (1: «1 venta por enviar») |

No dicen cuánto suman ni de qué bodega son. «Inicio» no lo dice: ahí no se puede resolver ni quitar.

Mientras haya de esas, la tarjeta de la nube de «Ajustes» no dice que todo está guardado:

| La tarjeta decía | Dice |
| --- | --- |
| Tus datos están guardados en internet · Si pierdes o cambias tu celular, entra con tu número y tu PIN. | **Lo de esta bodega está guardado en internet** · Lo de otra bodega, todavía no. No borres la app ni sus datos. |
| Faltan enviar 3 ventas · Lo demás ya está guardado en internet. No borres la app ni sus datos hasta que se envíen. | **Faltan enviar 3 ventas** · Lo demás de esta bodega ya está guardado en internet. No borres la app ni sus datos hasta que se envíen. |

Cuál de las dos sale se decide como hasta ahora, y solo la segunda se toca. Cuántas son de otra bodega lo dice su fila, más abajo. Sin ventas de otra bodega, nada cambia.

**Ventas por enviar**, una rechazada por `venta_ya_guardada`:

> Esta venta ya estaba en tus cuentas, con otros datos. Vale la de «Ventas»: mírala antes de anotar nada.

Botones «Ver la que vale», solo con sesión, y «Ya la vi», que la quita de la pantalla: no pasa a «Anotadas aparte» ni suma ahí. No suma en «no entraron a tus cuentas» ni pide el cuaderno.

Para que se vea, «Inicio», «Ajustes» e «Ingreso» llevan a ella en el mismo lugar que las no aceptadas, si no hay de esas ni falta enviar nada: «1 venta ya estaba en tus cuentas. Toca para verla.» (3: «3 ventas ya estaban en tus cuentas. Toca para verlas.»), en gris. «Venta lista», si le toca a la que se acaba de hacer, dice lo mismo que «Ventas por enviar» y no «Anótala aparte». Sin sesión el texto es «Esta venta ya estaba en tus cuentas, con otros datos. No la anotes otra vez.»

**Ventas por enviar, sin sesión**: qué dice la tarjeta, debajo de «Faltan enviar 8 ventas» y su suma. Sale de cuántas pueden salir **en ese momento**, no de haber tocado: la app prueba sola cada 30 segundos y el texto cambia con ella.

| De las que faltan, pueden salir | Texto, antes y después de tocar | «Enviar ahora» |
| --- | --- | --- |
| todas | el de siempre: Están guardadas en tu celular. Se envían solas cuando hay internet y la app está abierta. | sí |
| 6 de 8 | Están guardadas en tu celular. 6 se envían solas cuando hay internet y la app está abierta. Las otras 2 se enviarán cuando vuelvas a entrar. (1 y 1: «1 se envía sola cuando hay internet y la app está abierta. La otra se enviará cuando vuelvas a entrar.») | sí |
| ninguna: sin pase, o tras un 401 | Están guardadas en tu celular. Se enviarán cuando vuelvas a entrar. (1: «Está guardada en tu celular. Se enviará cuando vuelvas a entrar.») | no sale: no enviaría nada |

Debajo del botón, después de tocarlo, solo cómo les fue a **las que pueden salir** en el último intento, también si después del toque la app probó sola o cambió cuántas faltan. Con los textos de la 007:

| Pasa | Debajo del botón |
| --- | --- |
| No hay internet | Todavía no hay conexión. Prende los datos o acércate a un wifi. |
| El servidor contestó, pero quedan de esas | No todas entraron. La app sigue probando sola. |
| Ya no queda ninguna que pueda salir: entraron, o llegó un 401 | nada. Baja el número de arriba, cambia el texto y se va el botón. Con lector, el texto nuevo se lee solo |

- «Faltan enviar… Se enviarán cuando vuelvas a entrar. No borres la app.» es de «Ingreso» y la bienvenida: aquí no se repite, porque el número está en el título y «No borres la app ni sus datos…», al final de la lista.
- La fila de una venta que ya no puede salir tampoco dice «La app sigue probando», aunque antes hubiera quedado trabada.
- Si hay ventas de dos bodegas, se cuentan juntas. Con sesión, nada cambia.

Sin sesión, una no aceptada solo tiene «Ya la anoté»: «Probar otra vez» vuelve al entrar. Un fiado dice solo «Fiado»: los nombres de los clientes ya se borraron (013).

**Celulares con tu cuenta** (013): en la pregunta cambia solo la última frase: «Si le faltan ventas por enviar, se enviarán solas cuando tenga internet.» El dibujo 32b no trae «Cuando tenga internet, dejará de ver…»: vale la de la 013.

## En el celular

- **`pases`** suma la bodega: `[número, token, bodega]`. La app anterior sigue leyendo los suyos, y los de ella, sin bodega, la reciben al cerrarse esa sesión. Un ingreso descartado (013) no deja pase. Al entrar o registrarse se guardan los de los 5 números más recientes, uno por número, y **no se suelta el de una bodega con ventas por enviar**: ni por ser el sexto, ni porque ese número entre a otra bodega. Por eso un número puede tener dos, de bodegas distintas; si vuelve a entrar a la misma, el nuevo reemplaza al viejo. Si los pases no se pueden leer al entrar, no se escribe encima. Al cerrarse la sesión, si ningún pase lleva su token (no se pudo guardar al entrar), se agrega primero, con su bodega y el número vacío: así lo vendido no sale con el token de una sesión anterior. El número vacío no cuenta entre los 5 ni reemplaza a nadie, pero sí en el tope de 10. Así llegan a 10 como máximo; de más, se va el más antiguo. Si la cola no se puede leer, no se suelta ninguno hasta ese tope. Si la sesión ya estaba cerrada al actualizar la app, ese pase no recibe bodega: lo que falte sale al volver a entrar.
- **La entrega**: sin sesión guardada, «Ingreso», la bienvenida y «Ventas por enviar» buscan en `ventas.db` ventas sin enviar ni rechazo de una bodega que tenga pase, primero la del pase más nuevo, y las envían con ese token, en el orden de siempre. Empieza al mostrar una de las tres, también después de «Salir», y sigue cada 30 segundos con la app a la vista y al volver a ella. Con 401 no insiste hasta que la app se cierre del todo y se abra otra vez: volver de segundo plano no cuenta.
- **No poder leer no es no tener.** Si falla la lectura de la sesión, de los pases o del archivo, no se envía nada, se dice, y se prueba otra vez a los 30 segundos. «Ventas por enviar» decide con lo mismo: solo si de verdad no hay sesión, o si no se puede saber, se abre sin ella.
- La entrega no toca la venta a medias ni la última, tampoco las de otra bodega.
- Con «Ya no entran más celulares» o con el PIN bloqueado a la vista, sigue enviando sin decirlo; la tarjeta se ve al volver.
- Con una sesión abierta, todo sale con su token, como hoy.
- Entrar mientras se entrega: la venta que iba en camino se envía otra vez y da 200.
- **Un rechazo que la app no conoce**: al vender, un 4xx con `codigo` y `mensaje`, que no sea 401 ni 429, vale como `venta_invalida` con ese mensaje. Queda en «no aceptadas», no trabada.
- **Un fiado sin `cliente`** en la respuesta también entró: la deuda llegará con la lista.
- **La página siguiente de las marcadas, en camino cuando llega otra vez la primera** (al revisar, al volver a la app o al abrir la pantalla): sirve mientras la última venta de la lista siga siendo la misma, haya o no ventas debajo de la primera página. Si la última cambió, se descarta, porque dejaría un hueco; y si quedan más, se pide otra enseguida desde la nueva última, sin esperar a que la persona baje. Si falla, sale «No se pudieron traer más. Toca para probar otra vez.» Así la lista nunca queda corta sin decirlo. Si ese aviso ya estaba a la vista cuando llega otra vez la primera, se trata igual que una en camino: con la misma última sigue a la vista; si la última cambió y quedan más, se pide otra desde la nueva última; si no quedan más, se quita.

| Había | Llega la primera página con | La que venía en camino |
| --- | --- | --- |
| 20 de 45 | las mismas 20 | sirve: quedan 40 |
| 40 de 45 | las mismas 20 primeras | sirve: quedan 45 |
| 20 de 45 | 3 nuevas y 17 de esas; las otras 3 siguen debajo | sirve: quedan 43 de 48 |
| 20 de 45 | 20 de 25 nuevas, ninguna de las que había | se descarta, y se pide desde la última de esas 20: quedan 40 de 70 |

- Las marcadas no se guardan en el celular. Se piden al mostrar «Inicio», «Ventas» o su pantalla y al volver a la app, una vez por minuto como máximo; al abrir su pantalla, tras revisar y tras anular una venta, siempre. También enseguida al volver la señal, con cualquiera de las tres a la vista, si el último pedido falló: la señal vuelve cuando la lista de productos baja después de no haber podido. Con 403 no se vuelven a pedir en esa sesión, y no se dice nada en «Inicio» ni en «Ventas». Desde la 022, «Inicio» tampoco espera el minuto cuando acaban de entrar ventas de la cola (`valores.md` de la 022).

## Permisos y «Siempre cuadra»

`mb_tienda` agrega `ventas.cierre` y cambia `bodegas.revisadas_hasta`. `mb_plataforma` cambia `sesiones.apartada_en`; `mb_tienda` sigue sin ver `sesiones`. La bitácora no cambia.

`cierre` está si y solo si lleva `tras_un_cierre`: lo impide la base. Las pruebas comprueban además, con el resto de las marcas, que `llego_tras_contar` sale del libro según su regla.
