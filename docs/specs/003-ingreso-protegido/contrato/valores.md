# 003 · Valores exactos

Lo que aquí no aparece sigue como en `docs/specs/002-registro-e-ingreso/contrato/valores.md`.

## Errores nuevos

Los 429 llevan además `espera_segundos`, entero de 1 o más; los otros errores no llevan ese campo.

| HTTP | `codigo` | `mensaje` |
| --- | --- | --- |
| 403 | `pin_actual_errado` | Ese no es tu PIN de ahora. Prueba otra vez. |
| 422 | `pin_igual` | El PIN nuevo es igual al de ahora. Elige otro. |
| 429 | `demasiados_intentos` | El PIN se escribió mal varias veces. Por seguridad, hay que esperar. |
| 429 | `demasiados_ingresos` | Entraste muchas veces hoy. |
| 429 | `conexion_frenada` | Hay muchos errores desde tu internet. Cambia de wifi a datos, o de datos a wifi, y prueba de nuevo. |
| 429 | `registros_frenados` | Hoy se crearon muchas bodegas desde tu internet. Cambia de wifi a datos, o de datos a wifi, y prueba de nuevo. |

Orden en `PUT /v1/pin`: 400, 401, `pin_invalido` (de cualquiera de los dos), `pin_igual`, `pin_facil`, 429, 403. En las otras rutas, el 429 va después de los 422.

## Celular conocido

`pase` es el token de la última sesión de esa cuenta en ese celular, abierta o cerrada. El celular es conocido si la huella de `pase` es de una sesión de la cuenta activa de ese número y esa sesión tiene `conocido = true`. Un `pase` que falta, es nulo o no sirve no da error: el celular es desconocido. `dispositivo` nunca decide nada.

Al cambiar el PIN, todas las sesiones de esa persona menos la que lo cambió quedan con `conocido = false`, también las ya cerradas.

## Topes

| Tope | Se cuenta por | Máximo | Dentro de | Al llegar al máximo |
| --- | --- | --- | --- | --- |
| Conocido | persona y `dispositivo` guardado en la sesión de `pase` | 5 | 24 horas | Bloqueo de 15 minutos |
| Número, corto | número normalizado | 5 | 24 horas | Bloqueo de 15 minutos |
| Número, largo | número normalizado | 10 | 24 horas | Bloqueo de 24 horas |
| Conexión | dirección | 30 | 60 minutos | Espera a que salga el más viejo |
| Registros | dirección | 10 | 24 horas | Espera a que salga el más viejo |
| Ingresos | persona | 30 | 24 horas | Espera a que salga el más viejo |

- El intento se cuenta **antes** de comparar el PIN. Uno rechazado con 429 no se cuenta en ningún tope.
- «Ingresos» cuenta los aciertos: cada sesión que se abre con PIN, sea ingreso (201) o registro repetido (200). Se cuenta después de comparar y antes de abrir la sesión. Lleno, da `demasiados_ingresos`; los demás topes se tratan como con cualquier PIN correcto. Si la sesión no se llega a abrir, se devuelve.
- Al vencer un bloqueo se empieza de cero en ese tope.
- Si el PIN era correcto: el tope «Conocido» vuelve a cero; en los demás se devuelve solo ese intento.
- Si no se llegó a comparar (503), se devuelve. Un pedido cortado por el celular queda contado.
- Con varios topes llenos se informa el primero en este orden: Número largo, Número corto, Registros, Conexión. En el registro, los de Número solo se miran si los otros dos tienen sitio y hay que comparar el PIN: con Registros lleno sale `registros_frenados`.
- Si el PIN era correcto pero luego falla la base (503), el intento también se devuelve.
- El bloqueo de un celular conocido sigue hasta vencer aunque ese celular vuelva a entrar como desconocido.

| Ruta | Topes |
| --- | --- |
| `POST /v1/sesiones`, conocido | Conocido |
| `POST /v1/sesiones`, desconocido | Número largo y corto, Conexión |
| `PUT /v1/pin` | Conocido |
| `PUT /v1/bodegas/{id}` | Registros y Conexión, antes de calcular nada |

En el registro: con 201 se devuelve Conexión; con 409, Registros; con 200, ambos. Si hay que comparar el PIN (mismo celular y misma bodega) se cuentan antes también los dos de Número; si están llenos da 429 y se devuelven Registros y Conexión. Con el cupo de registros lleno tampoco se acepta repetir uno. El bloqueo de un número no impide registrarlo si no tiene cuenta.

## Conexión

1. La dirección es la del otro extremo del socket. Lo escrito en cabeceras no cuenta.
2. Si ese extremo es exactamente `PROXY_DE_CONFIANZA`, vale el **último** valor de `X-Forwarded-For`, juntando todas las líneas de esa cabecera en orden. Lo que haya delante no importa, aunque no sea texto. Si falta o no es una dirección, vale la del proxy.
3. IPv4 dentro de IPv6 (`::ffff:203.0.113.7`) es la IPv4. En IPv6 cuentan los primeros 64 bits.
4. `PROXY_DE_CONFIANZA` es una sola dirección. Antes de comparar, las dos pasan por la regla de la IPv4 dentro de IPv6: `10.0.0.2` y `::ffff:10.0.0.2` son la misma. Los 64 bits no se aplican aquí. Sin ella no hay proxy. Mal escrita, el servidor no arranca y dice «PROXY_DE_CONFIANZA no es una dirección».

## Qué se guarda de los intentos

`clave` es SHA-256 de: clave del servidor, `|`, tipo de tope, `|`, dato. Ni el celular ni la dirección se guardan ni van al registro del programa.

## Turnos

4 cálculos de Argon2 a la vez, como en la 002: 1 reservado para celulares conocidos y cambios de PIN, 3 para el resto. Antes, los pedidos pasan de uno en uno en dos filas: la de su conexión y la de su cuenta o número. En cada una, los de celulares conocidos van aparte de los demás. La de la conexión va primero, antes de contar en la base: quien manda cientos a la vez solo se demora a sí mismo. Toda la espera junta dura 5 segundos como máximo; luego, 503 `no_disponible`.

## Acciones que se anotan

| `accion` | Cuándo | `dispositivo` |
| --- | --- | --- |
| `bodega_registrada` | Registro con 201; no se anota además `ingreso` | el del pedido |
| `ingreso` | Ingreso con 201 o registro repetido con 200 | el del pedido |
| `ingreso_bloqueado` | El error que causa un bloqueo de una cuenta que existe; una fila aunque llene dos topes | el conocido, o vacío |
| `pin_cambiado` | Cambio con 204 | el de la sesión |
| `salida` | La sesión estaba abierta y se cerró con «Salir»; con otro motivo de cierre no se anota | el de la sesión |

`ingreso_bloqueado` es la única que no va en la misma transacción que su acción: si la fila falla, el bloqueo se mantiene, el intento queda contado y se responde 503.

`objeto`, `antes` y `despues` van vacíos en todas. Los topes de conexión no se anotan: no son de una bodega. Motivo de cierre al cambiar el PIN: `pin_cambiado`.

## Cómo se dice la espera

Minutos hacia arriba; desde 60 minutos, horas hacia arriba. Texto: «Podrás probar otra vez en …».

| Segundos | Texto |
| --- | --- |
| 1 · 60 | 1 minuto |
| 61 | 2 minutos |
| 900 | 15 minutos |
| 3540 | 59 minutos |
| 3541 · 3600 | 1 hora |
| 3601 | 2 horas |
| 86400 | 24 horas |

En un aviso de `demasiados_intentos` o `demasiados_ingresos`, la app une el mensaje del servidor y ese texto con un espacio y punto final. En los dos frenos por conexión muestra solo el mensaje.

## En el celular

`expo-secure-store`, además de `dispositivo` y `sesion`:

- `pases`: `[["900480317","<token>"]]`, lista del más reciente al más antiguo, con 5 números como máximo. El número son las últimas 9 cifras de lo escrito. Se guarda junto con `sesion` al registrarse o ingresar y no se borra al salir ni con `sesion_cerrada`. Si no se puede leer, se ingresa sin `pase`; si no se puede guardar, se entra igual.

## Casos raros en la app

- `sesion_cerrada` que llega tarde, cuando ya hay otra sesión guardada: no borra nada ni cambia de pantalla.
- El celular no puede borrar la sesión: «Tu celular no pudo cerrar la sesión. Prueba de nuevo.» En la lista, con el botón «Probar de nuevo».
- `/ajustes` o `/cambiar-pin` sin sesión guardada: va a la bienvenida, como la lista.
- Un 429 sin `espera_segundos`: solo el mensaje, como aviso.
