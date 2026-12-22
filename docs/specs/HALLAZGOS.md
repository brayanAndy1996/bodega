# Hallazgos

Severidad: baja, media o alta. Uno medio o alto no se cierra sin su commit de ajuste en la fábrica, o «ninguno» con la razón.

| Spec | Hallazgo | Severidad | Causa raíz | Estación | Cambio en la fábrica (commit) |
| --- | --- | --- | --- | --- | --- |
| 001 | Pruebas y código en un mismo commit (a6ceda3), subido sin esperar el control que lo detectó | media | Regla no aplicada | orquestador | `infra/ci/subir.sh`: no sube si el control falla |
| 001 | El hook dejaba pasar `if …; then rm …; fi` sobre una prueba | media | Falta en el plan | arquitecto | Casos 31 a 34 del anexo D y `reglas.mjs` |
| 001 | `Costo` no tenía prueba: `dominio` en 83 % de cobertura | baja | Prueba débil | tester | Ninguno: el umbral del CI lo atrapó |
| 001 | El paso del 503 fallaba aunque el servidor respondía bien | baja | Error del modelo | devops | Ninguno: error puntual en un script |
| 001 | Con monto 0, `por_monto` da «sin resultado» en Rust y 1 g en TypeScript | baja | Falta en el plan | arquitecto | Pendiente: la spec de vender agrega datos inválidos a los vectores |
| 001 | `npm audit` marca 16 avisos en herramientas de compilación de Expo; no viajan en la app | baja | Dependencia externa | devops | Pendiente: revisar con cada versión de Expo |
| 001 | Sobreviven 3 mutantes en `por_peso`: ninguna prueba usa 0 gramos ni precio negativo o 0 | baja | Prueba débil | tester | Pendiente: la 008 agrega esos casos a los vectores. `infra/ci/mutantes.sh` ya lo mide en cada cambio |
| 002 | Un pedido a medias se esperaba para siempre: 1100 conexiones dejaban sin respuesta al servidor y no lo dejaban apagarse | media | Falta en el plan | arquitecto | Límite de 10 s en CA-10, pregunta nueva en la plantilla de `plan.md` y ataque en el catálogo |
| 002 | Con la base congelada a mitad de una consulta, el pedido quedaba colgado | baja | Prueba débil | tester | CA-10 lo exige y hay prueba adversarial |
| 002 | El nombre de la bodega aceptaba caracteres invisibles o que dan vuelta al texto | baja | Falta en el plan | arquitecto | `valores.md` los rechaza; vale para todo nombre que escriba una persona |
| 002 | Sospecha: un ingreso en espera mientras se cambia el PIN abriría una sesión con el PIN viejo | por confirmar | Falta en el plan | arquitecto | Pendiente: la 003 abre la sesión solo si el PIN y la persona siguen iguales |
| 002 | Sospecha: al reactivar a una persona, sus sesiones viejas revivirían | por confirmar | Falta en el plan | arquitecto | Pendiente: la 023 cierra las sesiones al retirar |
| 002 | Sospecha: la espera de turno de Argon2 no tiene tope | por confirmar | Falta en el plan | arquitecto | Pendiente: en la 003 el límite de intentos va antes de la espera |
| 002 | El servidor usa una conexión por pedido y no limita cuántas hay a la vez: muchas conexiones nuevas y seguidas todavía podrían agotarlo | baja en desarrollo | Decisión consciente | arquitecto | Pendiente: en la publicación, el proxy de delante limita conexiones por dirección y se mide si conviene reutilizarlas |
| 002 | Un nombre con un emoji compuesto o pegado de WhatsApp puede llevar marcas invisibles; se rechaza y el mensaje no explica por qué | baja | Falta en el plan | arquitecto | Pendiente: la 004 decide el mensaje junto con los nombres de productos |
