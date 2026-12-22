# ADR 0002 · Aislamiento: seguridad por fila y dos roles de base de datos

Estado: propuesto (Puerta 2) · 2026-12-22

## Contexto

Ninguna bodega puede ver a otra (RNF-05). El ingreso busca un celular sin saber de qué bodega es. El panel actúa sobre todas, sin leer ventas ni clientes.

## Opciones

1. Una base o un esquema por bodega.
2. Filtrar por `bodega_id` solo en el código.
3. **Seguridad por fila con un rol único** que cambia de modo con una variable.
4. **Seguridad por fila con dos roles en ejecución.**

## Decisión

Opción 4.

- `mb_tienda`: solo ve filas de la bodega fijada en la transacción. El envoltorio de `datos` la fija con `set_config('app.bodega_id', …, true)` y es la única forma de consultar.
- `mb_plataforma`: registro, ingreso, sesiones y panel. Sin permisos sobre productos, ventas, clientes ni deudas.
- `mb_migra`: dueño de las tablas. Solo migraciones y mantenimiento; el servidor no tiene su clave.
- Claves y referencias incluyen `bodega_id`.
- Una tarea que recorre bodegas lo hace una por una, con el envoltorio.

## Consecuencias

- Comprobado en PostgreSQL 16 y con sqlx 0.9.1: sin bodega fijada no se ve nada; no se puede escribir en otra bodega; una línea no puede apuntar a un producto ajeno; la bodega fijada no sobrevive a la transacción; `mb_plataforma` no puede leer ventas.
- Tras una transacción la variable queda vacía, no nula: la política debe usar `nullif`. Comprobado.
- Protege de consultas mal escritas, el error probable. No de una inyección de SQL; eso lo cubren los parámetros de SQLx.
- Costo: dos grupos de conexiones y una consulta más por pedido.
