# 020 · Valores exactos

✔ = probado el 2026-12-27 con una sonda desechable · ◐ = supuesto. Los días son de Lima. «Último día» es el último cubierto, entero.

## Rutas

| Ruta | Responde |
| --- | --- |
| `POST /v1/panel/sesiones` | 201 con el token |
| `DELETE /v1/panel/sesiones/actual` | 204 |
| `POST /v1/panel/bodegas/buscar` | 200 con hasta 50 bodegas |
| `GET /v1/panel/bodegas/{bodega_id}` | 200 con la bodega, sus pagos y `si_activas` |
| `PUT /v1/panel/bodegas/{bodega_id}/activaciones/{activacion_id}` | 200 con la bodega como quedó |
| `DELETE /v1/panel/bodegas/{bodega_id}/activaciones/{activacion_id}` | 200 con la bodega como quedó |

- **Orden**: 400, 401, 503 si no llegó su turno, 422, 404, 409.
- Toda respuesta de `/v1/panel/` lleva `Cache-Control: no-store`.
- El servidor no envía cabeceras que dejen usar la API desde otra página, como hasta hoy.

## Errores

| HTTP | `codigo` | `mensaje` |
| --- | --- | --- |
| 401 | `credenciales_invalidas`, en el panel | El usuario, la contraseña o el código no son correctos. Cada código sirve una sola vez: espera el siguiente. |
| 401 | `sesion_cerrada`, en el panel | Vuelve a entrar con tu usuario, tu contraseña y tu código. |
| 429 | `conexion_frenada`, en el panel | Hay muchos errores desde tu internet. Por seguridad, hay que esperar. |
| 429 | `demasiados_intentos`, en el panel | El código se escribió mal varias veces. Si no fuiste tú, alguien sabe tu contraseña: crea otra desde el servidor. |
| 401 | `sesion_cerrada`, en la app, por `cambio_de_plan` | Tu plan ahora permite usar un solo celular. Para usar este, entra otra vez. |
| 404 | `bodega_no_existe` | Esa bodega ya no está. |
| 404 | `activacion_no_existe` | Ese pago no está en esta bodega. |
| 409 | `bodega_cambiada` | Esta bodega cambió mientras la mirabas. Revisa cómo está y hazlo otra vez si hace falta. |
| 409 | `activacion_ya_guardada` | Este pago ya se había guardado con otros datos. Vale el primero. |
| 422 | `meses_invalidos` | Elige de 1 a 12 meses. Una bodega no puede quedar pagada a más de 24 meses de hoy. |
| 422 | `monto_invalido` | El monto va de S/ 0.00 a S/ 99999.99. |

Los seis últimos son nuevos. Los demás ya existen y solo cambia el texto.

## La cuenta del administrador

Nace, se recupera y se cambia con una sola orden, en la computadora donde corre el servidor:

```bash
docker compose -f infra/docker-compose.yml run --rm administrador ejemplo
```

`ejemplo` es el usuario: de 3 a 20 letras sin tilde o números, en minúsculas. Otro: «El usuario lleva de 3 a 20 letras minúsculas o números, sin espacios ni tildes.»

**Lo que muestra**, y nada más:

```text
Usuario:     ejemplo
Contraseña:  xxxxx-xxxxx-xxxxx-xxxxx
Clave para tu app de códigos (tipo: basada en la hora):
             XXXX XXXX XXXX XXXX XXXX XXXX XXXX XXXX
Guarda la contraseña donde solo tú la veas. No se vuelve a mostrar.
Agrega la clave en tu app y escribe el código de 6 números que ves:
```

- Con el código correcto guarda y dice «Listo. Ya puedes entrar al panel.» Tras 3 códigos malos, o sin nadie que escriba: «No se guardó nada. Corre la orden otra vez.», y sale con error. **Hasta entonces la base no cambia.**
- Si el usuario ya existe, antes dice «Ese usuario ya existe. Al terminar, su contraseña y su app de códigos de antes dejan de servir, y se cierran sus sesiones.»
- **Contraseña**: 20 signos al azar de `abcdefghijkmnpqrstuvwxyz23456789` (32 signos, sin `l`, `o`, `0` ni `1`): 100 bits. La crea el servidor; nadie elige una fácil. Se guarda con Argon2id y la clave del servidor, como un PIN.
- **Clave de la app**: 20 bytes, en base32 ✔. No se guarda: son los primeros 20 bytes de `SHA-256(clave del servidor | "|totp|" | sal)`, y la base tiene solo la `sal`, de 16 bytes al azar. Con la base robada no se saca ningún código.
- **Código**: TOTP de 6 cifras, SHA-1 y 30 segundos, como lo espera toda app de códigos ✔ (los seis ejemplos de la norma RFC 6238). Vale desde 30 segundos antes hasta 30 después de los suyos ✔.
- **Un código sirve una vez**: se guarda el número de su paso y solo entra uno mayor. De dos a la vez entra uno.

## Entrar

En este orden:

1. Fila y tope de la conexión.
2. La contraseña. Sin ese usuario se hace el mismo trabajo, contra una de mentira.
3. Con la contraseña correcta, y **antes** de mirar el código, se cuenta el intento en los dos topes de códigos.
4. El código, su paso, la sesión y la bitácora, en una transacción.

| Tope | Cuánto | Al pasarse |
| --- | --- | --- |
| Errores por conexión, aparte de los del PIN | 10 en 1 hora | 429 `conexion_frenada` |
| Códigos malos **con la contraseña correcta**, por administrador | 5: 15 minutos. 10 en 24 horas: 24 horas | 429 `demasiados_intentos` |

- **Una contraseña errada nunca bloquea la cuenta**: si no, cualquiera dejaría afuera al administrador. Con 100 bits no hace falta.
- **Lo escrito**: al usuario se le quitan los espacios de los extremos y se pasa a minúsculas; a la contraseña, los espacios y los guiones, y también se pasa a minúsculas; al código, los espacios. Un código vacío o que no son 6 cifras es un código malo: 401, y cuenta.
- Un 429 `demasiados_intentos` no suma otro error a la conexión. Con la contraseña robada y cientos de conexiones se puede demorar unos segundos el ingreso de celulares nuevos; crear otra contraseña lo corta.
- Un acierto se devuelve de los topes; los errores de antes siguen contando.
- Quien ya robó la contraseña acierta un código con 3 de cada 1 000 000 intentos, y tiene 10 al día: 1.1 % en un año ✔.
- La orden de arriba cambia la sal, y con ella los topes empiezan de cero: así vuelve a entrar quien quedó afuera.

## La sesión

- Token de 64 cifras, en su propia tabla. El de una bodega da 401 en `/v1/panel/`, y este da 401 en todo lo demás.
- Vive **solo en la memoria de la página**: ni cookie, ni `localStorage`, ni dirección. Al recargar o abrir otra pestaña hay que entrar otra vez, con otro código.
- Dura 30 minutos sin pedir nada, y 8 horas como máximo. Se mira en cada pedido, y otra vez al tomar su turno.
- Puede haber varias a la vez: una por pestaña.
- El panel vuelve solo a «Ingreso» a los 30 minutos sin tocar nada, aunque no haya internet, y no deja a la vista ninguna bodega.

## Qué se ve de una bodega

**Nombre, celular del dueño, plan, estado, último día, cuándo se registró, y los pagos que anotó el administrador.** Nada más: ni ventas, clientes, fiados, productos, costos, gastos, vendedores ni celulares usados.

## Estado

Sale del día de hoy, de `prueba_hasta` y de `pago_hasta`. Si las dos existen, manda la más lejana.

| Hoy | Estado |
| --- | --- |
| Hasta el último día pagado | `activa` |
| Si no, hasta el último día de prueba | `prueba` |
| Si no, los 5 días que siguen al último día | `gracia` |
| Después | `solo_ver` |

Con último día 2027-02-06: el 06 `activa`, del 07 al 11 `gracia`, el 12 `solo_ver` ✔. Cambia a las 00:00 de Lima (05:00 UTC).

## Fechas al activar

Se suman meses desde el día siguiente al último cubierto: quien paga antes no pierde días, y quien paga en la gracia no los gana. En «solo ver» se cuenta desde hoy, con hoy incluido. Si el mes no tiene ese día, vale el último que tenga.

Registrada el 2026-12-22: su prueba cubre hasta el 2027-01-06. ✔ con dos cálculos distintos, en Python y en PostgreSQL.

| # | Hoy | Prueba hasta | Pagado hasta | Estado | Meses | Queda hasta |
| --- | --- | --- | --- | --- | --- | --- |
| F1 | 2026-12-28 | 2027-01-06 | — | `prueba` | 1 | 2027-02-06 |
| F2 | 2027-01-11 | 2027-01-06 | — | `gracia` | 1 | 2027-02-06 |
| F3 | 2027-01-12 | 2027-01-06 | — | `solo_ver` | 1 | 2027-02-11 |
| F4 | 2027-02-01 | 2027-01-06 | 2027-02-06 | `activa` | 1 | 2027-03-06 |
| F5 | 2027-02-11 | 2027-01-06 | 2027-02-06 | `gracia` | 1 | 2027-03-06 |
| F6 | 2027-02-12 | 2027-01-06 | 2027-02-06 | `solo_ver` | 1 | 2027-03-11 |
| F7 | 2027-02-01 | 2027-01-06 | 2027-02-06 | `activa` | 12 | 2028-02-06 |
| F8 | 2027-01-31 | 2026-12-01 | — | `solo_ver` | 1 | 2027-02-27 |
| F9 | 2028-01-31 | 2026-12-01 | — | `solo_ver` | 1 | 2028-02-28 |
| F10 | 2026-12-31 | 2026-12-01 | — | `solo_ver` | 2 | 2027-02-27 |
| F11 | 2027-02-01 | 2027-01-06 | 2028-01-31 | `activa` | 12 | 2029-01-31, justo el tope |
| F12 | 2027-02-01 | 2027-01-06 | 2028-02-01 | `activa` | 12 | 422 `meses_invalidos` |

- **Tope**: lo que queda no pasa de 24 meses contados desde hoy.
- El plan nuevo vale enseguida, también en la prueba o con meses pagados. No se calcula ninguna diferencia de dinero.
- El panel no suma fechas: las recibe en `si_activas`.

## Activar y deshacer

`activacion_id` nace en el panel al abrir el formulario. `ultimo_dia` es el que se vio. Toda activación lo mueve hacia adelante ✔, así que basta para notar que algo cambió.

| Pasa | Resultado |
| --- | --- |
| El mismo pedido dos veces, o veinte a la vez | 200 todas, un solo pago |
| Se repite después de deshacerlo | 200 con la bodega de ahora. No revive |
| Mismo `activacion_id`, otro plan, meses, monto o día | 409 `activacion_ya_guardada`, también si ya se deshizo |
| Repetir uno que ya se guardó, aunque hoy pase del tope o cambie el día | se reconoce primero: 200 |
| Pasa del tope y además la bodega cambió | 422 primero |
| Dos pestañas activan 1 mes viendo lo mismo | un 200 y un 409 `bodega_cambiada` |
| Se confirma pasada la medianoche y la fecha ya es otra | 409 `bodega_cambiada` |
| Deshacer la última | 200: vuelven el plan y el `pago_hasta` de antes |
| Deshacerla otra vez | 200, sin cambios |
| Deshacer una que no es la última sin deshacer | 409 `bodega_cambiada` |
| Deshacer F4 y luego F1 | queda como recién registrada: `negocio`, sin pago |
| Deshacer la de otra bodega | 404 `activacion_no_existe` |

- **Corregir** es deshacer y activar otra vez, bien. No hay otra forma de cambiar un plan o una fecha. Si se corrige cuando lo de antes ya venció, los meses cuentan desde hoy; el resumen muestra la fecha antes de guardar.
- Si otra pestaña deshizo un pago y la fecha que se ofrece es la misma, no hay aviso: queda igual que lo que se ve, y el libro dice las dos cosas.
- Nada se borra: la fila deshecha sigue a la vista, tachada.
- **Monto**: céntimos, de 0 a 9 999 999. Con 0 se lee «Sin cobro». El panel no sabe cuánto cuesta cada plan.

**Al pasar de Negocio a Básico**, activando o deshaciendo (renovar Básico no cierra nada), y en la misma transacción: se cierran con motivo `cambio_de_plan` todas las sesiones abiertas, menos las del celular abierto que el dueño usó último. El uso se anota cada 10 minutos (013): si usó dos en ese rato, puede quedar el otro, y basta con entrar otra vez. Si el dueño no tiene ninguno abierto, queda el último que usó alguien. Lo que esos celulares ya vendieron entra igual, sin marca. Después del cierre vale lo mismo que con `otro_celular` (014). Volver a Negocio no las reabre.

## Buscar

| `filtro` | Cuáles | Orden |
| --- | --- | --- |
| `por_vencer` | Último día de hoy a 7 días más, y las que están en gracia. También pruebas | La que vence antes, primero |
| `solo_ver` | Las que están en ese estado | La que venció hace menos, primero |
| `todas` | Todas | La registrada hace menos, primero |

- 50 por página. A igual fecha, por identificador, de menor a mayor. `siguiente` lleva el lugar exacto: una bodega nueva no repite ni salta filas.
- **Texto**, 40 letras como máximo, contadas en el servidor después de quitar los espacios de los extremos; con más, 400. Vacío o solo espacios es como no enviarlo. Si tiene 3 cifras o más y ninguna letra, busca en el celular, leído como al registrarse: valen solo las cifras, y se quita un `51` de adelante si quedan 11 o si va escrito `+51`, aunque esté a medio escribir. Si no, en el nombre, sin mirar mayúsculas ni tildes: `nandu` halla «Bodega Ñandú». `%` y `_` son letras comunes.
- Con 10 000 bodegas, 16 milisegundos ✔.

## Qué queda anotado

`bitacora_admin`: quién, cuándo, acción, bodega y pago. Sin nombres, celulares, contraseñas ni códigos.

`administrador_creado` · `administrador_renovado` · `ingreso` · `salida` · `codigo_bloqueado` · `bodega_activada` (`despues`: céntimos) · `activacion_deshecha` (`objeto`: el pago deshecho)

Una contraseña errada no se anota: cualquiera llenaría la tabla. Repetir un pedido no anota otra vez.

## Permisos en la base ✔

| Tabla | `mb_plataforma` | `mb_tienda` |
| --- | --- | --- |
| `administradores` | leer; cambiar `ultimo_paso` | nada |
| `sesiones_admin` | leer, agregar; cambiar `usada_en` y `cerrada_en` | nada |
| `bitacora_admin` | solo agregar, sin leer | nada |
| `pagos_suscripcion` | leer y agregar | nada |
| `bodegas.plan`, `.pago_hasta` | **no puede escribirlos**, tampoco al registrar una bodega: solo los mueve el libro | nada nuevo |

Crear o renovar un administrador lo hace solo `mb_migra`, con la orden.

## Un dato, dos programas

| Dato | Quiénes lo leen | Para que no difieran |
| --- | --- | --- |
| Fechas | `dominio` y PostgreSQL | Solo `dominio` suma. PostgreSQL recibe el día y lo guarda como las 00:00 de Lima. El filtro se compara con `situacion` |
| Texto buscado | El panel, Rust y PostgreSQL | El tope lo pone el servidor. Mayúsculas, tildes y `%` se tratan en SQL, igual que el nombre |
| Monto | El panel, de lo escrito a céntimos; el servidor, un entero | El servidor mira sus topes en el entero que recibió, y la pantalla muestra lo que él devolvió |
| Usuario, contraseña y código | El panel los manda como se escribieron | Solo el servidor los limpia |

## Que no frene las ventas

- Lo que pide un administrador, después de mirar su sesión, va de uno en uno, con 5 segundos de espera.
- Activar y deshacer hacen además la fila de accesos de esa bodega, no la de sus ventas.
- Comprobar la contraseña usa los turnos de los celulares que nunca entraron, no el reservado.

## Pantallas y textos

Una columna de 560 de ancho como máximo, igual en computadora y en celular.

| Dónde | Pasa | Texto |
| --- | --- | --- |
| Ingreso | título | Panel de Mi Bodega |
| | casillas | Usuario · Contraseña · Código de 6 números |
| | debajo del código | Está en la app de códigos de tu celular. |
| | botón | Entrar · Entrando… |
| | ayuda | ¿Perdiste la contraseña o tu app de códigos? Se crean otras desde la computadora del servidor. El README dice cómo. |
| | 429 | el mensaje, y «Prueba otra vez en 15 minutos.», que baja solo. Desde 2 horas: «en 24 horas», hacia arriba |
| | sin conexión | el aviso de siempre, y la casilla del código queda vacía: el anterior quizá ya se usó. «Probar de nuevo» la enfoca |
| | 401 al usar el panel | vuelve aquí, con el mensaje del servidor |
| Bodegas | arriba | Bodegas · Salir |
| | debajo | Tu ingreso anterior: 26/12/2026, 21:40. Si no fuiste tú, crea otra contraseña desde el servidor. |
| | buscar | Busca por nombre o celular |
| | filtros | Por vencer · Solo ver · Todas |
| | cada fila | nombre; celular; plan; estado; y una frase de abajo |
| | más | Ver más |
| | nada | Ninguna bodega vence en estos días. · Ninguna bodega está en «Solo ver». · Todavía no hay bodegas. · No encontramos ninguna con «…». |
| Frase | `prueba` | Prueba hasta el 06/01/2027 |
| | `activa` | Pagado hasta el 06/02/2027 |
| | `gracia` | Venció el 06/02/2027 |
| | `solo_ver` | Venció el 06/02/2027 |
| Estado | etiqueta | En prueba · Activa · En gracia · Solo ver |
| Bodega | arriba, bajo el estado | Registrada el 22/12/2026 |
| | botones | Activar o ampliar · Volver |
| | pagos | Pagos anotados · Todavía no hay pagos. · 1 mes · Básico · S/ 30.00, o «Sin cobro» · Anotado el 01/02/2027. Usuario: {usuario} · Deshecho |
| | el último | Deshacer |
| Activar | preguntas | ¿Qué plan? Básico: un celular / Negocio: hasta 5 celulares · ¿Cuántos meses? · ¿Cuánto te pagó? |
| | bajo el monto | Si no le cobraste, escribe 0. |
| | monto vacío o mal escrito | Escribe cuánto te pagó, por ejemplo 30 o 30.50. |
| | resumen | Quedará en plan Básico hasta el 06/02/2027. |
| | pasa de Negocio a Básico | Se cerrará en sus celulares, menos en el último que usó el dueño. |
| | botones | Sí, activar · Cancelar · Guardando… |
| | ya no cabe ni 1 mes (`si_activas` vacío) | en la bodega, en lugar del botón: Ya está pagada hasta el 06/01/2029. Por ahora no se puede ampliar más. |
| | listo | Listo. Pagado hasta el 06/02/2027. |
| | listo, pero ese pago ya se deshizo en otra pestaña | Ese pago ya se deshizo. Mira cómo quedó la bodega. |
| | sin respuesta | No sabemos si se guardó. Toca «Probar de nuevo»: no se anotará dos veces. |
| Deshacer | pregunta | ¿Deshacer este pago? Volverá al plan Negocio, hasta el 06/01/2027. Los celulares que se cerraron tienen que entrar otra vez. |
| | si vuelve de Negocio a Básico | además: Se cerrará en sus celulares, menos en el último que usó el dueño. |
| | sin respuesta | el aviso de «sin conexión» |
| | botones | Sí, deshacer · No |
| | listo, arriba de la ficha | Listo. Ese pago ya no cuenta. |
| Todas | sin conexión | No hay conexión con el servidor. Revisa tu internet y prueba de nuevo. · Probar de nuevo |

- El monto acepta punto o coma, y dos decimales como máximo. `30.` y `.5` no valen. El aviso sale al salir de la casilla; «Sí, activar» sigue apagado hasta que todo esté bien. Se convierte a céntimos sin decimales de por medio.
- Un 409 cierra el formulario, muestra el mensaje y trae la bodega de ahora. No reenvía solo.
- «Probar de nuevo» usa el mismo `activacion_id`, también tras un 503, que se lee como «sin respuesta». Mientras no se sabe, el formulario no se puede cambiar. «Cancelar» tras no saber si se guardó trae la bodega otra vez.
- «Atrás» del navegador va a la lista, no fuera del panel. La dirección nunca lleva un nombre, un celular ni un token.
- Al buscar se espera a que deje de escribir, o «Enter». Al volver de una bodega se pide la lista otra vez, con el mismo filtro y lo buscado, desde la primera página.
- Tras activar o deshacer, el teclado queda en el aviso.
- «Salir» lleva a «Ingreso» aunque no haya internet: la sesión vence sola en el servidor. Un pedido sin respuesta se corta a los 10 segundos. El tiempo con la computadora suspendida también cuenta.
- Tras «Salir», «Atrás» no muestra nada de antes. Una respuesta tardía de otra sesión se bota.
- Los nombres se muestran como texto. Uno de 40 letras baja de renglón sin partir palabras.

## Cabeceras del panel

En `panel/cabeceras.ts`, para `vite preview` ahora y para el servidor de publicación después ◐:

```text
Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self' data:; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'
X-Content-Type-Options: nosniff
Referrer-Policy: no-referrer
Cache-Control: no-store
```

Con `npm run panel` no van: Vite necesita código dentro de la página, y solo se abre en `localhost`.
