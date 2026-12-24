# Datos personales en Perú: lo que afecta a la app

Investigación del 2026-12-22. No es asesoría legal.
✔ = comprobado en el texto oficial · ◐ = tomado de la investigación, sin segunda comprobación · ? = por consultar con un abogado

Normas: Ley 29733 y su [reglamento, DS 016-2024-JUS](https://cdn.www.gob.pe/uploads/document/file/7756037/6554453-reglamento-de-la-ley-n-29733.pdf); [Código de Protección y Defensa del Consumidor](https://diariooficial.elperuano.pe/Normas/obtenerDocumento?idNorma=17).

## Quién responde por los datos

- El **bodeguero** es el titular de los datos de sus clientes; quien alquila la app los guarda por encargo suyo. ◐ Hace falta un contrato que lo diga, dentro de los términos de uso. ?
- Quien alquila la app es titular de los datos de dueños y vendedores. ◐
- Cada titular inscribe su banco de datos; el trámite es gratuito. ◐ La app podría guiar al bodeguero.

## Qué exige a la app

| Exigencia | Tipo | Dónde se atiende |
| --- | --- | --- |
| Control de acceso por persona y por rol | Obligación ◐ | Sesiones, permisos |
| Registro de accesos y acciones, conservado 2 años como mínimo ✔ | Obligación | Bitácora (RF-062) |
| Respaldo semanal como mínimo, con verificación ✔ | Obligación | Etapa de publicación |
| Conexión cifrada | Obligación ◐ | Servidor |
| Corregir y borrar o anonimizar a un cliente que lo pida (10 días hábiles) | Obligación ◐ | Corregir: RF-108, hecho en la 010. Anonimizar: RF-109, en la 026 |
| Entregar a un cliente sus datos (20 días hábiles) | Obligación ◐ | RF-110, en la 026 |
| Borrar los datos de una bodega que se va; máximo 2 años si autoriza conservarlos ✔ | Obligación | RF-112, en la 027 |
| Borrar la cuenta desde la app y desde una web | [Exigencia de Google Play](https://support.google.com/googleplay/android-developer/answer/13327111?hl=en) ✔ | RF-112, en la 027 |
| Aviso de privacidad | Obligación ◐ | RF-111, en la 027 |
| Avisar un incidente grave en 48 horas | Obligación ◐ | Procedimiento, etapa de publicación |

## Dónde se guardan los datos de un cliente y cuándo se borran

Desde la spec 010. Hasta la etapa 6, solo con nombres inventados.

| Dato | Dónde | Cuándo se borra |
| --- | --- | --- |
| Nombre, celular y deuda | Servidor, `clientes` | Con la bodega. Anonimizar: 026 |
| Cada fiado, con el identificador del cliente | Servidor, `ventas` y `movimientos_cuenta` | Con la bodega |
| Que se creó o corrigió un cliente, sin decir qué | Servidor, `bitacora` | A los 2 años como mínimo |
| Nombre, celular y deuda de todos | Celular, `catalogo.db` | Al salir, al cerrarse la sesión o al entrar con otra bodega. Si la app muere en medio, al abrirla sin sesión |
| A quién se le fió una venta por enviar | Celular, `ventas.db`: solo el identificador | Al entrar la venta. Al salir sigue, porque falta enviarla |
| Los movimientos de una cuenta | Celular, solo en memoria | Al cerrar la pantalla |

- El celular borra sobrescribiendo (`secure_delete`), y Android no copia estos archivos a la cuenta de Google (`allowBackup: false`). No van cifrados: los protege el bloqueo del celular y que Android separe los archivos de cada app.
- El nombre y el celular no van a direcciones, registros, errores, la bitácora ni el papel.
- Quien administra la plataforma no puede leer clientes ni deudas: su rol de base no tiene permiso.
- **Falta en la publicación**: `log_error_verbosity = terse`. Sin eso, si la base rechaza una fila escribe el nombre en su registro. Y los respaldos: tendrán nombres, y borrar a alguien no lo quita de los ya hechos.

## Fiados

- Anotar una deuda no parece requerir consentimiento, porque es parte de la relación con el cliente. ◐ ?
- Está prohibido avisar a terceros de la deuda ◐ y hacer visitas o llamadas de cobranza de 20:00 a 07:00, sábados, domingos y feriados ✔. No se halló una regla específica para WhatsApp. ? Propuesta: el mensaje va solo al deudor y la app avisa si es un horario restringido.
- Nunca compartir deudores entre bodegas.

## Servidor fuera del Perú

Se puede, pero debe comunicarse al Registro e informarse a las personas. ◐ Falta confirmar si basta la excepción por contrato o se necesitan cláusulas. ?
