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

- Hechas dos de las cuatro acciones: buscar y activar. Las otras dos, en la 021 (abajo).
- Cómo nace la cuenta, qué bloquea a quien adivina y quién mueve el plan: ADR 0014.
- La sesión vive en la memoria de la página: 30 minutos sin tocar nada, 8 horas como máximo.
- «Sin permisos sobre ventas, clientes ni deudas» está comprobado, tabla por tabla. El rol sí lee cuentas y sesiones, porque sirve también al ingreso de las bodegas.
- La red privada sigue abierta: se decide en la publicación, y debe cubrir también `/v1/panel/`, no solo la página.

## Desde la spec 021

- Hechas las cuatro acciones. **«Restablecer un PIN cierra las sesiones de esa cuenta» ya no vale tal cual**: el panel crea un código de 12 cifras, que no cambia nada; las sesiones se cierran cuando el dueño lo usa. No hay PIN temporal (ADR 0015).
- El código se ve una vez, en la memoria de la página. Al irse de ella se cierra la sesión: si no, «Atrás» lo traía de vuelta.
- **Todo lo que cambia una bodega mira otra vez la sesión dentro de su transacción** (`DesdeElPanel`). Antes, una acción en camino podía guardarse justo después de renovar la cuenta.
- **Renovar la cuenta** (ADR 0014) anula además todos los códigos sin usar, de todas las bodegas. Los topes de 20 al día, el de códigos y el de números liberados, llevan la sal de la cuenta: vuelven a cero.
- Lo que el ladrón ya hizo no se deshace solo: está en `bitacora_admin`, que se lee desde el servidor con `mb_migra`.
