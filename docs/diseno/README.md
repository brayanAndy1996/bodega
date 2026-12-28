# Diseño aprobado

Las 18 pantallas que aprobó el usuario el 2026-12-22. «P5» en los requerimientos es `pantallas/05-…`.

- `pantallas/`: cómo se ve cada una (390×844, al doble de resolución). Los datos son de ejemplo.
- `fuente/`: la misma pantalla en HTML, para copiar medidas y textos exactos. No es código de la app.
- `tokens.json`: colores, letra, radios y espacios. La app los toma de aquí; no se escriben colores a mano.
- `generar/`: cómo se hacen. `python3 spec_NNN.py` escribe el HTML con las piezas de `kit.py`; `NODE_PATH=$(npm root -g) node capturar.cjs 19-registro` saca la imagen. Un nombre que termina en `-360x640` o en `-1280x800` se captura en ese tamaño.
- `iconos/`: ilustraciones de productos (licencia MIT). Se usan cuando el producto no tiene foto.

## Agregadas por el equipo, por revisar por el usuario

| Pantalla | Spec |
| --- | --- |
| 01b Bienvenida, 19 Registro, 20 Ingreso; en la lista de productos, «Todavía no tienes productos.» y «Probar de nuevo» | 002 |
| 21 Celular bloqueado (y al terminar la espera), 22 Cambiar PIN, 18b Ajustes; botón «Ajustes» en la lista y aviso verde «Listo. Tu PIN cambió.» | 003 |
| 03b Escanear (4 estados), 09b Productos (3), 10b Detalle, 11b Producto nuevo (2) | 004 |
| 09c Productos, 03c Escanear, 10c Detalle (3 estados), 11c Producto nuevo y Editar, 12c Llegó mercadería (2), 23 Corregir y Contar (3) | 005 |
| 02b Inicio (4), 03d Escanear vendiendo (4), 05b Venta actual (2), 06b Cobrar (3), 08b Venta lista (2); barra nueva en 09d Productos y 10d Detalle | 006 |
| 24 Ventas por enviar (3), 02c Inicio (con ventas por enviar, 2 días, 3 días y reloj), 03e Escanear, 08c Venta lista, 09e Productos, 11d Producto nuevo, 18c Ajustes y 22b Cambiar PIN, sin internet | 007 |
| 04b Por kilo o monto (5), 04c Otro monto, 02d Inicio, 03f Escanear y 05c Venta actual, con lo que va por kilo | 008 |
| 25 Ventas (4), 26 Venta (6), 08d Venta lista con «Anular venta» y 02e Inicio con «Ver ventas». Sin dibujo, con el mismo estilo: Inicio sin venta de hoy y con la última anulada; en «Venta», sin internet, mala señal al anular y «ya estaba anulada» | 009 |
| 08e Venta lista (5), 26b Venta (4), 18d Ajustes (2), 27 Tiquetera (8), 02f Inicio, y el papel de 58 y de 80 mm y el de una anulada. En «tras la prueba», la llave y la nota siguen abajo, al desplazar | 028 |
| 07b Cobrar con «Fiado» (6), 07c buscar cliente (2), 28 Cliente nuevo y Corregir (5), 08f Venta lista fiada (2), 14b Fiados (3), 15b Cuenta (4), 26c Venta fiada, 02g Inicio y 24b Ventas por enviar. Cuatro son de 360×640: su nombre lo dice | 010 |
| 15c Cuenta con pagos (5), 29 Registrar pago (11, con «Pago anotado»), 30 Pago (3), 26d Venta fiada con «Anular venta» (4), 08g Venta lista fiada (2), y con saldo a favor: 07d Cobrar, 07e buscar cliente y 14c Fiados. Cuatro son de 360×640: ahí todo va más junto, y en «Venta lista» el visto va al lado del título | 011 |
| 08h Venta lista con WhatsApp (5), 26e Venta (2), 15d Cuenta con «Recordar por WhatsApp» (5) y 31 ¿Recordarle ahora? (2). Tres son de 360×640: en «Venta lista», «WhatsApp», «Imprimir» e «Inicio» van en una fila, con su dibujo encima | 012 |
| 18e Ajustes con «Celulares con tu cuenta» (2), 32 Celulares con tu cuenta (8), 33 Ya no entran más celulares (5) y 20b Ingreso, cuando se cerró la sesión. Dos son de 360×640: ahí el icono de cada fila va sin su marco | 013 |
| 34 Ventas por revisar (5), 02h Inicio con «3 ventas por revisar», 25b Ventas (2), 20c Ingreso con ventas por enviar (6), 24c Ventas por enviar, con la que ya estaba en las cuentas (2, una sin sesión), y 32b, la pregunta con su frase nueva. Dos son de 360×640: en «Ingreso», «¿Olvidaste tu PIN?» va cerrado y debajo del botón, y «Crear mi bodega» sigue abajo, al desplazar. En 34, la lista se desliza por debajo del botón fijo | 014 |
| 01c Bienvenida con ventas por enviar (2): sin conexión y, a 360×640, al entrar con una no aceptada. Las tarjetas de 20c van en el lugar de la canasta. Todo va en una columna: a 360×640 cabe entero, y si hay más avisos o la letra es grande, lo último sigue abajo, al desplazar | 014 |
| 16b Resumen (10: hoy, bajado hasta el final, 7 días, sin costo, pérdida, sin ventas, sin internet, sin internet ni cifras, sin ganancia y 360×640) y 02i Inicio con «Hoy vendiste» y «Lo más vendido» (3). La barra ya trae «Resumen», con el fondo entero. En «Lo más vendido» el «+» va arriba, porque junto a un precio de S/ 22.00 no cabe. A 360×640, los días de las barras y «Lo más vendido» siguen abajo, al desplazar. En la app, los periodos miden 48 de alto y no 44 como en la imagen: lo de abajo baja unos puntos | 015 |
| 16c Resumen con la tarjeta «Gastos» (2, bajado hasta el final), 35 Gastos y compras (5), 36 Anotar gasto (3) y 37 ¿Quitar este gasto? En un gasto va un tacho y no «›», porque al tocarlo se pregunta si se quita. Dos son de 360×640: en «Anotar gasto», con el teclado, los seis para tocar van en una fila que se desliza y «¿Cuándo fue?» sigue abajo, al desplazar | 016 |
| 17b Avisos (5: con todo, bajado hasta el final, sin nada, sin internet y 360×640), 02j Inicio con la campana (3), 09f Productos con sus filtros (3), 11e Producto nuevo con mínimo y vencimiento (2), 12d Llegó mercadería con la fecha (2) y 10e Detalle con «Vence el…». Cuatro son de 360×640: en «Inicio», un nombre de 40 letras va en dos renglones y sin la tienda; en «Llegó mercadería», lo que llegó y lo pagado siguen arriba, al desplazar | 017 |
| 13b Etiquetas (6: con 24, en cero, desde «Detalle», sin códigos, sin internet y más de 200), 09g Productos con la etiqueta junto al «+», 10f Detalle con «Imprimir etiqueta», 11f Producto nuevo con el nombre que llega solo (2), 18f Ajustes con «Nombres automáticos» y «Tamaño de etiquetas» (2) y el papel: la hoja A4 y una etiqueta de cerca, con las medidas de `valores.md`. Tres son de 360×640: en «Etiquetas», el dibujo va sin su marco. La muestra de arriba en 13b no va a escala, para que su letra mida 14; el papel sí, menos la línea de recorte de la hoja, más gruesa para que se vea. En 18f, «Ajustes» está bajado hasta el final | 018 |
| 11g Producto nuevo con la caja de la foto (5: sin foto y con foto, también a 360×640, y guardado pero falta la foto), 38 Foto del producto (4: la cámara, también a 360×640; sin permiso y preparando), 10g Detalle con la foto, 09h Productos, 02k Inicio y 03g Escanear, con fotos y dibujos mezclados. Donde irá una foto hay un dibujo de `iconos/` sobre un color liso que llena el cuadro; el dibujo de siempre va suelto o en su marco claro. La foto mide lo mismo que el dibujo que reemplaza, menos en «Detalle», donde es un cuadrado de 196. En «Lo más vendido» los dos bajan de 50 a 44: a 360 de ancho, una foto de 50 toca el «+». En 03g, lo de «En esta venta» sigue con su dibujo | 019 |
| El panel del administrador, una página web de una sola columna de 560: 39 Ingreso (4), 40 Bodegas (5), 41 Bodega (3) y 42 Activar (4). Dos son de 1280×800 y dos de 360×640; a 360×640, «Activar» está bajado hasta el final. En cada bodega, el estado va debajo del nombre, y la pregunta de deshacer es la hoja de 26 y 37 | 020 |
| 43 Olvidé mi PIN (4, con «Mi número ya tiene cuenta»), 44 Crear mi PIN nuevo (4), 20d Ingreso con «Cerrar mi cuenta en los otros celulares» (3), 02l Inicio con el aviso de una vez (2), 19b Registro cuando el celular ya tiene cuenta y 22c Cambiar mi PIN con «¿Olvidaste tu PIN?». En el panel: 41b Bodega con «Olvidó su PIN» y «Liberar número» (3, una liberada), 45 Olvidó su PIN (5) y 46 ¿Liberar? (2). Siete son de 360×640 y una de 1280×800. A 360×640, en 43 no va el dibujo, en 44 «Crear mi PIN» sigue abajo, al desplazar, en 20d «Crear mi bodega» también, y en 45, antes de crear el código, los botones quedan pegados abajo | 021 |
| 47 Mi plan (8), 02m Inicio con el aviso antes de vencer (5) y en «Solo ver» (4), 03h Escanear en «Solo ver», lo de anotar apagado en 09i Productos, 10h Detalle, 11h Producto nuevo, 15e Cuenta y 26f Venta, 18g Ajustes con «Mi plan» y 34b Ventas por revisar con el motivo nuevo. Seis son de 360×640. Con el aviso, «Hoy vendiste» va más baja y sin la canasta, para que lo de vender casi no se mueva. En «Solo ver», a 360×640 la tarjeta va sin su dibujo; ahí se dibujó el caso más alto, con «Todavía no está activo.» | 022 |
| 48 Vendedores (6: con tres, también a 360×640; ninguno, Básico, sin internet y recién quitada), 49 Agregar vendedor (3), 50 Código para María (2), 51 María (3: con acceso, sin acceso y la pregunta), 18h Ajustes del dueño y del vendedor (2), 32c Celulares con el nombre del vendedor y 01d Bienvenida con «Tengo un código». Lo que ve un vendedor, sin costos: 10i Detalle (2), 11i Producto nuevo, 12e Llegó mercadería y 16d Resumen, bajado hasta el final. Compras: 35b con lo que falta completar y 52 Compra (3: completar, también a 360×640, y la pregunta). Cinco son de 360×640: 48, 49, 50, 10i y 52. En 51 el PIN va en la misma tarjeta que el botón que lo pide, sin otra hoja; quitar no lo pide y va aparte. En 50 no va «‹»: se sale con «Listo», porque el código no se vuelve a mostrar, y a 360×640 se dibujó el caso más alto, con «Mientras no lo use…». En 18h, «Vendedores» va tras «Mi plan» y lo último sigue abajo, al desplazar | 023 |

## Cambios aprobados que aún no están dibujados

Se dibujan y se aprueban con la spec que los use. El detalle está en `docs/02-requerimientos.md`.

| Pantalla | Cambio |
| --- | --- |
| P7 | Sin señal, desactivar lo que necesita internet |
| P18 | «Descargar mis datos» (lo demás ya está en 18b) |

## Pantallas que faltan

Datos personales y borrar cuenta.
