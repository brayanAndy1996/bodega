# 022 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/src/` | `suscripcion.rs`, nuevo; `productos.rs`, `marcadas.rs`, `errores.rs` (en el esqueleto) |
| `api/crates/dominio/src/` | `horas.rs`, `suscripcion.rs` |
| `api/crates/datos/` | `migrations/0019_solo_ver.sql`; `src/{lib,ventas,marcadas,suscripcion,productos}.rs` |
| `api/crates/servidor/src/` | `suscripcion.rs`, nuevo; `fallo.rs`, `ventas.rs`, `marcadas.rs`, `fotos.rs`, `productos.rs`, `lib.rs` |
| `cliente/src/acceso.ts` | `verSuscripcion`, dos códigos, `solo_ver` y el motivo |
| `app/src/plan/` | Nuevo: `plan.ts`, `usePlan.ts`, `textos.ts`, `AvisoDelPlan.tsx`, `TarjetaSoloVer.tsx`, `NoSeAnota.tsx` |
| `app/src/` | `app/mi-plan.tsx`, nueva; `productos/catalogo.ts`; `ventas/{permiso,ventas,SinSenal}`; las pantallas de «Lo que se apaga» |

## Contratos

`contrato/openapi.json`. La base, probada en PostgreSQL 16 sobre la 0017 del esqueleto; K0 lo repite sobre la definitiva:

```sql
ALTER TABLE bodegas ADD COLUMN suscripcion_en timestamptz NOT NULL DEFAULT now();
ALTER TABLE bodegas ADD COLUMN solo_ver_desde timestamptz NOT NULL GENERATED ALWAYS AS (greatest(
    (greatest(prueba_hasta, pago_hasta) AT TIME ZONE 'UTC' + interval '5 days') AT TIME ZONE 'UTC',
    suscripcion_en)) STORED;
-- `mover_suscripcion` escribe además `suscripcion_en = now()`. `ventas.marcas` admite `en_solo_ver`.
-- Ningún permiso nuevo
```

```rust
// dominio
pub fn en_solo_ver(relojes: Relojes, desde: i64) -> Option<bool>     // None: pasó el plazo
Plazo::{vende_hasta(self) -> Dia, quedan(self, hoy: Dia) -> Option<u32>}
// datos · `Escritura` guarda `solo_ver_desde` si ya empezó: lo trae el UPDATE del candado
Escritura::{confirmar, confirmar_aunque_solo_ver}
pub fn es_solo_ver(error: &Error) -> bool
Lectura::{esta_en_solo_ver, suscripcion}
Venta.ahora: i64      Vendido::{TardeEnSoloVer, EnEspera}
```

```ts
// app/src/plan/plan.ts · en memoria; `null`: no se sabe, o no es el dueño
usePlan(): { plan: MiSuscripcion | null; estado: 'cargando' | 'listo' | 'sin_conexion' | 'no_es_dueno'; refrescar(): void }
// app/src/ventas/permiso.ts · suma { estado: 'solo_ver' }, antes que los demás
```

**Ojo: esto compila y dice mentira.**
- Sin su rama en `From<datos::Error>`, el 403 sale como 503 y cierra la fila de la bodega.
- `CREATE OR REPLACE` borra lo que no se repite: `SECURITY DEFINER` y `search_path` van otra vez. `mover_suscripcion` es ahora `AFTER` y compara con lo de antes: se le agrega la columna a ese `UPDATE`, y `pagos_suscripcion_antes` no se toca.
- Una bodega se vence en una prueba moviendo `prueba_hasta` **y** `suscripcion_en`: con la segunda en hoy, empieza hoy.
- `poner` una foto escribe el disco antes de `confirmar`: se mira en su primer paso, con el candado, y solo si la foto es nueva.
- El dato vale después de esperar el candado, no antes: si no, una venta que esperaba al activar saldría marcada.
- `confirmar_aunque_solo_ver` la usan solo vender y `revisar`.

## Qué supone de la 020 y la 021

Que están cerradas y sin cambios en lo que usa:

- 020: `Plazo` y sus cuatro estados, `mover_suscripcion`, `pagos_suscripcion`, y los tipos `Plan` y `EstadoDeBodega`. Desde la 021, `activar` y `deshacer` reciben `DesdeElPanel`, que mira la sesión del panel dentro de la transacción, y activar una bodega sin dueño da 409: las pruebas activan con dueño.
- 021: `GET /v1/ayuda` y `verAyuda`. Su migración es la 0018.

No pide cambiarlas. Mientras no existan, solo se puede dibujar. Si cambian, K0 corrige esta spec antes.

## Pantallas

Con ▫, también a 360 × 640. 24 imágenes:

- **47 Mi plan**, 8: prueba; Negocio ▫; Básico, sin contacto; gracia; solo ver ▫; sin internet.
- **02m Inicio**, 8: aviso a 5 días ▫; gracia; plan recién cambiado; solo ver, dueño ▫; quien no es dueño; sin internet.
- **03h Escanear**, 1: la tarjeta.
- Con lo de anotar apagado, 5: **09i Productos**, **10h Detalle**, **11h Producto nuevo** a 360 × 640, **15e Cuenta** y **26f Venta**.
- **18g Ajustes** con «Mi plan», 1. **34b Por revisar** con el motivo nuevo, 1.

## Decisiones y alternativas descartadas

- **ADR 0016**.
- **`solo_ver` va en la lista de productos**: ya baja cada 30 segundos, y así un vendedor no ve el plan.
- **Marca propia y no `tras_un_cierre`**: aquella habla de un celular que se cerró.
- **Que la app esconda los botones**: nadie sabría dónde quedaron.
- **Reintentar solas las rechazadas al activar**: casi nadie llega; está «Probar otra vez».
- Sin dependencias nuevas.

## Listo para lo que sigue

En `04-backlog.md`, «Lo que la 022 deja listo».

## Riesgos

- El reloj del servidor adelantado bloquea a todas: publicación.
- Quien apaga el internet vende hasta 3 días más, y una app alterada, 2 500 ventas marcadas: ADR 0016.
- Registrarse con otro número da otra prueba: lo ve el administrador.
- El botón de WhatsApp quizá se quite para publicar: es una sola pieza.
- Muchas pantallas cambian poco. Si no cabe, el corte es dejar las de anotar con su 403 y apagarlas después.

## Checklist de la fábrica

- [x] ¿Acceso nuevo? No: la fila propia, con el envoltorio. Va en aislamiento. ¿Sin internet? CA-17. ¿Dinero? CA-5 a CA-10.
- [x] ¿Espera algo de afuera? La base: 503 en 3 segundos. ¿Texto de una persona? Ninguno.
- [x] ¿Secretos? No. ¿Enlace? «Mi plan» no recibe nada.
- [x] ¿Qué crece? Ventas marcadas: tope 2 500, CA-8.
- [x] ¿Versión anterior? CA-13; una app vieja no conoce `solo_ver`: el servidor igual frena. ¿Función con permisos propios? `mover_suscripcion`: CA-11.
- [x] ¿Dos programas leen el mismo dato? Los 5 días, en `dominio` y la base: CA-1 y CA-10 comparan.
- [x] ¿Dato que cambia mientras tanto? CA-9. ¿Algo al lado de un nombre? No.
