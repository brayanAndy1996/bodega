# ADR 0014 · Cuenta del administrador y libro de pagos

Estado: propuesto · 2026-12-27, con la spec 020. Precisa el ADR 0009; no lo cambia.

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
- **`pagos_suscripcion` es un libro**, como el stock y la deuda (ADR 0007). Un disparador mueve `plan` y `pago_hasta`; `mb_plataforma` no tiene permiso para escribirlos. Deshacer agrega una fila.
- **El token va en una cabecera, no en una cookie**: otra página no puede usarlo.

## Consecuencias

- `mb_plataforma` sigue sirviendo al ingreso de las bodegas y al panel. Un rol aparte separaría más, pero suma otro grupo de conexiones; se puede agregar después.
- Perder la clave del servidor obliga a renovar al administrador, como a todos los PIN.
- Recargar la página pide entrar otra vez con un código nuevo.
- Quien ya tiene la contraseña puede bloquear los códigos 24 horas. Se arregla con la orden, que además la cambia.
- Un código no resiste una página falsa que lo pida. La llave de acceso (ADR 0009) sigue siendo la mejora.
- La orden usa el rol `mb_migra`. En publicación, su clave no debe quedar al alcance del servidor.
