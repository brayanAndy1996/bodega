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
- **Permiso de 3 días**: lo cuenta el celular desde su último contacto. Si su reloj retrocede, pide internet. El servidor acepta, marcadas, las ventas hechas hasta 3 días después de perder el derecho a vender; después las rechaza.
- **Catálogo**: cada escritura sube la `version` de la bodega. Con la app abierta, el celular pide cada 30 segundos lo cambiado desde su versión.

## Qué hace ya el envío (spec 006)

- **Guarda antes de enviar.** La venta a medias y la cola están en `ventas.db`, aparte del catálogo. Confirmar pasa la venta de una a otra en una sola transacción. El identificador nace con la primera línea: dos toques, o morir en medio, no hacen dos ventas.
- **Precisa el orden**: primero las que nunca fallaron, de la más antigua a la más nueva; luego las que fallaron. Con la más antigua siempre primero, una trabada frenaba a todas.
- **Cuándo**: al confirmar, al abrir la app y con cada bajada del catálogo, cada 30 segundos con la app a la vista. Sin red se intenta una sola; dos fallos seguidos del servidor terminan el recorrido.
- **La hora**: si el reloj del celular difiere en 5 minutos o menos, vale la suya tal cual. Si no, la calculada, con su marca. Nunca después de ahora ni antes de crearse la bodega.
- **Un archivo dañado no se borra**: se usa otro y luego se juntan. Una fila que no se entiende se queda y se avisa.
- **En el servidor**, lo que guarda una bodega hace fila antes de pedir una conexión, 5 segundos como máximo. Así una cola larga no deja sin vender a otra bodega.
- **Falta**: contar y mostrar lo pendiente, los 3 días y el reloj que retrocede (007); el límite por sesión y las ventas tras un cierre (014).

## Consecuencias

- El camino sin internet se ejercita en cada venta, no solo cuando falla la señal.
- El servidor nunca frena una venta en caja: avisa después, con marcas.
- Una sesión cerrada aún entrega su cola y no recibe datos.
- No comprobado: envío con la app cerrada. No se promete.
