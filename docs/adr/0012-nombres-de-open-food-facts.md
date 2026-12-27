# ADR 0012 · Nombres de Open Food Facts

Estado: propuesto · 2026-12-27, con la spec 018. Falta la consulta legal, antes de publicar.

## Contexto

Un código nuevo trae su nombre de Open Food Facts (RF-015). Es un servicio gratuito de voluntarios, con licencia ODbL. Su documentación, leída el 2026-12-27, pide decir quién pregunta y cómo contactarlo, y permite 15 consultas de producto por minuto por dirección. Quien se pasa puede quedar bloqueado.

## Opciones

1. **Pregunta el celular.** El límite sería de cada celular, pero cada uno le daría su dirección a otro servicio, y cambiar algo obligaría a actualizar la app.
2. **Pregunta el servidor.** Una sola dirección y un solo límite para todas las bodegas.
3. **Bajar la lista entera** y buscar en ella. Sin límites, pero son gigabytes, una tarea diaria, y guardar una copia de su base.

## Decisión

Opción 2.

- Hacia afuera va solo el código de barras. La dirección está escrita en el servidor y no se siguen redirecciones: la ruta no sirve para llegar a otro lado.
- Nunca frena: con 3 segundos sin respuesta, o al pasar un tope, no hay nombre y la persona lo escribe.
- Topes propios, más bajos que los suyos, y uno por bodega, para que ninguna gaste lo de todas.
- Lo que contestan se recuerda en memoria, no en la base.
- Sin un contacto en la configuración, el servidor no pregunta nada. El contacto lo pone el usuario, y no va en el repositorio.
- La app nombra a Open Food Facts y su licencia donde llega un nombre y en «Ajustes».

## Consecuencias

- Las pruebas usan un simulador: la dirección se cambia solo desde el código de las pruebas.
- El nombre que la persona acepta queda en su producto, como si lo hubiera escrito.
- Con muchas bodegas, 12 por minuto no alcanza. La salida es la opción 3, que obliga a mirar otra vez la licencia.
- **Un abogado debe confirmar** si esos nombres, guardados entre todas las bodegas, forman una base derivada que haya que compartir, y dónde más se nombra la fuente.
