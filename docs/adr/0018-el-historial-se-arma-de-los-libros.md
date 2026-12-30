# ADR 0018 · El historial se arma de los libros, y lo visto se cuenta por `version`

Estado: propuesto · 2026-12-30, con la spec 024. Precisa los ADR 0002, 0007 y 0008.

## Contexto

El dueño quiere ver quién hizo cada cosa (RF-062) y enterarse de lo que un vendedor anuló o bajó de precio (RF-103). Eso ya está guardado, pero en cuatro tablas: `bitacora`, `ventas`, `anulaciones` y `movimientos_cuenta`. La `bitacora` no tiene la `version` de la bodega que sí llevan las otras.

## Opciones

- **De dónde sale**: copiar cada anulación y cada pago también a la bitácora; o juntar las tablas al leer.
- **Hasta dónde vio el dueño**: una hora; una marca en cada fila; o la `version` de la bodega.
- **El modelo del celular**: dejar que `mb_tienda` lea unas columnas de `sesiones`; pedirlo con `mb_plataforma`; o copiarlo en cada venta.

## Decisión

- **Se junta al leer.** Lo que ya dice un libro no se copia: dos copias pueden no coincidir. Con sus índices, la primera página toma 1.2 milisegundos entre 200 000 filas.
- **`bitacora.version`**, que escribe `anotar`. Lo visto es un número en `bodegas`, igual que «Ventas por revisar». La hora de una fila es la de empezar: una baja de precio que esperaba el candado se guardaba con hora anterior a la que vio el dueño y no avisaba nunca. Probado: contando por hora se pierde; por `version`, no.
- **`mb_tienda` lee cinco columnas de `sesiones`**: `bodega_id`, `id`, `dispositivo`, `modelo` y `creada_en`. Nunca la huella del token ni de quién es. La base sigue mostrándole solo su bodega.

## Consecuencias

- Una acción nueva se ve sola en el historial, y pide una fila en `valores.md` y su texto. Sin ellos no compila la app.
- Lo que anota `mb_plataforma` (ingresos, PIN, vendedores) no tiene `version`: sale en el historial y no puede avisar. Si algún día debe avisar, se resuelve ahí.
- Los nombres se buscan al mostrar: sale el de ahora. Así, anonimizar a un cliente lo borra también de lo viejo, y la bitácora sigue sin nombres.
- «`mb_tienda` no lee `sesiones`» deja de valer entero: una prueba fija cuáles columnas.
- Se agregan cuatro índices. La bitácora pasa de 195 a 250 bytes por fila.
