# Mi Bodega

App para el celular que lleva las ventas, el stock, los precios y los fiados de una bodega.
Usa la cámara para leer códigos de barras y **funciona sin internet**.

## Qué hace

| Pantalla | Para qué sirve |
|---|---|
| **Vender** | Escanear productos seguidos, buscarlos por nombre o tocarlos en la lista rápida. Vende por unidad, por kilo o por monto («dame 2 soles de azúcar»). |
| **Cobrar** | Efectivo con cálculo de vuelto, pago con el celular (Yape / Plin, Nequi…), tarjeta o fiado. |
| **Productos** | Precio, costo, ganancia, stock, aviso de «por acabarse» y fecha de vencimiento. Al registrar uno nuevo intenta traer su nombre desde internet. |
| **Etiquetas** | Crea un código de barras para lo que no tiene (pan, huevos, granel) y genera un PDF para imprimir en hoja A4, carta o etiquetera de 50×25 mm. |
| **Fiados** | Cuánto debe cada cliente, pagos parciales y recordatorio por WhatsApp. |
| **Resumen** | Ventas, ganancia y efectivo del día, la semana o el mes; lo más vendido; lista de compras; anular ventas. |
| **Ajustes** | Moneda, copia de respaldo y restauración. |

## Cómo instalarla en el celular

Es una app web instalable: se abre con un enlace `https://` y se agrega a la pantalla de inicio.

- **Android (Chrome):** menú ⋮ → *Instalar app*.
- **iPhone (Safari):** *Compartir* → *Agregar a inicio*. Hazlo **antes** de registrar productos: la app instalada no comparte datos con Safari.

La cámara solo funciona con `https://` (o en `localhost`); es una regla de los navegadores.

## Dónde están los datos

En el propio celular (IndexedDB). No hay servidor ni cuentas, así que:

- dos celulares **no** comparten información;
- si se pierde el celular o se borran los datos del navegador, solo queda la **copia de respaldo**. La app recuerda hacerla cada 7 días.

Lo único que sale a internet es el código de barras de un producto nuevo, para buscar su nombre en
[Open Food Facts](https://world.openfoodfacts.org) (datos abiertos, licencia ODbL). Se puede apagar en Ajustes.

## Desarrollo

Requiere Node 22 o superior.

```bash
npm install
npm run dev      # http://localhost:5173
npm test         # lógica: códigos, dinero, ventas, fiados, respaldo
npm run e2e      # la app completa con una cámara simulada
npm run build    # genera dist/, listo para cualquier hosting estático
```

Hecha con React, TypeScript y Vite. Lee códigos con [zxing-wasm](https://github.com/Sec-ant/zxing-wasm) y guarda los datos con [Dexie](https://dexie.org).

```
src/
  data/        base de datos y reglas: productos, ventas, fiados, reportes, respaldo
  lib/         códigos de barras, lector, dinero, fechas, etiquetas PDF
  components/  piezas compartidas de la interfaz
  screens/     una pantalla por archivo
```

Dos reglas que conviene respetar al cambiar el código:

- El dinero se guarda en **céntimos enteros**, nunca con decimales.
- Los códigos propios empiezan con `200` (rango reservado para uso interno de cada tienda) y su contador **nunca retrocede**: una etiqueta ya impresa no puede terminar cobrando otro producto.
