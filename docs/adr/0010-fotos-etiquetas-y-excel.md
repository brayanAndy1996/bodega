# ADR 0010 · Fotos, etiquetas PDF y descarga en Excel

Estado: aceptado (Puerta 2) · 2026-12-22

## Contexto

Foto opcional por producto (RF-012), etiquetas en tres tamaños (RF-018) y descarga para Excel (RF-007).

## Opciones

- **Fotos**: disco del VPS, o un servicio de archivos aparte.
- **Etiquetas**: PDF hecho en el servidor, o en el celular con `expo-print`.
- **Descarga**: `.xlsx` hecho en el servidor, o CSV.

## Decisión

- **Fotos**: el celular las reduce a JPEG pequeño. El servidor comprueba tamaño y tipo, y las guarda en disco, en la carpeta de la bodega, detrás de un puerto `Archivos`. Las entrega una ruta que verifica la bodega. Una foto no cambia: el celular la guarda una vez.
- **Etiquetas**: PDF hecho en el servidor con `printpdf`, al pedirlo. No se guarda.
- **Código propio**: 2, cinco cifras de la bodega, seis de un contador que nunca baja, y el dígito de control EAN-13. Sin ese dígito un lector no lo acepta; sin las cifras de la bodega, la etiqueta de otra tienda abriría un producto de aquí. Lo asigna el servidor (spec 004).
- **Excel**: `.xlsx` con `rust_xlsxwriter`, una hoja por tema, con celdas de texto o número, nunca fórmulas. Se genera al pedirlo y no se guarda.

## Consecuencias

- El PDF del servidor mide lo mismo en todos los celulares y se prueba en el CI. Hecho en el celular dependería de cada Android y se probaría a mano.
- El `.xlsx` evita los problemas del CSV: separadores, tildes y fórmulas inyectadas.
- Las fotos se respaldan junto con la base. El puerto permite mudarlas después.
- La ruta de fotos es un acceso nuevo: se atacó en la spec 019.
- Las fotos están en uso desde la spec 019. Cómo se guardan, y qué se corrigió al atacarlas: ADR 0013.
- `printpdf` está en uso desde la spec 018, y un lector (ZXing) lee sus etiquetas en las pruebas. No comprobado: `rust_xlsxwriter` existe, no lo compilé. Falta probar el PDF de 50×25 mm en una etiquetera real, y que ML Kit rechace un código sin dígito de control.
