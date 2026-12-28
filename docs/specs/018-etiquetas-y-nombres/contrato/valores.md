# 018 · Valores exactos

Lo que aquí no aparece sigue como en `valores.md` de la 004, la 005 y la 017. Los ejemplos son inventados.

## Errores nuevos

| HTTP | `codigo` | `mensaje` |
| --- | --- | --- |
| 422 | `etiquetas_invalidas` | Puedes hacer de 1 a 200 etiquetas por vez. |

`GET /v1/nombres/{codigo}` da 401 o 422 `codigo_invalido`, en ese orden. Nunca 400: una dirección que no se entiende es un código mal escrito.

## Topes de etiquetas

- De 1 a 200 sumando todas. Cada cantidad, 1 o más. Un producto va una sola vez en la lista. Con eso, el pedido más grande pesa 13 437 bytes y entra en los 16 KB de siempre.
- Orden de respuesta: 400 (cuerpo), 401, 422, 404. En el PDF van en el orden del pedido, juntas las de un mismo producto.
- Nombre, precio y código son los del servidor en ese momento.
- La respuesta es `application/pdf` con `Cache-Control: no-store`. El título del documento es «Etiquetas» y no lleva el nombre de la bodega.

## Medidas

Todo en milímetros. **La etiqueta mide 50×25 en los tres tamaños**; cambia cuántas van juntas.

| Tamaño | Página | Columnas × filas | Por hoja | Margen izquierdo y de arriba | 200 etiquetas |
| --- | --- | --- | --- | --- | --- |
| `a4` | 210 × 297 | 4 × 11 | 44 | 5 · 11 | 5 hojas |
| `carta` | 215.9 × 279.4 | 4 × 10 | 40 | 8 · 14.7 | 5 hojas |
| `etiquetera` | 50 × 25 | 1 × 1 | 1 | 0 · 0 | 200 páginas |

En A4 y carta, una línea gris de 0.3 puntos marca por dónde recortar, solo en las filas con etiquetas. En la etiquetera no hay línea.

**Dentro de la etiqueta**, desde su esquina de arriba a la izquierda:

| Qué | Letra | Dónde |
| --- | --- | --- |
| Nombre, 1 renglón | Poppins SemiBold 7.5 puntos, al centro | base en 5.1 |
| Nombre, 2 renglones | igual | bases en 3.6 y 6.7 |
| Precio | Poppins Bold 10.5, al centro | base en 10.8 |
| Barras, negras | — | de 12.4 a 21.0: 8.6 de alto |
| Cifras del código | Poppins SemiBold 7, al centro | base en 23.6 |

**Barras.** El módulo mide **0.375**: son 3 puntos justos de una etiquetera de 203 por pulgada, y 114 % del tamaño normal del EAN (0.33). El mínimo de la norma es 0.264.

**El alto no llega al de la norma**, 18.28: con nombre y precio no cabe en 25. Con barras bajas hay que apuntar más derecho. Son para leer dentro de la bodega, con el celular; no para vender el producto en otra tienda.

| Código | Módulos | Barras | Empiezan en | Blanco a la izquierda | Blanco a la derecha | Blanco que pide la norma |
| --- | --- | --- | --- | --- | --- | --- |
| 13 cifras | 95 | 35.625 | 8.0 | 8.0 | 6.375 | 4.125 y 2.625 |
| 8 cifras | 67 | 25.125 | 12.5 | 12.5 | 12.375 | 2.625 y 2.625 |

Los guardados solo tienen 13 u 8 cifras: un UPC de 12 ya se guarda con un cero delante (004), y ningún código lleva letras. No hace falta otro tipo de barras.

`1` es negro. Los comprobó también un programa ajeno (python-barcode):

```text
2123450000012 10100110010010011010000100111010110001010011101010111001011100101110010111001011001101101100101
7751271021975 10101110110111001001100100110110111011011001101010111001011011001100110111010010001001001110101
96385074      1010001011010111101111010110111010101001110111001010001001011100101
```

## Nombre en la etiqueta

Ancho máximo del renglón: 46. Se parte entre palabras; una palabra más ancha se parte donde no quepa. Si pasa de dos renglones, el segundo termina en «…». Un carácter que la letra no tiene se omite; si no queda ninguno, la etiqueta va sin nombre.

| Nombre | Renglones |
| --- | --- |
| Pan francés | Pan francés |
| Ñoquis de papa con salsa picante, güisqui y maíz — ÁÉÍÓÚ Ü | Ñoquis de papa con salsa · picante, güisqui y maíz — ÁÉÍÓÚ Ü |
| Supercalifragilisticoespialidosoextraordinariamentelargo1234 | Supercalifragilisticoespialidosoex · traordinariamentelargo1234 |
| MMMMMMMMMM WWWWWWWWWW MMMMMMMMMM WWWWWWWWWW | MMMMMMMMMM · WWWWWWWWWW… |
| Galletas 🍪 | Galletas |

Precio: `S/ 0.30`; por kilo, `S/ 3.50 el kilo`. El más largo, `S/ 99999.99 el kilo`, mide 33.5 y entra.

## Lo que se envía a Open Food Facts

```text
GET https://world.openfoodfacts.org/api/v3.6/product/7750000000014?fields=code,product_name_es,product_name,brands,quantity
User-Agent: MiBodega/0.1.0 (contacto)
Accept: application/json
```

- Nada más: ni la bodega, ni la persona, ni la dirección del celular, ni cookies.
- La dirección está escrita en el código. Del celular solo entra el código, y ya pasó por `Codigo::leer`: 8 o 13 cifras.
- `contacto` es la variable `NOMBRES_CONTACTO`: de 5 a 100 caracteres visibles, sin espacios ni paréntesis. Vacía o ausente: nombres apagados. Con otra forma, el servidor no arranca: «NOMBRES_CONTACTO no sirve: escribe un correo o una página».
- Plazo de 3 segundos en total. Se leen 64 KB como máximo. No se sigue ninguna redirección ni se usa proxy.
- Solo sirve un 200 cuyo `code` sea el que se pidió. Un 302 quiere decir que está en otra lista, la de cosmética por ejemplo: vale como que no está.

## Cuánto se pregunta y se recuerda

La norma de Open Food Facts es 15 por minuto para toda nuestra dirección.

| Qué | Cuánto | Al pasarse |
| --- | --- | --- |
| Preguntas de todo el servidor | 12 en cualquier tramo de 60 segundos | `null` |
| Preguntas de una bodega | 5 en 60 segundos, y 200 en las 24 horas desde la primera | `null` |
| Contesta 403, 429 o 503 | 10 minutos sin preguntar nada | `null` |
| Nombre encontrado | se recuerda 7 días | se pregunta otra vez |
| No está (404 o 302), o su nombre no sirve | 1 día | se pregunta otra vez |
| No contestó, o contestó mal | no se recuerda | — |
| Códigos recordados | 5 000 | sale el más viejo |

Lo recordado sirve a todas las bodegas, no gasta preguntas, vive en memoria y se pierde al apagar.

## Nombre que llega

Se arma con el nombre en español; si no sirve, el general. Luego la primera marca y la cantidad, cada una si no está ya y si entra en 60.

| Paso | Regla |
| --- | --- |
| Un texto no sirve | Trae `<`, `>` o algo como `&quot;`; tiene letras que no son latinas; o es nombre o marca con menos de 2 letras |
| Se limpia | Solo los primeros 1 000 caracteres. Fuera marcas invisibles; la tilde suelta se junta con su letra; quedan letras, cifras y `. , % / + - ' ( ) ° & ! :`; lo demás es espacio; un espacio entre palabras |
| Largo | El nombre se corta en 60, entre palabras |
| Cantidad | Empieza en cifra, lleva una letra y tiene 12 caracteres o menos. «Ya está» se mira sin espacios ni mayúsculas |

| `product_name_es` | `product_name` | `brands` | `quantity` | Llega |
| --- | --- | --- | --- | --- |
| Leche evaporada | Evaporated milk | Vaquita | 400 g | Leche evaporada Vaquita 400 g |
| Leche evaporada Vaquita 400g | — | Vaquita, Lácteos del Sur | 400 g | Leche evaporada Vaquita 400g |
| vacío | `Galletas  de   soda 🍪` | Crujix | 6 x 34 g | Galletas de soda Crujix 6 x 34 g |
| — | Cookies | — | — | Cookies |
| Jabón (con la tilde suelta) de tocador | — | M&M's | 90 g | Jabón de tocador M&M's 90 g |
| `<b>Atún</b>` | Atún en aceite | — | 170 g | Atún en aceite 170 g |
| `Galletas &quot;Sol&quot;` | — | Sol | 100 g | `null` |
| — | 牛奶 | Vaquita | 1 L | `null` |
| — | — | Vaquita | 400 g | `null` |
| A | — | Vaquita | 400 g | `null` |
| Bebida gasificada sabor a fruta con vitaminas y extracto natural de maracuyá | — | Fresca | 500 ml | Bebida gasificada sabor a fruta con vitaminas y extracto |
| Mermelada de fresa con trozos de fruta y poca azúcar | — | La Huerta Feliz | 320 g | Mermelada de fresa con trozos de fruta y poca azúcar 320 g |
| 70 veces ñ | — | — | — | 60 veces ñ |
| 1 000 veces «Leche» | — | — | — | 10 veces «Leche» |
| Agua sin gas | — | Clara | aprox. 625 ml | Agua sin gas Clara |

Un campo que falta, es `null` o no es texto vale como vacío. Un nombre en otro idioma llega igual: se corrige.

## Cuándo lo pide la app

Todo a la vez: es un producto nuevo; hay internet; «Nombres automáticos» está encendido; `leerCodigo` lo acepta y no empieza en 2; ningún producto del celular lo tiene, y la casilla del nombre está vacía.

- Escaneado, o traído de «Escanear»: enseguida. Escrito a mano: al salir de la casilla, no antes, porque las primeras 8 cifras de uno de 13 a veces ya parecen un código.
- Una vez por código. Al cambiar el código, un nombre que llegó solo y nadie tocó se borra.
- Si al llegar la casilla tiene algo, o el código ya es otro, se ignora. A los 5 segundos la app deja de esperar.
- Cualquier respuesta que no sea un nombre vale como no encontrado, también un error.

## Textos en la app

| Dónde | Pasa | Texto |
| --- | --- | --- |
| Productos | botón de etiqueta, con lector | Etiquetas |
| Detalle | bajo las cifras del código | Imprimir etiqueta |
| Etiquetas | arriba | Elige cuántas quieres. Se crea un PDF para imprimir en casa o en una librería. |
| | tamaños | Hoja A4 · Carta · Etiquetera |
| | bajo los tamaños | Entran 44 en cada hoja. Recorta por las líneas. · con carta, 40 · Para rollo de etiquetas de 50 × 25 mm. |
| | título de la lista | Códigos creados por la app |
| | el que vino de «Detalle» | va primero, bajo «Este producto» |
| | fila | el nombre · S/ 0.30, o S/ 3.50 el kilo · su cantidad, con «Quitar una», «Agregar una» y «Cuántas etiquetas de Pan francés» para el lector |
| | botón | Crear 24 etiquetas · Crear 1 etiqueta · en 0, «Crear etiquetas», apagado |
| | más de 200 | Puedes hacer hasta 200 por vez. Baja alguna. |
| | creando | Creando… |
| | se cerró el menú de compartir | Listo. Si no lo enviaste, toca el botón otra vez. Al imprimir, elige «Tamaño real». |
| | sin internet | Necesitas internet para crear etiquetas. |
| | el servidor no contesta | No hay conexión con el servidor. Toca el botón otra vez. |
| | no pudo guardar el archivo | Tu celular no pudo guardar el PDF. Revisa que tenga espacio. |
| | falta el módulo, o no se puede compartir | Esta app no puede compartir el PDF. Instala otra vez «Mi Bodega» con su archivo nuevo. |
| | ningún código propio | Todavía no hay códigos creados por la app. Registra un producto sin código y la app le pone uno. |
| | ningún producto, o no pudo cerrar la sesión | lo mismo que «Productos» en ese caso |
| Producto nuevo, bajo «Nombre» | buscando | Buscando el nombre… |
| | llegó | Lo encontramos en Open Food Facts. Revísalo y corrígelo si hace falta. «Open Food Facts» es un enlace a `https://world.openfoodfacts.org/product/` y el código |
| | no llegó | No encontramos el nombre. Escríbelo. |
| Ajustes | fila con llave | Nombres automáticos · Los busca en internet por su código |
| | fila | Tamaño de etiquetas · Hoja A4, Carta o Etiquetera. Abre «Etiquetas» |
| | al final, siempre | Los nombres automáticos vienen de Open Food Facts, con la licencia ODbL. Dos enlaces: `https://world.openfoodfacts.org` y `https://opendatacommons.org/licenses/odbl/1-0/` |
| | no se guardó | Tu celular no pudo guardarlo. Toca otra vez. |

- «Buscando…» y «No encontramos…» se quitan al escribir un nombre. El de Open Food Facts sigue mientras quede algo de ese nombre: se quita al vaciar la casilla o cambiar el código.
- Cantidades: de 0 a 200, solo cifras, vacía vale 0. No se guardan al salir de la pantalla.

## En el celular

- Almacén seguro, clave `preferencias`: `{"nombres":true,"tamano":"a4"}`. Si falta o no se entiende, vale eso. Es del celular: salir no lo borra.
- `Etiquetas.pdf`, uno solo, en la carpeta de archivos pasajeros. No lleva datos de clientes ni costos.
