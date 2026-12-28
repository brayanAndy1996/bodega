# 023 · Vendedores

Nivel: A · Estado: aprobada · Requerimientos: RF-060, RF-061, RF-099 a RF-102, RF-016, RF-044, RF-087, RNF-05, RNF-06, RNF-08, RNF-09; S2, S8, S10; HU-10; CO-06 y CO-08; ADR 0002, 0007, 0008, 0015 y 0017

## Objetivo

Que el dueño dé y quite acceso a sus vendedores sin mostrarles costos, y arregle sus compras.

## Alcance

- **Parte 1, Vendedores**: crearlos, darles un código para su PIN y quitarlos; la app sin costos; «Salir».
- **Parte 2, Compras**: completar lo pagado y anular una.

Cada una sirve sola: si no caben juntas, la 2 sale como spec aparte con sus tareas.

## Fuera de alcance

- Mostrar quién hizo cada venta: 024.
- Cambiar de rol, corregir un nombre, o un vendedor en dos bodegas.
- Que un vendedor se vaya solo o borre sus datos: 027.

## Nivel de riesgo

1. Dinero o stock: sí, la parte 2.
2. Costos al vendedor: sí.
3. Nadie lo notaría: sí.
4. Combinaciones: sí.

## Criterios de aceptación

Reglas, topes y textos exactos: `contrato/valores.md`.

**Vendedores**

- CA-1 (RF-060): Agregar a María pide el PIN del dueño y da un código; con el PIN errado no se guarda nada. Con el código crea su PIN y entra, y su sesión dice `vendedor`.
- CA-2 (RF-100): «Dar un código», fila por fila. Hasta usarlo, el PIN y los celulares de antes siguen.
- CA-3 (RF-101): Un número con cuenta en otra bodega: 409. Libre apenas lo quitan ahí. Quien dejó vencer su código sin usarlo no frena a quien se registra.
- CA-4 (RF-061, RF-099): «Qué hace cada uno»: toda operación del contrato, con los dos roles. Lo que recibe un vendedor es idéntico tenga o no costos la bodega.
- CA-5 (RNF-06): El dueño usa todo, sale y entra María en ese celular: ni archivos ni memoria tienen un costo, gasto o compra. Si entra sin que él salga, la sesión de él se cierra.
- CA-6 (RF-087, RNF-08): «Quitar», fila por fila. Con internet, la app de María sale en 1 minuto o menos; sus 8 ventas por enviar entran una vez, marcadas y a su nombre.
- CA-7: Al devolverle el acceso no revive ninguna sesión, y lo de un token de antes entra marcado.
- CA-8: Cien rondas de quitarla mientras guarda, por cada ruta que escribe: entró antes, o es 401 y no cambia nada. Igual con un dueño cuyo número liberan, y sin costos en la respuesta.
- CA-9 (RF-102): «Al cambiar de plan», fila por fila.
- CA-10: El vendedor 11 recibe 409 y el código 21 del día, 429. Con cinco celulares abiertos, María recibe 409 y conserva su código.
- CA-11: Con el celular abierto del dueño y sin su PIN, nadie da acceso.
- CA-12: «Salir» cierra todas las sesiones de ese celular; descartar un ingreso tardío, solo la suya.
- CA-13: Ni código, PIN, nombre ni celular de un vendedor en registros, errores, direcciones o bitácora.
- CA-14: Migrar una base de la 022 no cambia ninguna fila. Con 11 000 sesiones, quitar toma 0.5 segundos o menos.

**App**

- CA-15: «Textos», fila por fila, en los tamaños de `plan.md`.
- CA-16: María no ve nada de «Lo que no ve un vendedor», tampoco por un enlace, y su app no pide ninguna ruta `/v1/dueno/`.
- CA-17: El código se va al salir de su pantalla y no queda guardado.
- CA-18: «Salir» y «Ventas por enviar», caso por caso.

**Compras**

- CA-19: «Completar», fila por fila.
- CA-20: «Anular», fila por fila; cien rondas contra vender, contar y otra llegada. El stock es siempre la suma de su libro.
- CA-21: Tras anular, ninguna consulta usa ese costo: lo impide la base.
- CA-22: María repite su llegada después de que el dueño la completó o la anuló: 200, sin notarlo.
- CA-23: «La lista», cifra por cifra.

Siguen los límites anteriores.

## Ataques que cubre

De `ATAQUES.md`, «Vendedores y permisos»: todos, menos los de la 024 (quién anuló o bajó un precio). De «Acceso»: reactivar, y la respuesta perdida de un ingreso.

Agrega: el vendedor toma el celular del dueño y se devuelve el acceso; ocupar un número ajeno; averiguar qué números tienen cuenta; usar un código mientras lo quitan; bajar de plan mientras entra; anular una compra ya contada; completar una vieja para cambiar el costo de hoy.

## Casos de oro y preguntas para el usuario

CO-06, entero con un vendedor. CO-08: al anular la llegada, el stock vuelve a −2. Ninguna pregunta bloquea; tras la raya, lo que vale mientras tanto.

1. ¿Cuántos vendedores en Negocio? — 10 con acceso y 5 celulares a la vez, contando el tuyo.
2. ¿Prefieres ponerle tú el PIN? — Recibe un código y crea el suyo: lo que hace queda a su nombre.
3. ¿Y quien trabaja en dos bodegas? — Un número en cada una.
4. ¿Cuánto se guarda el nombre y número de quien se fue? También es consulta legal. — Mientras exista la bodega.

## Decisiones del equipo (2026-12-28, reversibles)

- **Todo acceso nace de un código, y todo código pide el PIN del dueño** (ADR 0017).
- **Nadie cambia de rol.**
- **Al bajar a Básico**, lo que sus vendedores ya vendieron entra sin marca.
- **Anular una compra es «me equivoqué»**: si alguien contó después, el stock no se toca.
- **Lo ya vendido conserva su costo**, como en la 006.
