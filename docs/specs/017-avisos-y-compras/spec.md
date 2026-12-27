# 017 · Avisos y compras

Nivel: C · Estado: aprobada · Requerimientos: RF-011 (filtros), RF-012 (mínimo y vencimiento), RF-040, RF-041, RF-042, RF-050, RF-061, RNF-05, RNF-06, RNF-09, RNF-10, HU-09; «Diferencias con las pantallas aprobadas», P11 y P12

## Objetivo

Que el bodeguero vea a tiempo qué se acaba y qué vence, y mande su lista de compras sin recorrer los estantes.

## Alcance

- Servidor: cada producto puede llevar un mínimo y una fecha de vencimiento. Se guardan al crear y editar; la fecha, también al recibir. Ninguna ruta nueva.
- App: «Avisos» (P17); la campana en «Inicio» (P2); los filtros de «Productos» (P9); los dos datos en «Producto nuevo» y «Editar» (P11), y la fecha en «Llegó mercadería» (P12) y en «Detalle» (P10).

Los avisos los calcula el celular con su lista: salen también sin internet.

## Fuera de alcance

- Notificaciones con la app cerrada, cuánto pedir, lista por proveedor y frenar la venta de algo vencido: nadie lo pidió.
- Una fecha por entrega: se aprobó una por producto, la más próxima.
- Etiquetas: 018. Ocultar un producto: 026.

## Nivel de riesgo

1. Dinero o stock mal guardado: no. Ni el stock ni el costo cambian.
2. Datos ajenos: no. Dos datos más en rutas que ya existen; ninguno es un costo.
3. Nadie lo notaría: sí, un aviso que falta.
4. Combinaciones: no. Un aviso sale de un solo producto, y dos celulares que editan ya chocan con `edicion`.

Un sí: C, igual que M14. Sin ataque ni reservados.

## Criterios de aceptación

Reglas, tablas y textos exactos: `contrato/valores.md`.

**Servidor**

- CA-1: Crear o editar con mínimo 5 y vencimiento 24/12/2026 los guarda y devuelve. Sin ellos, quedan vacíos. Repetirlo da 200; repetir la creación con otro mínimo o fecha, 409 `producto_cambiado`. Cambiar solo uno de los dos sube `edicion`. Uno sin ninguno se responde igual que antes.
- CA-2: Fuera de «Topes» da su 422 en el orden dicho; un decimal o un día que no existe, 400, antes de mirar quién pide. Nada se guarda.
- CA-3: Al recibir, «Qué fecha queda», fila por fila y por las dos rutas. Si la fecha cambia, sube `edicion`.
- CA-4: Repetir una llegada con su misma fecha da 200 aunque el producto ya tenga otra. Con una distinta, o sin ella, 409 `ya_guardado`.
- CA-5 (RNF-06): Un vendedor guarda y ve los dos datos igual que el dueño. Dos bodegas iguales, una con costos, reciben lo mismo.
- CA-6: Migrar una base de la 016 deja los dos vacíos y no cambia ninguna `version`. `mb_plataforma` no gana permisos.

**App**

- CA-7 (RF-040, RF-041): «Qué se avisa», fila por fila: se acaban 6, por vencer 5, y la campana dice 10. En el límite, 15 días avisa y 16 no; con mínimo 15, quedan 15 avisa y quedan 16 no.
- CA-8: «Avisos» muestra las dos listas en su orden, con sus textos. Tocar uno abre su producto. Sin nada que avisar, lo dice; sin productos en el celular o si no pudo cerrar la sesión, dice eso.
- CA-9 (RF-011): «Se acaban» y «Por vencer» filtran, dicen cuántos y se combinan con buscar.
- CA-10: Con mínimo 5 y 8 gaseosas, vender 3 sin internet la pone en «Avisos» al instante, antes de enviarse. Al cambiar el día con la app abierta, los avisos se rehacen en un minuto o menos.
- CA-11 (RF-042): La lista de compras es el mensaje de `valores.md`, letra por letra, y WhatsApp pregunta a quién. No lleva cantidades, precios ni costos. Con 120 productos van 100 y «y 20 más».
- CA-12 (RF-050): Sin internet se ve todo; enviar la lista, guardar y recibir dicen que lo necesitan.
- CA-13: Las fechas escritas cumplen «Fecha escrita», fila por fila, y debajo se lee en palabras lo entendido.
- CA-14: El mínimo se escribe como una cantidad de la 005. Al pasar de unidad a kilo, o al revés, su casilla se vacía y lo dice. Si otro celular cambió el producto, el aviso dice también los dos datos de ahora.
- CA-15: Un catálogo guardado por la app anterior sigue sirviendo sin internet, sin avisos de fecha ni mínimo.
- CA-16: A 360×640, con el teclado abierto en la fecha o el mínimo, se ven la casilla, su aviso y el botón. En «Inicio», el nombre de la bodega no choca con la campana ni con «Ajustes».
- CA-17: Con 3 000 productos, calcular los avisos toma 50 milisegundos o menos en la máquina de pruebas.

Siguen los límites anteriores: botones de 48, letra de 14 y cobertura de 90 %.

## Casos de oro y preguntas abiertas

CO-08: el arroz en −2 está en la lista de compras. Sin preguntas.

## Decisiones del equipo (2026-12-24, reversibles)

- **Sin mínimo, avisa al llegar a 0.** Otro número sería adivinar.
- **Uno sin contar no «se acaba»**: «Avisos» dice cuántos son.
- **Al recibir vale la fecha más próxima; si lo de antes se acabó**, la nueva o ninguna.
- **El último día todavía sirve**: «Vence hoy», y mañana, «Venció ayer».
- **Sin día, el último del mes**: muchos envases no lo dicen.
- **La lista lleva solo nombres.** Cuánto pedir lo escribe la persona.
- **La campana cuenta productos** y no se apaga al mirarla: baja cuando se arregla.
- **Ninguno de los dos va a la bitácora**: RF-062 no los nombra.
