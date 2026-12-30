# ADR 0017 · Una sola puerta para los vendedores, y el permiso se mira al guardar

Estado: aceptado · 2026-12-30, en la revisión final de la spec 023. Precisa los ADR 0002, 0007, 0008 y 0015, y RF-100 y RF-102.

## Contexto

El dueño crea vendedores, les cambia el PIN, los quita y a veces los devuelve. RF-100 decía «pone un PIN temporal». Un vendedor trabaja al lado del celular del dueño, que suele estar abierto. Y desde hoy alguien puede perder su permiso mientras un pedido suyo hace fila.

## Opciones

- **Cómo entra**: un PIN que pone el dueño; un PIN temporal; o el código de la 021.
- **Quién puede dar acceso**: quien tenga la sesión del dueño, o quien además sepa su PIN.
- **Cómo se devuelve**: reactivar con un toque, o con un código nuevo.
- **Dónde se mira el permiso**: al llegar el pedido, o también con el candado.
- **Bajar de plan**: tratarlo como un despido, o aparte.

## Decisión

- **El código de la 021 es la única puerta**: crear, cambiar el PIN y devolver el acceso son lo mismo. El dueño nunca sabe el PIN de otro: lo que hace un vendedor queda a su nombre.
- **Crear un código pide el PIN del dueño.** Sin eso, un vendedor despedido, o un ladrón con el celular abierto, se da un acceso que sobrevive a que el dueño cambie su PIN. Quitar no lo pide: es reversible y urge.
- **El permiso se mira otra vez con el candado**, donde empieza a guardar toda ruta menos vender (`escribir_como`). Quitar toma el mismo candado. `mb_tienda` lee de `usuarios` solo `id`, `rol`, `activo` y `nombre`.
- **Vender no lo mira**: una venta que ya ocurrió entra aunque la persona ya no esté (ADR 0006).
- **Nadie cambia de rol**, y `mb_plataforma` no tiene permiso para hacerlo. Por eso la sesión puede llevarlo guardado.
- **`por_plan` separa a quien quedó fuera porque la bodega bajó de plan**: lo que ya vendió no se marca.

## Consecuencias

- Con el celular del dueño en la mano se puede quitar a todos y ver los costos, como hoy. No se puede dejar una puerta abierta.
- Si el dueño olvidó su PIN, primero lo recupera (021).
- Volver a Negocio no devuelve los accesos: son hasta 10 códigos.
- Un número se ocupa al agregarlo. Si nadie usa el código, vuelve a quedar libre cuando otro lo pide; si lo usó, solo lo libera su dueño.
- **Quién puede guardar lo exige una prueba, no el compilador.** `escribir`, que no lo mira, sigue pública para vender. `quien_escribe.rs` falla si la llama otro archivo del servidor, y otra prueba pide una fila por cada operación que escribe.

## Lo que cambió al construirlo

- **El código se cuenta después de comparar el PIN**, y el PIN se compara otra vez con el candado. Sin lo primero, quien no lo sabía gastaba los 20 del dueño; sin lo segundo, valía uno que él ya había cambiado.
- **«Solo ver» se mira antes que el número**, y un número ajeno gasta un código: si no, serviría para averiguar quién tiene cuenta.
- **Soltar un número no toma el candado de la otra bodega**, solo la fila de esa persona. Dar un código y usarlo toman esa misma fila: así no se cruzan.
- **Un vendedor que usa su código respeta el tope de cinco celulares**, y si no entra no lo gasta. Al dueño no se le mira.
- **Anular o completar una compra no cambia ninguna fila del libro**: el ADR 0007 dice cómo.
- **Aceptado hasta la 027**: el código no prueba que el número sea de quien lo recibe. Una bodega puede agregar uno ajeno, usar ella el código y dejar a esa persona sin poder registrarse. Antes de publicar, el panel debe poder soltarlo.
