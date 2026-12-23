# 013 · Valores exactos

Lo que aquí no aparece sigue como en `valores.md` de la 002 y la 003.

## Errores nuevos

| HTTP | `codigo` | `mensaje` |
| --- | --- | --- |
| 409 | `tope_de_celulares` | Tu bodega ya usa todos los celulares que permite su plan. Para entrar en este, hay que cerrar uno. |
| 404 | `celular_no_existe` | Ese celular ya no está en tu lista. |

Al ingresar, el 409 es `TopeDeCelulares`: suma `celulares`, vacío si quien entra no es el dueño. Al repetir un registro es un `ErrorApi`, sin lista.

## Qué plan tiene una bodega

El de `bodegas.plan`: `negocio` al registrarse, durante la prueba y después, hasta que la 020 permita cambiarlo.

| `plan` | Tope |
| --- | --- |
| `basico` | 1 |
| `negocio` | 5, contando el del dueño |

Un valor que no se conoce es una falla (503), nunca Negocio.

Para probar Básico en desarrollo, con la bodega inventada que se quiera:

```
docker compose -f infra/docker-compose.yml exec db psql -U mb_migra -d mi_bodega \
  -c "UPDATE bodegas SET plan = 'basico' WHERE nombre = 'Bodega inventada'"
```

## Qué es un celular abierto

Un `dispositivo` con una sesión, al menos, sin cerrar, usada en los últimos 90 días y de una persona activa. Se cuenta por bodega.

## Entrar

Vale para `POST /v1/sesiones` y para un registro repetido. Va después de comparar el PIN y de contar el ingreso, en una transacción que toma primero el candado de la bodega:

1. La persona ya no está activa, o su PIN cambió: como en la 003.
2. **Básico**: se cierran las sesiones de los demás celulares, con motivo `otro_celular`. Entra.
3. **Negocio**: si viene `cerrar` y quien entra es el dueño, se cierra ese celular como en «Cerrar un celular». Después, si hay 5 **otros** abiertos, 409: todo se deshace, también ese cierre. Si no, entra.

- Un celular que ya estaba abierto no ocupa otro lugar, y sus sesiones de antes siguen.
- `cerrar` se pasa por alto si no es de esa bodega, si ya estaba cerrado, en Básico, o si entra un vendedor.
- Un 409 devuelve lo contado en «Ingresos», «Conocido», «Número» y «Conexión», igual que un acierto.
- El orden de las respuestas: 400, 422, 429 por errores, 401, 429 `demasiados_ingresos`, 409.

## Ver los celulares

`GET /v1/dueno/celulares`. 401, 403 `solo_dueno`, 200.

| Campo | Qué es |
| --- | --- |
| `id` | La sesión más nueva de ese celular. Nunca el `dispositivo` |
| `modelo` | El de esa sesión, o `null` |
| `entro` | Cuándo empezó esa sesión |
| `usado` | El uso más reciente de cualquiera de sus sesiones |
| `este` | Es el que pregunta. En el 409, siempre `false` |
| `tope` | 1 o 5 |

Orden: este primero; después, del último usado al más antiguo; empatados, el que entró después; al final, por `id`. Si el plan bajó, puede haber más que `tope`: salen todos.

## Cerrar un celular

`DELETE /v1/dueno/celulares/{celular_id}`. Orden: 400, 401, 403 y, con el candado:

1. La sesión de quien lo pide ya se cerró: 401. No se cierra nada.
2. La bodega nunca tuvo una sesión con ese `id`: 404.
3. Se cierran **todas** las sesiones abiertas de ese celular, de cualquier persona, con motivo `cerrado_por_el_dueno`. 200 con los que quedan. Si ya estaba cerrado, 200 igual.

El dueño puede cerrar el suyo: el pedido siguiente da 401. La app no lo ofrece; para eso está «Salir». `conocido` no cambia.

## Por qué se cerró

Un token cerrado sigue dando 401 `sesion_cerrada`. Cambia solo el `mensaje`:

| `motivo_cierre` | `mensaje` |
| --- | --- |
| `otro_celular` | Entraron con tu cuenta desde otro celular. Tu plan permite usar uno a la vez. |
| `cerrado_por_el_dueno` | El dueño cerró la sesión de este celular. |
| `salir`, `pin_cambiado`, vencida, no existe, o la persona no está activa | Vuelve a entrar con tu celular y tu PIN. |

## Bitácora

| `accion` | Cuándo | `objeto` | `dispositivo` |
| --- | --- | --- | --- |
| `celular_cerrado` | El dueño cerró uno que estaba abierto, desde la lista o al ingresar. Una fila por celular | el `id` que pidió | desde el que lo pidió |

Al ingresar va antes de la fila `ingreso`, en la misma transacción. En Básico, el celular que sale no lleva fila: lo dicen `ingreso` y el motivo de su sesión. El modelo no se escribe ahí.

## El modelo

En el celular se junta `Brand` y `Model`, de `Platform.constants`. La marca va con mayúscula inicial, y se omite si el modelo ya empieza con ella.

| `Brand` | `Model` | Se envía |
| --- | --- | --- |
| `samsung` | `SM-A145M` | Samsung SM-A145M |
| `Redmi` | `23053RN02A` | Redmi 23053RN02A |
| `motorola` | `moto g54` | Motorola moto g54 |
| `OPPO` | `OPPO A17` | OPPO A17 |
| `Infinix` | vacío | Infinix |
| no hay, como en la versión web | no hay | no se envía |

En el servidor, se limpia como un nombre (002) y se corta en 40 caracteres, sin dejar un espacio al final. Nunca rechaza:

| Llega | Se guarda |
| --- | --- |
| `  Samsung   SM-A145M ` | Samsung SM-A145M |
| `Moto` + U+202E + `rola` | Motorola |
| 45 letras `a` | 40 letras `a` |
| 39 letras `a`, un espacio y `bc` | 39 letras `a` |
| vacío, `---`, solo emojis, con un carácter U+0000, o sin el campo | nada |
| un número en lugar de un texto | 400 `pedido_invalido` |

## Textos en la app

El nombre es `modelo` o, si no hay, «Celular sin nombre». Las horas las escribe `escribirCuando`; ejemplos vistos el 23 de diciembre.

| Dónde | Pasa | Texto |
| --- | --- | --- |
| Ajustes | la fila | Celulares con tu cuenta · Mira cuáles están abiertos |
| Ajustes | sin internet | Celulares con tu cuenta · Necesita internet |
| La lista | título | Celulares con tu cuenta |
| La lista | tope de 5 | 3 de 5 celulares abiertos |
| La lista | tope de 5, llena | 5 de 5 celulares abiertos · Para entrar en otro, cierra uno. |
| La lista | tope de 1 | Tu plan permite usar un celular a la vez. Si entras en otro, este se cierra. |
| Una fila | es este | Samsung SM-A145M · Este celular |
| Una fila | los demás | Redmi 23053RN02A · Se usó ayer, 6:15 p. m. · Entró el 2 de diciembre · «Cerrar» |
| Una fila | entró hoy o ayer | Entró hoy · Entró ayer |
| La lista | solo este, con tope de más de 1 | No hay otro celular abierto. |
| La pregunta | | ¿Cerrar Redmi 23053RN02A? · Dejará de ver tus ventas y tus datos. Para volver a entrar pedirá el PIN. · Si le faltan ventas por enviar, se enviarán cuando vuelva a entrar. · «Sí, cerrar» · «No» |
| La pregunta | mientras | Cerrando… |
| Listo | | Redmi 23053RN02A quedó cerrado. · ¿Lo perdiste? Cambia también tu PIN. · «Cambiar mi PIN» |
| Sin respuesta | al cerrar, encima de «Sí, cerrar» | No hay conexión con el servidor. Toca «Sí, cerrar» otra vez. |
| Sin respuesta | al abrir la lista | el `SIN_CONEXION` de siempre · «Probar de nuevo» |
| El último uso | otro día | Se usó **el** 20 de diciembre, 4:40 p. m. `escribirCuando` no pone «el»: solo sirve igual con hoy y ayer. La hora no se parte |
| Sin internet | | Necesitas internet para cerrar un celular. |
| 403, 404 o 503 | | el mensaje del servidor. Con 404 la lista se pide otra vez |
| Tope, al ingresar | título | Ya no entran más celulares |
| Tope, al ingresar | con lista | Tu plan permite 5 celulares a la vez. Elige cuál cerrar para entrar en este. |
| Tope, al ingresar | nada elegido | botón apagado: Elige un celular |
| Tope, al ingresar | elegido | botón: Cerrar ese y entrar |
| Tope, al ingresar | llegó otra lista | Entró otro celular mientras elegías. Elige otra vez. |
| Tope, al ingresar | lista vacía | Tu bodega ya usa todos los celulares que permite su plan. Pídele al dueño que cierre uno: en su celular, en «Ajustes». |
| Ingreso | se cerró | el `mensaje` del servidor |

El número de «Tu plan permite 5…» es cuántos trae la lista.

## En el celular

- **No se guarda nada nuevo.** El PIN escrito queda en memoria solo mientras «Ya no entran más celulares» está a la vista.
- El mensaje del cierre viaja en memoria, no en la dirección. Si la app murió en medio, «Ingreso» dice el texto de siempre.
- `pases` no cambia.
