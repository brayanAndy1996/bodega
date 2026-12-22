# 003 · Resultados

## Escenarios reservados

6 escenarios escritos antes del código, fuera del repositorio. SHA-256 del paquete: `33322238ac0aee0d7e327ee71800e1a0eff11e3e5f9a9970f1046aa9ba5670dd`. Quien los escribió comprobó que fallan sin implementación y que detectan 23 errores puestos a propósito.

El 2026-12-22 se comprobó que la huella no cambió y se corrieron sobre `bd18cca`: 5 pasan y 1 falla. Falla solo por contradecir una regla agregada después del ataque, el tope «Ingresos» (CA-21): abre más de 30 sesiones de una persona en un día. Con ese tope subido en la copia temporal, y nada más, pasan los 6. Al cerrar, los 6 pasaron a la suite (`base_escenarios_003.rs`), con ese ajustado a CA-21.

## Verificación

2026-12-22, sobre `bd18cca`. Verificó un tester que no escribió ni el código ni las pruebas, en copias temporales del repositorio.

| Corrida | Comando | Salida |
| --- | --- | --- |
| Rust | en `api/`: `scripts/con-postgres.sh cargo test --workspace --locked --no-fail-fast`, tres veces | 188 pasan, 0 fallan, las tres veces |
| TypeScript | `npm run lint && npm run tipos && npm test` | Sin avisos; 885 pasan, 0 fallan |
| Orden | `cargo clippy … -D warnings`, `cargo fmt --check`, `infra/ci/generados.sh` | Limpio; «Generados al día.» |
| Punta a punta | `con-postgres.sh python3 e2e.py`: programa real, PostgreSQL 16 temporal y direcciones 127.0.x.y como conexiones distintas | 92 comprobaciones, 0 fallas |
| Avalancha | `con-postgres.sh python3 avalancha.py`: hasta 500 pedidos a la vez al programa real | 30 comprobaciones, 0 fallas |
| Versión anterior | `con-postgres.sh python3 antes.py`: programa de `16fc020` y después el de hoy, sobre la misma base | 19 comprobaciones, 0 fallas |
| App | `con-postgres.sh bash app.sh`: app exportada para web contra el programa real, con Playwright a 390×844 y 360×640; almacén seguro simulado | 110 comprobaciones, 0 fallas |

Las cuatro últimas son guiones temporales de esta verificación: no quedan en el repositorio.

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 Conocido | Punta a punta: cinco 401; el sexto, con el PIN correcto, 429 con 900 s. A los 14.5 minutos, 429 con 30 s; a los 15, 201. El otro celular conocido entra durante el bloqueo. Dos vueltas de cuatro errores y un acierto, sin bloqueo. Pruebas `ca_01_*` | Cumplido |
| CA-2 Desconocido | Punta a punta: cinco formas de escribir el número, cinco dispositivos y cinco conexiones dan cinco 401 y luego 429 con 900 s; el décimo, 86400 s. El dueño entra en los dos bloqueos y a las 24 horas entra un desconocido. Pruebas `ca_02_*` | Cumplido |
| CA-3 Pase | Punta a punta: `dispositivo` copiado, token de otra cuenta, inventado, mal formado, de 5000 letras y de un celular que dejó de ser conocido: todos 429 durante el bloqueo del número. Pruebas `ca_03_*` y `solo_el_pase_propio_y_vigente_hace_conocido` | Cumplido |
| CA-4 A la vez y reinicio | Punta a punta: 50 a la vez, 5 respuestas 401 y 45 respuestas 429; ocho aciertos a la vez, ocho 201, con pase y sin él. Reinicio: siguen los dos bloqueos y el otro celular conocido entra. Pruebas `ca_04_*` | Cumplido |
| CA-5 No delata | Punta a punta: misma serie, cuerpos y cabeceras con y sin cuenta. Medianas de 20 intentos, tres vueltas: 23.0 y 23.1, 23.3 y 23.3, 23.8 y 23.8 ms; bloqueados, 4.0 y 4.0 ms. Prueba `ca_05_la_serie_*` | Cumplido |
| CA-6 Repetir registro | Punta a punta: tres 409; con 2 errores más, 429 en ambas rutas. Seis repeticiones con el PIN correcto, seis 200, y solo queda contado «Ingresos». Pruebas `ca_06_*` | Cumplido |
| CA-7 Conexión | Punta a punta: 123456 contra 1000 números, 30 respuestas 401 y 970 `conexion_frenada`. Desde ahí entra el conocido; desde otra, uno nuevo. Al salir el más viejo, uno más y otra vez 429. Pruebas `ca_07_*` | Cumplido |
| CA-8 Registros | Punta a punta: diez 201 con un 409 en medio; la undécima, `registros_frenados`, y no cambia ninguna cuenta de filas. 31 rechazos con 409: el último da `conexion_frenada`. Pruebas `ca_08_*` | Cumplido |
| CA-9 Proxy | Punta a punta, sin `PROXY_DE_CONFIANZA`: la cabecera no cambia nada. Con él: 31 errores con direcciones inventadas delante, un `conexion_frenada`; dos líneas, bytes que no son texto, IPv4 dentro de IPv6 y un /64, como en `valores.md`. Vacía o mal escrita en 4 formas, no arranca y lo dice. Pruebas `ca_09_*` | Cumplido |
| CA-10 Avalancha | Dos vueltas con el programa real; el dueño, desde otra conexión, entra en 63 ms o menos en todas: 500 errores contra su número desde 20 conexiones, 300 contra 300 números desde 10, y 300 aciertos de cuentas propias desde una. El 503 llega entre 5.0 y 5.1 s y no cuenta: 184 sesiones abiertas, 184 contadas. Un 429 tarda 4 ms; un cálculo, más de 20. Pruebas `ca_10_*` | Cumplido, con un límite abajo |
| CA-11 Cambio de PIN | Punta a punta: 204; esa sesión sigue y las otras tres dan 401. El viejo da 401 y el nuevo 201. El otro celular pasa a desconocido; el que cambió, no. Pruebas `ca_11_*` | Cumplido |
| CA-12 Rechazos | Punta a punta: cinco `pin_invalido`, cuatro `pin_facil` y `pin_igual`, sin gastar intentos. Tres 403 y dos 401 al ingresar suman cinco: el sexto da 429 en ambas rutas y la sesión sigue. Pruebas `ca_12_*` | Cumplido |
| CA-13 Cruces | Punta a punta: 20 rondas de un cambio con 8 ingresos y 4 registros a la vez, y queda solo la sesión que cambió; 10 rondas de dos cambios a la vez, un 204 y un 401 o 403, y queda una. Pruebas `ca_13_*` y `todo_a_la_vez_contra_el_cambio_de_pin` | Cumplido |
| CA-14 Una fila | Punta a punta: cada acción, una fila; «Salir» dos veces, una. Con la bitácora rota a propósito, registro, ingreso, cambio y salida dan 503 y no cambian nada; el bloqueo da 503 y queda. 40 conexiones cortadas entre 0 y 39 ms: 39 llegaron a bloquear y las 39 tienen su fila. `Escritura::anotar`: `ca_14_anotar_*` | Cumplido |
| CA-15 Permisos y secretos | Con SQL directo: ningún rol cambia, borra, vacía ni pone la hora; `mb_plataforma` no lee; `mb_tienda` ve solo la suya. El dueño de las tablas solo borra lo de más de 2 años o la bodega entera. Más abajo, «Nada secreto». Pruebas `ca_15_*` | Cumplido |
| CA-16 Espera en la app | App real: «15 minutos», al minuto «14 minutos», «1 minuto», y al final «Ya puedes probar otra vez.» con su botón. Con el vencimiento adelantado en la base a 5 s, vence en tiempo real y entra. 24 horas también. Al cambiar el PIN y al registrarse sale como aviso; los frenos por conexión, sin espera. 31 ingresos: «Entraste muchas veces hoy. Podrás probar otra vez en 24 horas.» `espera.test.tsx` | Cumplido; falta el celular real |
| CA-17 Pantallas | App real: textos del plan en Ajustes, cambiar PIN y bloqueo; los 7 avisos de cambiar PIN; PIN distintos, ningún pedido; dos toques, uno; un 403 vacía solo el PIN de ahora y no sale; respuesta perdida, el aviso largo y luego el 403. Todo lo que se toca mide 48 o más, salvo «Volver», de 46 como en la 002. `ajustes.test.tsx`, `cambiar-pin.test.tsx` | Cumplido; falta el celular real |
| CA-18 Pase en la app | App real, mirando lo que se envía: tras «Salir» y tras `sesion_cerrada` va el token anterior; con dos cuentas, cada una el suyo, y la primera vez de la segunda va sin pase. `pases.test.tsx` | Cumplido, salvo la sesión de la versión anterior; ver abajo |
| CA-19 Abrir | App real: entra directo, sin casillas de PIN. `sesion.test.tsx` | Cumplido |
| CA-20 Casos raros | App real: un `sesion_cerrada` retenido hasta que hay otra sesión no borra nada; si el celular no puede borrar, avisa en Ajustes y en la lista, y «Probar de nuevo» lo resuelve; el celular se ve «900 480 317» al salir del campo. `sesion.test.tsx` | Cumplido |
| CA-21 Ingresos | Punta a punta: 30 entre ingresos y repetidos; el siguiente da `demasiados_ingresos` por las tres vías, sin sesión ni fila de más. 60 a la vez, abren 30. Quien estaba adentro sigue y cambia su PIN en 53 ms. A las 24 horas vuelve a entrar. Pruebas `cuarenta_aciertos_*`, `muchas_sesiones_*` | Cumplido |
| Mutantes, 80 % | 94 %; detalle en «Mutantes» | Cumplido |

## Mutantes

En GitHub, sobre `bd18cca`: 143 mutantes, 67 no compilan, mueren 72 de 76 (94 %). Tardó 53 minutos. Sobreviven cuatro: el orden al informar entre dos topes llenos, esperar a que se devuelva un intento antes de responder, borrar de la memoria una fila vacía (comprobado aparte con una sonda) y poner en cero el tope de un conocido en vez de restarle uno.

## Quien tenía la versión anterior

Base con las dos primeras migraciones, y una bodega, dos sesiones abiertas y una cerrada hechas con el programa de `16fc020`. Tras migrar, las filas son idénticas salvo la columna nueva. Las dos sesiones sirven y ven su producto. Con el número bloqueado para desconocidos, los tres tokens de antes entran: esos celulares cuentan como conocidos, también el que había salido. Desde una sesión de antes se cambia el PIN. Una app sin actualizar, que no envía `pase`, también entra.

**Falla en la app:** lo anterior vale para el servidor si recibe el token. La app de la 002 guardaba solo `sesion`, sin `pases`, y la de hoy no crea el pase de esa sesión. Quien actualiza sigue adentro, pero tras «Salir» o `sesion_cerrada` su primer ingreso va sin `pase` y cuenta como desconocido, contra CA-18. Se vio en la app real: guardar solo `sesion` y `dispositivo`, abrir, «Salir», bloquear el número con 5 errores desde otro celular e ingresar con el PIN correcto; no envía `pase` y sale «Espera un momento». Desde el siguiente ingreso ya funciona. No se pierde ningún dato, y la app todavía no se publica.

## Nada secreto

Al final de cada corrida se buscaron, como texto y en hexadecimal, los PIN, todos los tokens y sus huellas, los celulares, los nombres, las direcciones y la clave (hasta 2430 datos) en cuatro lugares: las filas de `bitacora` e `intentos_ingreso`, el registro del programa, las respuestas de error y el registro de PostgreSQL. Ninguno aparece. El programa solo escribió «Escuchando en el puerto …», «PROXY_DE_CONFIANZA no es una dirección» y «Fallo: PostgreSQL P0001», este por la falla puesta a propósito. Tampoco aparecen en la consola del navegador ni en las direcciones de las pantallas.

## Errores puestos a propósito

En una copia temporal, de a uno. Los 10 se detectan.

| Qué se rompió | Pruebas que fallan |
| --- | --- |
| Al cambiar el PIN, los celulares que ya habían salido siguen siendo conocidos | `ca_11_cambiar_el_pin_deja_solo_la_sesion_que_lo_cambio` y dos más |
| La sesión se abre aunque el PIN haya cambiado en medio | `ca_13_un_ingreso_a_mitad_del_cambio_no_entra` y cinco más |
| El tope del conocido se cuenta por el `dispositivo` que diga el pedido | `ca_01_el_dispositivo_del_pedido_no_decide_a_quien_se_cuenta` y dos más |
| Vale la primera dirección de `X-Forwarded-For` | `ca_09_con_proxy_vale_la_ultima_direccion` y tres más |
| Un pedido cortado no anota el bloqueo | `cortar_el_error_que_bloquea_no_borra_el_rastro` |
| Los conocidos no tienen turno reservado | `ca_10_esperar_turno_para_calcular_tiene_limite` |
| No hay fila por conexión | `cuentas_propias_no_dejan_fuera_a_otro_dueno` |
| El tope «Ingresos» no frena | `cuarenta_aciertos_a_la_vez_abren_treinta_sesiones` y una más |
| App: un `sesion_cerrada` atrasado borra cualquier sesión | 4 de CA-20 |
| App: envía el pase más reciente, sea de quien sea | 6 de CA-18 |

## Cobertura por archivo

Líneas. Rust con `-C instrument-coverage`; TypeScript con `jest --coverage`.

- Rust, 91 % o más en todos salvo `servidor/src/main.rs`, 80 % (faltan `migrar` y `openapi`, que se corrieron a mano, y el error al aceptar conexiones).
- App, 97 % o más en las pantallas y en `sesion.ts`; 100 % en `espera.ts`, `navegacion.ts` y `Bloqueado.tsx`. Debajo de 90 %: `CampoPin.tsx`, 80 % (el foco, visto en las capturas); `Olvido.tsx`, 75 % (una línea, la 13); y de la 001, `calculo.ts`, 89 %, y `tipos.ts`, 80 %.
- Con el código instrumentado, donde un PIN cuesta unas 12 veces más, fallan 21 pruebas que envían muchos pedidos o miden tiempo. Sin instrumentar pasan todas, tres de tres.

## Diferencias con el diseño

Comparadas a 390×844 con 18b, 21, 21 listo y 22. Ninguna impide usar la app.

- Los renglones se parten distinto en «Para volver necesitas tu celular y tu PIN» y «Podrás probar otra vez en 15 minutos.»: en el navegador no actúa el reparto parejo, que es de Android.
- La tarjeta «¿Olvidaste tu PIN?» mide unos 4 puntos más de alto. Ajustes sube 1 o 2 puntos.
- Las casillas del PIN son un poco más transparentes, como en la 002, y el rojo del aviso es algo más claro.
- **A 360×640:** en «Cambiar mi PIN» el aviso empuja el botón. Con uno de un renglón se corta su borde; con la espera o sin conexión, el botón queda fuera de la vista y hay que desplazarse. Al terminar el bloqueo, de «Probar de nuevo» se ve solo la parte de arriba. El aviso siempre queda a la vista.

## Observaciones

- **Límite de CA-10:** si los 300 aciertos con pase de cuentas propias salen de la **misma** conexión que usa el dueño, él espera 4.8 a 4.9 s (cuatro de cuatro veces), no 3. Los conocidos de una conexión comparten fila. Hace falta estar en su mismo wifi con unas 300 cuentas propias. Con errores, o con aciertos sin pase, desde esa misma conexión entra en 42 ms. Decidido después: CA-10 pide 3 segundos desde otra conexión y 5 desde la misma.
- **Prueba parecida a la anterior:** `cuentas_propias_no_dejan_fuera_a_otro_dueno` pone al dueño en otra conexión, así que no ve este caso.

## Solo en un celular real

Seis comprobaciones, en `docs/specs/POR-PROBAR.md`.
