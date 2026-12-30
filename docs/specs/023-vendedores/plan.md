# 023 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| Los dos esqueletos | tipos, códigos, migraciones `0020_vendedores` y `0021_compras`, rutas y firmas |
| `api/crates/dominio/src/celulares.rs` | cuántos vendedores lleva cada plan |
| `api/crates/datos/src/` | `{vendedores,compras}.rs`, nuevos; `{permisos,acceso,celulares,entregas,codigos_de_pin,suscripcion,stock,gastos,ventas}.rs` |
| `api/crates/servidor/src/` | `{vendedores,compras}.rs`, nuevos; `intentos.rs`, `fotos.rs` y las que guardan |
| `cliente/src/acceso.ts` | seis llamadas y la de `/v1/llegadas/`, que faltaba; ocho códigos |
| `app/src/` | `vendedores/`, `acceso/rol.ts`, `app/vendedores/`, `gastos/HojaCompra.tsx`, nuevos; `plan/`; las de «Lo que no ve un vendedor»; `acceso/sesion.ts`, `app/{ajustes,ingreso,registro,crear-pin,por-enviar,index}.tsx` |
| `panel/src/` | una frase en «Activar» y «Deshacer» |

## Contratos

`contrato/openapi.json`, y las firmas en los esqueletos:

```rust
Base::escribir_como(quien, Puede::{Cualquiera, Dueno})   // `escribir` queda solo para vender
pub fn ya_no_puede(error: &Error) -> Option<NoPuede>     // SinAcceso(motivo): 401 · NoEsDueno: 403
Base::{vendedores, agregar_vendedor, dar_codigo, quitar_vendedor, salir_del_celular}
crear_pin_con_codigo -> Restablecido::{Listo, NoSirve, Llena}
pub(crate) fn quitar_por_plan(tx, bodega)                // la crea B1; antes de `dejar_uno` (020)
Escritura::{completar_compra, anular_compra}
Venta.entrego · Cuenta.{pin_hash: Option<String>, rol}
```

**Ojo: esto compila y dice mentira.**
- El esqueleto calla: `persona` y `anoto` salen vacíos, `entrego` no se guarda y `por_que_se_cerro` no da los cuatro motivos nuevos.
- `Cuenta` y `Persona` leen `pin_hash` como si nunca faltara: sin rehacer `.sqlx`, quien no tiene PIN recibe 503 y no 401.
- `entrega` marca lo de quien no está activo: hay que excluir `por_plan`, o todo lo vendido antes de bajar de plan sale marcado.
- `por_que_se_cerro` pide que la persona siga activa: `retirado` nunca se diría.
- Crear un vendedor no pasa por `confirmar`, y `con_candado` no dice si está en «Solo ver»: se mira a mano, al final.
- `abrir_sesion` en Básico cierra a los demás antes de mirar el rol.
- «Salir» toca ahora varias filas de `sesiones`: sin candado, se traba con «Quitar».
- Soltar un número toca otra bodega: sin su candado, con `FOR NO KEY UPDATE` en esa persona, solo si no tiene PIN (`FOR UPDATE` se traba con `cerrar_sesion`) y mirando su código en otra orden.
- `mb_migra` ve los costos anulados: las pruebas leen con `mb_tienda`.
- Las fotos preguntan por la persona al tomar su turno; también con el candado, las dos veces.
- Pedir otra conexión con una transacción abierta agota el grupo: el motivo de `SinAcceso` se busca después de soltarla.

## Qué usa de la 020, 021 y 022

Comparado con lo programado, en `f66ce2e`:

- **020**: `dejar_uno`, que llaman `activar` y `deshacer`. Primero se quita a los vendedores: si no, puede quedar abierto uno.
- **021**: la tabla `codigos_de_pin`, `huella_de_codigo` y `POST /v1/pin/olvidado`. `guardar_codigo_de_pin` y su tope son del administrador: el dueño lleva los suyos.
- **022**: `confirmar` frena lo de compras; `base_solo_ver.rs` obliga a clasificar las seis. `TarjetaSoloVer` y `usePlan` saben si es el dueño por un 403: ahora, por la sesión.

## Pantallas

Con ▫, también a 360 × 640. 27 imágenes:

- **48 Vendedores**, 6: con tres ▫; ninguno; Básico; sin internet; recién quitada.
- **49 Agregar vendedor**, 3: vacía ▫; número con cuenta.
- **50 Código para María**, 2 ▫. **51 María**, 3: con acceso; sin acceso; la pregunta.
- **18h Ajustes**, 2: dueño; vendedor. **32c Celulares** con nombres, 1. **01d Bienvenida**, 1.
- Vendedor: **10i Detalle** ▫, **11i Producto nuevo**, **12e Llegó mercadería**, **16d Resumen**, 5.
- **35b Compras**, 1. **52 Compra**, 3: completar ▫; la pregunta.

Sin dibujo, por ser solo un texto: lo demás.

## Decisiones y alternativas descartadas

- **ADR 0017**.
- **`rol` en la sesión**, y no preguntarlo cada vez: no cambia.
- **Esconder el costo anulado en la base**, y no en cada consulta: son dos hoy y habrá más.
- **Borrar o cambiar la fila de `costos`**: es un libro.
- **Agregar una fila con el costo anterior**: sin compra anterior no hay qué poner.
- **Una pantalla aparte para lo que falta completar**: la lista de compras ya lo dice.
- **`escribir` sigue pública**: una prueba exige que solo la llame `ventas.rs`. Esconderla cambiaría 50 llamadas de las pruebas.
- **Quien no tiene PIN lleva nombre**: una sola regla en la base. Los vendedores puestos a mano antes siguen valiendo.
- Sin dependencias nuevas.

## Listo para lo que sigue

En `04-backlog.md`, «Lo que la 023 deja listo».

## Riesgos

- Quitado sin internet, vende hasta 3 días: S2.
- Si el administrador activa Básico por error, hay que devolver el acceso uno por uno.
- El vendedor sabe cuánto se vende: RF-099.
- Un vendedor que ya creó su PIN depende de su dueño para liberar su número: 027.
- `whatsapp://send` falta verlo en un Android.
- Muchas pruebas de la 005 a la 016 cambian poco.

## Checklist de la fábrica

- [x] ¿Acceso nuevo? CA-4 a CA-8. ¿Sin internet? Lo dice. ¿Dinero? CA-19 a CA-23.
- [x] ¿Espera algo de afuera? La base: 503 en 3 s. ¿Texto de una persona? El nombre: 40.
- [x] ¿Secretos? CA-13 y CA-17. ¿Enlace? CA-16.
- [x] ¿Qué crece? Personas y códigos: 20 al día.
- [x] ¿Versión anterior? CA-14, y sesión sin `rol`. ¿Función con permisos propios? Ninguna.
- [x] ¿Dos programas leen el mismo dato? `valores.md`. ¿Dato que cambia mientras tanto? CA-8, CA-20.
- [x] ¿Algo al lado de un nombre? El número y el estado van debajo.
