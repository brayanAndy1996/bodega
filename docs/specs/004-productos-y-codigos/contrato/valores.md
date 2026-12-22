# 004 · Valores exactos

Lo que aquí no aparece sigue como en `valores.md` de la 002 y la 003.

## Errores nuevos

| HTTP | `codigo` | `mensaje` |
| --- | --- | --- |
| 422 | `codigo_invalido` | Ese código está incompleto o tiene un número mal. Revísalo, o déjalo vacío y la app crea uno. |
| 422 | `codigo_de_otra_tienda` | Ese código lo puso otra tienda y puede repetirse. Déjalo vacío y la app crea uno. |
| 422 | `nombre_de_producto_invalido` | Escribe el nombre del producto con letras o números, 60 como máximo. |
| 422 | `precio_invalido` | El precio va de S/ 0.01 a S/ 99999.99. |
| 404 | `producto_no_existe` | Ese producto ya no está en tu bodega. |
| 409 | `codigo_repetido` | Otro de tus productos ya tiene ese código. |
| 409 | `producto_cambiado` | Este producto cambió mientras lo escribías. Si guardas otra vez, queda lo que escribiste. |

Los dos 409 llevan además `producto` (`ChoqueProducto`): el que ya tiene el código, o este mismo como está ahora.

## Código

Se quitan espacios, guiones y marcas invisibles, como en el celular (002). Los puntos y paréntesis no: aquí no se usan. Deben quedar 8, 12 o 13 cifras ASCII. Con 12 se agrega un cero delante. La última es el dígito de control: contando desde la derecha y sin ella, se suman las cifras multiplicadas por 3, 1, 3, 1…; el dígito es lo que falta para la decena. Casos: `vectores/codigos.json`, los mismos para Rust y TypeScript. Ese archivo no se genera: se escribe a mano.

La cámara busca `ean13`, `ean8` y `upc_a`, nada más. Un UPC-A llega con 12 cifras en Android y en iPhone, y con 13 en el navegador.

**Propio**: `2`, las 5 últimas cifras del identificador de la bodega leído como número decimal, un número de 6 cifras que empieza en 000001 y el dígito de control. Lo asigna el servidor con el candado de la bodega (`bodegas.codigos_propios`), que nunca baja. Si se agotaran los 999 999, no se guarda nada y da 503. En la bodega `0b0de6a0-0000-4000-8000-00000000000a`: `2413860000017` y luego `2413860000024`.

**De otra tienda**: empieza en 2 y no lo tiene ningún producto de la bodega.

## Al guardar

`PUT /v1/productos/{producto_id}`. Primero 400, 401 y los 422 en este orden: código, nombre, precio. Después, con el candado de la bodega, lo primero que se cumpla:

1. Trae `edicion` y la bodega no tiene ese producto: 404.
2. Ya existe con los mismos datos: 200, sin tocar nada, sea cual sea `edicion`. Sin `codigo`, vale como igual si el guardado empieza en 2.
3. Ya existe y `edicion` falta o no es la actual: 409 `producto_cambiado`.
4. El código es de otro producto: 409 `codigo_repetido`.
5. El código empieza en 2 y no es el que ya tiene este producto: 422 `codigo_de_otra_tienda`.
6. Se guarda: 201 al crear, con `edicion` 1; 200 al editar, con una más. `version` es la de la bodega en esa escritura.

Sin `codigo` (ausente o nulo), uno que ya tiene código propio lo conserva; los demás reciben uno. Un `codigo` vacío, `""`, es inválido: la app lo omite. Lo que no guarda nada tampoco sube la versión de la bodega ni gasta un código.

## Lo que cambió

`GET /v1/productos?desde=N` da los de `version` mayor que N, de menor a mayor: 200, más los que empaten con el último. `hay_mas` es `true` si van 200 o más. Sin `desde` es 0. Negativo, vacío o que no es número: 400.

## Nombre del producto

Las marcas invisibles (categoría Cf) se quitan y los rellenos coreanos pasan a espacio. Los espacios de los extremos se quitan y los repetidos quedan en uno. Quedan de 1 a 60 caracteres, con una letra o cifra al menos. El tabulador y el salto de línea cuentan como espacios; los demás caracteres de control se rechazan. **Vale también para el nombre de la bodega**, con 40: deja de rechazar las marcas y las quita.

| Entrada | Queda |
| --- | --- |
| `  Leche   Gloria ` · `Leche`U+200B` Gloria` | `Leche Gloria` |
| U+202E`Gloria` | `Gloria` |
| `Pan`U+3164`francés` | `Pan francés` |
| `Pan 👨‍👩‍👧` (tres emojis unidos por U+200D) | `Pan 👨👩👧` |
| vacío · U+3164 · `🍞` · `¡!` · `Pan`U+0007 · `ñ` × 61 | rechazado |

## Precio escrito (solo en la app)

Se quitan los espacios de los extremos y un `S/` delante. Debe quedar: cifras y, si acaso, un punto o una coma con 0, 1 o 2 cifras detrás. Se arma con enteros, nunca con `parseFloat`: `4.35 * 100` da 434.99999999999994.

| Entrada | Céntimos |
| --- | --- |
| `4.5` · `4,50` · `S/ 4.50` · ` s/4.5 ` · `0004.50` | 450 |
| `4` · `4.` | 400 |
| `0.5` · `0,05` · `99999.99` | 50 · 5 · 9999999 |

| Entrada | Aviso |
| --- | --- |
| vacío · espacios · `S/` | Escribe el precio. |
| `0` · `0.00` | El precio debe ser de S/ 0.01 o más. |
| `100000` · 400 cifras | El precio más alto es S/ 99999.99. |
| `.5` · `4 50` · `4.505` · `1,500` · `1,234.50` · `-4` · `4e3` · `4.5.0` · `S/. 4.50` · `４.50` (ancho completo) | Escribe el precio así: 4.50 |

## Buscar

Se comparan sin tildes (NFD, sin U+0300 a U+036F) ni mayúsculas. Un producto sale si su nombre contiene todas las palabras, en cualquier orden, o si lo escrito, sin espacios ni guiones, son 4 cifras o más y su código las contiene. Orden: por nombre sin tildes, y luego por código.

Con «Leche Gloria 400 g» (7751271021975), «Piña en almíbar» (0036000291452), «Pan francés» (2413860000017) y «Café molido 200 g» (96385074):

| Se escribe | Sale |
| --- | --- |
| vacío | Café, Leche, Pan, Piña |
| `leche` · `GLO lec` · `400` · `1975` · `775 1271 021975` | Leche |
| `pina` · `036000291452` | Piña |
| `frances` | Pan |
| `CAFÉ` | Café |
| `197` · `xyz` | nada |

## Dibujo

Mientras no haya fotos (019), el dibujo sale del nombre: la primera palabra que esté en la tabla, sin tildes ni mayúsculas, sola o con «s» o «es» al final. Si ninguna está, `canasta`.

| Dibujo | Palabras |
| --- | --- |
| `leche` · `queso` · `huevo` · `arroz` | leche, yogurt · queso · huevo · arroz |
| `baguette` · `galleta` · `chocolate` | pan · galleta · chocolate |
| `gaseosa` · `jugo` | gaseosa, cola, coca, inca · jugo, nectar, refresco |
| `lata` | salsa, atun, conserva |
| `jabon` · `papelh` | jabon, detergente, champu, shampoo · papel |
| `papa` · `tomate` · `lechuga` · `zanahoria` · `pimiento` | papa · tomate · lechuga · zanahoria · pimiento, aji |
| `platano` · `limon` · `naranja` · `manzana` · `palta` | platano · limon · naranja · manzana · palta |

Las palabras se separan por todo lo que no sea letra ni cifra. «Salsa de tomate» da `lata`; «Coca-Cola 500 ml», `gaseosa`; «PAPAS amarillas», `papa`; «Panes de yema», `baguette`; «Papaya», «Vela misionera» y «Compañía», `canasta`.

## Catálogo guardado

Un archivo de `expo-sqlite`, `catalogo.db`, con una sola bodega a la vez: su identificador, `desde`, si ya se bajó entero, y los productos.

- **Baja** al abrir la app con sesión, al volver a ella, cada 30 segundos con la app a la vista y después de guardar. Una bajada a la vez; con `hay_mas` sigue hasta terminar.
- Cada respuesta se guarda en una transacción junto con su `desde`: la `version` del último. De dos copias de un producto queda la de mayor `version`. Lo que devuelve un `PUT` se guarda, pero no mueve `desde`.
- Las escrituras van en fila, de a una.
- Antes de leer o escribir se comprueba la bodega. Si es otra, se vacía primero; si la respuesta es de una sesión que ya no está, se descarta.
- **Se borra** al salir y con `sesion_cerrada`.
- **Dañado** (no abre, o falla una lectura): se borra el archivo y se baja todo.
- **No deja escribir** (sin espacio): la lista sigue en memoria mientras la app esté abierta.

## Al escanear

- El mismo código que ya está en la tarjeta no hace nada, aunque llegue muchas veces por segundo. Uno distinto y válido reemplaza la tarjeta. Uno que no pasa el dígito de control se ignora.
- Si no está guardado, se baja lo que cambió antes de decir que no existe: 3 segundos como máximo y una vez por código en cada visita a la pantalla.
- Tras 8 segundos sin leer nada, cambia el texto de ayuda.
- La cámara está encendida solo con la pantalla a la vista y la app abierta. Al salir se apaga la luz.

## Acciones que se anotan

En la misma transacción, con `objeto` = el producto. Editar deja una fila por cada dato que cambió.

| `accion` | `antes` | `despues` |
| --- | --- | --- |
| `producto_creado` | — | precio en céntimos |
| `precio_cambiado` | céntimos | céntimos |
| `codigo_cambiado` | código como número | código como número |
| `nombre_cambiado` | — | — |
| `forma_de_venta_cambiada` | 0 por unidad, 1 por kilo | igual |

Un pedido repetido o rechazado no anota nada.
