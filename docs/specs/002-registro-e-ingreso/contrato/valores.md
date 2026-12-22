# 002 · Valores exactos

## Errores

Cuerpo: `{"codigo":"…","mensaje":"…"}`. La app muestra `mensaje` tal cual.

| HTTP | `codigo` | `mensaje` |
| --- | --- | --- |
| 400 | `pedido_invalido` | La app envió algo que el servidor no entiende. Actualiza la app. |
| 401 | `credenciales_invalidas` | El celular o el PIN no son correctos. |
| 401 | `sesion_cerrada` | Vuelve a entrar con tu celular y tu PIN. |
| 409 | `celular_registrado` | Ese celular ya tiene una cuenta. Toca «Ya tengo cuenta». |
| 422 | `nombre_invalido` | Escribe el nombre de tu bodega, con 40 letras como máximo. |
| 422 | `celular_invalido` | Escribe un celular de 9 números que empiece en 9. |
| 422 | `pin_invalido` | El PIN tiene 6 números. |
| 422 | `pin_facil` | Ese PIN es fácil de adivinar. Elige otro. |
| 503 | `no_disponible` | El servidor no responde. Prueba de nuevo en un minuto. |

Si hay varios errores se informa el primero, en este orden: 400, nombre, celular, PIN, 409.

Solo de la app, sin llamar al servidor o sin respuesta:

| Cuándo | Texto |
| --- | --- |
| Los dos PIN difieren | Los dos PIN no son iguales. |
| Sin respuesta en 10 segundos, o una que no cumple el contrato | No hay conexión con el servidor. Revisa tu internet y prueba de nuevo. |

## Celular

Se quitan espacios de cualquier tipo, guiones de cualquier tipo (`-`, U+2010 a U+2015, U+2212), puntos, paréntesis y marcas invisibles (categoría Cf de Unicode, como U+200E o U+202A, que aparecen al pegar un número). Luego se quita `+51`, o `51` si quedan 11 caracteres. Debe quedar `9` y 8 cifras ASCII más; eso se guarda.

| Entrada | Resultado |
| --- | --- |
| `987654321` · `987 654 321` · `+51 987 654 321` · `51987654321` · `+51-987-654-321` · `(+51) 987.654.321` | `987654321` |
| vacío · `+51` · `98765432` · `9876543210` · `887654321` · `51987654` · `0051987654321` · `+5151987654321` · `987654321a` · `９87654321` (primera cifra de ancho completo) | rechazado |

## Nombre de la bodega

Se quitan los espacios de los extremos y los repetidos quedan en uno. De 1 a 40 caracteres, al menos una letra o cifra visible, ningún carácter de control ni invisible: categorías Cc y Cf de Unicode (U+200B, U+202E, U+2066…) y los rellenos coreanos U+115F, U+1160, U+3164 y U+FFA0. `ñ` × 40 sirve; × 41, no. `¡!` no sirve.

## PIN fáciles (RF-083)

Son 6 cifras ASCII. Se rechaza si cumple cualquiera:

| Regla | Ejemplos |
| --- | --- |
| Todas iguales | 000000 |
| Cada cifra es la anterior más 1, o menos 1; después del 9 viene el 0 | 123456, 890123, 987654, 210987 |
| Dos cifras repetidas tres veces, o tres repetidas dos veces | 121212, 480480 |
| Tres pares, o dos tríos | 112233, 111222 |
| Patrones de teclado: 147258, 258369, 147369, 159357, 159753, 789456, 456123, 123321 | — |
| Las últimas 6 cifras del celular | 480317 con 900480317 |

Sirven, con ese celular: 480216, 123457, 112234, 135790. En total se rechazan 2199 de 1 000 000 con el celular 900480317 y 2198 con 987654321, porque 654321 ya estaba.

## PIN guardado

Argon2id, versión 19, 19456 KiB, 2 pasadas, 1 hilo, sal al azar de 16 bytes y la clave del servidor como secreto. Se guarda como `$argon2id$v=19$m=19456,t=2,p=1$…`. Como máximo 4 cálculos a la vez (76 MiB); el resto espera.

## Token

32 bytes al azar, en 64 cifras hexadecimales minúsculas. La base guarda el SHA-256 de ese texto.

## En el celular

`expo-secure-store`, dos claves:

- `dispositivo`: UUID creado una vez. No se borra al salir.
- `sesion`: `{"token":"…","bodega":{"id":"…","nombre":"…"}}`. Se borra al salir o al recibir `sesion_cerrada`.
