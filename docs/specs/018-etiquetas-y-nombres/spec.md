# 018 · Etiquetas y nombres

Nivel: C · Estado: aprobada · Requerimientos: RF-015, RF-018, RF-050, RF-061, RF-098, RNF-05, RNF-06, RNF-09, RNF-10, HU-04; «Diferencias con las pantallas aprobadas», P18

## Objetivo

Que el bodeguero imprima etiquetas que un lector entienda, y que el nombre de un producto de fábrica se escriba solo.

## Alcance

- Servidor: un PDF de etiquetas en tres tamaños, y el nombre de un código según Open Food Facts.
- App: «Etiquetas» (P13), que se abre desde «Productos» (P9) y «Detalle» (P10); el nombre que llega solo en «Producto nuevo» (P11), y dos filas en «Ajustes» (P18).

Los dos necesitan internet, y la app lo dice.

## Fuera de alcance

- Etiquetas en la tiquetera de la 028: ver «Decisiones».
- Hojas ya cortadas, logo, fotos de Open Food Facts.
- Foto del producto: 019. Ocultar uno: 026.

## Nivel de riesgo

1. Dinero o stock mal guardado: no. Se copia el precio.
2. Datos ajenos: no. Se lee con el envoltorio de siempre, sin costos, y hacia afuera va solo el código.
3. Nadie lo notaría: no. Una etiqueta mala no se lee, y un nombre malo se ve.
4. Combinaciones: sí: tamaños, códigos y textos que llegan de fuera.

Un sí: C, como M13.

## Criterios de aceptación

Medidas, tablas y textos exactos: `contrato/valores.md`.

**Etiquetas, en el servidor**

- CA-1 (RF-018): 200 etiquetas dan 5 hojas en A4, 5 en carta y 200 páginas de 50×25 mm. Todo mide lo de «Medidas».
- CA-2: Un lector de verdad (ZXing) lee en cada etiqueta su código y ningún otro, en los tres tamaños: 200 códigos distintos de 13 y 8 cifras, en blanco y negro, a 150, 203 y 300 puntos por pulgada, y a 203 achicada a 94 %.
- CA-3: «Barras» da, módulo por módulo, los tres códigos de la tabla. `barras.ts`, igual.
- CA-4: El PDF trae su letra, y la ñ y las tildes se leen al sacar su texto. «Nombre en la etiqueta», fila por fila.
- CA-5: 0 o 201 etiquetas, una cantidad de 0 y un producto repetido dan 422 `etiquetas_invalidas`. Un producto que no existe, o de otra bodega, 404 `producto_no_existe`.
- CA-6 (RNF-06): Un vendedor recibe el mismo PDF que el dueño.
- CA-7: Con 20 pedidos de 200 etiquetas a la vez de una bodega, otra guarda un producto en menos de 1 segundo.

**Nombres, en el servidor**

- CA-8 (RF-015): Con el simulador, «Nombre que llega», fila por fila.
- CA-9: Sale un solo pedido, igual a «Lo que se envía». Nada de la bodega ni de la persona.
- CA-10: Un código que empieza en 2 responde `null` sin preguntar afuera. Uno mal escrito da 422 `codigo_invalido`. Sin sesión, 401.
- CA-11: Si el servicio tarda más de 3 segundos, corta, falla, redirige, contesta otra cosa o pasa de 64 KB, la respuesta es `null` en 3.5 segundos o menos. La redirección no se sigue.
- CA-12: «Cuánto se pregunta y se recuerda», fila por fila. Con 1 000 pedidos en un minuto de 20 bodegas salen 12 o menos.
- CA-13: Sin `NOMBRES_CONTACTO`, el servidor arranca, no pregunta nada y responde `null`. Mal escrito, no arranca y lo dice.

**App**

- CA-14: «Etiquetas» lista los códigos creados por la app, en orden y en 0. Con 12, 8 y 4, el botón dice «Crear 24 etiquetas». Pasar de 200 lo avisa y apaga el botón.
- CA-15: «Imprimir etiqueta» abre «Etiquetas» con ese arriba y en 1, también si es de fábrica.
- CA-16: Al crear se abre el menú de compartir con `Etiquetas.pdf`. Crear otra vez lo reemplaza. La app no dice que se imprimió.
- CA-17: El tamaño elegido queda en el celular, también tras «Salir».
- CA-18 (RF-050): Sin internet, «Etiquetas» se ve y su botón dice que lo necesita. «Producto nuevo» sigue como hoy.
- CA-19 (RF-015): Al escanear un código nuevo, o al terminar de escribirlo, el nombre llega solo si la casilla está vacía. Lo que escribe la persona nunca se reemplaza. «Guardar» no espera al nombre.
- CA-20: Bajo un nombre que llegó se lee de dónde viene, con enlace. «Ajustes» lo dice siempre, con la licencia.
- CA-21: Con «Nombres automáticos» apagado no sale ningún pedido.
- CA-22: Con una app instalada antes de la 018, «Etiquetas» pide instalarla otra vez, y lo demás funciona.
- CA-23: A 360×640, con el teclado abierto en una cantidad, se ven la casilla y el botón.

Siguen los límites anteriores.

## Casos de oro y preguntas abiertas

Ningún CO aplica. Sin preguntas que frenen.

## Por revisar por el usuario

1. **Prender los nombres pide un contacto suyo** (correo o página), que Open Food Facts exige. Hasta entonces están apagados.
2. **Antes de publicar**: la consulta legal de `plan.md`, «Licencia», y el formulario de uso de Open Food Facts, que se llena a su nombre.
3. Los dibujos nuevos, y si le sirve una hoja con líneas para recortar.

## Decisiones del equipo (2026-12-27, reversibles)

- **Una sola etiqueta de 50×25 mm** para los tres tamaños, y hasta 200 por vez.
- **La tiquetera no entra**: no sabe dónde empieza cada adhesivo, y ninguna real se ha probado. Queda en el backlog.
- **Los nombres se recuerdan solo en memoria**: no se arma otra base con datos de otros.
- **La llave de nombres es de cada celular**, como la tiquetera.
