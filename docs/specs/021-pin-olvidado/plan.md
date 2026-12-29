# 021 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/src/` | `acceso.rs`, `panel.rs`, `errores.rs` (en el esqueleto) |
| `api/crates/datos/` | `migrations/0018_pin_olvidado.sql`, `src/codigos_de_pin.rs`, nuevos; `src/acceso.rs`; `src/celulares.rs`: dos motivos; `src/suscripcion.rs`: `activar` mira si hay dueño |
| `api/crates/servidor/src/` | `pin_olvidado.rs`, `ayuda.rs`, nuevos; `acceso.rs`, `panel.rs`, `intentos.rs`, `fallo.rs`, `lib.rs`, `main.rs` |
| `infra/`, `.github/`, `README.md` | `CONTACTO_WHATSAPP`; comprobación; pasos |
| `cliente/src/` | `acceso.ts`, `panel.ts` |
| `app/src/` | `app/{pin-olvidado,crear-pin}.tsx`, `acceso/{ayuda,codigo}.ts`, nuevos; `app/{ingreso,registro,cambiar-pin,inicio}.tsx`, `acceso/Olvido.tsx`, `mensajes/whatsapp.ts`, `productos/recados.ts` |
| `panel/src/` | Dos pantallas nuevas; «Bodega» y «Bodegas» |

## Contratos

`contrato/openapi.json`. La base, probada en PostgreSQL 16 sobre la 0017 definitiva, con sus dos disparadores:

```sql
CREATE TABLE codigos_de_pin (
    bodega_id uuid NOT NULL, usuario_id uuid NOT NULL,
    huella bytea NOT NULL CHECK (octet_length(huella) = 32),
    creado_en timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (bodega_id, usuario_id),
    FOREIGN KEY (bodega_id, usuario_id) REFERENCES usuarios ON DELETE CASCADE);
-- seguridad por fila, con política solo para `mb_plataforma`
GRANT SELECT, INSERT (bodega_id, usuario_id, huella), UPDATE (huella, creado_en), DELETE
    ON codigos_de_pin TO mb_plataforma;
GRANT UPDATE (activo) ON usuarios TO mb_plataforma;
```

```rust
Base::{guardar_codigo_de_pin, codigo_de_pin_sirve, crear_pin_con_codigo, liberar_numero}
Activada::SinDueno   Cierre::{PinRestablecido, NumeroLiberado}
Entrada.cerrar_los_demas: bool   Apertura::Abierta { cerrados: u32 }
Ajustes.contacto: Option<Celular>
```

**Ojo: esto compila y dice mentira.**
- Mirar el código antes de cifrar no basta: vale el `DELETE … RETURNING` con el candado.
- `por_que_se_cerro` pide que la persona siga activa: `numero_liberado` nunca se diría.
- `NumeroLargo` sigue bloqueado si no se borra en la misma transacción.
- `CodigoDePin` y `PinConCodigo`, sin `Debug`.
- `recibir_cuerpo` da 400 a todo POST o PUT sin cuerpo, y las dos rutas nuevas del panel no llevan. Que deje pasar el vacío: donde hace falta, `Json` da el mismo 400.
- `irSinVuelta` olvida los recados: el aviso de «Inicio» se deja después.

## Qué supone de la 020

Que está cerrada: `Administra`, `bitacora_admin`, `en_turno_del_panel`, `en_el_panel`, `no-store`, «Bodega» y la regla de ESLint. No hay que cambiarla antes. La 021 le agrega un 409 a `panel_activar`, dos botones, «Sin celular» donde hoy sale solo el plan, y los pedidos sin cuerpo. La tarea que corre en ese turno solo falla con un error de la base: un 409 o un 429 se devuelve adentro, como en `activar`.

## Pantallas

App, a 390 × 844; con ▫, también a 360 × 640:

- **43 Olvidé mi PIN**, 4: con WhatsApp ▫; sin contacto; «Mi número ya tiene cuenta».
- **44 Crear mi PIN nuevo**, 4: vacía ▫; código errado; sin respuesta.
- **20d Ingreso** al que sacaron, 3: opción apagada ▫; encendida.
- **02l Inicio**, 2: PIN nuevo; cerramos 2 celulares.
- **19b Registro** con el 409, 1. **22c Cambiar mi PIN** con «¿Olvidaste tu PIN?», 1.

Panel:

- **41b Bodega**, 3: con los botones ▫; liberada.
- **45 Olvidó su PIN**, 5: por comprobar ▫; creado ▫ y a 1280 × 800.
- **46 Liberar**, 2: la pregunta ▫.

## Decisiones y alternativas descartadas

- **ADR 0015**.
- **`GET /v1/ayuda`** y no una variable de la app: el número se cambia sin instalarla otra vez.
- **Que «Ingreso» muestre siempre la opción de cerrar**: estorba a quien no la necesita.
- **Avisar en el panel si el código se usó**: la persona lo cuenta.
- **Sin dependencias nuevas.** Android deja capturar la pantalla del código: usado, ya no sirve.

## Listo para lo que sigue

- **022**: estas rutas no miran la suscripción; en «Solo ver» también se restablece.
- **023**: el dueño crea el código de su vendedor con la misma tabla. «Olvidé mi PIN» le dirá que se lo pida a su dueño. `cerrar_los_demas` ya ignora a un vendedor.
- **027**: las bodegas sin dueño son las primeras por borrar.
- **Publicación**: poner el contacto; el servidor va antes que la app.

## Riesgos

- Ladrón con el celular desbloqueado y su WhatsApp: ADR 0015. El nombre de la bodega no lo frena; «cuándo la registró», algo.
- Alguien libera su propio número para otros 15 días gratis: lo ve el administrador.
- Los datos de una bodega liberada por error quedan sin quien los vea.
- El mensaje queda en el portapapeles y en WhatsApp: vence, y usado no sirve.
- Con 100 000 sesiones, usar un código toma 3 segundos, como cambiar el PIN hoy; con 11 000, un año de 30 al día, 0.2.

## Checklist de la fábrica

- [x] ¿Acceso nuevo? CA-2, CA-4, CA-13. ¿Sin internet? Lo dice. ¿Dinero? No.
- [x] ¿Espera algo de afuera? La base: 503 en 3 s. ¿Texto de una persona? Ninguno guardado.
- [x] ¿Secretos? CA-14 y CA-20. ¿Enlaces? CA-19.
- [x] ¿Qué crece? Un código por persona; bitácora con tope de 20. Un error, solo intentos, como hoy.
- [x] ¿Versión anterior? CA-9 y CA-16. ¿Función con permisos propios? Ninguna.
- [x] ¿Dos programas leen el mismo dato? El código, el celular, el vencimiento y el contacto: `valores.md`, «Un dato, dos programas».
- [x] ¿Dato que cambia mientras tanto? El pago y el dueño, con el candado: CA-11. ¿Algo al lado de un nombre? No.
