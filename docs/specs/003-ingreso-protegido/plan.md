# 003 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/src/` | `pase`, `CambioPin`, 5 códigos y `espera_segundos` (en el esqueleto) |
| `api/crates/datos/` | `migrations/0003_ingreso_protegido.sql` (en el esqueleto), `src/acceso.rs`; nuevos `src/intentos.rs` y `src/bitacora.rs` |
| `api/crates/servidor/src/` | `acceso.rs`, `fallo.rs`, `pines.rs`; nuevos `conexion.rs` e `intentos.rs`. `main.rs` ya pasa la dirección y lee el proxy (en el esqueleto) |
| `cliente/src/acceso.ts` | `cambiarPin` y `esperaSegundos` |
| `app/src/app/` | `ajustes.tsx`, `cambiar-pin.tsx`; cambian `ingreso`, `registro` y `productos` |

## Contratos

`contrato/esqueleto.patch` se aplica con `git apply` sobre `7ba6ecc` o posterior. Su OpenAPI es igual a `contrato/openapi.json`. Ruta nueva: `PUT /v1/pin`, `cambiar_pin`: 204, 400, 401, 403, 422, 429, 503.

```ts
| { estado: 'rechazado'; codigo: CodigoError; mensaje: string; esperaSegundos?: number }
cambiarPin(url: string, token: string, cambio: CambioPin): Promise<Resultado<null>>
```

## Orden de un ingreso

1. Validar. Ver si el celular es conocido; la consulta se hace tenga o no cuenta el número.
2. Tomar la fila de la conexión y después la de esa persona (conocido) o número (desconocido), en memoria. Siempre en ese orden. Sin ella, 8 aciertos a la vez darían 429.
3. Contar el intento en la base. Lleno: 429, sin tocar Argon2.
4. Tomar turno y comparar. Acierto: devolver el intento y contar en «Ingresos».
5. `abrir_sesion` solo guarda si la persona sigue activa y su `pin_hash` es el comparado (`INSERT … SELECT … FOR SHARE`). Si no, 401 `credenciales_invalidas`.

`cambiar_pin` hace en una transacción: PIN, cierre de las otras sesiones, `conocido` y bitácora. El PIN va primero: bloquea la fila contra el paso 5.

## La bitácora para las specs siguientes

Una acción nueva es una variante de `Accion` y una llamada a `Escritura::anotar` antes de `confirmar`. Precios y stock van en `antes` y `despues`; el producto o la venta, en `objeto`; varios campos, varias filas. No hay columna de texto libre: un nombre no cabe. Los nombres se buscan al mostrarla (024).

## Pantallas

Con el estilo de P18, 19 y 20. Las dibuja otra persona antes de F1, marcadas «por revisar por el usuario».

**21 Celular bloqueado** (reemplaza al formulario en `/ingreso`)
- Encabezado «Ingresar» y Volver (a la bienvenida). Imagen `celular`.
- Título «Espera un momento». Texto: el `mensaje`. Destacado: «Podrás probar otra vez en 15 minutos.», que se actualiza solo.
- Tarjeta: «¿Usas la app en otro celular? Desde ese puedes entrar.»
- Tarjeta «¿Olvidaste tu PIN?», igual que en 20.
- Al terminar la espera: «Ya puedes probar otra vez.» y botón «Probar de nuevo», que vuelve al formulario con el celular escrito y el PIN vacío. Antes no hay botón.

**22 Cambiar PIN** (`/cambiar-pin`)
- Encabezado «Cambiar mi PIN» y Volver (a Ajustes).
- Casillas «Tu PIN de ahora», «Tu PIN nuevo», «Repite tu PIN nuevo». Ayuda: «No uses 123456, tu número ni números repetidos.»
- Nota: «Tus otros celulares tendrán que entrar con el PIN nuevo.» Botón «Cambiar mi PIN».
- Estados: enviando (botón ocupado); avisos, sin borrar lo escrito: «Los dos PIN nuevos no son iguales.», el del servidor, o con la espera. Un 403 vacía solo el PIN de ahora.
- Sin conexión: «No hay conexión con el servidor. Si al probar de nuevo dice que ese no es tu PIN de ahora, tu PIN ya cambió: usa el nuevo.»
- Con 204 vuelve a Ajustes con el aviso verde «Listo. Tu PIN cambió.»
- Si la persona vuelve atrás antes de la respuesta, Ajustes dice el resultado, bueno o malo: al instante si está a la vista, o al abrirse. No pasa a otra cuenta.
- Con `no_disponible`, el mismo texto que sin conexión: el PIN pudo cambiar.

**18 Ajustes** (`/ajustes`; se entra con «Ajustes», que reemplaza a «Salir» en la lista)
- Encabezado «Ajustes» y Volver (a la lista). Sin barra inferior.
- Tarjeta de color, icono de nube: «Tus datos están guardados en internet» y «Si pierdes o cambias tu celular, entra con tu número y tu PIN.» Sin botón.
- Filas: `tienda`, nombre de la bodega, «Nombre de tu bodega» (no se toca, sin flecha). Candado, «Cambiar mi PIN», «Te pedirá el PIN de ahora», con flecha. «Salir», «Para volver necesitas tu celular y tu PIN».
- Nota: «La app se abre sin pedir tu PIN. Ponle clave a la pantalla de tu celular.»
- «Salir» se comporta como en la 002: ocupado, avisa si falla y no sale. Ajustes abre sin internet.
- No van aún: copia, restaurar, país, nombres automáticos, etiquetas, descargar.

## Decisiones y alternativas descartadas

- **Token anterior como prueba**, no un secreto nuevo: si se pierde una respuesta, el que ya tenía sigue sirviendo.
- **Lista de horas por fila**, no contador con ventana fija, que aceptaría hasta 59 errores en una hora.
- **Un solo proxy, por dirección exacta.** Creer la cabecera sin mirar quién la envía deja falsificarla.
- **Huellas en `intentos_ingreso`**: sería otra lista de celulares y direcciones de personas.

## Lo que enseñó la sonda (PostgreSQL 16)

- Un solo `INSERT … ON CONFLICT DO UPDATE … WHERE … RETURNING` cuenta bien: 50 a la vez, 5 aceptados. Sin fila devuelta, está lleno.
- Cambio e ingreso cruzados, en los dos órdenes: 0 sesiones abiertas con el PIN viejo.
- Borrar una bodega se lleva su bitácora pese al disparador; `TRUNCATE` en cascada falla.
- Con varios topes, contarlos en una transacción y siempre en el mismo orden: evita interbloqueos. `datos` ordena las claves por dentro, venga como venga la lista.

## Listo para lo que sigue

- 013: al cerrar un celular perdido, poner también `conocido = false`.
- 021: restablecer un PIN debe dejar en cero los topes de ese número, o el dueño no podrá usar el temporal.
- 023: retirar a alguien ya impide `abrir_sesion`.

## Riesgos

- Quien robe un celular conocido tiene 480 intentos al día: unos 1000 días para la mitad de los PIN. Se corta cambiando el PIN desde otro.
- Con un celular nuevo, un atacante que insista puede dejar fuera al dueño (ADR 0008): lo resuelve la 021.
- Diez registros falsos frenan los registros de esa dirección por 24 horas; se evita cambiando de wifi a datos.
- En Docker, todos los celulares parecen una conexión. El proxy real se prueba en la publicación.
- `intentos_ingreso` no se purga sola: va con el mantenimiento de la publicación.

## Checklist de la fábrica

- [x] ¿Acceso nuevo a datos de bodegas? Sí: `bitacora` y una ruta; CA-15 y prueba de aislamiento.
- [x] ¿Sin internet? Ajustes abre; cambiar el PIN avisa.
- [x] ¿Dinero? No.
- [x] ¿Espera algo de afuera? Turnos: 5 s, CA-10. Base: 503 en 3 s.
- [x] ¿Texto de una persona? Ninguno nuevo.
- [x] ¿Secretos? PIN, token y dirección: CA-15.
