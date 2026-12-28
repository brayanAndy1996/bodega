# 019 · Valores exactos

Lo que aquí no aparece sigue como en `valores.md` de la 004, la 005, la 017 y la 018. ✔ = probado el 2026-12-27 con una sonda desechable · ◐ = supuesto.

## Rutas

| Ruta | Responde |
| --- | --- |
| `PUT /v1/productos/{producto_id}/foto/{foto_id}?antes={foto}` | 200 con el producto. El cuerpo es el JPEG, no JSON; su `Content-Type` no se mira |
| `DELETE /v1/productos/{producto_id}/foto/{foto_id}` | 200 con el producto |
| `GET /v1/fotos/{foto_id}` | 200 con el JPEG |

- Las usan el dueño y el vendedor, como «Crear y editar un producto». Ninguna está en `/dueno/`.
- `foto_id` nace en el celular, uno por cada foto elegida, y es el mismo al repetir. `antes` es la foto que se veía; sin ella, no tenía.
- **Orden al poner**: 400 por la dirección, 401, 503 si no llegó su turno, 422, 404, 409, 503 `sin_lugar_para_fotos`.
- **Cabeceras de la foto**: `Content-Type: image/jpeg`, `X-Content-Type-Options: nosniff`, `Cache-Control: no-store`. Con otra, el celular podría dejar una copia que «Salir» no borra.

## Errores nuevos

| HTTP | `codigo` | `mensaje` |
| --- | --- | --- |
| 422 | `foto_invalida` | Esa foto no sirve. Toma otra o elige otra. |
| 404 | `foto_no_existe` | Esa foto ya no está. |
| 409 | `foto_cambiada`, con `producto` | La foto de este producto cambió mientras elegías la tuya. Si guardas otra vez, queda la tuya. |
| 409 | `tope_de_fotos`, con `producto` | Tu bodega ya tiene 3000 fotos. Quita una para poner otra. |
| 503 | `sin_lugar_para_fotos` | Por ahora no se pueden guardar más fotos. |

Al quitar, el mensaje de `foto_cambiada` es otro: «La foto de este producto ya es otra. Mírala antes de quitarla.»

## Poner y quitar

| El producto tiene | Llega | Queda |
| --- | --- | --- |
| nada | `X`, sin `antes` | `X` · 200 |
| `X` | `X` otra vez, con cualquier `antes` | `X`, y nada cambia · 200 |
| `X` | `Y` con `antes=X` | `Y` · 200, y el archivo de `X` se borra |
| `Y` | `X` con otro `antes` que no es `Y` | `Y` · 409 `foto_cambiada` |
| nada | `Y` con `antes=X` | nada · 409 `foto_cambiada` |
| `X` | quitar `X` | nada · 200 |
| nada | quitar cualquiera | nada · 200 |
| `Y` | quitar `X` | `Y` · 409 `foto_cambiada` |

- Poner o quitar sube `version`, para que llegue a los otros celulares, y no `edicion`: no choca con quien edita el nombre o el precio.
- Guardar el producto no toca la foto. Una app anterior a la 019 no la borra.
- Un `foto_id` que ya usa otro producto de esa bodega: 400. Solo pasa con una app alterada. Si además `antes` no coincide, gana el 409: se mira primero. La base lo avisa con la regla `productos_foto`, y el servidor lo traduce.
- No se anota en la bitácora y nada de la foto dice quién la puso.

## Qué se acepta

En este orden. Lo que no cumple es 422 y no toca la base ni el disco.

1. De 1 a 153 600 bytes.
2. Empieza en `FF D8 FF` y termina en `FF D9`.
3. Su cabecera dice 600 × 600. Se mira **antes** de abrirla y antes de pedir memoria, también en lo que la biblioteca entendió: si las dos lecturas no dicen lo mismo, no sirve.
4. Se puede leer como JPEG, con 100 pasadas como máximo.
5. Escrita de nuevo pesa 300 000 bytes o menos, que es lo que guarda el celular. Solo pasa de ahí una trucada.

| Archivo | Resultado |
| --- | --- |
| JPEG de 600 × 600, en color o en gris, normal o progresivo | 200 ✔ |
| De 599 × 600, o de 1200 × 1200 | 422 ✔ |
| Bomba: dice 65 500 × 65 500 y pesa 41 KB | 422, en menos de 1 milisegundo ✔ |
| 100 KB con 8 309 pasadas | 422, en 5 milisegundos ✔ |
| PNG o HTML con nombre de foto | 422 ✔ |
| Cortado a la mitad, o sin sus 2 últimos bytes | 422. Por la regla 2: **la biblioteca lo abre igual**, con el resto en gris ✔ |
| Con un ZIP o un `<script>` pegado al final | 422, por la regla 2 ✔ |
| Lo mismo, con `FF D9` puesto después | 200, y lo pegado no se guarda ✔ |
| Con ubicación, marca del celular, autor y comentario | 200, y nada de eso se guarda ✔ |
| 153 601 bytes, o vacío | 422 |
| De cuatro colores (CMYK) | 422: la app nunca lo envía |
| Cortado a la mitad, con `FF D9` puesto después | 200, con el resto en gris. Es una foto fea, no un peligro |

## Lo que se guarda

- La imagen se abre y se escribe de nuevo, con calidad 75. Del archivo que llegó no queda ningún byte: solo salen los puntos de la imagen. ✔
- Mide siempre 600 × 600. La orientación que diga el archivo no se usa: la app ya la envía derecha.
- Pesos con la sonda: una foto normal llega con 41 KB y queda en 49; una con mucho grano, 60 y 68; ruido puro, 139 y 247. ✔
- Tarda de 10 a 25 milisegundos ✔, con la imagen dos veces en memoria: unos 2 MB.

## Topes

| Qué | Cuánto | Al pasarse |
| --- | --- | --- |
| Una foto, al llegar | 153 600 bytes y 10 segundos | 422; o 503 `no_disponible` |
| Fotos de una bodega | 3 000. Cambiar una no suma. Las de productos ocultos (026) cuentan | 409 `tope_de_fotos` |
| Disco del servidor | Con menos de 5 000 000 000 bytes libres no se guarda ninguna, de nadie | 503 `sin_lugar_para_fotos` |
| Poner y quitar, por bodega | De una en una, con 5 segundos de espera | 503 `no_disponible` |
| Ver, por bodega | Lo mismo, en otra fila | 503 `no_disponible` |
| Abrir y escribir de nuevo, en todo el servidor | 2 a la vez | espera su turno |
| Leer, escribir y borrar en el disco, en todo el servidor | 8 a la vez | espera su turno |
| Cada paso con el disco | 2.5 segundos | 503 `no_disponible` |

- 3 000 fotos normales son unos 150 MB; lo peor, unos 900 MB.
- Los 5 GB son para la base: comparte el disco, y si se llena nadie vende. Si el disco se llena igual al escribir, la respuesta es la misma.
- Las filas de fotos son aparte de la de ventas. Solo el paso con la base, de milisegundos, va en la de siempre.

## En el disco

- `{FOTOS_CARPETA}/{bodega_id}/{foto_id}.jpg`. Los dos nombres salen de un `Uuid` ya leído, nunca del texto que llegó.
- Carpetas `0700` y archivos `0600`, del usuario `servidor`.
- Se escribe en un `.tmp`, se fuerza al disco, se le cambia el nombre y se fuerza la carpeta.
- `FOTOS_CARPETA` es obligatoria. Al arrancar se prueba a escribir ahí. Sin la variable: «falta la variable FOTOS_CARPETA», como las demás. Si no se puede: «FOTOS_CARPETA no sirve: el servidor no puede escribir en esa carpeta», y no arranca. Si la carpeta no existe tampoco arranca, y no la crea: así un volumen mal montado se nota.
- Los bytes libres son los que puede usar un programa cualquiera («avail» en `df`), sin la reserva de `root`.

**Poner, paso a paso**, con la fila de fotos de esa bodega tomada:

1. Con el candado de la bodega se lee la foto de ahora y la lista de las que están en uso. Se suelta sin guardar nada.
2. Se borra de su carpeta todo lo que no está en uso.
3. Se escribe el archivo nuevo.
4. Con el candado otra vez, se cambia `productos.foto`, solo si sigue siendo la de `antes`, y se confirma.
5. Se borra el archivo de antes. Si falla o vence, la respuesta es 200 igual: la nueva ya quedó.

- **Repetir la que ya está puesta**: si su archivo está, 200 sin escribir nada, también sin lugar en el disco. Puede limpiar lo que sobra o no. Si falta, se escribe otra vez, con las reglas de siempre.
- **Quitar**: se cambia la base, se confirma y se borra el archivo enseguida. Si el disco falla o se corta ahí, 200 igual, y lo borra el siguiente «poner».
- **La sesión** se mira al llegar y al tomar el turno. Si se cierra después, esa foto entra.
- **La fila de fotos de la bodega dura hasta que termina el trabajo con el disco**, no hasta que vence el plazo. Si no, una limpieza trabada que se suelta tarde borra, con su lista vieja, la foto que entró después.

| Si se corta | Queda | Se arregla |
| --- | --- | --- |
| Antes de 3 | igual que antes | — |
| Después de 3, o 4 da 409 | el producto con su foto de antes; sobra un archivo | en el siguiente «poner» de esa bodega |
| Después de 4 | el producto con la nueva; sobra el de antes | igual |
| No se sabe si 4 entró | una de las dos de arriba. El paso 1 siguiente espera el candado, así que ya lo sabe | igual |

Nunca queda un producto con una foto que no se escribió. Si el archivo falta por un respaldo viejo o un disco dañado, `GET` da 404, la app muestra el dibujo, y se puede poner otra o quitarla.

## En el celular

**Al elegirla**

- Con la cámara, en la pantalla «Foto», sin guardar la original: `takePictureAsync({ pictureRef: true })`. De la galería, con el selector de Android, que no pide permiso.
- Se abre achicada a 1 600 puntos por lado como máximo, se corta el cuadrado del centro y se lleva a 600 × 600. Una más chica se agranda.
- JPEG con calidad 0.7; si pasa de 153 600 bytes, 0.5, y después 0.3. Si ni así entra, «No pudimos abrir esa foto. Elige otra.»
- El JPEG hecho tiene que terminar en `FF D9`: si no, faltó espacio y se dice «sin espacio».
- Se borran enseguida la copia que deja el selector y lo intermedio, también si algo falla. La elegida se borra al salir del formulario sin guardar.
- Todo esto funciona sin internet. Guardar, no: el formulario ya lo dice.

**Las guardadas**

- `fotos/{bodega_id}/{foto_id}.jpg`, en la carpeta de archivos pasajeros. Android puede borrarla si falta espacio: se bajan otra vez. No va a la galería ni a la cuenta de Google.
- La que se acaba de poner queda ahí con su identificador: no se baja.
- Se baja solo la que está a la vista y falta, de a 2, primero la última que apareció. La que sale de la pantalla antes de empezar se olvida. Sin internet no se pide nada.
- Solo se guarda lo que empieza en `FF D8 FF` y pesa 300 000 bytes o menos.
- Una foto que llega dos veces y no se puede abrir o guardar, porque está dañada, pesa de más o el celular está lleno, no se pide más hasta abrir otra vez la app. Al abrirla, no se pide ninguna hasta que el servidor contesta la lista.
- Un 404 no se repite mientras el producto no cambie. Un fallo de la conexión o del servidor se repite a los 30 segundos, si sigue a la vista.
- Quedan solo las del catálogo: 3 000 como máximo. Las que sobran se borran al terminar la primera bajada de cada vez que se abre la app.
- **Se borran enteras** `fotos/` y las dos donde quedan restos al preparar una, `ImagePicker/` e `ImageManipulator/`, en `borrarCatalogo`: con «Salir», con la sesión cerrada y al abrir la app sin sesión, si murió a la mitad. Al abrir una bodega se borran las carpetas de las demás.
- Una respuesta que llega cuando ya es otra sesión no se escribe.

## Dónde se ve

| Se ve | Sigue el dibujo |
| --- | --- |
| «Productos», «Inicio» al vender, la tarjeta de «Escanear», «Detalle» y el formulario | «Venta actual», «Llegó mercadería», «Corregir», «Avisos», «Resumen», etiquetas y papel |

Mientras no está en el celular, o si no se puede abrir, va el dibujo de siempre, sin aviso ni hueco. El lector de pantalla no dice nada nuevo en las filas; en «Detalle» dice «Foto del producto».

«A la vista», en una lista, son las filas que ella mantiene dibujadas.

## Textos en la app

| Dónde | Pasa | Texto |
| --- | --- | --- |
| Formulario, arriba | sin foto | Tomar foto (opcional). Abre «Foto» |
| | con foto | la foto, «Foto del producto» para el lector · Cambiar foto · Quitar foto |
| Foto | título | Foto del producto |
| | sobre la cámara | Pon el producto dentro del cuadro |
| | debajo | Solo la ve tu bodega. |
| | botones | Tomar foto · Elegir de tu galería. La luz, como en «Escanear» |
| | trabajando | Preparando la foto… |
| | falta el permiso | Para tomar la foto, permite usar la cámara. · Permitir cámara |
| | permiso negado para siempre | Abre los ajustes de tu celular y permite la cámara a esta app. · Abrir ajustes |
| | la cámara falla | No pudimos abrir la cámara. · Probar de nuevo |
| | no se pudo abrir la elegida | No pudimos abrir esa foto. Elige otra. |
| | sin espacio | Tu celular no pudo guardar la foto. Revisa que tenga espacio. |
| | falta un módulo | Esta app no puede poner fotos. Instala otra vez «Mi Bodega» con su archivo nuevo. |
| Formulario, al guardar | el producto entró y la foto no | Tu producto ya está guardado, pero la foto no. Toca «Guardar producto» otra vez. |
| | el servidor dijo por qué | Tu producto ya está guardado, pero la foto no. Y el mensaje del servidor |
| | no se pudo quitar | Tu producto ya está guardado, pero la foto sigue ahí. Toca «Guardar producto» otra vez. |
| | la suya había entrado sin saberlo, y la caja mostraba otra | Tu producto ya está guardado, pero su foto es esta. Si no la quieres, toca «Quitar foto» y guarda otra vez. |

- Con el permiso negado, «Elegir de tu galería» sigue sirviendo.
- Al volver de «Foto» sin elegir, el formulario queda igual. Abierta por un enlace, sin formulario detrás, va sola a «Inicio».
- Un 409 al quitar muestra solo el mensaje del servidor, y la caja pasa a la foto nueva.
- Tras un 409 la caja muestra la elegida, y el toque siguiente va con la de ahora en `antes`. Si en vez de guardar se toca «Quitar foto», se descarta la elegida y la caja muestra la de ahora; para quitar esa hay que tocarlo otra vez.
- En iPhone, la frase del permiso es «Mi Bodega usa la cámara para leer códigos de barras y tomar fotos de tus productos.»
