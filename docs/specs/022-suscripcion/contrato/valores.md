# 022 · Valores exactos

✔ = probado en PostgreSQL 16, el 2026-12-28 con una sonda y el 2026-12-29 con la 0019 ya sobre la 0018 definitiva · ◐ = supuesto. Horas y días, de Lima. «Último día» y los cuatro estados son los de la 020. Lo que no está aquí sigue como en la 007, 014, 020 y 021.

## Rutas

| Ruta | Quién | Responde |
| --- | --- | --- |
| `GET /v1/dueno/suscripcion` | el dueño | 200 `MiSuscripcion`. 401, 403 `solo_dueno`, 503 |
| `GET /v1/productos` | todos | como hoy, y además `solo_ver`: si la bodega lo está ahora |

`solo_ver` es todo lo que sabe un vendedor: ni el plan ni las fechas.

## Errores

| HTTP | `codigo` | `mensaje` |
| --- | --- | --- |
| 403 | `solo_ver`, nuevo | Tu bodega está en «Solo ver»: puedes mirar todo, pero no anotar nada nuevo. |
| 429 | `ventas_en_espera`, nuevo | Hay muchas ventas por entrar. Siguen guardadas en este celular y entrarán cuando se active el plan. |
| 422 | `venta_invalida`, ya existe | Esta venta se hizo más de 3 días después de que tu bodega quedó en «Solo ver». Anótala en tu cuaderno. Si se activa tu plan, toca «Probar otra vez». |

- **El 403 `solo_ver` va al final**: 400, 401, 403 `solo_dueno`, 422, 404, 409 y recién ahí `solo_ver`. Repetir algo que ya entró antes de vencer da su 200 de siempre: no es nada nuevo.
- Con `solo_ver` no se guarda nada, tampoco en el disco: poner una foto lo mira antes de escribir el archivo, después de sus 409 y antes de borrar las que sobran. Con la foto que el producto ya tiene da 200, como hoy; si faltaba su archivo, lo escribe.
- **Vender va en este orden**: 200 si es repetida, 409, 422 por el cierre del celular, 422 por «Solo ver», 404 y al final el 429. Así solo espera la que de verdad va a entrar.
- **El 429 no trae `espera_segundos`**: nadie sabe cuándo se activará. El celular la vuelve a enviar solo, como a toda la que quedó esperando. Una app anterior no conoce el código y hace lo mismo.

## Desde cuándo

`bodegas.solo_ver_desde`, que calcula la base. Es lo más tarde de dos cosas:

1. Las 00:00 del día que sigue al último de gracia.
2. La última vez que el administrador movió el plan, o cuando se instaló esta versión.

La segunda está por «Deshacer»: si se deshace el 20 un pago hecho el 12, «Solo ver» empieza el 20 y no el 12. Si no, se rechazarían ventas hechas cuando sí se podía vender.

| Pasa | Solo ver desde |
| --- | --- |
| Registrada el 2026-12-22, sin pagar: último día 2027-01-06 | 2027-01-12, 00:00:00 ✔ |
| Pagada hasta el 2027-02-06 | 2027-02-12, 00:00:00 ✔ |
| Ya vencida al deshacer su pago | ese momento ✔ |
| Ya vencida al instalar esta versión | ese momento ✔ |

- Manda el reloj del servidor, siempre. El del celular no decide nada. Al guardar se compara la hora en que empezó a guardarse (`now()`), que puede ser un instante anterior a conseguir el turno: lo que empezó antes de la medianoche todavía entra. Lo que sí se mira ya con el turno es `solo_ver_desde`, por si se activó mientras esperaba.
- **Al activar deja de estarlo en el acto**, sin tocar nada más. Nada se borró ni se movió.

## Qué se puede en «Solo ver»

Vale igual para el dueño y para un vendedor.

| | Operaciones |
| --- | --- |
| **No entra**: 403 `solo_ver` | crear y editar un producto (las dos rutas) · poner y quitar una foto · llegó mercadería (las dos rutas) · corregir el stock · crear y corregir un cliente · **anotar y anular un pago de fiado** · anular una venta · anotar y quitar un gasto |
| **Tiene su regla** | vender: «Ventas que llegan» |
| **Sigue igual** | todo lo que solo lee · etiquetas · «Ya revisé» de las marcadas · registrar una bodega · entrar y salir · cambiar el PIN, o crear otro con un código · ver y cerrar celulares · todo el panel |
| **Lo que falta programar, decidido** | descargar los datos (025), borrar la cuenta (027), y anonimizar o entregar los datos de un cliente (026): sí. Ocultar (026) y crear un vendedor (023): no. Quitarle el acceso o restablecerle el PIN (023): sí |

En la app, sin servidor, siguen: imprimir, enviar por WhatsApp y recordar una deuda.

Son 14 operaciones en la primera fila ✔ (contadas en `cliente/openapi.json`). De las 30 que no son GET, quedan vender y 15 que siguen igual ✔. Una prueba exige que toda operación que escribe esté en una de las filas: una ruta nueva sin clasificar la hace fallar.

## Ventas que llegan

Solo se mira si la bodega **está** en «Solo ver» cuando la venta toma su turno. Se suma a «Tras un cierre» de la 014, que no cambia: si una de las dos rechaza, no entra; si las dos marcan, lleva las dos marcas.

Solo ver desde el 2027-01-12, 00:00:00 ✔:

| Se hizo, según el servidor | Llega | Queda |
| --- | --- | --- |
| el 11, 11:00 p. m. | el 12, 10:00 a. m. | sin marca |
| el 12, 12:05:00 a. m. | el 12, 10:00 a. m. | sin marca |
| el 12, 12:05:01 a. m. | el 12, 10:00 a. m. | `en_solo_ver` |
| el 14, 6:00 p. m. | el 20, 9:00 a. m. | `en_solo_ver` |
| el 15, 12:00:00 a. m. | el 20, 9:00 a. m. | `en_solo_ver` |
| el 15, 12:00:01 a. m. | el 20, 9:00 a. m. | 422 |
| el 14, 6:00 p. m., con el celular 2 años adelantado | el 20, 9:00 a. m. | `en_solo_ver` y `hora_corregida`, el 14 |
| el 11, con el celular 2 años adelantado, que corrigió su hora antes de enviar | el 20, 9:00 a. m. | `en_solo_ver` y `hora_corregida`, el 20: no se sabe cuándo se hizo, y no se rechaza por eso |
| cualquiera de estas | ya activada | sin `en_solo_ver` |

- **Repetida**: 200, aunque el plazo haya pasado.
- El motivo `en_solo_ver` sale el último en «Ventas por revisar».
- **Un fiado** entra igual y sube la deuda.
- La respuesta trae `productos` y `cliente` como siempre: quien mira puede verlos.
- **Tope**: si ya llegaron 2 500 ventas marcadas desde que empezó «Solo ver», la siguiente recibe 429 `ventas_en_espera` y **sigue en la cola** del celular; al activar entra sola. Son cinco celulares con la cola llena (RNF-04 y S10): nadie de buena fe llega. Mirarlo toma 2 milisegundos con 200 000 ventas ✔.
  - Solo espera la que llevaría la marca. Una hecha antes de quedar en «Solo ver» entra siempre, llegue cuando llegue: mentir en eso pide una app alterada, y se acepta (ADR 0016).
  - Cuentan las marcadas que llegaron desde `solo_ver_desde`. Si se activa y después se deshace, la cuenta empieza otra vez.

## `MiSuscripcion`

| Campo | Qué es |
| --- | --- |
| `plan`, `estado`, `ultimo_dia` | como en el panel |
| `vende_hasta` | el último día de gracia: `ultimo_dia` más 5 |
| `quedan` | cuántos días faltan para `ultimo_dia`; 0 es hoy. Vacío en `gracia` y `solo_ver` |
| `vende_hasta_hoy` | hoy es `vende_hasta` |
| `celulares` | cuántos a la vez: 1 o 5, de `Plan` |
| `cambio_hoy` | el administrador movió el plan hoy, y hay un pago que vale: `pago_hasta` no está vacío |

| Hoy | Prueba hasta | Pagado hasta | `estado` | `vende_hasta` | `quedan` | `vende_hasta_hoy` |
| --- | --- | --- | --- | --- | --- | --- |
| 2027-01-01 | 2027-01-06 | — | `prueba` | 2027-01-11 | 5 | no |
| 2027-01-06 | 2027-01-06 | — | `prueba` | 2027-01-11 | 0 | no |
| 2027-01-07 | 2027-01-06 | — | `gracia` | 2027-01-11 | — | no |
| 2027-01-11 | 2027-01-06 | — | `gracia` | 2027-01-11 | — | sí |
| 2027-01-12 | 2027-01-06 | — | `solo_ver` | 2027-01-11 | — | no |
| 2027-02-25 | 2027-01-06 | 2027-02-28 | `activa` | 2027-03-05 | 3 | no |

Ni montos, ni pagos, ni quién lo anotó.

El día en que se instala esta versión, `cambio_hoy` sale también en las bodegas que ya tenían un pago. Se deja así: lo que dice es cierto, y al día siguiente se va.

## Avisos antes de vencer

Solo al dueño y solo en «Inicio». Ni ventanas, ni sonido, ni notificación, ni nada en «Escanear», «Venta actual» o «Cobrar». Con una venta a medias no sale. Uno a la vez: el primero que se cumpla. Se toca y abre «Mi plan».

| Cuándo | Texto |
| --- | --- |
| `gracia` | Tu plan terminó. Puedes vender hasta el 11 de febrero. Toca para ver tu plan. |
| `gracia`, el último día | Tu plan terminó. Hoy es el último día para vender. Toca para ver tu plan. |
| `cambio_hoy` | Listo. Tu plan es Básico, hasta el 6 de febrero. |
| `quedan` de 5 a 2 | Tu plan termina el 6 de febrero. Toca para ver tu plan. |
| `quedan` 1 · 0 | Tu plan termina mañana. Toca para ver tu plan. · Tu plan termina hoy. Toca para ver tu plan. |

En la prueba, «Tu prueba gratis termina…». En la gracia dice siempre «Tu plan terminó»: el día está en «Mi plan».

Con un aviso a la vista, «Hoy vendiste» va más baja y sin la canasta (02m), para que no empuje lo de vender.

## La app en «Solo ver»

**Quién decide**: lo último que dijo el servidor, que se guarda en el celular. Nunca la fecha del celular: una mal puesta no bloquea a quien pagó, ni desbloquea a quien no.

| Pasa | Qué hace la app |
| --- | --- |
| Llega `solo_ver: true` | no deja **empezar** otra venta. La que está a medias se termina y se cobra |
| Sin internet cuando vence | sigue vendiendo, hasta los 3 días sin conexión de la 007. Al volver, lo vendido entra según la tabla |
| Sin internet, y lo último que supo es `true` | sigue en «Solo ver», aunque se cierre la app |
| Llega `solo_ver: false` | vuelve todo solo: con la app a la vista, en 30 segundos o menos, **también mientras todavía envía lo vendido sin señal**. «Probar de nuevo» pregunta en el momento |
| Un 403 `solo_ver` al guardar | lo escrito queda en la pantalla, se dice el mensaje y se baja la lista enseguida |
| Una respuesta de un servidor anterior, sin `solo_ver` | vale `false` |

«Solo ver» manda sobre «Conéctate para seguir vendiendo» y sobre el reloj.

**Lo que se apaga**: el botón queda a la vista y apagado, con una línea por pantalla: «En «Solo ver» no se puede anotar.» También sin internet: esa línea, no la otra. En «Venta» y «Venta lista», que además tienen WhatsApp, sin internet se suma «WhatsApp necesita internet», en vez de «WhatsApp y anular necesitan internet».

| Pantalla | Apagado | Sigue |
| --- | --- | --- |
| Inicio | la cuadrícula, «Lo más vendido» y buscar: en su lugar, la tarjeta | los avisos de ventas de siempre, si tocan («Faltan enviar N ventas», las que no entraron a tus cuentas y las que hay por revisar); «Hoy vendiste», «Ver ventas» y «Ver resumen», debajo |
| Escanear | la cámara: en su lugar, la tarjeta | |
| Productos · Detalle | «Agregar» · «Editar», «Llegó más» y «Corregir» o «Contar» | buscar, filtros, etiqueta |
| Fiados · Cuenta · Pago | «Cliente nuevo» · «Registrar pago» y el lápiz · «Anular pago» | «Recordar por WhatsApp» |
| Ventas · Venta · Venta lista | «Anular venta» | «Enviar», «Imprimir», «Ya revisé» |
| Gastos | «Anotar gasto» y el tacho | la lista |
| Cualquier formulario ya abierto, o abierto por un enlace | «Guardar» | lo escrito |
| Ajustes | nada | todo |

## Textos

| Dónde | Pasa | Texto |
| --- | --- | --- |
| Tarjeta, en Inicio y Escanear | título | Tu bodega está en «Solo ver» |
| | dueño | Tu plan terminó el 6 de febrero. Puedes ver todo lo tuyo, pero no vender ni anotar. Tus datos siguen guardados. |
| | dueño, si no se sabe la fecha | Tu plan terminó. Puedes ver todo lo tuyo… (lo demás, igual) |
| | botones del dueño | Ver mi plan · Probar de nuevo |
| | quien no es dueño, según un 403 del plan | Por ahora no se puede vender ni anotar. Avísale al dueño. |
| | su botón | Probar de nuevo |
| | tocó «Probar de nuevo» y sigue | Todavía no está activo. |
| | sin internet | Para saber si ya se activó, conéctate a internet. |
| Inicio | con una venta a medias; no se toca, y los avisos de ventas van aparte | Termina esta venta. Después no se podrá empezar otra: tu bodega está en «Solo ver». |
| Ventas por enviar | la última respuesta fue 429 `ventas_en_espera` | el mensaje del servidor |
| Ventas por revisar | `en_solo_ver` | Se hizo cuando tu bodega ya estaba en «Solo ver». Está en tus cuentas. |
| | la misma, anulada | Se hizo cuando tu bodega ya estaba en «Solo ver». |
| Ajustes | fila | Mi plan · Negocio, hasta el 6 de febrero (sin saberlo: «Mira hasta cuándo lo tienes») |
| Mi plan | título | Mi plan |
| | arriba | Plan Negocio, con su etiqueta: En prueba · Activo · Terminó · Solo ver |
| | `prueba` | Tu prueba gratis termina el 6 de enero de 2027. |
| | `activa` | Lo tienes hasta el 6 de febrero de 2027. |
| | `gracia` | Terminó el 6 de febrero de 2027. Puedes seguir vendiendo hasta el 11 de febrero de 2027. |
| | `solo_ver` | Terminó el 6 de febrero de 2027. Puedes ver todo lo tuyo, pero no vender ni anotar. Tus datos siguen guardados. |
| | qué incluye | Qué incluye · Negocio: «Hasta 5 celulares a la vez». Básico: «Un celular a la vez. Si entras en otro, este se cierra.» · en los dos: «Ventas, stock, fiados, gastos, resumen y etiquetas» |
| | el otro plan | También hay plan Básico: un celular a la vez. · También hay plan Negocio: hasta 5 celulares a la vez. |
| | para seguir | Para seguir o cambiar de plan · Habla con quien te alquila la app. Cuando lo active, tu celular se entera solo. |
| | botón, si hay contacto | Escribir por WhatsApp |
| | WhatsApp se abre con | Hola. Quiero hablar de mi plan de Mi Bodega. |
| | sin internet | Necesitas internet para ver tu plan. · Probar de nuevo |
| | 403 | el mensaje del servidor, que `usePlan()` da en `mensaje` |

- **Ningún texto lleva precio, cuenta, número de Yape ni la palabra «paga»**: lo comprueba una prueba. El porqué, en `spec.md`, «Preguntas».
- **Mientras no se sepa si es el dueño**, la tarjeta dice lo del dueño sin fecha: hoy no hay otros. La 023, que crea a los vendedores, lo sabrá desde que entran.
- La fila «Mi plan» de «Ajustes» está siempre, y se quita cuando un 403 del plan dice que no es el dueño.
- El contacto es el de `GET /v1/ayuda` (021). Sin él, no hay botón.
- Las fechas de los avisos van sin año, y las de «Mi plan», con año.

- Un pago cuya respuesta se perdió no se repite desde la app en «Solo ver»: si entró, sale en la cuenta del cliente.

## En el celular

- `solo_ver` se guarda en `catalogo.db`, en una tabla nueva, con su bodega. Se va con el catálogo, al salir o al cambiar de cuenta. Una versión anterior de la app no la mira.
- «Mi plan» vive en memoria. Se pide como las marcadas (014): al mostrar «Inicio», «Ajustes» o «Mi plan» y al volver a la app, una vez por minuto como máximo; y sin esperar si cambió `solo_ver`, o si volvió la señal y el último pedido había fallado. Con 403 no se pide más en esa sesión.
- **«N ventas por revisar»** suma una excepción a su minuto (014, «En el celular»): si la cola termina de enviar y entró al menos una venta, se vuelve a pedir una vez por tanda, no por venta. Con «Inicio» a la vista, enseguida; si no, al volver a «Inicio», aunque no haya pasado el minuto. Si no entró ninguna, no se pide. Si ese pedido falla, queda lo que se veía. Tras un 403 sigue sin pedirse.
- Si no llega, no hay aviso: no se muestra uno viejo ni se calcula con el reloj del celular.
