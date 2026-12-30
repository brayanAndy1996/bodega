# 022 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/src/` | `suscripcion.rs`, nuevo; `productos.rs`, `marcadas.rs`, `errores.rs` (en el esqueleto) |
| `api/crates/dominio/src/` | `horas.rs`, `suscripcion.rs`, `dia.rs` |
| `api/crates/datos/` | `migrations/0019_solo_ver.sql`; `src/solo_ver.rs`, nuevo; `src/{lib,ventas,marcadas,suscripcion}.rs` |
| `api/crates/servidor/src/` | `suscripcion.rs`, nuevo; `fallo.rs`, `ventas.rs`, `marcadas.rs`, `fotos.rs`, `productos.rs`, `panel.rs`, `lib.rs` |
| `cliente/src/acceso.ts` | `verSuscripcion`, dos códigos, `solo_ver` y el motivo |
| `app/src/plan/` | Nuevo: `plan.ts`, `usePlan.ts`, `textos.ts`, `AvisoDelPlan.tsx`, `TarjetaSoloVer.tsx`, `NoSeAnota.tsx` |
| `app/src/` | `app/mi-plan.tsx`, nueva; `productos/catalogo.ts`; `ventas/{permiso,ventas,SinSenal}`; las pantallas de «Lo que se apaga» |

## Contratos

`contrato/openapi.json`. La base, probada en PostgreSQL 16 sobre la 0018:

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
Escritura::{confirmar, confirmar_aunque_solo_ver, esta_en_solo_ver}
pub fn es_solo_ver(error: &Error) -> bool
Lectura::{esta_en_solo_ver() -> bool, suscripcion() -> Suscripcion { hoy, plan, plazo, cambio_hoy }}
Venta.ahora: i64      Vendido::{TardeEnSoloVer, EnEspera}
```

```ts
// app/src/plan/plan.ts · en memoria; `null`: no se sabe, o no es el dueño
usePlan(): { plan: MiSuscripcion | null; estado: 'cargando' | 'listo' | 'sin_conexion' | 'no_es_dueno'; mensaje: string | null; refrescar(): void }
// `mensaje`: el del servidor, solo con `no_es_dueno`
verCatalogo().soloVer: boolean      // y permisoDe(conexion, sinInternet, ahora, soloVer?)
// app/src/ventas/permiso.ts · suma { estado: 'solo_ver' }, antes que los demás
```

**Ojo: esto compila y dice mentira.**
- En el esqueleto, `solo_ver` sale siempre `false`, `confirmar` no frena y `en_solo_ver` no aparece entre los motivos. No fallan solos: los piden CA-1, CA-2 y CA-5.
- La hora es `now()`, como en todo `datos`, y no `clock_timestamp()`: así vale el reloj de mentira de las pruebas. Con ese reloj no se vende: `recibida_en` sigue en la hora real.
- Una bodega se vence en una prueba moviendo `prueba_hasta` **y** `suscripcion_en`: con la segunda en hoy, empieza hoy. `solo_ver_desde` no se escribe.
- `poner` una foto escribe el disco antes de `confirmar`: se mira en su primer paso, con `Escritura::esta_en_solo_ver`, y solo si la foto es nueva.
- `solo_ver_desde` vale después de esperar el candado, no antes: si no, una venta que esperaba al activar saldría marcada.
- `confirmar_aunque_solo_ver` la usan solo vender y `revisar`.

## Qué usa de la 020 y la 021

Comprobado el 2026-12-29 en el código ya cerrado. No pide cambiarlo:

- 020: `Plazo` y sus cuatro estados, `mover_suscripcion`, y los tipos `Plan` y `EstadoDeBodega`. `activar` y `deshacer` reciben `DesdeElPanel`, y activar una bodega sin dueño da 409: las pruebas activan con dueño.
- 021: `GET /v1/ayuda`. Lo que va por `con_tope`, y los cinco motivos de cierre, no miran el plan.

## Pantallas

Con ▫, también a 360 × 640. 25 imágenes:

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
- Quien apaga el internet vende hasta 3 días más, y una app alterada vende sin fin si miente la hora: aceptado, ADR 0016.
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
