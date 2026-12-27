# ADR 0013 · Cómo se guarda una foto

Estado: propuesto · 2026-12-27, con la spec 019. Precisa el ADR 0010; no lo cambia.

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

## Consecuencias

- Una biblioteca más para abrir JPEG que envían extraños: es de Rust sin código nativo, corre con dos turnos y con el tamaño ya comprobado.
- Rehacerla baja un poco la calidad. A 600 × 600 no se espera que se note.
- Un archivo de sobra dura hasta la siguiente foto de esa bodega. Son uno o dos por bodega.
- Con más de un servidor a la vez, la fila en memoria no alcanzaría: habría que ordenar las fotos en la base.
- Dentro de PostgreSQL todo sería una transacción, pero los respaldos y la base crecerían con las fotos. Descartado, como en el ADR 0010.
