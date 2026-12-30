# 021 · Valores exactos

✔ = probado el 2026-12-28 con una sonda en PostgreSQL 16 · ◐ = supuesto. Lo que no está aquí sigue como en la 003, 013, 014 y 020.

## Rutas

| Ruta | Quién | Responde |
| --- | --- | --- |
| `GET /v1/ayuda` | cualquiera | 200 con `whatsapp`, o vacío. No toca la base |
| `POST /v1/pin/olvidado` | quien tiene un código | 201 `PinCreado` |
| `POST /v1/sesiones` | como hoy | acepta `cerrar_los_demas`; con él, el 201 trae `celulares_cerrados` |
| `POST /v1/panel/bodegas/{bodega_id}/codigos-de-pin` | el administrador | 201 `CodigoDePin` |
| `PUT /v1/panel/bodegas/{bodega_id}/liberacion` | el administrador | 200 con la bodega como quedó |

En el panel vale el orden de la 020; el 429 va al final. Las dos rutas nuevas del panel no llevan cuerpo; `{}` también vale, y otra cosa da 400.

## Errores nuevos

| HTTP | `codigo` | `mensaje` |
| --- | --- | --- |
| 401 | `codigo_de_pin_errado` | Ese código no sirve: está mal escrito, venció o ya se usó. Si ya creaste tu PIN nuevo, entra con él. |
| 409 | `bodega_sin_dueno` | El número de esta bodega se liberó. Nadie entra con ella. |
| 409 | `bodega_activada` | Esta bodega ya tuvo un pago anotado. Su número no se puede liberar. |
| 429 | `demasiados_codigos` | Hoy se crearon 20 códigos. Por seguridad, hay que esperar. |

`sesion_cerrada`, en la app, por el motivo nuevo:

| `motivo_cierre` | `mensaje` |
| --- | --- |
| `pin_restablecido` | Se creó un PIN nuevo para tu cuenta con un código del administrador. Si no fuiste tú, escríbele. |
| `numero_liberado` | Este número es de otra persona y ya no entra a esta bodega. Crea la tuya con tu propio número. |

El segundo se dice aunque la persona ya no esté activa; con los demás motivos sigue la regla de la 013.

## El código

- **12 cifras al azar**, todas igual de probables; puede empezar en 0. Se muestra de a cuatro: `1234 5678 9012`.
- **Se guarda solo su huella**: `SHA-256(clave del servidor | "|codigo_de_pin|" | id de la persona | "|" | las 12 cifras)`. Con la base robada no se saca.
- **Uno por persona.** Crear otro reemplaza la fila; usarlo la borra ✔.
- **Renovar la cuenta del administrador** (020) borra todos los códigos sin usar, de todas las bodegas, y su tope de 20 empieza de cero. Uno que iba en camino con la sesión cerrada tampoco se guarda: la sesión se mira dentro de la misma transacción. Así, quien robó el panel no se queda con nada.
- **Vale 24 horas exactas** desde que se creó, según el reloj de la base. Vencido, la fila queda hasta crear otro o liberar: ya no sirve de nada.
- Es del dueño activo de esa bodega: de otro no sirve. No se vuelve a mostrar. Crearlo toma el candado de la bodega, para no cruzarse con «Liberar».
- Lo escrito con espacios lo limpia la app. En el servidor, lo que no son 12 cifras es un código errado.

**Adivinar**: 30 errores por hora y conexión. Con 1 000 conexiones sin parar las 24 horas son 720 000 pruebas contra 1 000 000 000 000: 7 de cada 10 millones ✔. Por eso un error **nunca** cuenta en el número: un extraño no puede bloquear a nadie con esta ruta.

## Usar el código

1. 400; 422 `celular_invalido`, `pin_invalido`, `pin_facil`.
2. Fila de la conexión. **Se cuenta el intento** en «Conexión» de la 003, el mismo de los PIN errados. Lleno: 429 `conexion_frenada`.
3. Se mira el código. Si no sirve: 401. Lo que no tiene cuenta hace el mismo trabajo.
4. Solo con un código bueno se cifra el PIN, en el turno reservado. Así un extraño no gasta turnos.
5. En la fila de accesos, y todo o nada: el candado; **borrar el código, si todavía sirve y la persona sigue activa** (si no, 401); el PIN; cerrar y dejar de conocer todas las sesiones de la persona, también las ya cerradas; en Básico, cerrar los demás celulares con `otro_celular`; abrir la sesión; la bitácora; y poner en cero «Número largo», «Número corto», «Ingresos» y «Conocido» de este celular.

- El intento bueno se devuelve. No cuenta en «Ingresos».
- **No mira el tope de Negocio**: podrían quedar seis (la 013 ya lo admite). Si no, cinco vendedores dejarían afuera al dueño.
- `restablecido` es cuándo se creó el código.
- Se puede poner el mismo PIN de antes: no se dice que era ese.
- Las sesiones que ya estaban cerradas conservan su motivo y su hora.

## Qué pasa con cada cosa

| | Al crear el código | Al usarlo | Al liberar el número | Al entrar cerrando los demás |
| --- | --- | --- | --- | --- |
| PIN | sigue el de antes | el nuevo | nadie entra | sigue |
| Celulares abiertos | siguen | se cierran los de la persona | se cierran todos | se cierran todos menos este |
| Siguen conocidos | sí | no | sí | sí |
| Bloqueos y topes del número | siguen | a cero | siguen | siguen |
| Ventas por enviar de un celular cerrado | — | salen al entrar en él con el PIN nuevo | salen solas a la bodega de antes, marcadas | salen solas, marcadas (014) |
| Código pendiente | reemplaza al anterior | se borra | se borra | sigue |

Un código sin usar no cambia nada: al vencer, todo sigue como antes. Tampoco lo anula cambiar el PIN: si no, quien robó el celular y sabe el PIN lo anularía.

## Entrar cerrando los demás

Con `cerrar_los_demas: true`, el PIN correcto y si entra **el dueño**, antes de mirar el plan y el tope: a todo celular de la bodega con sesiones sin cerrar, menos este, se le hace lo de «Cerrar un celular» de la 013, de cualquier persona. Motivo `cerrado_por_el_dueno`, `apartada_en` y una fila `celular_cerrado` por cada uno que estaba abierto, con el mismo `objeto` que en la 013.

- `celulares_cerrados`: cuántos estaban abiertos. 0 si no había, o si entra un vendedor.
- Manda sobre `cerrar`. Cuenta en «Ingresos» como cualquier ingreso.
- Sin el campo, la respuesta no trae `celulares_cerrados`.

Con un ladrón que cierra sin parar: entrando como hoy lo sacaron 100 de 100 veces; así, ninguna ✔.

## Liberar

Con el candado, en este orden:

1. No existe: 404. Tiene **alguna** fila en `pagos_suscripcion`, también deshecha: 409 `bodega_activada`.
2. Nadie activo: 200, sin cambios.
3. Todas sus personas dejan de estar activas, se cierran sus sesiones con `numero_liberado`, se borran sus códigos y se anota.

La bodega y sus datos quedan, sin dueño. **`panel_activar` de la 020 mira lo mismo**: sin dueño activo, 409 `bodega_sin_dueno`. Sin eso, en 101 de 200 rondas quedó liberada y pagada ✔.

## Topes y bitácoras

| Tope | Cuánto |
| --- | --- |
| Códigos creados, por administrador | 20 en las últimas 24 horas, que se van corriendo. Un 404 o un 409 se devuelve |
| Números liberados, por administrador | 20 en las últimas 24 horas, en un contador aparte. Un 404, un 409 o repetir una ya liberada no cuenta. Lleno: 429 `demasiados_codigos` con `espera_segundos` y el mensaje «Hoy se liberaron 20 números. Por seguridad, hay que esperar.» |

El orden al liberar: 404; 409; si ya estaba liberada, 200 sin contar; contar; liberar. Si no terminó en liberada, se devuelve lo contado. Renovar la cuenta del administrador pone los dos contadores en cero.

| Dónde | `accion` | `objeto` |
| --- | --- | --- |
| `bitacora_admin` | `codigo_de_pin_creado` | la persona |
| `bitacora_admin` | `numero_liberado` | — |
| `bitacora` de la bodega | `pin_restablecido`, sin otra `ingreso` | — |

Un código errado no se anota: cualquiera llenaría la tabla.

## Permisos en la base ✔

| | `mb_plataforma` | `mb_tienda` |
| --- | --- | --- |
| `codigos_de_pin` | leer, agregar, reemplazar y borrar | nada |
| `usuarios.activo` | cambiar | nada nuevo |

## Un dato, dos programas

| Dato | Quiénes lo leen | Para que no difieran |
| --- | --- | --- |
| Código | El panel lo muestra, WhatsApp lo lleva, la app lo saca del texto y el servidor lo compara | La app manda 12 cifras y el servidor no limpia nada. Una prueba pasa el mensaje que arma el panel por el lector de la app |
| Celular del dueño | La base, el panel y `wa.me` | El enlace se arma con las 9 cifras del servidor y `51` delante, nunca con lo que escribió la persona |
| Vencimiento | La base decide; el panel lo muestra | El panel recibe `vence` y no suma horas |
| Contacto | El servidor lo revisa; la app arma el enlace | La misma regla de un celular. La app usa solo 9 cifras; otra cosa vale como vacío |

**Leer el código** (app): el primer grupo de 12 cifras, con un espacio (de cualquier clase) o un guion como máximo entre dos, sin otra cifra pegada ✔. Si la casilla ya tenía un código y se pega otro, vale el que se pegó.

| Pegan | Queda |
| --- | --- |
| el mensaje entero, de abajo | `1234 5678 9012` |
| `123456789012` · `1234-5678-9012` | `1234 5678 9012` |
| `1234 5678 901` · 13 cifras seguidas | lo escrito, y al tocar el botón: El código tiene 12 números. |

## El contacto

`CONTACTO_WHATSAPP`, en `infra/.env`, que git ignora. Un celular, con las reglas de la 002. Vacío, solo espacios o sin la variable: no hay. Mal escrito, el servidor no arranca: «CONTACTO_WHATSAPP no sirve: escribe un celular de 9 números». Nunca va en el repositorio, en un registro ni en una captura; en los ejemplos, `900 000 009`.

## En la app

| Dónde | Pasa | Texto |
| --- | --- | --- |
| Ingreso | «¿Olvidaste tu PIN?», al tocarlo | abre «Olvidé mi PIN» |
| | lo sacó el servidor | Cerrar mi cuenta en los otros celulares · Márcalo si perdiste un celular o te sacan apenas entras. Los demás tendrán que entrar otra vez con su PIN. |
| Cambiar mi PIN | debajo de «Tu PIN de ahora» | ¿Olvidaste tu PIN? |
| Registro | 409 `celular_registrado`, bajo el aviso | Yo no creé esa cuenta |
| Olvidé mi PIN | título | Olvidé mi PIN |
| | pasos | 1. Escríbenos por WhatsApp desde el celular con el que te registraste. · 2. Ahí te enviaremos un código de 12 números. · 3. Con ese código creas tu PIN nuevo. |
| | botones | Escribir por WhatsApp · Ya tengo mi código |
| | sin contacto, el paso 1 y sin el primer botón | 1. Escríbele por WhatsApp a quien te alquila la app, desde el celular con el que te registraste. |
| | debajo | ¿Perdiste el chip? Pide a tu operador el mismo número. Por seguridad, solo enviamos el código a ese número. · Tus ventas por enviar no se pierden. No borres la app. |
| | sin internet | Necesitas internet para pedir tu código. |
| Mi número ya tiene cuenta | título | Mi número ya tiene cuenta |
| | texto | Si la cuenta es tuya, entra con tu PIN. · Si otra persona usó tu número, escríbenos por WhatsApp desde ese celular. Lo revisamos y te avisamos cuando quede libre. |
| | sin contacto, el segundo y sin el primer botón | Si otra persona usó tu número, escríbele por WhatsApp a quien te alquila la app, desde ese celular. Lo revisa y te avisa cuando quede libre. |
| | botones | Escribir por WhatsApp · Ya tengo cuenta |
| WhatsApp | se abre con | Hola. Olvidé mi PIN de Mi Bodega. · Hola. Mi número ya tiene una cuenta en Mi Bodega y yo no la creé. |
| | no se abre | Tu celular no pudo abrir WhatsApp. Escríbenos al 900 000 009. |
| Crear mi PIN nuevo | título | Crear mi PIN nuevo |
| | casillas | Tu celular · El código que te dieron (cambiado en la 023) · Tu PIN nuevo · Repite tu PIN nuevo |
| | bajo el código | Puedes pegar el mensaje entero. |
| | bajo el PIN | No uses 123456, tu número ni números repetidos. |
| | nota | Se cerrará tu cuenta en tus otros celulares. Nunca te llamaremos para pedirte este código. |
| | botón | Crear mi PIN |
| | no son iguales | Los dos PIN nuevos no son iguales. |
| | sin internet, y el botón apagado | Necesitas internet para crear tu PIN. |
| | código errado | el mensaje · Pedir otro código |
| | sin respuesta | No hay conexión con el servidor. Prueba de nuevo. Si dice que el código no sirve, tu PIN ya cambió: entra con el nuevo. |
| Inicio, una vez | entró con código | Listo. Ya vale tu PIN nuevo. El administrador lo restableció hoy, 10:40 a. m. |
| | entró cerrando 1 o más | Cerramos 1 celular. ¿Perdiste uno? Cambia también tu PIN. (2: «Cerramos 2 celulares.») · Cambiar mi PIN |

- La opción sale con el recado del cierre o con `cerrada=si`, siempre apagada.
- «Crear mi PIN nuevo» guarda la sesión como un ingreso. Los avisos de «Inicio» van en memoria.
- En segundo plano se borran solo los dos PIN. Al salir de la pantalla, todo.
- Un 404 en `/v1/ayuda` es de un servidor anterior: vale como sin contacto. Sin internet, la pantalla va como sin contacto, con su aviso, y se arregla sola en 60 segundos o menos al volver la señal.
- Un 503 al crear el PIN se lee como «sin respuesta».
- Los avisos de «Inicio» se van al pasar a otra pantalla, y no vuelven.
- «Listo. Tu PIN cambió.», y el fallo que llega tarde, los dice una vez la pantalla a la que se vuelve: «Inicio», «Mis celulares» o «Ajustes», con la misma pieza que ya usa «Ajustes». Al irse de ella, se quita. Si se vuelve a otra, espera a la primera de las tres que se abra.
- Desde «Cambiar mi PIN» sí hay una cuenta abierta: la sesión nueva reemplaza a la de antes.

## En el panel

| Dónde | Pasa | Texto |
| --- | --- | --- |
| Bodega | botones, bajo «Activar o ampliar» | Olvidó su PIN · Liberar número (solo sin pagos) |
| | sin dueño, en lugar del celular y de los tres botones | Sin celular: su número se liberó. |
| Bodegas | sin dueño, en la fila | Sin celular |
| Olvidó su PIN | título | Olvidó su PIN |
| | bajo el título | el nombre de la bodega · 900 000 001 · Registrada el 22/12/2026 |
| | comprobar | Antes de crear el código, comprueba que es el dueño: · Te escribió por WhatsApp desde 900 000 001. Si fue desde otro número, no sigas. · Te dijo el nombre de su bodega y más o menos cuándo la registró. · Ya comprobé las dos cosas |
| | aviso | Su PIN y sus celulares siguen igual hasta que use el código. Si le creas otro, el anterior deja de servir. |
| | si no la creó | ¿Dice que no creó esta bodega? No le des un código: vería datos de otra persona. Usa «Liberar número». |
| | botones | Crear código · Cancelar · Creando… |
| | creado | Código para 900 000 001 · 1234 5678 9012 · Vence el 29/12/2026, 10:40. Sirve una vez. |
| | botones | Copiar mensaje (después, «Copiado») · Abrir su WhatsApp · Listo |
| | debajo | Pega el mensaje en ese chat y en ningún otro. Al salir de aquí no se vuelve a mostrar. |
| | no se pudo copiar | Cópialo a mano, del recuadro. |
| | sin respuesta | No sabemos si se creó. Toca «Crear código» otra vez: el de antes dejará de servir. |
| Los dos topes | 429, en «Olvidó su PIN» y en «Liberar» | el mensaje del servidor y, en la línea de abajo, «Prueba otra vez en 5 horas.», escrito como en «Ingreso» |
| Liberar | pregunta | ¿Liberar 900 000 001? · Hazlo solo si te escribieron desde ese número y dicen que no crearon esta bodega. Quien la usa ya no podrá entrar. Sus datos se guardan, pero nadie los verá. No se puede deshacer. |
| | casilla y botones | Me escribieron desde 900 000 001 · Sí, liberar · No |
| | listo | Listo. 900 000 001 ya puede crear su bodega. |
| | sin respuesta | No sabemos si se liberó. Toca «Sí, liberar» otra vez. |

**El mensaje**, que se ve en un recuadro y se copia:

```text
Hola. Este es tu código para crear un PIN nuevo en Mi Bodega:
1234 5678 9012
Vence el 29/12/2026, 10:40 y sirve una vez.
En la app toca «¿Olvidaste tu PIN?» y luego «Ya tengo mi código».
No se lo des a nadie. Si no lo pediste, no hagas nada: tu PIN sigue igual.
```

- «Abrir su WhatsApp» es un enlace a `https://wa.me/51900000001`, **sin texto**: un enlace con el código quedaría en el historial del navegador. Con `noopener noreferrer`.
- Queda en el portapapeles de la computadora hasta copiar otra cosa.
- El código se va a los 30 minutos sin tocar nada, con la sesión (020). Al irse de la página, la sesión se cierra: «Atrás» no trae nada. En el recuadro va con espacios comunes, para poder copiarlo a mano.
- En las imágenes, siempre `1234 5678 9012`.
