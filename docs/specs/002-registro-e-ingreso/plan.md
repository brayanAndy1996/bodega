# 002 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/src/` | `acceso.rs`, `errores.rs`, `productos.rs` (en el esqueleto) |
| `api/crates/dominio/src/acceso.rs` | `Celular`, `NombreBodega`, `revisar_pin_nuevo` |
| `api/crates/datos/` | `migrations/0002_acceso.sql` (en el esqueleto), `src/acceso.rs`, `src/productos.rs`, `motivo` en `lib.rs` |
| `api/crates/servidor/src/` | `acceso.rs`, `productos.rs`; nuevos `fallo.rs`, `pines.rs`, `sesion.rs`; `main.rs` ya lee la clave (en el esqueleto) |
| `cliente/src/acceso.ts` | Cuatro funciones, abajo |
| `app/src/app/` | Rutas `index`, `registro`, `ingreso`, `productos` y `_layout`. Se borran `App.tsx`, `index.ts` y `PantallaConexion.tsx` |
| `app/src/acceso/` | Sesión guardada y componentes: campo, casillas de PIN, botón |
| `infra/` | Clave en Docker, `ci/mutantes.sh`, trabajo de mutantes |

## Contratos

`contrato/esqueleto.patch` trae tipos, tablas, permisos y firmas con `todo!()`. Se aplica con `git apply` sobre `48c8657` o posterior. Su OpenAPI es igual a `contrato/openapi.json`.

| Ruta | Operación | Respuestas |
| --- | --- | --- |
| `PUT /v1/bodegas/{bodega_id}` | `registrar_bodega` | 201, 200, 400, 409, 422, 503 |
| `POST /v1/sesiones` | `ingresar` | 201, 400, 401, 422, 503 |
| `DELETE /v1/sesiones/actual` | `salir` | 204, 401, 503 |
| `GET /v1/productos` | `listar_productos` | 200, 401, 503 |

Cliente, para que las pruebas y las pantallas no esperen:

```ts
type Resultado<T> =
  | { estado: 'listo'; datos: T }
  | { estado: 'rechazado'; codigo: CodigoError; mensaje: string }
  | { estado: 'sin_conexion' };
registrarBodega(url: string, bodegaId: string, registro: Registro): Promise<Resultado<SesionAbierta>>
ingresar(url: string, ingreso: Ingreso): Promise<Resultado<SesionAbierta>>
salir(url: string, token: string): Promise<Resultado<null>>
listarProductos(url: string, token: string): Promise<Resultado<Producto[]>>
```

Ninguna lanza errores. Los tipos salen de `components['schemas']`.

## Orden dentro del registro

1. Validar; calcular el hash del PIN **fuera** de la transacción.
2. Una transacción de `mb_plataforma`: bodega, dueño y sesión. Los choques se resuelven con `ON CONFLICT DO NOTHING`; si algo ya existía, se deshace todo.
3. Si ya existía: solo si la cuenta de ese celular es de esa misma bodega y el PIN coincide, se abre otra sesión y da 200. Si no, 409.
4. Producto de ejemplo, si toca, en otra transacción con `escribir`: `mb_plataforma` no puede tocar productos. Solo se agrega si no hay ninguno.

## La clave del servidor

- El servidor lee el archivo que nombra `CLAVE_PIN_ARCHIVO`. Un archivo y no una variable: las variables se ven en `docker inspect`.
- En desarrollo, un servicio `clave` de Docker Compose crea 32 bytes al azar en el volumen `claves` la primera vez y no los cambia. Nada queda en el repositorio. `down -v` borra clave y base juntas.
- Las pruebas pasan una clave inventada en `Ajustes`.

## Decisiones y alternativas descartadas

- **Varias sesiones por celular físico.** Cerrar la anterior al reingresar parece más limpio, pero un pedido atrasado por mala señal cerraría la sesión buena. El tope de la 013 contará `dispositivo`, no sesiones.
- **Ingreso con `POST`**, aunque el ADR 0004 pide `PUT` con identificador: repetirlo solo abre otra sesión.
- **Un solo código 409** para celular ocupado y bodega ajena: no revela que un identificador existe.
- **Producto de ejemplo por variable**, no por ruta ni para todas las bodegas. La 004 lo retira.
- **`expo-router` desde ya**: cambiar de navegación con más pantallas costaría más.

## Listo para lo que sigue

- 003: `sesiones.dispositivo` dice qué celulares ya entraron. Los contadores irán en `intentos_ingreso`, antes de comparar el PIN. El registro también compara un PIN (paso 3): debe contarse.
- 013 y 014: cierre con motivo, inicio y último uso ya están.
- 023: `rol` y `activo` existen; el celular queda libre al desactivar.

## Lo que enseñó la sonda

- Sin optimizar `argon2` y `blake2` en desarrollo, comprobar un PIN es muy lento; el esqueleto ya los optimiza. Optimizado: 25 ms.
- `cargo-mutants` copia solo `api/`, y dos pruebas de `dominio` leen `vectores/` y `docs/`. Se arregla con un `TMPDIR` que tenga enlaces a esas dos carpetas.
- En Jest hay que simular `expo-secure-store` y `expo-crypto`. Las pruebas no van en `app/src/app/`: expo-router toma cada archivo como pantalla.

## Riesgos

- Hasta la 003 se pueden probar PIN sin límite. No hay datos reales antes de publicar.
- Perder la clave deja inservibles todos los PIN. El respaldo se define en la publicación.
- Que Expo Go abra la app con los paquetes nuevos solo se ve en un celular: va a `POR-PROBAR.md`.

## Checklist de la fábrica

- [x] ¿Acceso nuevo a datos de bodegas? Sí: nivel A, CA-8 y CA-9.
- [x] ¿Sin internet? Todo necesita conexión y lo dice.
- [x] ¿Dinero? Solo se muestra un precio en céntimos.
- [x] ¿Secretos? PIN, token y clave: CA-7, CA-10, CA-11.
