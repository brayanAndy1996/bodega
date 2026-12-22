# ADR 0001 · Un solo programa, dividido en cuatro crates

Estado: propuesto (Puerta 2) · 2026-12-22

## Contexto

Cientos de bodegas, unas 200 ventas diarias cada una, un VPS. Lo construyen agentes y lo mantiene una persona.

## Opciones

1. **Monolito modular**: un binario y cuatro crates con dependencias en un solo sentido.
2. **Servicios separados** para la API, el panel y las tareas.
3. **Un solo crate** con módulos.

## Decisión

Opción 1.

- `dominio`: cálculos puros. Sin red, base ni reloj.
- `contratos`: tipos de la API. Depende solo de `dominio`.
- `datos`: SQLx, migraciones y el envoltorio de tienda.
- `servidor`: rutas, sesiones y órdenes de mantenimiento (`migrar`, `admin crear`, `borrar-cuentas`).

Capas: ruta → caso de uso en `servidor` → `dominio` y `datos`. Los servicios externos van detrás de un puerto con simulador. El panel web lo entrega el mismo binario. No hay tareas en segundo plano: el estado de la suscripción se calcula al leer.

## Consecuencias

- Los límites de cada rol coinciden con carpetas, y el compilador impide saltarse capas. Una prueba sobre `cargo metadata` vigila las dependencias.
- Las pruebas de `dominio` corren sin base de datos y en segundos.
- Un solo proceso que desplegar y vigilar.
- Si el proceso cae, caen la API y el panel a la vez. Con ventas en cola en el celular es aceptable.
- Los servicios separados darían más aislamiento del panel. Se descartan porque triplican despliegue y contratos sin necesidad a esta escala. La separación del panel se logra con un rol de base de datos propio (ADR 0002).
