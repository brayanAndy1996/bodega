# 004 · Productos y códigos

Nivel: B · Estado: aprobada (2026-12-22, por el orquestador; ver «Autonomía» en la skill) · Requerimientos: RF-010 (sin stock), RF-011 (buscar), RF-012 (código, nombre, forma de venta y precio), RF-013, RF-014, RF-050 (ver sin internet; lo demás avisa), RF-062 (anotar), RF-095 (precio), RF-098, RNF-01; ADR 0002, 0003, 0006, 0007, 0010

## Objetivo

El bodeguero escanea un código y ve el producto y su precio, con o sin internet. Si no lo tiene, lo crea ahí mismo; si el producto no trae código, la app le pone uno.

## Alcance

- Servidor: guardar un producto, bajar lo que cambió, código propio y bitácora.
- App: P3, P9, P10 y P11 en su primera versión, la barra de abajo y el catálogo guardado. Textos en `plan.md`, «Pantallas».
- Retirar «Leche de ejemplo» y `DATOS_DE_EJEMPLO`.

## Fuera de alcance

- Stock, costo y ganancia: 005. Agregar a una venta: 006. «Se acaban» y «Por vencer»: 017. Etiquetas y nombre automático: 018. Fotos: 019. Quitar un producto (RF-107): 026; mientras tanto, uno creado por error se corrige.

## Nivel de riesgo

1. Dinero: no. El precio se escribe y se ve; nada se calcula con él.
2. Datos de otra bodega: no, todo pasa por el envoltorio.
3. Nadie lo notaría: sí, un código repetido cobra otro producto.
4. Combinaciones: sí, dos celulares a la vez y pedidos repetidos.

## Criterios de aceptación

Mensajes, formatos y tablas exactas: `contrato/valores.md`.

**Servidor**

- CA-1: Crear «Leche Gloria 400 g», 7751271021975, por unidad, 450, da 201 con `edicion` 1. Repetirlo da 200 y el mismo producto. Veinte a la vez dan un 201 y diecinueve 200, una fila y una anotación.
- CA-2: Editar con `edicion` 1 da 200 y `edicion` 2; repetir ese pedido da 200 sin cambiar nada. Dos celulares editan distinto desde la 2: uno da 200; el otro, 409 `producto_cambiado` con el producto de ahora. Si lo reenvía con esa edición, da 200.
- CA-3: Todos los casos de `vectores/codigos.json` pasan en Rust y en TypeScript. Crear con 036000291452 y luego otro con 0036000291452 da 409 `codigo_repetido` con el primero. Dos celulares a la vez con el mismo código: un 201 y un 409.
- CA-4: Sin código, la bodega de `valores.md` recibe 2413860000017 y luego 2413860000024. Veinte creaciones a la vez dan veinte códigos distintos. Un código propio reemplazado por el de fábrica no vuelve a usarse, y otra bodega recibe otros.
- CA-5: 2000000000015 da 422 `codigo_de_otra_tienda`. El código propio de otro producto de la bodega da 409 con ese producto. El que ya tiene ese producto se acepta.
- CA-6: Nombres, precios y códigos inválidos dan su 422 en el orden dicho, y un precio 4.5 da 400. Editar un producto que no existe, o el de otra bodega, da 404. Nada se guarda.
- CA-7: `desde` da solo lo posterior y en orden. Con 3 000 productos, y otro celular creando 60 mientras se baja, no falta ninguno.
- CA-8: Cada acción de `valores.md` deja sus filas, con quién y desde qué celular; los pedidos repetidos o rechazados, ninguna.
- CA-9: Registrarse deja la lista vacía aunque exista `DATOS_DE_EJEMPLO=si`. Migrar una base con bodegas, sesiones y la leche de ejemplo conserva todo menos la leche, y esa sesión sigue sirviendo.

**App**

- CA-10: Cada precio de la tabla da sus céntimos exactos o su aviso.
- CA-11: Buscar da lo de la tabla. Con 3 000 productos se dibujan 30 tarjetas o menos al abrir, y buscar toma menos de 50 ms en Node.
- CA-12: Con el catálogo guardado y sin internet se ve la lista, se busca, se escanea y se abre un producto. Sin catálogo ni internet sale el aviso y «Probar de nuevo».
- CA-13: Lo que cambió otro celular aparece en 30 segundos o al volver a la app. Una bajada cortada sigue desde la última página. Una copia vieja que llega tarde no reemplaza a una nueva.
- CA-14: Tras «Salir» o `sesion_cerrada`, `catalogo.db` no tiene productos. Quien entra con otra cuenta no ve ninguno de la anterior, ni si no se pudieron borrar, ni si llega tarde una respuesta suya.
- CA-15: Con `catalogo.db` dañado, la app lo rehace y baja todo; sin internet lo explica. Sin espacio para guardar, la lista se ve igual.
- CA-16: Escanear un producto guardado muestra nombre y precio, y tocarlo lo abre. Un código leído 50 veces seguidas da una sola tarjeta y un solo pedido como máximo; uno dañado no hace nada. Escribir el número hace lo mismo que escanearlo.
- CA-17: Uno que no existe ofrece «Crear producto», que abre el formulario con ese código puesto. Uno de otra tienda lo abre vacío y dice por qué. Si otro celular ya lo creó, se muestra ese producto.
- CA-18: Sin permiso de cámara, o si la cámara no abre, se explica qué hacer y siempre se puede escribir el código. Al volver de los ajustes con el permiso dado, la cámara abre sola.
- CA-19: El formulario conserva lo escrito ante cualquier error, y tocar dos veces envía uno. Sin respuesta, reintentar usa el mismo identificador. Sin internet dice «Necesitas internet para guardar» antes de tocar nada y se habilita solo al volver. Con código repetido ofrece «Ver ese producto»; con el producto cambiado muestra cómo quedó y un segundo toque guarda lo escrito.
- CA-20: Las cuatro pantallas tienen los textos y estados del plan; el dibujo de cada producto es el de la tabla «Dibujo»; todo botón hace algo. Las barras de P10 son las de `vectores/codigos.json`. Un enlace `mibodega://` con un código o un texto no lo muestra ni lo usa.

Se mantienen los límites de la 002 y la 003: aislamiento por rutas, 503 en 3 segundos, tamaños de botón y letra.

## Casos de oro y preguntas abiertas

Ninguno.

## Decisiones del equipo (2026-12-22, reversibles)

- **El código propio lleva 5 cifras de la bodega** en vez de contar desde 2000000000015, como en el ejemplo de P10. Así, la etiqueta de otra bodega con esta app casi nunca coincide con un producto de aquí. Precisa RF-098.
- **No se acepta un código en 2 de otra tienda**: puede repetirse, o cambiar con el peso.
- Se aceptan EAN-13, EAN-8 y UPC-A. UPC-E queda fuera: sus 8 cifras se confunden con un EAN-8 y es raro en Perú; a ese producto la app le pone código.
- Tras escanear algo desconocido hay que tocar «Crear producto»; no se abre solo, por si la lectura fue sin querer.
- La barra tiene «Productos», escanear y «Ajustes». «Ajustes» deja el encabezado hasta que la 006 traiga «Inicio».
- Las marcas invisibles de un nombre se quitan en vez de rechazarse, también en el de la bodega. Cierra el pendiente de la 002: la persona no las ve ni podría corregirlas.
- El dibujo de un producto sale de su nombre, sin internet ni fotos; si no se reconoce, la canasta.
- El catálogo se borra al salir: volver a bajarlo es barato.
- «Leche de ejemplo» se borra al migrar: hoy es el único producto que puede existir.
- El vendedor crea y cambia precios igual que el dueño (`01`); queda anotado.
