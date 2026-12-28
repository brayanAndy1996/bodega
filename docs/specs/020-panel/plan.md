# 020 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/`, `servidor/{Cargo.toml,src/{lib,fallo,sesion}.rs}` | Vienen en el esqueleto |
| `api/crates/dominio/src/` | `suscripcion.rs`, nuevo; `dia.rs`: sumar días y meses |
| `api/crates/datos/` | `migrations/0017_panel.sql`, `src/{administradores,suscripcion}.rs`, nuevos; `src/celulares.rs`: `Cierre::CambioDePlan` |
| `api/crates/servidor/src/` | `panel.rs`, `codigos.rs`, `administrador.rs`, nuevos; `intentos.rs`, `filas.rs`, `main.rs` |
| `infra/`, `.github/`, `README.md` | Servicio `administrador`; comprobación; pasos |
| `cliente/` | `src/panel.ts`, nuevo, y su entrada en `exports`; `src/acceso.ts`: seis códigos |
| `panel/` | `src/`, `cabeceras.ts`, `vite.config.ts`, `eslint.config.js`, `package.json` |

## Contratos

`contrato/openapi.json`. La base, probada en PostgreSQL 16:

```sql
-- administradores(id, usuario único, clave_hash, sal, ultimo_paso, creado_en)
-- sesiones_admin(huella, administrador_id, creada_en, usada_en, cerrada_en)
-- bitacora_admin(id, en, administrador_id, accion, bodega_id, objeto, antes, despues)
--   sin referencia a bodegas. Intocable, como `bitacora`
CREATE TABLE pagos_suscripcion (
    bodega_id uuid NOT NULL REFERENCES bodegas ON DELETE CASCADE, id uuid NOT NULL,
    numero bigint GENERATED ALWAYS AS IDENTITY,          -- cuál es la última
    administrador_id uuid NOT NULL REFERENCES administradores, en timestamptz NOT NULL DEFAULT now(),
    deshace uuid, meses smallint, monto bigint,          -- meses y monto: solo al activar
    plan text NOT NULL, hasta timestamptz,               -- cómo queda
    plan_antes text NOT NULL, hasta_antes timestamptz,   -- los pone el disparador
    PRIMARY KEY (bodega_id, id), UNIQUE (bodega_id, deshace),
    FOREIGN KEY (bodega_id, deshace) REFERENCES pagos_suscripcion ON DELETE CASCADE);
-- `pagos_suscripcion_antes`, BEFORE INSERT: toma el candado y copia lo de antes
-- `mover_suscripcion`, AFTER INSERT, SECURITY DEFINER, como `mover_stock`: escribe `bodegas.plan` y `pago_hasta`
```

Las firmas públicas van completas en `esqueleto.patch`. Lo que decide:

```rust
// dominio · `Plazo { prueba, pago }`: el primer día que ya no cubren
Plazo::{situacion, ultimo_dia, al_activar}   // al_activar: None si pasa del tope
// datos
Base::{administrador, entrar_al_panel, sesion_del_panel, salir_del_panel, anotar_codigo_bloqueado}
Base::{buscar_bodegas, bodega_del_panel, activar, deshacer}
hay_administrador, guardar_administrador     // mb_migra
// servidor · extractor `Administra`; falta `Filas::de_panel(administrador)`, de B1
semilla, paso_del_codigo, crear_administrador   // la hora se les pasa
```

**Ojo: esto compila y dice mentira.**
- Un disparador `BEFORE` corre aunque la fila choque: con `ON CONFLICT DO NOTHING` movía el plan sin dejar fila. Por eso el que escribe es `AFTER` (hallazgo de A1; el esqueleto lo trae como era).
- El candado va primero (`con_candado`), y **después** se busca si el pago ya está.
- La hora de los códigos es la del servidor; el día, el de la base.
- `check` de `totp-rs` no evita repetir un código: eso lo hace `UPDATE … WHERE ultimo_paso < $1`.
- Al tomar el turno se mira otra vez la sesión, como `ya_no_puede`.
- El filtro está en SQL y el estado en `dominio`: una prueba los compara.
- El texto buscado y el nombre pasan por la misma expresión de SQL. Si uno se limpia en Rust, no se encuentran.
- Una ruta sin `Administra` queda abierta: una prueba recorre `/v1/panel/`.

## Dependencias

| Cuál | Versión | Licencia | Para |
| --- | --- | --- | --- |
| `totp-rs`, solo `alloc` | 6.0.0 | MIT | Códigos y base32. Trae 2 más, permisivas |
| `vitest` | 5.1.2 | MIT | Probar el panel |
| `jsdom` | 26.1.0 | MIT | Página simulada; ya está |
| `@testing-library/react` · `dom` | 16.3.3 · 10.4.2 | MIT | Tocar y leer |

Vistas el 2026-12-28 en crates.io, npm y OSV, sin avisos. `jsdom` usa `parse5` 7.3.0, que tiene uno y ya venía con las pruebas de la app: solo lee páginas nuestras. `totp-rs` dio los ejemplos de la norma. Las demás son de desarrollo.

## Pantallas

A 390 × 844, menos donde se dice:

- **39 Ingreso al panel**, 4: vacía, también a 1280 × 800; datos errados; esperando 15 minutos.
- **40 Bodegas**, 5: «Por vencer», también a 1280 × 800 y a 360 × 640 con un nombre de 40 letras; sin resultados; sin conexión.
- **41 Bodega**, 3: sin pagos; con tres, uno deshecho; la pregunta de deshacer.
- **42 Activar**, 4: vacía; con resumen y aviso de Básico, también a 360 × 640; sin respuesta.

## Decisiones y alternativas descartadas

- **ADR 0014**.
- **Cookie**: el ADR 0009 pide no guardar la sesión en el navegador.
- **QR en la terminal**: una dependencia para algo que se hace una vez.

## Listo para lo que sigue

- **021**: el extractor, la bitácora y «Bodega» para sus botones. «Nunca se activó»: sin filas en `pagos_suscripcion`.
- **022**: `Plazo` sirve al dueño; `mb_tienda` ya lee esas columnas.
- **023**: quedar en Básico es una sola función: ahí desactiva vendedores.
- **027**: borrar una bodega se lleva sus pagos. Qué conservar, lo dice la consulta legal.
- **Publicación**: HTTPS, panel y API en la misma dirección, `cabeceras.ts`, `PROXY_DE_CONFIANZA` y crear allá la cuenta de verdad.

## Riesgos

- Si el reloj de Docker se atrasa al suspender la computadora, ningún código entra.
- Una página falsa roba contraseña y código.

## Checklist de la fábrica

- [x] ¿Acceso nuevo? CA-6 a CA-8. ¿Sin internet? Lo dice. ¿Dinero? `Centimos`; solo se anota.
- [x] ¿Espera algo de afuera? La base. ¿Texto de una persona? La búsqueda: 40 letras.
- [x] ¿Secretos? CA-1 y CA-16. ¿Enlace? No lleva nada.
- [x] ¿Qué crece? Pagos y bitácora, solo con un administrador adentro; intentos, como hoy.
- [x] ¿Versión anterior? CA-17. ¿Función con permisos propios? `mover_suscripcion`: CA-8.
- [x] ¿Dos programas leen el mismo dato? Fechas, texto buscado y monto: `valores.md`, «Un dato, dos programas».
- [x] ¿Dato que cambia mientras tanto? `ultimo_dia`: CA-12. ¿Algo al lado de un nombre? La etiqueta va debajo.
