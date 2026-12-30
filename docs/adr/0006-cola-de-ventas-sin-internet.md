# ADR 0006 · Cola de ventas: un solo camino, con o sin internet

Estado: aceptado (Puerta 2) · 2026-12-22

## Contexto

Cero ventas perdidas o repetidas (RNF-04). La hora del celular no es confiable. S2 da 3 días sin conexión.

## Opciones

1. Con internet, venta directa al servidor; sin internet, cola.
2. **Siempre cola**: guardar en el celular y enviar después.
3. Un motor de sincronización de terceros.

## Decisión

Opción 2.

- **Identificador**: UUID creado en el celular. La clave es `(bodega, id)`; un envío repetido recibe la respuesta original y no cambia nada.
- **Orden**: una por pedido, la más antigua primero. El resultado no depende del orden: stock y deuda son sumas.
- **Reintentos**: los fallos de red se reintentan siempre. Un rechazo definitivo pasa a «no aceptadas» y sigue visible.
- **Hora**: cada pedido lleva el reloj actual del celular. El servidor calcula el desfase, corrige la hora y la limita entre el inicio de la sesión y la llegada. Guarda también la original.
- **Permiso de 3 días**: lo cuenta el celular desde su último contacto. Vencido, no se empieza otra venta. Si su reloj retrocede, tampoco. Lo precisa «Qué agrega la app sin señal». El servidor acepta, marcadas, las ventas hechas hasta 3 días después de perder el derecho a vender; después las rechaza.
- **Catálogo**: cada escritura sube la `version` de la bodega. Con la app abierta, el celular pide cada 30 segundos lo cambiado desde su versión.

## Qué hace ya el envío (spec 006)

- **Guarda antes de enviar.** La venta a medias y la cola están en `ventas.db`, aparte del catálogo. Confirmar pasa la venta de una a otra en una sola transacción. El identificador nace con la primera línea: dos toques, o morir en medio, no hacen dos ventas.
- **Precisa el orden**: primero las que nunca fallaron, de la más antigua a la más nueva; luego las que fallaron. Con la más antigua siempre primero, una trabada frenaba a todas.
- **Cuándo**: al confirmar, al abrir la app y con cada bajada del catálogo, cada 30 segundos con la app a la vista. Sin red se intenta una sola; dos fallos seguidos del servidor terminan el recorrido.
- **La hora**: si el reloj del celular difiere en 5 minutos o menos, vale la suya tal cual. Si no, la calculada, con su marca. Nunca después de ahora ni antes de empezar la sesión en que se vendió.
- **Un archivo dañado no se borra**: se usa otro y luego se juntan. Una fila que no se entiende se queda y se avisa.
- **En el servidor**, lo que guarda una bodega hace fila antes de pedir una conexión, 5 segundos como máximo. Así una cola larga no deja sin vender a otra bodega. Los resúmenes (015) hacen su propia fila por bodega, para no frenar la caja, y al tomar el turno miran otra vez la sesión y el rol: mientras esperaban pudieron cambiar. Cambiar un PIN y cerrar un celular hacen otra, de accesos (015): detrás de las ventas, un celular robado que vende sin parar dejaba al dueño con 503. Entrar hace las suyas, por conexión y por número (ADR 0008).

## Qué agrega la app sin señal (spec 007)

- **Sin pausas crecientes.** Prueba cada 30 segundos con la app a la vista. Es la carga de siempre, y esperar más solo retrasaría el desbloqueo.
- **Qué es contacto**: una respuesta del contrato, también un 503 o un rechazo. No lo son una página web, un pedido sin respuesta ni abrir la app. Un servidor que falla y lo dice nunca bloquea.
- **Quién lo anota**: cada bajada de la lista. Si la lista no baja, también la respuesta a una venta.
- **Se bloquea empezar, no terminar.** Con una venta a medias se agrega, se cambia y se cobra. La siguiente ya no empieza.
- **Solo después de probar y fallar.** Con internet, abrir la app tras 10 días no bloquea. Al abrirla sin señal se puede empezar una venta hasta que falla el primer intento, 10 segundos como máximo. El límite que vale lo pone el servidor, desde el cierre de la sesión.
- **El reloj**: se guarda la hora más alta vista. Más de 10 minutos por debajo bloquea. Poner bien la hora desbloquea sin internet.
- **Dónde se guarda**: en `catalogo.db`, tres horas por bodega. Se va con el catálogo.
- **«Sin internet» se quita con la primera respuesta**, sin esperar a que termine la cola. La primera lista tampoco la espera.
- **Una no aceptada no se borra.** Se prueba otra vez con su mismo identificador, o se aparta como anotada en el cuaderno. Una anotada no se envía más.
- **Antes de cambiar la forma de un producto**, desde ese celular, entran sus ventas por enviar.

## Qué agrega una sesión cerrada (spec 014)

- **Entrega con el token que ya tiene, sin PIN.** A quien se retiró no se le puede pedir que entre, y en Básico entrar cerraría al otro. La respuesta no trae productos ni cliente.
- **Una venta es de la sesión en que se hizo.** El servidor la busca por celular y hora calculada, y queda a nombre de esa persona aunque la envíe otra. Con 5 minutos de tolerancia justo antes de entrar, por un reloj que se corrige.
- **El plazo cuenta para hacer la venta, no para que llegue.** Hasta 5 minutos después del cierre entra sin marca; hasta 3 días, marcada; después, 422 con un código que toda app ya conoce. Con la sesión abierta no hay plazo.
- **Lo que envía un celular al que el dueño le quitó el acceso va siempre marcado**, aunque diga que es de antes: solo lo dice ese celular.
- **En la app**: sin sesión, la bienvenida, «Ingreso» y «Ventas por enviar» envían cada venta con el pase de su bodega, nunca con el de otra. Si no hay con qué, se cuenta y se dice.
- **Un rechazo que la app no conoce** (4xx con `codigo` y `mensaje`, menos 401 y 429) vale como `venta_invalida`: queda en «no aceptadas» y no trabada.
- **Si el celular iba adelantado y corrige su hora antes de enviar**, no se sabe cuándo vendió: vale la hora en que llega. Con la sesión cerrada va marcada como hecha tras el cierre, y no se le mira el plazo: no se rechaza por un descuadre del reloj.

## Qué agrega «Solo ver» (spec 022)

- **Con la bodega en «Solo ver» hay plazo aunque la sesión siga abierta**: 3 días para hacer la venta, con su marca `en_solo_ver`; después, 422 `venta_invalida`, que toda app conoce. Se suma a lo de una sesión cerrada (ADR 0016).
- **Un motivo nuevo para esperar**: pasadas 2 500 marcadas, 429 `ventas_en_espera`. La venta sigue en la cola y entra sola al activar. Una app anterior no conoce el código y hace lo mismo.
- **En el celular**, lo último que dijo el servidor manda sobre los 3 días y el reloj: no se empieza otra venta. La que está a medias se termina y se cobra.

## Consecuencias

- El camino sin internet se ejercita en cada venta, no solo cuando falla la señal.
- El servidor nunca frena una venta en caja: avisa después, con marcas.
- Una sesión cerrada aún entrega su cola y no recibe datos.
- No comprobado: envío con la app cerrada. No se promete.
