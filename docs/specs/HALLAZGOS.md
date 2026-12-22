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
| 002 | La espera de turno de Argon2 no tiene tope: con la base congelada y 200 registros a la vez, uno tardó 3.36 s y CA-10 pide 3 | baja | Falta en el plan | arquitecto | Pendiente: en la 003 el límite de intentos va antes de la espera |
| 002 | El servidor usa una conexión por pedido y no limita cuántas hay a la vez: muchas conexiones nuevas y seguidas todavía podrían agotarlo | baja en desarrollo | Decisión consciente | arquitecto | Pendiente: en la publicación, el proxy de delante limita conexiones por dirección y se mide si conviene reutilizarlas |
| 002 | Un nombre con un emoji compuesto o pegado de WhatsApp puede llevar marcas invisibles; se rechaza y el mensaje no explica por qué | baja | Falta en el plan | arquitecto | Pendiente: la 004 decide el mensaje junto con los nombres de productos |
| 002 | La pantalla de ingreso muestra como aviso el texto que traiga un enlace `mibodega://ingreso?aviso=…`: cualquiera puede escribir ahí «manda tu PIN a este número» con la cara de la app. Visto al leer el código en R1 | media | Error del modelo | arquitecto | La app recibe solo una marca y muestra un texto fijo; hay prueba en las cuatro pantallas. Ataque en el catálogo y pregunta nueva en la plantilla de `plan.md` |
| 002 | Si «Salir» y la carga de la lista se cruzan, un 401 atrasado borra la sesión que haya en ese momento, aunque sea otra; y si el celular falla al borrar, la lista se queda cargando | baja | Falta en el plan | arquitecto | Pendiente: la 003, que mueve «Salir» a Ajustes, borra solo si el token guardado es el rechazado, y avisa si no pudo |
| 002 | El celular se ve como se escribe y no «987 654 321», como en el diseño | baja | Prueba débil | frontend | Pendiente: la 003 lo agrupa al salir del campo, en registro e ingreso; no mientras se escribe, que mueve el cursor |
| 002 | El servidor acepta cabeceras de hasta 400 KB por conexión y no limita cuánto espera a que el celular reciba la respuesta | baja en desarrollo | Falta en el plan | arquitecto | Pendiente: en la publicación, junto con el tope de conexiones; la 004 lo mira si la lista crece |
| 002 | Si una regla de la base rechaza una fila, PostgreSQL escribe la fila entera en su propio registro, con el celular y el PIN cifrado. Hoy el servidor valida antes y no ocurre | baja | Falta en el plan | arquitecto | Pendiente: en la publicación, `log_error_verbosity = terse` |
| 002 | Si se pierde la clave de los PIN y no la base, Docker crea otra sin avisar y ningún PIN sirve | baja en desarrollo | Decisión consciente | arquitecto | Pendiente: en la publicación la clave no se crea sola, y se respalda aparte de la base |
| 002 | El CI no corría las pruebas `adversarial_*` con base: el trabajo rápido las tomaba y fallaban, y el de la base las omitía | media | Falta en la fábrica | orquestador | Los dos filtros separan `base_*` y `adversarial_*` |
| 003 | Quien sabe el PIN abría sesiones sin tope: con 200 mil, el dueño ya no podía cambiar su PIN ni sacarlo, y `sesiones` y `bitacora` crecían sin límite | media | Falta en el plan | arquitecto | CA-21: 30 en 24 horas. Pregunta nueva en la plantilla de `plan.md`: qué crece y hasta dónde |
| 003 | 300 cuentas del atacante con PIN correcto ocupaban el turno reservado y otro dueño esperaba 5 s | media | Falta en el plan | arquitecto | Fila por conexión en `valores.md`, exigida en CA-10 |
| 003 | Cortar la conexión justo en el error que bloquea dejaba el bloqueo sin anotar | media | Error del modelo | backend | CA-14 lo exige y hay prueba adversarial |
| 003 | Un byte que no es texto delante en `X-Forwarded-For` hacía contar el error al proxy | baja | Error del modelo | backend | `valores.md` lo precisa y hay prueba adversarial |
| 003 | Sospecha: quien tenga un bloque /48 de IPv6 dispone de 65 536 «conexiones» | por confirmar | Decisión consciente | arquitecto | Pendiente: en la publicación, junto con el tope de conexiones del proxy |
| 003 | Sospecha: si la base confirma una devolución después de 2.5 s, el reintento quita un error de más | baja | Decisión consciente | backend | Aceptado: exige una base lenta en ese instante y regala un intento |
| 003 | `ca_13_un_ingreso_con_el_pin_viejo_no_sobrevive_al_cambio` falla 1 de 5 veces por casualidad | baja | Prueba débil | tester | Se corrige en C1 |
| 003 | 300 cuentas propias con pase desde el mismo wifi del dueño lo hacen esperar 4.9 s | baja | Decisión consciente | arquitecto | Aceptado: CA-10 lo precisa |
| 003 | Quien viene de la app de la 002 no tiene `pases` y su primer ingreso tras «Salir» cuenta como desconocido | baja | Falta en el plan | arquitecto | Aceptado: solo hay instalaciones de prueba. Pregunta nueva en la plantilla de `plan.md` |
