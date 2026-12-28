# ADR 0009 · Panel del administrador

Estado: aceptado (Puerta 2) · 2026-12-22

## Contexto

Cuatro acciones (RF-070 a RF-073) sobre todas las bodegas. Quien tome el panel puede restablecer cualquier PIN. Los requerimientos no decían cómo entra el administrador.

## Opciones

Tecnología:

1. **React con Vite**, usando el cliente generado.
2. Páginas armadas por el servidor en Rust.
3. Pantallas dentro de la app móvil.

Segundo paso:

1. **Código de una app autenticadora (TOTP).**
2. Llave de acceso (WebAuthn).
3. Panel visible solo por una red privada.

## Decisión

React con Vite, y contraseña larga más TOTP.

- Las rutas `/v1/panel/…` usan el rol `mb_plataforma`, sin permisos sobre ventas, clientes ni deudas (ADR 0002).
- Los administradores están en una tabla aparte y se crean con una orden en el servidor. No hay registro por web.
- Sesión corta, que no se guarda en el navegador.
- Cada acción se escribe en `bitacora_admin`, que solo acepta filas nuevas. El PIN temporal no aparece en registros.
- Restablecer un PIN cierra las sesiones de esa cuenta.

## Consecuencias

- El panel comparte lenguaje, cliente y lint con la app; el rol frontend ya lo domina.
- Las páginas armadas en Rust evitarían un proyecto, pero quedarían fuera del contrato generado y sumarían plantillas y protección de formularios.
- TOTP no resiste una página falsa que pida el código. La llave de acceso sí, y puede agregarse después.
- La red privada es la defensa más fuerte, pero es parte del despliegue, que va al final. Esta decisión no la impide.
- Si se pierde el autenticador, se recupera desde el servidor, por SSH.
- `totp-rs` 6.0.0: compilado y en uso desde la spec 020.

## Desde la spec 020

- Hechas dos de las cuatro acciones: buscar y activar. Restablecer un PIN y liberar un número, en la 021; el PIN temporal pasó a ser un código (ADR 0015).
- Cómo nace la cuenta, qué bloquea a quien adivina y quién mueve el plan: ADR 0014.
- La sesión vive en la memoria de la página: 30 minutos sin tocar nada, 8 horas como máximo.
- «Sin permisos sobre ventas, clientes ni deudas» está comprobado, tabla por tabla. El rol sí lee cuentas y sesiones, porque sirve también al ingreso de las bodegas.
- La red privada sigue abierta: se decide en la publicación, y debe cubrir también `/v1/panel/`, no solo la página.
