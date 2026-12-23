# 007 · Resultados

## Escenarios reservados

6 escenarios de la app escritos antes del código, fuera del repositorio. SHA-256 del paquete: `708079dcdc4888f32560f79d3a23ce140ab2759d02d3d03b8f26439024a24793`. Quien los escribió comprobó que fallan contra la app de la 006, que se pueden cumplir y que detectan 35 de 37 errores puestos a propósito; los otros dos no cambiaban nada visible. Tras los últimos ajustes repitió 8 de los 37.

En la verificación el SHA-256 es el mismo. Tal como se escribieron pasan 5 de 6, tres veces de tres. El otro se detiene en una sola comprobación, porque la spec aclaró después un caso que ahora acepta. En una copia temporal se adaptó solo esa comprobación: tolera ese caso y nada más, y a cambio mide que sea una sola venta y que dure menos de 400 ms (duró entre 50 y 150). Así pasan los 6, tres veces de tres. No falla por el cambio de «Probar otra vez». Los originales no se tocaron.

## Verificación

2026-12-23, sobre `7ea71c8`, en una copia. Verificó un tester que no escribió ni el código ni las pruebas.

**25 de los 26 criterios se cumplen. CA-26 no se cumple siempre: ver «Problemas», 1.**

| Corrida | Comando | Salida |
| --- | --- | --- |
| Orden y tipos | `npm run lint`, `npm run tipos` | Sin avisos |
| TypeScript | `npm test` | 3783 pasan, 219 fallan. Las 219 son de `calculo.test.ts`, por los vectores que la 008 ya agregó: es lo esperado en ese commit |
| Android | en `app/`: `npx expo export --platform android` | Termina |
| Rust | `con-postgres.sh cargo test -p servidor --test base_dos_celulares` | 2 pasan. El resto de Rust no se corrió: la 007 no cambia el servidor |
| Veinte sin señal | `app.sh veinte.cjs` | 62 comprobaciones en cada tamaño, 0 fallas |
| Trabadas y no aceptadas | `app.sh atascos.cjs` | 50 en cada uno, 0 fallas |
| 3 días y reloj | `app.sh dias.cjs` | 53 en cada uno, 0 fallas |
| Salir y volver a entrar | `app.sh salir.cjs` | 27 en cada uno; **2 fallas en cada uno**, las dos de CA-26 |
| Producto nuevo, pasar a kilo y lo guardado | `app.sh nuevo.cjs` | 22 en cada uno, 0 fallas |
| Actualizar desde la 006 | `app.sh antes.cjs`: app de `5ebea1d` y después la de hoy | 19 en cada uno, 0 fallas |
| Dos celulares, zona horaria, dos toques | `co10.cjs`, `zona.cjs`, `doble.cjs`, `ca26.cjs`, `vista.cjs` | Abajo |

Desde «Veinte sin señal» son guiones temporales: la app exportada para web contra el programa real y PostgreSQL 16 temporal, con Playwright, a 390×844 y a 360×640. No quedan en el repositorio. Las primeras corridas tuvieron fallas del propio guion (el reloj fingido se perdía al matar el navegador, un número mal leído, una navegación encimada); se corrigieron y se repitió entero. El servidor de ese commit ya trae la 008.

**Cómo se probó la app en la web.** Como en la 006: `expo-sqlite` de verdad y, solo en la copia, el almacén seguro en `localStorage`. Un intermediario corta la red, demora o pierde respuestas, contesta 503, 422 o una página web, y anota cada pedido. El reloj se mueve cambiando `Date.now`. «Matar la app» es matar el navegador con SIGKILL. El disco lleno no se pudo provocar ahí.

**El dinero y el stock.** Cada venta se anotó aparte, con cuentas propias, y se comparó con lo que mostró la app y con la base: exacto, redondeo, total, medio, con cuánto pagó y líneas. En cada tamaño entraron 115 ventas por S/ 282.27, una sola vez cada una, sin un céntimo de diferencia. El stock de cada producto vendido por unidad coincide en la base, en la app y en la cuenta aparte, y es la suma de su libro.

En la tabla, «app real» son esos guiones y los `.test.ts` son de la app.

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 Cuántas faltan | App real: 17.00, 4.50 y 24.00, «Faltan enviar 3 ventas» y S/ 45.50; con internet, nada al vender, y pasado el minuto el aviso sale solo. `inicio-sin-senal.test.tsx` | Cumplido; los 60 segundos justos no tienen prueba |
| CA-2 La lista | App real: tres y veinte, en orden, con hora, productos, medio y total; tocar abre las líneas; siguen tras matar la app. 500 sin pintarlas todas, solo en `por-enviar.test.tsx` | Cumplido |
| CA-3 «Enviar ahora» | App real: sin red lo dice, no cambia nada, y dos toques prueban una venta | Cumplido |
| CA-4 Trabada | App real: con 503 y con una respuesta rara; a las 24 h, «Avísale…»; sin red no sale como trabada; no frena a la siguiente | Cumplido; las 24 horas justas no tienen prueba |
| CA-5 No aceptada | App real: arriba, con monto, líneas y motivo; dos suman S/ 24.10; no suma en las que faltan ni resta stock | Cumplido |
| CA-6 «Probar otra vez» | App real: sin red, rechazada y aceptada; un pedido con dos toques; muerta con la respuesta en camino, no se pierde ni se repite. Morir en cada paso, `cola.test.ts` | Cumplido; ver «Problemas», 2 y 5 |
| CA-7 «Ya la anoté» | App real: pregunta, «No», «Sí» con dos toques; deja de avisar en «Inicio»; sigue en la lista y en «Ajustes» tras matar la app, y no se envía | Cumplido |
| CA-8 Dónde se dice | App real: «Venta lista», la lista y «Ajustes»; sin nada por enviar, no | Cumplido; ver «Problemas», 3 |
| CA-9 48 y 72 horas | App real: 47 h 57, 48 h («mañana»), pasada la medianoche («hoy»), 71 h 57 y 72 h, con la hora del límite. Al segundo, `tres-dias.test.ts` | Cumplido |
| CA-10 Se bloquea empezar | App real: a medias se agrega tocando y escaneando, se cambia y se cobra; la siguiente no empieza, en «Inicio» ni en «Escanear», sin cámara; buscar, ver y la lista siguen | Cumplido |
| CA-11 Después de probar | App real: 10 días cerrada y con 5 s de demora, el bloqueo no aparece en ningún cuadro. `bloqueo.test.tsx` | Cumplido |
| CA-12 Contacto | App real: una página web con 200 a todo no desbloquea; un 503, sí. 503 por 4 días, `tres-dias.test.ts` | Cumplido |
| CA-13 Cómo se sale | App real: sola a los 29 s, con 4 ventas todavía por enviar y ya sin «Sin internet»; con 60 en cola, se quita tras la primera. 500, `tres-dias.test.ts` | Cumplido |
| CA-14 Reloj | App real: 9 min 30 s nada, 11 min bloquea, también al abrirla; ponerla bien desbloquea sin red; con internet no se ve; Honolulu, Tokio y Madrid no bloquean. 10:00 y 10:01, `permiso.test.ts` | Cumplido |
| CA-15 Atrasar 2 días | App real: bloqueada enseguida y a los 3 días; al conectarse la cola entra | Cumplido |
| CA-16 Cada pantalla | App real: cada fila de la tabla. En «Producto nuevo» y «Cambiar mi PIN», al volver la señal se enciende solo y lo escrito sigue; en «Ajustes», «Salir» se enciende solo. En las hojas de stock, eso solo en `productos/sin-senal.test.tsx` | Cumplido |
| CA-17 De cuándo es | App real: «hoy» y con fecha; sin saberla, la nota de antes | Cumplido |
| CA-18 500 y 40 muertes | `cortes.test.ts` | Cumplido; solo en la prueba |
| CA-19 Al volver la señal | App real: 20 y 60, una vez cada una; se vende mientras tanto; el stock no salta; «Salir» contesta a los 3.4 s, con el toque incluido. 500 y 501 pedidos, `cola-larga.test.ts` | Cumplido |
| CA-20 Disco lleno | `cobrar-sin-senal.test.tsx` | Cumplido; solo en la prueba |
| CA-21 CO-10 | `ca_21_dos_celulares_venden_sin_internet`. App real, dos navegadores: S/ 9.00 y −1 en la base y en los dos | Cumplido |
| CA-22 Pasar a kilo | App real: no entra, no se guarda y conserva lo escrito; si entra, un solo toque; solo el precio, 0.2 s | Cumplido; ver «Problemas», 4 |
| CA-23 Actualizar | Abajo, «Quien tenía la versión anterior». `desde-la-006.test.ts` | Cumplido |
| CA-24 Volver a entrar | App real: con 42 por enviar, los productos salen en 0.25 s y se vende. 500, `cola-larga.test.ts` | Cumplido |
| CA-25 Recién creado | App real, con la cámara y la bajada a 5 s: entra solo, vibra y lo dice; no entra si escaneó otro, salió o tocó «Crear producto» | Cumplido |
| CA-26 «Salir» y la sesión cerrada | App real: en el segundo toque, bien; sin tocar «Salir», la venta a medias sigue; en el primer toque, **la venta a medias queda** | **No siempre**; «Problemas», 1 |
| Límites anteriores | App real: letra de 14 o más y nada se sale de ancho en todas las capturas | Cumplido |

De las tres filas de la 006 «para la 007», la primera lista y el producto recién creado quedan resueltos. «Salir» mientras se envían, a medias.

## Problemas

Ninguno pierde una venta, dinero ni stock.

1. **«Salir» puede dejar la venta a medias** (baja; CA-26). Pasa si la venta recibe `sesion_cerrada` en los 3 segundos del **primer** toque. `perderSesion` publica el cierre y borra el archivo; mientras tanto la pantalla llega a `olvidarSesion`, que limpia `fallo` antes de que `ajustes.tsx:76` lo mire. «Salir» ve ventas por enviar, muestra «Hay ventas que todavía no se enviaron» un instante y se detiene: no pide la salida ni borra nada. Depende de qué termina primero: con el almacén seguro instantáneo de la web falla 10 de 10; demorándolo 5, 20 o 60 ms, 0 de 12. En un celular no se sabe. Pasos: sin red, tres ventas y otra a medias; volver la red con 1.2 s de demora por venta; abrir «Ajustes», tocar «Salir» y cerrar la sesión en el servidor antes de que conteste. Al entrar otra vez, la venta a medias está.
2. **Una venta que sí entró puede quedar en pantalla como no aceptada** (baja). Si dos toques en «Probar otra vez» llegan antes de que la pantalla se repinte, `probar` (`por-enviar.tsx`) la suma dos veces: «2 ventas, S/ 1.40» en lugar de una de S/ 0.70. Si hay otra no aceptada, al entrar queda pegada con «Enviando…» hasta salir de la pantalla (seguía a los 65 s): alguien podría anotarla en su cuaderno. Se envía una sola vez. Con dos toques de dedo a 30 ms o con doble clic no pasa; solo con dos en el mismo instante, como podría ser con la app trabada. Pasos: dos no aceptadas, y dos `click()` en la misma instrucción.
3. **«Ajustes» se contradice al salir** (baja; falta en el plan). Con internet y ventas de hace menos de 60 segundos, arriba dice «Tus datos están guardados en internet» y abajo «Hay ventas que todavía no se enviaron». Es la regla de los 60 segundos, tal como está escrita. Pasos: vender con la red lenta y tocar «Salir» antes del minuto.
4. **A 360×640, el aviso de pasar a kilo sale cortado** (baja). «Una venta de este producto todavía se está guardando…» queda entre 596 y 665 de 640, y empuja «Guardar producto» fuera de la vista. Es lo que ya pasaba con otros avisos del formulario desde la 005.
5. **A 360×640, «Probar otra vez» sin red responde fuera de la vista si queda otra no aceptada** (baja). «Todavía no hay conexión…» sale a 664, debajo del borde. Se ve que la venta pasó a «Falta enviar 1 venta», pero no por qué. Con una sola no aceptada se ve bien.

## Quien tenía la versión anterior

La app de la 006 guardó una sesión, cuatro productos, tres ventas por enviar, una no aceptada, una a medias y la última. Se cambió por la de hoy sin red y 5 días después. Abre con la misma sesión y pregunta por la venta a medias, que es de hace rato. No está bloqueada: los 3 días cuentan desde que se abre, y a las 49 horas avisa. La cola y sus datos son iguales byte por byte, y las tablas de `ventas.db`, las mismas. `catalogo.db` suma `conexion`, con la bodega y tres horas. Al volver la red entran las tres una vez, la venta a medias se cobra y la no aceptada entra con «Probar otra vez».

## Nada secreto

En los bytes de `ventas.db` y `catalogo.db` no hay costos ni el token. El token está solo en el almacén seguro (`sesion` y `pases`, como antes). Las direcciones de la app no llevan token, celular ni costos, y tampoco hay costos en los pedidos que no son de `/v1/dueno/`. El programa solo escribió «Escuchando en el puerto …». Un enlace a «Ventas por enviar» sin sesión lleva a la bienvenida.

## Errores puestos a propósito

No hay mutantes: el servidor no cambia. En una copia se pusieron 26 errores de a uno: se detectan 19. A los que pasaron las pruebas de la spec se les corrieron también todas las de `ventas`, `productos` y `acceso`.

| Qué se rompió | Pruebas que fallan |
| --- | --- |
| A las 72 horas justas todavía se vende | 21 |
| El reloj bloquea a los 10:00 justos | 3 |
| «Sin internet» se quita al terminar la cola | 5 |
| La primera lista también espera a la cola | 4 |
| La hora más alta vista se pierde en cada intento | 21 |
| La respuesta a una venta no cuenta como contacto | 1 |
| Un 503 no cuenta como contacto | 7 |
| Una anotada se puede volver a enviar | 2 |
| Se puede anotar una que falta enviar | 2 |
| Una respuesta rara no sale como trabada | 4 |
| Bloqueado, tampoco se agrega a la venta a medias | 7 |
| «Probar otra vez» la envía sin guardarlo antes | 7 |
| «Ya la anoté» no se guarda en el celular | 19 |
| «Inicio» sigue avisando de las anotadas | 3 |
| «Ya la anoté» queda encendido mientras se envía | 1 |
| Cambiar solo el precio espera a la venta | 1 |
| El aviso de celular lleno sale recién al tercer fallo | 4 |
| «Venta lista» no dice hasta cuándo | 3 |
| Bloqueado con venta a medias, «Inicio» la tapa | 5 |
| Mientras se prueba una no aceptada, también sale y suma en «Faltan enviar» | **Ninguna** |
| Al primer «Salir», la sesión ya cerrada no borra la venta a medias | **Ninguna** |
| Al segundo «Salir», tampoco | **Ninguna** |
| Tras tocar «Escribir el número», el código anterior entra solo | **Ninguna** |
| A los 60 segundos justos todavía no se cuenta | **Ninguna** |
| A las 24 horas justas no dice a quién avisar | **Ninguna** |
| «Enviar ahora» sin el atajo contra dos toques | **Ninguna** |

- **Los dos de «Salir»** son las líneas de CA-26. Ninguna prueba cierra la sesión durante el primer toque, que es donde falla.
- **La que se está probando** se contaría dos veces en la pantalla, como no aceptada y como por enviar.
- **«Enviar ahora»** no tiene riesgo: el botón se apaga y el envío ya es uno solo a la vez.
- **«Escribir el número»** no está en CA-25, que habla de escanear otro, crear o salir.

## Cobertura por archivo

Líneas, con `jest --coverage`, de los 22 archivos de la app que cambió la spec: 94 % o más en todos. 100 % en `permiso.ts`, `ventas.ts`, `useVentas.ts`, `textos.ts`, `SinSenal.tsx`, `por-enviar.tsx`, `escanear.tsx`, `cobrar.tsx`, `venta-lista.tsx`, `productos.tsx`, `Formulario.tsx`, `Destacado.tsx`, `useCatalogo.ts`, `useSinInternet.ts` y `Boton.tsx`; `catalogo.ts`, 99 %; `ajustes.tsx`, 98 %; `cambiar-pin.tsx`, 98 %; `Hoja.tsx`, 97 %; `inicio.tsx`, 95 %; `ingreso.tsx`, 95 %; `registro.tsx`, 95 %.

Al medir la cobertura con otra prueba pesada a la vez fallaron 32 casos de tres archivos que no son de esta spec, por lentitud. Medidos solos pasan los 115.

## Diferencias con el diseño

Comparadas a 390×844 las trece imágenes de 02c, 03e, 08c, 09e, 11d, 18c, 22b y 24. Los textos son iguales y ninguna diferencia impide usar la app.

- En «Productos», la nota va debajo de la casilla de buscar; en la imagen, encima.
- «Producto nuevo» y «Cambiar mi PIN» conservan abajo una ayuda que la imagen no dibuja. Lo demás queda a 6 puntos o menos.
- **A 360×640** se miraron las capturas una por una. Lo que hace falta para seguir se ve sin desplazar en «Inicio», «Escanear», la tarjeta de bloqueo (también con «Todavía no hay conexión»), «Venta lista», «Ajustes» y la lista, salvo los problemas 4 y 5. En «Inicio», las notas se van con la lista si uno la desplaza. En «Producto nuevo», «Registro» y «Cambiar mi PIN», el botón pide desplazarse, y el aviso de arriba se ve.
- «Necesitas internet para salir» sale en gris muy claro, igual que en la imagen: es el motivo, y cuesta leerlo.
- **Textos.** De los 62 textos de `plan.md` buscados letra por letra, la app real mostró todos menos tres: los dos del disco lleno, que solo se comprobaron en las pruebas, y «de ayer» en «Productos», que se vio con «hoy» y con fecha.

## Solo en un celular real

Que «Arreglar la hora» abra la fecha del celular; el disco lleno; el modo avión y un wifi que no navega; quedarse sin batería y si conserva la hora; si el problema 1 llega a pasar con su almacén seguro; 100 o más ventas en cola con la cámara encendida; la vibración, la letra grande y el lector de pantalla. Están en la tabla «Para `POR-PROBAR.md`» de `tasks.md`, salvo el problema 1.
