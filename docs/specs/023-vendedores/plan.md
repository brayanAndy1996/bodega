# 023 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/src/` | `vendedores.rs`, nuevo; `acceso.rs`, `celulares.rs`, `gastos.rs`, `errores.rs` (en el esqueleto) |
| `api/crates/datos/` | `migrations/{0020_vendedores,0021_compras}.sql`; `src/{vendedores,compras}.rs`, nuevos; `src/{lib,permisos,acceso,celulares,entregas,codigos_de_pin,suscripcion,stock,gastos,ventas}.rs` |
| `api/crates/servidor/src/` | `{vendedores,compras}.rs`, nuevos; `sesion.rs`, `fallo.rs`, `acceso.rs`, `pin_olvidado.rs`, `lib.rs`, y las que guardan |
| `cliente/src/acceso.ts` | seis llamadas, ocho códigos, tres campos |
| `app/src/` | `vendedores/`, `acceso/rol.ts`, `app/vendedores/`, `gastos/HojaCompra.tsx`, nuevos; las de «Lo que no ve un vendedor»; `acceso/sesion.ts`, `app/{ajustes,por-enviar,productos,index}.tsx` |
| `panel/src/` | una frase en «Activar» y «Deshacer» |

## Contratos

`contrato/openapi.json`. La base, probada en PostgreSQL 16:

```sql
-- 0020 · vacío: el dueño no tiene nombre, y un vendedor nuevo no tiene PIN (dos CHECK lo exigen)
ALTER TABLE usuarios ADD COLUMN nombre text CHECK (char_length(nombre) BETWEEN 1 AND 40),
    ADD COLUMN por_plan boolean NOT NULL DEFAULT false, ALTER COLUMN pin_hash DROP NOT NULL,
    ADD CHECK (NOT (activo AND por_plan));
GRANT UPDATE (por_plan) ON usuarios TO mb_plataforma;
GRANT SELECT (bodega_id, id, rol, activo, nombre) ON usuarios TO mb_tienda;
ALTER TABLE ventas ADD COLUMN entrego_id uuid CHECK (entrego_id <> usuario_id);
-- 0021 · compras_anuladas(bodega_id, id, usuario_id, en, version), solo se agrega
ALTER TABLE costos ADD COLUMN llegada_id uuid;   -- las de antes, por producto y version
CREATE POLICY valen ON costos AS RESTRICTIVE FOR SELECT TO mb_tienda USING (llegada_id IS NULL
    OR NOT EXISTS (SELECT FROM compras_anuladas a WHERE a.bodega_id = costos.bodega_id AND a.id = llegada_id));
CREATE POLICY se_completa ON compras AS RESTRICTIVE FOR UPDATE TO mb_tienda
    USING (pagado IS NULL) WITH CHECK (pagado IS NOT NULL);
```

```rust
Base::escribir_como(quien, Puede::{Cualquiera, Dueno})   // `escribir` queda solo para vender
pub fn ya_no_puede(error: &Error) -> Option<NoPuede>     // SinAcceso: 401 · NoEsDueno: 403
Base::{vendedores, agregar_vendedor, dar_codigo, quitar_vendedor, salir_del_celular}
pub(crate) fn quitar_por_plan(tx, bodega)                // antes de `dejar_uno` (020)
Escritura::{completar_compra, anular_compra}
Cuenta.{pin_hash: Option<String>, rol: Rol}
```

**Ojo: esto compila y dice mentira.**
- `entrega` marca lo de quien no está activo: hay que excluir `por_plan`, o todo lo vendido antes de bajar de plan sale marcado.
- `por_que_se_cerro` pide que la persona siga activa: `retirado` nunca se diría.
- Sin su rama en `From<datos::Error>`, `ya_no_puede` sale como 503 y cierra la fila de la bodega.
- Crear un vendedor no pasa por `confirmar`: «Solo ver» se mira a mano, con el candado.
- `abrir_sesion` en Básico cierra a los demás antes de mirar el rol.
- «Salir» toca ahora varias filas de `sesiones`: sin candado, se traba con «Quitar».
- `mb_migra` ve los costos anulados: la política es para `mb_tienda`. Las pruebas leen con ese rol.
- Las fotos preguntan por la persona al tomar su turno; también con el candado.

## Qué supone de la 020, 021 y 022

Que están cerradas y sin cambios en lo que usa. No pide tocarlas antes; si difieren, K0 corrige esta spec.

- **020**: `dejar_uno`, que llaman `activar` y `deshacer`. Primero se quita a los vendedores: si no, puede quedar abierto uno.
- **021**: `codigos_de_pin`, `POST /v1/pin/olvidado`, el lector del código y el permiso para cambiar `activo`. Esta spec lo abre a vendedores y cambia tres textos.
- **022**: `solo_ver_desde`, `confirmar`, `NoSeAnota`, «Mi plan», y la prueba que obliga a clasificar cada ruta que escribe.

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
