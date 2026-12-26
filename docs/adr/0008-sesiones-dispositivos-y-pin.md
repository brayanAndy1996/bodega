# ADR 0008 · Sesiones, celulares y PIN

Estado: aceptado (Puerta 2) · 2026-12-22

## Contexto

Celular y PIN de 6 cifras, sin SMS. RNF-07 bloquea la cuenta entera: un extraño deja fuera al dueño, y aun así caben 480 000 intentos diarios contra 1 000 números.

## Opciones para el bloqueo

1. Por número (RNF-07).
2. Por número y celular. Un atacante inventa celulares y nunca se bloquea.
3. **Celulares conocidos y desconocidos**, más un límite por conexión.

## Decisión

Opción 3.

- **PIN**: Argon2id con sal y con una clave del servidor que no está en la base. Sin ella, una base filtrada entrega los PIN en horas.
- **Celular conocido**: el que ya entró a esa cuenta. Lo prueba con el token de su última sesión, abierta o cerrada (el «pase»); el identificador que manda el celular no prueba nada. Contador propio: 5 fallos, 15 minutos.
- **Desconocidos**: un contador por número: 5 fallos, 15 minutos; 10 en un día, 24 horas. No afecta a los conocidos.
- **Por conexión**: 30 fallos por hora y 10 registros al día. Los conocidos ni gastan ni sufren ese límite. Los pedidos de una misma conexión hacen fila aparte. Un número sin cuenta responde igual que uno con cuenta.
- **Aciertos**: 30 sesiones por persona en 24 horas. Sin tope, quien sabe el PIN llena la base.
- **Cambiar el PIN** cierra las demás sesiones de la persona y quita la condición de conocido a sus otros celulares.
- El intento se cuenta antes de comprobar el PIN: veinte envíos simultáneos son veinte intentos. Los contadores viven en PostgreSQL.
- **Sesión**: token al azar; el servidor guarda su huella y el celular lo guarda en `expo-secure-store`. Cada pedido la consulta: un cierre remoto vale al instante.
- **Básico**: al entrar un celular nuevo se cierran las sesiones de los demás celulares, bajo el candado de la bodega (ADR 0007).
- **Negocio**: cinco celulares abiertos, contados bajo el mismo candado (spec 013).
- **Costos**: solo las rutas `/dueno/` los devuelven; el celular nunca los guarda.

## Consecuencias

- El dueño sigue entrando desde su celular durante un ataque. Con celular nuevo, necesita al administrador.
- Cerrar un celular no impide volver a entrar en él a quien sabe el PIN. Si lo robaron con el PIN, el remedio es cambiarlo.
- Muchos clientes de un operador comparten conexión: por eso el límite cuenta solo fallos y es alto.
- Perder la clave del servidor obliga a restablecer todos los PIN.
- No comprobado: ver la conexión real del cliente depende del despliegue.

## Varios celulares (spec 013)

- **Se cuentan celulares y no sesiones.** Quien pierde la respuesta y repite su ingreso tiene dos sesiones, y cerrar la anterior podría cerrar la buena.
- **Con el tope lleno, el dueño elige cuál cerrar en el mismo ingreso** (`cerrar`): el PIN se comprueba una vez, y cerrar y entrar pasan juntos o no pasan. A un vendedor no se le muestra la lista.
- **El tope no deja afuera al dueño**: se rechaza solo si quedarían más de los que permite el plan y también más de los que había.
- **Cerrar un celular no le quita lo de «conocido».** Quien tiene en la mano un celular abierto, sin saber el PIN, cerraría los del dueño, bloquearía su número con PIN errados y le impediría volver. Cambiar el PIN sí lo quita, y la app lo ofrece al cerrar.
- **Entrar, cerrar un celular y cambiar el PIN toman primero el candado**, antes de tocar otra fila: así no se traban. `mb_plataforma` lo toma con `FOR NO KEY UPDATE`, sin subir `version`: el catálogo no cambió. Los dos últimos hacen además la fila de su bodega en el servidor.
- **Por qué se cerró** lo sabe solo quien trae ese token.

Precisado en las specs 003 (2026-12-22) y 013 (2026-12-26). Los valores exactos están en su `contrato/valores.md`.
