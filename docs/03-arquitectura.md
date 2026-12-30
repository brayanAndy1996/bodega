# 03 · Arquitectura y stack

Estado: **aprobado por el usuario** (Puerta 2) · 2026-12-22

✔ = comprobado hoy con una prueba técnica · ◐ = supuesto. Cada decisión tiene su ADR en `docs/adr/`.

## Resumen para decidir

Se construyen tres cosas: un **servidor** en tu VPS, que guarda los datos oficiales de todas las bodegas; la **app Android** del bodeguero; y una **página web privada** para ti, el panel.

| Elección | Qué ganas | Qué cuesta |
| --- | --- | --- |
| App hecha con Expo | Sirve para Android y después para iPhone. La ves en tu celular escaneando un código QR | Expo saca varias versiones al año y hay que seguirlas |
| Toda venta se guarda primero en el celular y luego se envía | Vender es igual de rápido con o sin internet. Una mala señal no pierde ventas | El servidor se entera después. Si ve algo raro no frena la caja: marca la venta para el dueño |
| El celular calcula el total y el servidor lo recalcula | El cliente no espera. Un celular alterado no puede cambiar el total | Dos programas deben dar lo mismo; lo vigilan miles de casos de prueba compartidos |
| La base de datos separa cada bodega | Aunque un programador se equivoque, una bodega no ve a otra | Cada tabla nueva lleva más cuidado |
| PIN sin SMS, con bloqueos por celular | No pagas mensajes. Un extraño no puede dejar fuera al bodeguero | Un PIN de 6 cifras sigue siendo lo más débil. Quien lo olvida depende de ti: le das un código para crear otro |
| Un solo servidor y un solo programa | Barato; lo mantiene una persona | Si cae, nada se sincroniza; las bodegas siguen vendiendo |
| Etiquetas y Excel hechos en el servidor | Salen iguales en todos los celulares | Necesitan internet |
| Panel con contraseña y código de una app autenticadora | Robar tu contraseña no basta | Necesitas esa app en tu celular |

## Componentes

```mermaid
flowchart LR
  subgraph CEL["Celular · app Expo"]
    UI[Pantallas] --> CALC["Cálculo en TypeScript"]
    UI --> LOCAL[("SQLite: catálogo y cola")]
  end
  PANEL["Panel web · React"]
  subgraph VPS
    SRV["servidor · Axum"] --> DOM["dominio · cálculo puro"]
    SRV --> DAT["datos · SQLx y envoltorio de tienda"]
    DAT -->|"rol mb_tienda: solo su bodega"| PG[(PostgreSQL)]
    DAT -->|"rol mb_plataforma: cuentas y panel"| PG
    SRV --> DISCO[("Disco: fotos")]
  end
  CEL -->|"HTTPS · JSON del contrato"| SRV
  PANEL -->|"HTTPS · /v1/panel"| SRV
  SRV -.->|"puerto con simulador"| OFF["Open Food Facts"]
  CEL -.->|"enlace wa.me"| WA[WhatsApp]
  CEL -.->|"Bluetooth · solo la app instalada"| TIQ[Tiquetera]
```

Un solo binario. `dominio` no conoce red ni base. WhatsApp se usa con enlaces, sin integración. A la estructura de la metodología se suman `cliente/` (tipos generados) y `vectores/`.

## Stack

| Pieza | Versión | Motivo |
| --- | --- | --- |
| Rust, axum, tokio | 1.97 · 0.8.9 · 1.55.0 ✔ | Ya decidido. Compilador estricto |
| sqlx | 0.9.1 ✔ | Comprueba cada consulta SQL al compilar |
| PostgreSQL | 16 ✔ (la versión mayor se fija en 0.4) | Seguridad por fila y transacciones |
| utoipa | 6.0.0 ✔ | Genera OpenAPI 3.1 desde los tipos de Rust |
| argon2 | 0.6.0 ✔ | PIN con sal y con una clave fuera de la base |
| uuid, tower-http | 1.29.3 · 0.7.1 ✔ | Identificadores y trazas |
| printpdf, reqwest | 0.14.0 · 0.13.5 ✔ | PDF de etiquetas y Open Food Facts (spec 018) |
| image (solo JPEG), fs4 | 0.25.10 · 1.1.1 ✔ | Abrir una foto y escribirla de nuevo; cuánto queda libre en el disco (spec 019) |
| totp-rs (solo `alloc`) | 6.0.0 ✔ | Códigos de 6 cifras del administrador (spec 020) |
| rust_xlsxwriter, secrecy, tracing | 0.107 · 0.10 · 0.1 ◐ | Excel, secretos y registros. Existen; no los compilé |
| cargo-nextest, cargo-llvm-cov, cargo-mutants, cargo-deny, gitleaks | 0.9.154 · 0.9.4 · 27.1.0 | Pruebas, cobertura, mutantes, licencias y secretos |
| Expo, TypeScript estricto | SDK 58 ◐ | Posterior a lo que conozco; se confirma en la spec 002 |
| expo-camera, expo-sqlite, expo-secure-store, expo-router, expo-crypto, expo-file-system, expo-image-picker, expo-image-manipulator, expo-sharing, netinfo | 58.x · netinfo 12.1 ◐ | Escáner, catálogo y cola, token, pantallas, fotos y señal |
| openapi-typescript, openapi-fetch | 7.13.0 ✔ · 0.17 ◐ | Cliente TypeScript generado |
| React, Vite | 19.3.0 · 8.4.5 ✔ | Panel: mismo lenguaje y mismo cliente que la app |
| vitest, jsdom, @testing-library/react | 5.1.2 · 26.1.0 · 16.3.3 ✔ | Pruebas del panel. No llegan a la página |

No hay Redis, colas, servidor de archivos ni tareas en segundo plano.

## Comparativas

**App móvil** (ADR 0003)

| Criterio | Expo (recomendada) | Flutter | Web instalable |
| --- | --- | --- | --- |
| Lenguajes en el repositorio | Rust y TypeScript | Rust, Dart y TypeScript | Rust y TypeScript |
| Cliente generado desde OpenAPI | Probado ✔ | Existe; menos usado ◐ | Probado ✔ |
| Escáner | ML Kit nativo | ML Kit nativo ◐ | Depende del navegador ◐ |
| Cola que resiste apagones | SQLite | SQLite | El navegador puede borrar sus datos ◐ |
| Verla durante el desarrollo | QR con Expo Go ◐ | Instalar un archivo | Abrir una dirección |
| iPhone después | Mismo código | Mismo código | Escáner y guardado peores ◐ |

**Cálculo en dos lugares** (ADR 0005)

| Criterio | Vectores compartidos + servidor oficial (recomendada) | Rust dentro del celular | Aceptar lo cobrado y solo verificar |
| --- | --- | --- | --- |
| Mismo resultado | Lo exigen miles de casos generados por Rust | Garantizado: un solo código | No se garantiza; solo se detecta |
| Costo | Unas 100 líneas de TypeScript más | Compilar Rust para Android; pierde Expo Go ◐ | Ninguno |
| Celular alterado | Vale el total del servidor | Igual | El total falso entra |

## Una venta, paso a paso

Hay un solo camino. Con internet, el paso 3 ocurre enseguida.

1. La app arma la venta con el catálogo guardado y calcula el total.
2. Al confirmar guarda en SQLite, en una transacción, la venta con su identificador único y su hora, y baja el stock local. Muestra «Venta registrada» y el vuelto. El contador «faltan enviar» sube.
3. Con señal envía `PUT /ventas/{id}`, una por una, la más antigua primero.
4. El servidor identifica la sesión, abierta o ya cerrada, busca en cuál se hizo la venta, y abre una transacción de esa bodega. Si el identificador ya existe, responde lo mismo que la primera vez.
5. Recalcula con `dominio`, toma el costo vigente, corrige la hora, guarda venta, líneas y movimientos, y actualiza stock o deuda. Si la bodega está en «Solo ver», aplica además su regla (abajo).
6. Responde «aceptada», con marcas si las hay. El celular la quita de la cola y actualiza su catálogo.

**Sin internet**: los pasos 1 y 2 no cambian. El 3 espera y reintenta al abrir la app, tras cada venta y cada 30 segundos con la app a la vista, sin pausas crecientes. Con la app cerrada no se envía. A los 3 días sin contacto, o si el reloj del celular retrocede más de 10 minutos, no se puede **empezar** otra venta; la que está a medias se termina y se cobra. Contacto es cualquier respuesta del contrato, también un 503; una página web, no. Por falta de conexión solo se bloquea después de probar y fallar. «Solo ver» tampoco deja empezar otra, y manda sobre lo demás. La cola no se borra. Detalle: ADR 0006. Ver la lista de ventas y anular necesitan internet: una venta que sigue en la cola se envía antes de anularla. Se fía sin internet a quien ya está en el celular; crear o corregir un cliente y ver sus movimientos, no.

**Si algo no cuadra**: el servidor rechaza solo lo que no puede ser una venta (forma inválida, fuera de tope o de plazo). Queda en el celular como «no aceptada», a la vista. Todo lo demás entra con una marca para el dueño: total distinto (vale el del servidor), hora corregida, hecha tras un cierre o enviada por un celular al que se le quitó el acceso, precio distinto al del catálogo, vendida de otra forma (por unidad o por kilo), llegada después de contar el producto y hecha en «Solo ver». El dueño las ve con su motivo en «Ventas por revisar» (RF-091).

**Con la sesión cerrada** el celular todavía entrega lo que vendió, sin PIN, y no recibe ningún dato: solo la ruta de vender acepta ese token (ADR 0008). El plazo es de 3 días para **hacer** la venta después del cierre, no para que llegue; si el celular corrigió su hora hacia atrás y no se sabe cuándo la hizo, entra marcada (ADR 0006).

**En «Solo ver»** (spec 022, ADR 0016): solo cuenta si la bodega lo está cuando llega la venta. La hecha antes, o hasta 5 minutos después, entra sin marca; hasta 3 días después, marcada; más tarde, queda «no aceptada», con «Probar otra vez» para cuando se active. Si el celular corrigió su hora hacia atrás, entra marcada. Con 2 500 marcadas desde que empezó, la siguiente que llevaría la marca recibe 429 `ventas_en_espera` y sigue en la cola. Al activar entra sola, y ya nada lleva la marca.

**Cambios de catálogo**: con la app abierta, el celular pregunta cada 30 segundos qué cambió desde su versión. Así se entera también de un cierre de sesión o de un bloqueo (RNF-08). La lista dice además si la bodega está en «Solo ver»: la app lo guarda y obedece, nunca al reloj del celular. Mientras envía la cola lo pregunta aparte. Es todo lo que sabe un vendedor; el plan y sus fechas son del dueño (`/v1/dueno/suscripcion`).

## Modelo de datos

Toda tabla de tienda lleva `bodega_id` en su clave y en sus referencias.

| Tabla | Columnas clave | Reglas |
| --- | --- | --- |
| `bodegas` | plan, prueba y pago hasta, `suscripcion_en`, `solo_ver_desde`, `version`, cuántos códigos propios creó, `revisadas_hasta` | El estado (prueba, activa, gracia, solo ver) sale del día de la base. Las fechas las suma `dominio`, menos `solo_ver_desde`, que la calcula la base: el fin de la gracia, o la última vez que se movió el plan si fue después (ADR 0016). El plan, el pago y `suscripcion_en` solo los mueve `pagos_suscripcion`. `revisadas_hasta` es la `version` hasta la que el dueño miró las ventas marcadas; nunca vuelve atrás. Ningún rol en ejecución puede borrarla |
| `usuarios` | celular, rol, `nombre` (solo un vendedor), `pin_hash`, activo, `por_plan` | Celular único entre los activos. Nadie cambia de rol: ningún rol en ejecución tiene permiso. Solo un vendedor puede no tener PIN: hasta que usa su primer código (ADR 0017). `por_plan` es quien quedó fuera porque la bodega bajó a Básico, y no porque lo quitaron. Quitar no borra nada, tampoco el nombre. `mb_tienda` lee solo `bodega_id`, `id`, `rol`, `activo` y `nombre`; nunca `pin_hash` ni el celular. Liberar un número desactiva a todas las personas de su bodega y no borra nada: queda sin dueño, y nadie puede entrar ni activarla (spec 021) |
| `sesiones` | usuario, celular físico (`dispositivo`), `modelo` según él mismo, huella del token, si es conocido, último uso (se anota cada 10 minutos), cierre y motivo, cuándo el dueño le quitó el acceso al celular (`apartada_en`) | Un celular está **abierto** si tiene alguna sesión sin cerrar, usada en los últimos 90 días y de una persona activa. Uno en Básico; cinco en Negocio. Al pasar a Básico queda el último que usó el dueño, y los demás se cierran con `cambio_de_plan`. Se cuentan celulares, no sesiones, con el candado de la bodega (ADR 0008). La lista del dueño no dice el `dispositivo`. `apartada_en` se pone en todas las de ese celular, también en las ya cerradas. `mb_tienda` no lee esta tabla |
| `intentos_ingreso` | clave (huella, sin celular ni dirección), fallos, bloqueado hasta | El intento se cuenta antes de comprobar el PIN o el código. Usar un código deja en cero los de esa persona |
| `codigos_de_pin` | bodega, persona, huella del código, cuándo se creó | El del dueño lo crea el administrador; el de un vendedor, su dueño, con su PIN. Uno por persona: crear otro reemplaza la fila y usarlo la borra. Vale 24 horas, según la base; vencido, la fila queda sin servir. Nunca se guarda el código. Se borran todos al renovar al administrador, también los de vendedores; los de una bodega, al liberar su número; y el de un vendedor, al quitarlo o al bajar a Básico. `mb_tienda` no la lee (ADR 0015) |
| `productos` | código, nombre, por unidad o kilo, precio, `stock`, `contado`, mínimo, vencimiento, `foto`, oculto, `version`, `edicion` | Código único por bodega. No guarda costos. `stock` y `contado` (si alguien ya dijo cuánto hay) solo los mueve el libro. `edicion` no sube al mover el stock ni al cambiar solo el costo o la foto. El vencimiento es uno solo, el más próximo; al recibir se decide cuál queda (spec 017). `foto` es solo el identificador de la que tiene ahora: la imagen va en el disco. Ningún producto nace con foto, y dos de una bodega nunca comparten una: lo exige la base |
| `costos` | producto, pagado, cantidad que llegó, si es por kilo, `version`, quién, de qué llegada es (`llegada_id`) | Solo se agrega, sin dividir. Vale la de mayor `version` contada como hoy se vende el producto. Lleva la `version` de su llegada, aunque se complete después. `llegada_id` vacío: el dueño lo escribió en el producto. La base esconde a `mb_tienda` los de una compra anulada (ADR 0007). Solo sale por las rutas `/dueno/`; desde la 006, la venta la lee para guardar su costo |
| `ventas` | medio, cliente si se fió, monto exacto, redondeo, total, total declarado, con cuánto pagó, hora y reloj del celular, hora que vale, cuándo llegó, día de Lima, quién, quién la envió si fue otra persona (`entrego_id`), celular, marcas, el cierre por el que va marcada (`cierre`), `version` | Solo se agrega. El identificador nace en el celular. Queda a nombre de la persona de la sesión en que se hizo, no de quien la envía; la hora nunca es de antes de esa sesión. `entrego_id` va vacío en las de antes de la 023 y todavía no sale por ninguna ruta. `cierre` está si y solo si lleva `tras_un_cierre`: lo exige la base. `en_solo_ver` es la marca de la hecha con la bodega ya en «Solo ver». La base comprueba el total y el redondeo, y pone cuándo llegó y el día. Las marcas no salen por las rutas de vender, listar, ver ni anular: solo por `/v1/dueno/ventas-marcadas`. Un fiado lleva el identificador del cliente, nunca su nombre, y no se redondea; ningún otro medio lleva cliente: lo exige la base |
| `venta_lineas` | número, producto, nombre, modo (`unidad`, `peso`, `monto`, `otro`), cantidad en unidades o gramos, precio cobrado y el del catálogo, importe, costo, su movimiento | Solo se agrega. Cada una mueve lo suyo; con producto y sin movimiento, ya se vendía de otra forma. «Otro monto» lleva solo su nombre y su importe. En `monto`, el importe es lo pedido y los gramos salen de él. La base comprueba el importe, los gramos y qué va vacío. El costo sale de la última compra contada como se vendió, se fija al llegar y solo saldrá por `/dueno/`. Dos pesadas son dos líneas |
| `anulaciones` | la venta (es su clave), quién, celular, hora del celular, cuándo, `version` | Solo se agrega; la venta no se toca. Una por venta: la base impide la segunda. Vale la hora del servidor. Resta del día de la venta, no del día en que se anuló. Quién la anuló solo saldrá por `/dueno/` |
| `compras_anuladas` | la llegada (es su clave), quién, cuándo, `version` | Solo se agrega; ni la llegada ni su costo se tocan. Una por compra. No se deshace. Si alguien contó o corrigió después, o cambió la forma de venta, el stock no se mueve. Solo el dueño |
| `movimientos_stock` | producto, tipo (llegada, corrección, venta, anulación), motivo si se corrigió, qué movimiento devuelve si es una anulación (`anula`), si es por kilo, cambio, `version`, quién; en una llegada, la fecha de vencimiento que se escribió | Solo se agrega. Su suma es el `stock`: lo mueve un disparador (ADR 0007). En una llegada o una corrección, el identificador nace en el celular. Una anulación devuelve una venta o una llegada, una sola vez, y solo si el producto se cuenta todavía de la misma forma: lo primero lo impide la base |
| `clientes` | nombre, celular si lo dio, `deuda`, `ultima_vez`, `version`, `edicion` | El identificador nace en el celular. No se borra. `deuda`, con signo, y `ultima_vez` solo las mueve el libro. `edicion` sube al corregir sus datos, no al fiarle. Puede haber dos con el mismo nombre. Ocultar y anonimizar llegan con la 026. `mb_plataforma` no la lee |
| `movimientos_cuenta` | cliente, tipo (`fiado`, `pago`, `redondeo`, `anulacion`), la venta que se fió, con qué se pagó, de qué pago es un redondeo (`de_pago`), qué fila devuelve una anulación (`anula`), cambio, hora, `version`, quién, celular | Solo se agrega. Su suma es la `deuda`: la mueve un disparador (ADR 0007). La fila de un fiado se copia de su venta, una por venta. El identificador de un pago nace en el celular. Una anulación devuelve entera otra fila, una sola vez, y lleva su `hora`; cuándo se anuló lo dice `en`. La cuenta que ve la app lista fiados y pagos, con su redondeo y su anulación dentro. `mb_plataforma` no la lee. Quién y desde qué celular no salen por la ruta de la cuenta |
| `compras` | la llegada (mismo identificador), proveedor, pagado; los dos opcionales | Solo el dueño. Sin fila, se anotó por la ruta de todos: la del vendedor. Lo pagado se escribe una vez: al anotar o al completar. Después no se cambia, lo exige la base; se anula y se anota otra vez. La lista del mes trae todas las llegadas sin anular, con el vendedor que las anotó |
| `gastos` | concepto, monto, fecha, quién y cuándo lo anotó, quién y cuándo lo quitó | Solo el dueño: solo sale por las rutas `/v1/dueno/`. El identificador nace en el celular. Lo anotado no se cambia ni se borra: solo se quita, y deja de salir y de sumar. No se resta de la ganancia ni mueve ningún saldo. El concepto no va a registros, errores ni bitácora. `mb_plataforma` no la lee |
| `bitacora` | quién, celular, acción, antes y después | Solo se agrega. Sin nombres ni celulares de nadie, ni montos de una compra. Vender no anota nada: la venta dice quién, cuándo y desde qué celular |
| `administradores` | usuario, contraseña cifrada, `sal`, paso del último código usado | La clave de los códigos no está: sale de la clave del servidor y la `sal`. Las crea y renueva solo `mb_migra`, con una orden (ADR 0014) |
| `sesiones_admin` | huella del token, administrador, inicio, último uso, cierre | Aparte de `sesiones`: un token de bodega no sirve en el panel, ni al revés. 30 minutos sin pedir nada, 8 horas como máximo |
| `bitacora_admin` | quién, cuándo, acción, bodega, pago o persona, céntimos | Solo se agrega: el servidor no puede ni leerla. Sin nombres ni celulares. No apunta a `bodegas`: queda aunque la bodega se borre. Nadie la cambia; se borra solo lo de más de 2 años |
| `pagos_suscripcion` | bodega, `numero`, quién, meses, monto, plan y fecha que deja, los de antes, a cuál deshace | Solo se agrega. Es el libro del plan: lo mueve un disparador (ADR 0014). La última es la de mayor `numero`, no la de mayor hora. Una activación se deshace una vez. Se va con su bodega |

`mb_tienda` no puede leer ninguna de estas cuatro.

- **Totales**: no se guarda ninguno. El resumen (RF-043) se suma en la base en cada pedido: una venta atrasada o una anulación cambia días ya pasados.
- **Dinero**: céntimos enteros. `Dinero` y `Costo` son tipos distintos. En JSON, un número entero.
- **Peso y stock**: gramos o unidades enteras.
- **Hora**: se guarda en UTC. El día de Lima lo calcula solo la base.
- **Bitácora**: se conserva 2 años como mínimo. La purga es una orden de mantenimiento.
- **Archivos**: fotos en disco, en `FOTOS_CARPETA`, una carpeta por bodega que solo abre el usuario `servidor`. Se guarda la imagen escrita de nuevo, nunca el archivo que llegó. Primero se escribe el disco y después la base; lo que sobra lo borra el siguiente «poner» de esa bodega (ADR 0013). PDF y Excel se generan al pedirlos y no se guardan.
- **Borrado**: productos y clientes se ocultan. Anonimizar reemplaza nombre y celular. Borrar una cuenta elimina la bodega y todo cae en cascada ✔; lo ejecuta una orden de mantenimiento.

## Convenciones críticas

| Convención | Mecanismo | Dónde falla |
| --- | --- | --- |
| Dinero en céntimos | Tipo `Dinero`; clippy prohíbe decimales en `dominio` | Compilación, CI 1 |
| Toda consulta pasa por el envoltorio | `datos` no expone la conexión | Compilación |
| Cada transacción fija su bodega | El envoltorio llama a `set_config` con alcance de transacción ✔ | Prueba de `datos` |
| Tablas de tienda con seguridad por fila y referencias con `bodega_id`; roles en ejecución que no son dueños ni la saltan | Prueba que recorre el catálogo de PostgreSQL; toda tabla debe estar clasificada | CI 2 |
| Los libros solo se agregan | Sin permiso de `UPDATE` ni `DELETE` ✔. La única excepción es completar una compra: solo donde `pagado` está vacío ✔ | Base de datos |
| Toda ruta que guarda mira quién puede, ya con el candado | `escribir_como` pide decir `Cualquiera` o `Dueno`. `escribir` queda solo para vender: una prueba lee el código del servidor y falla si otro archivo la llama, y otra pide una fila por cada operación de `openapi.json` que escribe ✔ | CI 1 y 2 |
| La ruta dice de quién es | Lo que empieza en `/v1/dueno/` es solo del dueño; lo demás, de los dos. Una prueba recorre `openapi.json` con los dos roles, y compara lo que recibe un vendedor con costos y sin ellos ✔. En la app, `esDueno` decide qué pedir y qué enseñar, nunca un permiso | CI 2 |
| Nadie usa el costo de una compra anulada | Política de lectura `valen` sobre `costos`, para `mb_tienda` ✔ | Base de datos |
| El stock solo lo mueve su libro | Disparador; el rol de tienda no puede escribir `stock` ni `contado`, ni ejecutar la función ✔ | Base de datos |
| La deuda solo la mueve su libro | Disparador; el rol de tienda no puede escribir `deuda` ni `ultima_vez`, ni ejecutar la función ✔ | Base de datos |
| El plan y la fecha de pago solo los mueve su libro | Dos disparadores: uno toma el candado y copia lo de antes; el otro mueve la bodega con la fila ya guardada. `mb_plataforma` no puede escribir `plan` ni `pago_hasta`, tampoco al registrar; ningún rol en ejecución escribe `suscripcion_en` ni `solo_ver_desde` ✔ | Base de datos |
| Nada se guarda en «Solo ver» | `Escritura::confirmar`, por donde pasa todo lo que guarda `mb_tienda`, no guarda y responde 403 `solo_ver`. Solo vender, con su regla, y «Ya revisé» usan `confirmar_aunque_solo_ver`. Una foto nueva se mira antes de tocar el disco. Una prueba exige clasificar cada operación de `openapi.json` que escribe ✔. Lo que usa `mb_plataforma` no pasa por ahí | Envoltorio, CI 2 |
| Los 5 días de gracia, iguales en `dominio` y en `solo_ver_desde` | Una prueba compara los dos en 400 fechas ✔. Cambiarlos pide una migración | CI 2 |
| Ni el nombre ni el celular de un cliente o un vendedor en registros o errores | `Cliente`, `CelularAbierto` y las compras escriben a mano su `Debug`, sin ellos; `Vendedor`, su código y lo que escribe una persona no tiene. Una prueba provoca cada error y lee todo lo que escribe el servidor ✔ | Compilación, CI 2 |
| El panel no lee ventas ni clientes | `mb_plataforma` no tiene permisos sobre ventas, clientes, cuentas, productos, costos, compras ni gastos, y no lee las bitácoras ✔. Ese rol sirve también al ingreso y sí lee `usuarios` y `sesiones`: que eso no salga por el panel lo cuida la lista cerrada de campos, comparada con `openapi.json` ✔ | Base de datos, CI 1 |
| Toda ruta del panel pide su sesión | El extractor `Administra`; una prueba recorre `/v1/panel/` en `openapi.json` ✔. Lo que cambia una bodega pide además `DesdeElPanel`: la sesión se mira otra vez dentro de la transacción, después del candado, y nadie la cierra hasta que termine ✔ | Compilación, CI 1 y 2 |
| El panel no guarda nada en el navegador ni ejecuta un nombre | ESLint prohíbe los almacenes, las cookies y meter HTML; la política de `panel/cabeceras.ts` lo corta aunque algo se escape ✔ | CI 1, navegador |
| Dos celulares no se pisan | Toda escritura bloquea primero la fila de su bodega ✔ | Envoltorio |
| Saldo igual a la suma de su libro | Comprobación tras cada prueba de integración | CI 2 |
| Costos fuera del alcance del vendedor | Solo las rutas `/dueno/` pueden devolver `Costo`, ni nada que nombre un costo o una ganancia; lo revisa una prueba sobre `openapi.json` ✔. El celular nunca los guarda: la ganancia del resumen vive solo en memoria | CI 1 |
| Una bodega no deja sin conexiones a otra | Filas en el servidor, de uno en uno y con 5 s de espera como máximo, para ocho usos: lo que pide cada administrador; lo que una bodega guarda; sus resúmenes; sus etiquetas, con dos turnos de dibujo para todo el servidor; poner y quitar fotos; ver fotos; cambiar un PIN, crearlo con un código, cerrar un celular, salir y dar o quitar acceso a un vendedor (accesos), para que no esperen detrás de las ventas; y entrar, por conexión y por número. Al tomar el turno de un resumen, de unas etiquetas, de una foto o de algo del panel se mira otra vez la sesión; en el resumen, también el rol. Para todo el servidor, dos fotos se escriben de nuevo a la vez y ocho trabajos usan el disco. La fila y el turno del disco duran hasta que ese trabajo termina, aunque el pedido ya se haya respondido ✔ | CI 2 |
| Ninguna ruta entrega datos de otra bodega | Prueba que recorre todas las rutas de `openapi.json` con identificadores ajenos | CI 2 |
| Contrato sincronizado | El CI regenera `openapi.json` y el cliente, y falla si cambian | CI 1 |
| Mismo cálculo en Rust y TypeScript | `vectores/calculo.json`, generado por Rust; lo ejecutan las dos suites | CI 1 |
| En la app, el dinero se opera solo en `calculo/` | Tipo marcado `Centimos` y regla de ESLint | Tipos, CI 1 |
| Secretos | Variables de entorno en un tipo que no se puede imprimir; `Pin`, `Token` y `Secreto` sin `Debug`; gitleaks | Compilación, CI 1 |
| Nada externo dentro de una transacción | Los puertos externos no reciben la transacción | Compilación |

En CI 2, las pruebas con base que miden tiempos corren solas (`api/.config/nextest.toml`): una nueva entra ahí por su nombre o en la lista. El trabajo `base` no para en la primera falla.

## Riesgo del dominio

Reemplaza a `03a-riesgo.md`. Cuatro preguntas: **1 dinero** (un monto, stock o deuda mal guardado), **2 datos ajenos** (otra bodega, o costos al vendedor), **3 silencio** (nadie lo notaría), **4 combinaciones** (muchos casos o dos celulares a la vez). Una cifra que solo se muestra no cuenta en la 1.

**A** = sí en 1 o 2, y otro sí. **B** = sí en 3 y 4. **C** = un sí. **D** = ninguno.

| Módulo | Nivel | Sí en | RF |
| --- | --- | --- | --- |
| M1 Acceso, sesiones, aislamiento y fotos | A | 2, 3, 4 | 001–003, 080–086 |
| M2 Vendedores, permisos e historial | A | 2, 3, 4 | 060–062, 099–103 |
| M3 Cálculo (Rust y TypeScript), cobro y anulación | A | 1, 3, 4 | 021–024, 026, 090, 094, 095 |
| M4 Stock, compras y costo | A | 1, 3, 4 | 016, 017, 025, 044 (compras), 107 |
| M5 Fiados y pagos | A | 1, 3, 4 | 031, 032, 093, 096, 097 |
| M6 Cola sin internet | A | 1, 3, 4 | 006, 050–053, 087–089, 091, 092 |
| M7 Servidor del panel | A | 2, 3 | 070–073, 104–106 |
| M8 Descarga de datos | A | 2, 3 | 007 |
| M16 Datos personales y borrado de cuenta (nuevo) | A | 2, 3 | 108–112 |
| M9 Suscripción y bloqueo | B | 3, 4 | 004, 005 |
| M10 Códigos únicos y propios | B | 3, 4 | 013, 014, 098 |
| M11 Resumen y ganancia | B | 3, 4 | 043 |
| M12 Pantallas de venta | C | 4 | 010, 020, 027 |
| M13 Productos y etiquetas | C | 4 | 011, 012, 015, 018 |
| M17 Imprimir en la tiquetera (no calcula: copia montos ya guardados). Vive en `app/src/tiquetera/` y `app/modules/tiquetera/` | B | 3, 4 | 114–118 |
| M14 Avisos, gastos y mensajes | C | 3 | 028, 033, 040–042, 044 (gastos), 113 |
| M15 Clientes, ajustes y pantallas del panel | D | — | 030 |

Los RF 080 a 113 se aprobaron en la Puerta 2. Cambios frente al borrador: M3 incluye el cálculo en TypeScript; la ruta de fotos es un acceso nuevo y va con M1; M16 es A porque borrar y anonimizar no tienen vuelta. El aislamiento se construye y se ataca una vez, en M1.

Siguen partidos: costo (M2, M4) y producto (M13); código (M10) y su PDF (M13); compra (M4) y gasto (M14); tope de celulares (M1) y vencimiento (M9); servidor del panel (M7) y sus pantallas (M15).

**Los cinco riesgos más graves**

1. **Las cuentas del día no cuadran.** Lo contienen: identificador único, cola visible, vectores compartidos, total oficial del servidor y saldo igual a su libro.
2. **Una deuda mal anotada.** La deuda sale de un libro que solo se agrega.
3. **El vendedor roba usando la app.** La app deja rastro y avisa al dueño; no lo impide.
4. **Un extraño entra, o deja fuera al dueño.** Con el bloqueo nuevo, un ataque repartido contra 1 000 números logra unos 10 000 intentos al día, no 480 000: una cuenta cada 100 días, y a la vista. El código para crear un PIN tiene 12 cifras: sus errores no cuentan contra el número, así que nadie puede impedir que el dueño use el suyo. Si se filtra la base, la clave externa impide adivinar los PIN.
5. **Alguien toma el panel.** Segundo paso, registro de acciones y un rol de base sin acceso a ventas. Aun así ve el nombre y el celular de todas las bodegas, y puede cambiarles el plan, que se deshace; crear hasta 20 códigos al día para entrar en otras tantas, y ahí el dueño se entera porque se cierran sus celulares; y liberar hasta 20 al día de las que nunca pagaron, que desde el panel no se deshace. Renovar la cuenta con la orden le cierra las sesiones y anula los códigos sin usar. Lo que ya hizo queda en `bitacora_admin`.

**Celular robado**: el dueño entra desde otro y cambia su PIN. Si el robado le cierra la sesión apenas entra, «Ingreso» le ofrece entrar cerrando todos los demás en el mismo paso, y el ladrón ya no llega (spec 021). Si tampoco puede con su PIN, o gastó sus 30 ingresos del día, pide un código: al usarlo se cierran sus sesiones, los tokens de antes no entregan nada y sus topes vuelven a cero. **Lo que queda**: quien tiene el celular desbloqueado, con su WhatsApp, puede pedir el código en su nombre. Primero se recupera el chip (S9, ADR 0015).

## Ver la app en tu celular

- **Elegido por el usuario**: su computadora con Docker y Node 22 en el mismo wifi que tu Android, y la app Expo Go. Un comando levanta el servidor y otro muestra un QR.
- **Para imprimir hace falta la app instalada** (ADR 0011): Expo Go no puede usar la tiquetera. Es una app de desarrollo que GitHub compila (`apk.yml`) y que se instala una vez; abre lo que sirve la computadora, igual que Expo Go. Los pasos están en el README. Expo Go sigue sirviendo para lo demás.

## VPS

- **Para empezar**: 2 núcleos, 4 GB de memoria y 80 GB de disco SSD. Guardar una venta tomó de 2 a 17 ms en esta máquina ✔; la carga real será de pocas ventas por segundo.
- **El disco manda**: estimo 10 GB al año por cada 100 bodegas con 200 ventas diarias ◐, más las fotos: unos 150 MB por bodega con 3 000. Elige un proveedor que deje ampliar disco y memoria sin reinstalar; pasa a 8 GB al superar unas 150 bodegas.
- **Región**: la más cercana a Lima que el proveedor ofrezca. Mide la demora desde un celular en Lima antes de contratar ◐. Fuera del Perú hay que comunicarlo al Registro (`03b`).
- Sin precios: no los comprobé.

## Queda abierto

- Consultas legales «?» de `03b`: qué se conserva tras borrar una cuenta, y el servidor en el extranjero.
- Expo SDK 58: Expo Go, envío con la app cerrada y demora del escáner (RNF-01) en un celular de 3 GB.
- PDF de 50×25 mm: probar con una etiquetera real. El papel: probar con una tiquetera real.
- Mutantes para el cálculo en TypeScript: por ahora lo miden los vectores.
- Si la app pide el PIN al abrirse: lo define la spec de acceso.
- Despliegue, respaldos, HTTPS y versiones viejas van al final. Nada aquí los impide: un binario, una base, una carpeta de fotos y una API con versión en la ruta (`/v1`).
