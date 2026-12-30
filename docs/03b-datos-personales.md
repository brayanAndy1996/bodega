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
| Registro de accesos y acciones, conservado 2 años como mínimo ✔ | Obligación | Bitácora (RF-062) y, desde el panel, `bitacora_admin` (RF-105). Buscar y mirar una bodega no se anota; ¿hace falta? ? |
| Respaldo semanal como mínimo, con verificación ✔ | Obligación | Etapa de publicación |
| Conexión cifrada | Obligación ◐ | Servidor |
| Corregir y borrar o anonimizar a un cliente que lo pida (10 días hábiles) | Obligación ◐ | Corregir: RF-108, hecho en la 010; en «Solo ver» no se puede. ? Anonimizar: RF-109, en la 026 |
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

## Dónde está una foto, quién la ve y cuándo se borra

Desde la spec 019. La foto es de un producto, pero puede salir una persona, una casa o un papel.

| Dónde | Qué hay | Cuándo se borra |
| --- | --- | --- |
| Servidor, disco (`FOTOS_CARPETA`) | Solo la imagen, escrita de nuevo: sin ubicación, fecha, marca del celular ni autor | Al cambiarla o quitarla. Si el disco falla justo ahí, con la siguiente foto que ponga esa bodega. Con la bodega: 027 |
| Servidor, `productos.foto` | Un identificador que no dice nada de la imagen | Al quitarla |
| Celular, carpeta de archivos pasajeros | Las que ya se vieron | Al salir, al cerrarse la sesión o al entrar con otra bodega. La que se cambió o quitó, al abrir otra vez la app |
| Celular, al preparar una | La copia de la elegida y lo intermedio | Enseguida. Si la app muere a la mitad, al salir o cuando Android vacíe esa carpeta |

- La ven el dueño y los vendedores de esa bodega, con su sesión abierta. Otra bodega recibe «no existe».
- El panel no las muestra y su rol de base no lee productos. Quien entra al servidor sí puede abrir los archivos: no van cifrados.
- No se anota quién la puso. Ni ella ni su identificador van a los registros.
- La original de la galería no se toca, y las de la app no van a la galería ni a la cuenta de Google.
- **Falta en la publicación**: los respaldos llevarán fotos, y quitar una no la saca de los ya hechos.

## Qué ve el administrador, y qué se guarda de él

Desde la spec 020.

| Dato | Dónde | Cuándo se borra |
| --- | --- | --- |
| Lo que ve de cada bodega: nombre, celular del dueño, plan, fechas y los pagos que se anotaron | Servidor. En el navegador, solo en la memoria de la página | Con la bodega (027). En el navegador, al salir, al recargar o a los 30 minutos quieto |
| Su usuario, su contraseña cifrada y la `sal` de sus códigos | Servidor, `administradores` | Todavía no hay forma de quitarlo. La orden cambia los dos últimos |
| Su WhatsApp de contacto (`CONTACTO_WHATSAPP`, spec 021) | Servidor, `infra/.env`: ni en la base ni en el repositorio | Al quitar esa línea y encender otra vez |
| Cuándo entró, salió y usó el panel | Servidor, `sesiones_admin` | Nada las borra todavía |
| Qué hizo | Servidor, `bitacora_admin` | A los 2 años como mínimo |

- No ve ventas, clientes, fiados, productos, fotos, costos, gastos, vendedores ni celulares usados: no hay ruta, y su rol de base no puede leer el negocio.
- De él no se guarda nombre, correo ni dirección de internet. El usuario sale al lado de cada pago y lo ven los demás administradores: que no sea su nombre completo.
- Lo buscado no se anota ni va en la dirección de la página.
- **El contacto lo ve cualquiera que abra la app**, también sin cuenta: conviene un número de trabajo. La app no lo guarda. Al escribirle, WhatsApp le muestra el número de quien escribe.
- «Abrir su WhatsApp» lleva el celular del dueño en la dirección de `wa.me`: queda en el historial de la computadora del administrador. El código no va ahí. El mensaje con el código queda en el chat y en el portapapeles; usado o vencido, ya no sirve.
- Quien entra al servidor puede leer la base entera: el límite es para el panel, no para quien lo mantiene.

## Bodegas sin dueño

Desde la spec 021. Al liberar un número, la persona que usaba esa bodega queda sin acceso y sus datos no se borran.

| Dato | Dónde queda | Quién lo ve | Cuándo se borra |
| --- | --- | --- | --- |
| Ventas, productos, fotos, gastos, y los clientes con sus deudas | Servidor, como antes | Nadie, por la app ni por el panel | Todavía no hay forma: 027 |
| El celular de quien la registró, que es de otra persona, y su PIN cifrado | Servidor, `usuarios`, sin acceso | Nadie; el panel dice «Sin celular» | Igual |
| El nombre de la bodega, su plan y sus fechas | Servidor, `bodegas` | El administrador | Igual |

- La dueña del número crea la suya y empieza vacía: no ve nada de la anterior.
- Las ventas que faltaban enviar entran todavía a la bodega de antes, marcadas.
- **Para la 027**: nadie puede pedir ese borrado desde la app. Cuánto se guardan los datos de una bodega sin dueño, y qué hacer si un cliente suyo pide los suyos: consulta legal. ?

## Bodegas que no renuevan

Desde la spec 022. En «Solo ver» no se borra ni se mueve nada.

| Dato | Quién lo ve | Cuándo se borra |
| --- | --- | --- |
| Todo lo de la bodega, también los clientes con su celular y su deuda | El dueño y sus vendedores, como antes. El panel, solo lo de su tabla | Todavía no hay plazo ni forma: 027 |

- Siguen «Recordar por WhatsApp» y lo que cuida la cuenta.
- En el celular lo único nuevo que se guarda es si la bodega está en «Solo ver». El plan vive en memoria.
- **Por decidir**: cuánto se guardan los datos de quien no renueva (usuario y consulta legal), y qué hacer si un cliente pide corregir los suyos estando en «Solo ver». Anonimizarlos y entregarlos (026) sí se podrá. ?

## Dónde están los datos de un vendedor

Desde la spec 023. Los escribe su dueño, no él.

| Dato | Dónde | Quién lo ve | Cuándo se borra |
| --- | --- | --- | --- |
| Nombre y celular | Servidor, `usuarios` | Su dueño, en «Vendedores»: los que tienen acceso y los 20 últimos sin él. El nombre, también en «Celulares con tu cuenta» y en cada compra que anotó | Con la bodega. Quitarle el acceso no los borra |
| PIN cifrado | Servidor, `usuarios` | Nadie | Igual |
| Su código | Servidor, `codigos_de_pin`: solo la huella | El dueño, una vez | Al usarlo, al quitarlo o al bajar a Básico |
| Qué hizo y desde qué celular | Servidor: ventas, libros y `bitacora`, con su identificador | Todavía nadie; el dueño, desde la 024 | Con la bodega; la bitácora, a los 2 años como mínimo |
| La lista de vendedores | Celular del dueño, solo en memoria | El dueño | Al salir de la pantalla |

- Ni su nombre, ni su celular, ni su código van a direcciones de la app, registros, errores o la bitácora.
- El mensaje con el código queda en el chat de WhatsApp. Usado o vencido, ya no sirve.
- El panel no lo muestra: no hay ruta. Su rol de base sí puede leer `usuarios`, porque también sirve para ingresar.
- **Un número ajeno**: una bodega puede agregar el de otra persona, que entonces no puede registrarse. Se resuelve antes de publicar: 027.
- **Para la 027**: un vendedor no puede irse solo ni borrar sus datos. Cuánto se guardan los de quien ya no trabaja, y quién responde por ellos si los escribió su dueño: usuario y consulta legal. ?

## Fiados

- Anotar una deuda no parece requerir consentimiento, porque es parte de la relación con el cliente. ◐ ?
- Está prohibido avisar a terceros de la deuda ◐ y hacer visitas o llamadas de cobranza de 20:00 a 07:00, sábados, domingos y feriados ✔. No se halló una regla específica para WhatsApp. ? Propuesta: el mensaje va solo al deudor y la app avisa si es un horario restringido.
- Nunca compartir deudores entre bodegas.

## Servidor fuera del Perú

Se puede, pero debe comunicarse al Registro e informarse a las personas. ◐ Falta confirmar si basta la excepción por contrato o se necesitan cláusulas. ?
