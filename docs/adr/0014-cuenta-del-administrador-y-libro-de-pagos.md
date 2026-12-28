# ADR 0014 · Cuenta del administrador y libro de pagos

Estado: aceptado · 2026-12-28, al cerrar la spec 020. Precisa el ADR 0009; no lo cambia.

## Contexto

El ADR 0009 decidió contraseña más código, cuenta creada por una orden y sesión que no se guarda en el navegador. Faltaba: cómo nace la primera cuenta con un repositorio público, dónde queda la clave de los códigos, qué bloquea a quien adivina sin dejar fuera al administrador, y quién puede cambiar el plan de una bodega.

## Opciones

- **Primera cuenta**: una contraseña de fábrica, una variable de entorno, una elegida por la persona, o una creada al azar por la orden.
- **Clave de los códigos**: guardada tal cual, cifrada, o calculada con la clave del servidor.
- **Adivinar**: bloquear la cuenta, o frenar solo la conexión.
- **Plan y fecha**: un permiso para cambiarlos, o un libro que los mueve.

## Decisión

- **Todo al azar y a la vista una vez.** La orden crea la contraseña (100 bits) y la clave de los códigos, y guarda solo si la persona prueba un código. La misma orden recupera: quien entra al servidor puede renovar la cuenta. No hay contraseña de fábrica ni en variables.
- **La clave de los códigos se calcula** con la clave del servidor y una sal. No hace falta una biblioteca de cifrado, y la base robada no la entrega.
- **La contraseña errada no bloquea la cuenta**; frena la conexión. Los códigos sí se bloquean, pero solo se cuentan si la contraseña es correcta: un extraño no llega ahí.
- **`pagos_suscripcion` es un libro**, como el stock y la deuda (ADR 0007). Dos disparadores mueven `plan` y `pago_hasta` (abajo); `mb_plataforma` no tiene permiso para escribirlos. Deshacer agrega una fila.
- **El token va en una cabecera, no en una cookie**: otra página no puede usarlo.

## Consecuencias

- `mb_plataforma` sigue sirviendo al ingreso de las bodegas y al panel. Un rol aparte separaría más, pero suma otro grupo de conexiones; se puede agregar después.
- Perder la clave del servidor obliga a renovar al administrador, como a todos los PIN.
- Recargar la página pide entrar otra vez con un código nuevo.
- Quien ya tiene la contraseña puede bloquear los códigos 24 horas. Se arregla con la orden, que además la cambia.
- Un código no resiste una página falsa que lo pida. La llave de acceso (ADR 0009) sigue siendo la mejora.
- La orden usa el rol `mb_migra`. En publicación, su clave no debe quedar al alcance del servidor.

## Lo que cambió al construirlo

- **El plan se mueve después de guardar la fila, no antes.** Era un solo disparador `BEFORE`, que corre aunque la fila choque: con `ON CONFLICT DO NOTHING` movía el plan sin dejar pago. Ahora son dos:
  - `pagos_suscripcion_antes`, `BEFORE INSERT`: toma el candado de la bodega y copia su plan y su fecha. No cambia nada, y corre con los permisos de quien inserta.
  - `mover_suscripcion`, `AFTER INSERT`, con los permisos del dueño de las tablas, como `mover_stock`: mueve la bodega solo si sigue como dice la fila. Si no, falla y no queda nada.
- Nadie puede ejecutar ni enganchar ninguna de las dos.
- **Lo que no impide**: quien lograra inyectar SQL con ese rol podría agregar una fila con cualquier plan, fecha o administrador. Queda en el libro, pero mentida. Es el mismo límite del ADR 0007.
- **Con la contraseña robada** y los códigos bloqueados, cada intento todavía calcula Argon2: cientos de conexiones demoran unos segundos el ingreso de celulares nuevos. Aceptado: renovar la cuenta lo corta.
- **El reloj decide.** Un código exige la hora del servidor con 30 segundos de margen. Si estuvo adelantado, alguien entró y luego se corrigió, ningún código sirve hasta alcanzar esa hora: la orden lo arregla.
