# 019 · Fotos

Nivel: A · Estado: aprobada · Requerimientos: RF-012 (la foto), RF-050, RNF-03, RNF-05, RNF-09; HU-05; ADR 0010 y 0013

## Objetivo

Que cada producto lleve su foto, si se quiere, y solo la vea su bodega.

## Alcance

- Servidor: poner, quitar y ver una foto, guardada en disco sin sus datos ocultos.
- App: ponerla en «Producto nuevo» y «Editar» (P11), con «Foto», nueva; y verla donde se elige un producto (P2, P3, P9, P10).

## Fuera de alcance

- Varias fotos, recortar a mano, fotos de Open Food Facts, etiquetas, papel o Excel.
- Ocultar: 026. Borrar la cuenta: 027. Respaldos: publicación.

## Nivel de riesgo

1. Dinero, stock o deuda: no.
2. Datos ajenos: sí, una ruta nueva entrega archivos de una bodega.
3. Nadie lo notaría: sí, una ubicación escondida no se ve.
4. Combinaciones: sí, dos celulares, cortes, y base y disco juntos.

## Criterios de aceptación

Reglas, topes y textos exactos: `contrato/valores.md`.

**Servidor**

- CA-1 (RF-012): Dueño y vendedor ponen una foto: 200, sube `version` y no `edicion`, y sale en la lista. `GET` da un JPEG de 600 × 600 con sus tres cabeceras.
- CA-2: «Qué se acepta», fila por fila. Lo rechazado no cambia base ni disco.
- CA-3: De una foto con ubicación, marca, autor y comentario no se guarda ni se entrega ninguno.
- CA-4: «Poner y quitar», fila por fila. La misma foto dos veces a la vez: dos 200 y un archivo.
- CA-5: Dos celulares ponen fotos distintas a la vez, cien rondas: un 200 y un 409 con el producto de ahora. Repetir con ese `antes` da 200.
- CA-6 (RNF-05): Foto o producto de otra bodega, o que no existe, y foto ya cambiada: 404, iguales. Un identificador con `..` o `/`: nunca 2xx. Sin sesión, cerrada, o cerrada mientras esperaba: 401.
- CA-7: «Topes», fila por fila. Sin lugar en el disco, vender, guardar productos y ver fotos siguen igual.
- CA-8: «Si se corta», fila por fila. Tras el siguiente «poner», en la carpeta solo hay fotos en uso.
- CA-9: Con 200 envíos de una bodega a la vez, la mitad a medio subir, y 500 pedidos de ver, ella y otra venden en menos de 1 segundo.
- CA-10: Con el disco congelado, poner y ver dan 503 sin acumularse; entrar con el PIN y vender siguen igual.
- CA-11: Sin `FOTOS_CARPETA`, o si no puede escribir ahí, el servidor no arranca y lo dice. Al recrear el contenedor las fotos siguen, con los permisos de «En el disco».
- CA-12: Migrar una base de la 018 no cambia ninguna fila. Guardar un producto desde una app anterior conserva su foto.
- CA-13 (RNF-03): Con 3 000 fotos, ponerla y verla toman 0.5 segundos o menos.
- CA-14: Ningún error deja identificadores ni rutas en el registro.

**App**

- CA-15: «Foto» devuelve la tomada o elegida al formulario, y lo escrito sigue. «Cambiar foto» y «Quitar foto» valen al guardar.
- CA-16: Se envía de 600 × 600, 153 600 bytes o menos y derecha, desde 4000 × 3000, 3000 × 4000, 12000 × 9000 y 200 × 150. No queda ninguna original ni intermedia.
- CA-17: Si el producto entra y la foto no, la app lo dice y el mismo botón envía lo que falta: un producto y una foto. Con `foto_cambiada`, el segundo toque deja la suya.
- CA-18: Sin permiso de cámara se puede elegir de la galería. El archivo para instalar no pide micrófono, ubicación ni acceso a las fotos.
- CA-19: «Dónde se ve», fila por fila.
- CA-20: Cada foto se baja una vez; al reabrir, también sin internet, sale sin pedirla. Con 3 000, bajar hasta el final pide solo las que quedan a la vista, de a 2.
- CA-21: Tras «Salir», cerrada la sesión, al entrar otra bodega, o si la app muere en cualquier paso y se abre sin sesión, no queda ninguna foto. Una que llega tarde no se escribe.
- CA-22: Con el archivo borrado o dañado, el dibujo, y se baja otra vez. Con 404, el dibujo, sin insistir.
- CA-23: Con la app instalada antes de la 019, «Foto» pide instalarla otra vez y lo demás funciona. Con un servidor anterior, el producto se guarda sin foto.
- CA-24: A 360 × 640 se llega a todo en cada estado de «Pantallas».

Siguen los límites anteriores.

## Ataques que cubre

De `ATAQUES.md`: identificadores ajenos, pedidos a medio subir, enlaces, «Salir» con respuestas tardías y la app que muere a la mitad.

Agrega: lo que no es imagen; bomba de puntos y de pasadas; un ZIP o un `<script>` pegado; adivinar fotos; llenar el disco con fotos, cortes o muchas bodegas; cambiarla sin parar; repetir una ya reemplazada; usar el identificador de la de otro producto; subir sin parar.

## Casos de oro y preguntas abiertas

Ninguno.

## Por revisar por el usuario

1. Un vendedor también pone, cambia y quita fotos.
2. Cada foto gasta unos 50 KB de datos y de espacio en cada celular: 3 000, unos 150 MB.
3. Los dibujos nuevos.

## Decisiones del equipo (2026-12-27, reversibles)

- **Un solo tamaño, cuadrado**: alcanza para «Detalle».
- **La cámara de la app y no la del celular**: abrir otra puede perder lo escrito.
- **No se anota quién la puso.**
