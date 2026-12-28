# ADR 0013 · Cómo se guarda una foto

Estado: aceptado · 2026-12-28, al terminar la spec 019 (propuesto el 2026-12-27). Precisa el ADR 0010; no lo cambia.

## Contexto

El ADR 0010 dice que el celular reduce la foto, el servidor comprueba tamaño y tipo y la guarda en disco. Quedaban tres dudas: cómo quitar los datos ocultos sin creerle a la app, cómo mantener juntos el disco y la base, que no comparten transacción, y quién borra lo que sobra. La arquitectura no tiene tareas en segundo plano.

## Opciones

- **Datos ocultos**: quitar del archivo las partes conocidas, o abrir la imagen y escribirla de nuevo.
- **Orden**: base primero, o disco primero.
- **Lo que sobra**: una tarea periódica, una orden de mantenimiento, o limpiar en cada «poner».
- **Dónde**: disco, o dentro de PostgreSQL.

## Decisión

- **Se escribe de nuevo.** Del archivo que llegó no queda ningún byte: ni ubicación, ni marca, ni nada pegado. El tamaño exacto, 600 × 600, se mira antes de abrirla.
- **Disco primero.** Se escribe el archivo, y recién con él a salvo se cambia `productos.foto`. Un corte puede dejar un archivo de sobra, nunca un producto con una foto que falta.
- **Cada «poner» limpia la carpeta de su bodega**, antes de escribir. Las fotos de una bodega pasan de una en una, y las que están en uso se leen con su candado (ADR 0007): así también cuenta la que se estaba confirmando.
- **La base guarda solo el identificador**, uno por producto. No hay tabla de fotos ni historia.
- **Se deja de aceptar con menos de 5 GB libres.** La base comparte el disco, y una foto vale menos que una venta.

## Lo que cambió al programarla y atacarla

- **La medida se mira dos veces.** Nuestra lectura de la cabecera y la de la biblioteca pueden no coincidir: una «foto» de 861 bytes decía 600 × 600 a la nuestra y 20 000 por lado a la otra, que gastaba 1.2 GB. Ahora se mira también lo que entendió la biblioteca, antes de que pida memoria. La nuestra sigue: es la única que dice cuántos colores trae.
- **Lo que se guarda también tiene tope**, 300 000 bytes. Una trucada de 150 KB salía con más de lo que el celular acepta guardar: el servidor decía que sí y nadie la veía.
- **La fila de fotos de la bodega dura hasta que termina el trabajo con el disco**, no hasta que vence el plazo. Si no, una limpieza trabada que se suelta tarde borraría, con su lista vieja, la foto que entró después.
- **Al repetir un «poner» se mira si su archivo está**, y si falta se escribe otra vez.

Comprobado con el programa compilado: se le mató en cada paso y en 150 momentos al azar, y nunca faltó el archivo de la foto que dice la base.

## Consecuencias

- Una biblioteca más para abrir JPEG que envían extraños: es de Rust sin código nativo, corre con dos turnos y con el tamaño ya comprobado.
- Rehacerla baja un poco la calidad. A 600 × 600 no se espera que se note.
- Un archivo de sobra dura hasta la siguiente foto de esa bodega. Son uno o dos por bodega. Si no pone ninguna más, se queda: lo recoge la orden de mantenimiento de la 027.
- Con más de un servidor a la vez, la fila en memoria no alcanza: la limpieza de uno borraría la foto que el otro está poniendo. Vale también para los minutos de una actualización, y para cualquier orden que borre desde fuera. Habría que ordenar las fotos en la base.
- Dentro de PostgreSQL todo sería una transacción, pero los respaldos y la base crecerían con las fotos. Descartado, como en el ADR 0010.
