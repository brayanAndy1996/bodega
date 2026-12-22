# ADR 0006 · Cola de ventas: un solo camino, con o sin internet

Estado: propuesto (Puerta 2) · 2026-12-22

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

## Consecuencias

- El camino sin internet se ejercita en cada venta, no solo cuando falla la señal.
- El servidor nunca frena una venta en caja: avisa después, con marcas.
- Una sesión cerrada aún entrega su cola y no recibe datos.
- No comprobado: envío con la app cerrada. No se promete.
