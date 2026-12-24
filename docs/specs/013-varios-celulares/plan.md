# 013 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/src/` | `celulares.rs`, nuevo; `acceso.rs`: `modelo` y `cerrar`; `errores.rs`: 2 códigos (en el esqueleto) |
| `api/crates/dominio/src/celulares.rs` | `Plan` y `Modelo` (firmas en el esqueleto) |
| `api/crates/datos/` | `migrations/0011_celulares.sql` (en el esqueleto); `src/celulares.rs`, nuevo; `src/acceso.rs`: entrar, cambiar el PIN y anotar el uso |
| `api/crates/servidor/src/` | `celulares.rs`, nuevo; `acceso.rs` (ya pasa el modelo y el tope, en el esqueleto); `sesion.rs` y `fallo.rs`: el mensaje del cierre |
| `cliente/src/acceso.ts` | Los códigos, dos funciones y `celulares` en el rechazo |
| `app/src/acceso/` | `modelo.ts`, `celulares.ts`, `useCelulares.ts` y `TopeDeCelulares.tsx`, nuevos; `navegacion.ts`; un icono en `Iconos.tsx`; `Fondo.tsx`, si hace falta para volver arriba |
| `app/src/productos/` | Quien llama a `cerradaPorElServidor` le pasa el mensaje: `useCatalogo.ts`, `useCosto.ts`, `Formulario.tsx` y `Hoja.tsx`; `recados.ts`: `cierre` |
| `app/src/app/` | `celulares.tsx`, nueva; `ajustes`, `ingreso`, `registro` y `cambiar-pin` |

`app/src/{clientes,ventas,mensajes}/` no cambian: la 010 y la 011 avisan con `perderSesion`, que ya lleva el mensaje hasta `useCatalogo`.

Las pruebas viejas que cambian están al final de `tasks.md`.

## Contratos

`contrato/esqueleto.patch` está hecho sobre `114978d` y se aplica con `git apply --3way`. Compila, y su OpenAPI es idéntico a `contrato/openapi.json`. Rutas nuevas: `ver_celulares` y `cerrar_celular`.

```ts
// cliente/src/acceso.ts
verCelulares(url, token): Promise<Resultado<CelularesAbiertos>>
cerrarCelular(url, token, id): Promise<Resultado<CelularesAbiertos>>
// en Resultado, `rechazado`: celulares?: CelularAbierto[]        // solo con `tope_de_celulares`; mal formada, []
// app/src/acceso/modelo.ts
modeloDelCelular(): string | undefined
// app/src/acceso/celulares.ts · puras
nombreDe(celular: CelularAbierto): string
cuandoSeUso(celular: CelularAbierto): string                       // «Se usó el 20 de diciembre, 4:40 p. m.»
cuandoEntro(celular: CelularAbierto): string                       // «Entró el 2 de diciembre»
// app/src/acceso/useCelulares.ts
useCelulares(sesion: SesionAbierta | null): {
  lista: CelularesAbiertos | null; fallo: string | null; reintentar(): void
  cerrar(id: string): Promise<{ estado: 'cerrado' } | { estado: 'no_existe' | 'fallo'; mensaje: string } | { estado: 'cerrada' }>
}
// app/src/acceso/navegacion.ts
cerradaPorElServidor(router, token: string, mensaje: string)       // obligatorio: sin él no compila
irPorCierre(router, mensaje: string): void                         // a «Ingreso», y deja el recado; la usa también «Salir»
// app/src/productos/recados.ts · en Recados
cierre?: string                                                    // «Ingreso» lo lee con useRecado; sin él, el texto de siempre
```

- La lista se pide al abrir la pantalla, al volver a ella y cuando vuelve internet. Al cerrar, vale la de la respuesta.
- Con `sesion_cerrada`, `useCelulares` llama a `perderSesion` y contesta `cerrada`: la pantalla no hace nada más.
- Dos toques hacen un solo pedido. Una respuesta de otra sesión se descarta.

**Ojo: esto compila y dice mentira.**
- En el esqueleto, `abrir_sesion` entra siempre: ni tope, ni modelo, ni cierre. Lo prueban CA-1 a CA-5.
- Si `con_candado` no va primero en `cambiar_pin`, nada se queja hasta que dos pedidos se traban: CA-8.
- `mensaje` se puede llenar con un texto propio. CA-23 lo prueba con uno que solo el servidor simulado conoce.
- `irSinVuelta` olvida los recados: el del cierre se deja **después**, o «Ingreso» dice siempre el texto de siempre.

## Pantallas

Dibujadas en `docs/diseno`, por revisar por el usuario: 18e (2), 32 (8), 33 (5) y 20b. Todo texto está en `valores.md`; si difiere del dibujo, vale el de ahí.

**Ajustes** (18e): una fila nueva después de «Cambiar mi PIN», con un icono de celular dibujado como los demás. Estados: normal; sin internet.

**Celulares con tu cuenta** (32, `/celulares`)
- «Volver» y el título. Debajo, en una línea, cuántos hay; con la lista llena, su segunda frase.
- Una tarjeta con una fila por celular: icono, nombre en hasta dos renglones y debajo, en gris, «Se usó…» y «Entró…». A la derecha, «Cerrar», de 48 de alto, con borde y texto rojo. La primera fila es este celular, con «Este celular» en verde y sin botón.
- Con lector: «Redmi 23053RN02A, se usó ayer, 6:15 p. m.»; el botón, «Cerrar Redmi 23053RN02A».
- **La pregunta** es una hoja sobre la lista, como en 26: el título, las dos frases, «Sí, cerrar» con borde rojo y debajo «No», verde y lleno. «Sí, cerrar» no responde en sus primeros 600 milisegundos.
- **Al terminar**: la fila se va y sale arriba una tarjeta con el visto verde, el aviso y «Cambiar mi PIN». La pantalla sube sola: quien cerró la quinta fila en un celular bajo tiene que verla. Lo mismo con el mensaje del 404.
- Estados: tres abiertos; llena, con uno sin nombre, y **a 360×640**; solo este; tope de 1; la pregunta; recién cerrado; sin internet. **Sin dibujo**, y también a 360×640: sin internet y sin lista; cargando y «Probar de nuevo»; 404; la pregunta con su error; llena y sin internet.

**Ya no entran más celulares** (33, reemplaza al formulario en `/ingreso`, como 21)
- «Ingresar» y Volver, que regresa al formulario con el celular escrito y el PIN vacío. Sin dibujo grande: la lista tiene que caber.
- Título, frase y las filas, sin «Cerrar»: cada una es una opción que se marca con un círculo. Ninguna viene marcada.
- Fijo abajo, el botón. Encima, el aviso si hay.
- Estados: nada elegido, también **a 360×640**; uno elegido; llegó otra lista; lista vacía, con el dibujo de 21. **Sin dibujo**: a 360×640, con el aviso encima del botón y con la lista vacía.

**Ingreso** (20b): el aviso de siempre, con el texto nuevo. Estados: uno, «Entraron con tu cuenta…».

## Decisiones y alternativas descartadas

- **El candado de la bodega**, como dice el ADR 0008, y no uno aparte: cambiar el plan (020) bloquea la misma fila, así que un ingreso nunca ve el plan a medias. `mb_plataforma` necesita poder cambiar una columna de `bodegas` para bloquearla; `version` es la que menos dice.
- **`FOR NO KEY UPDATE`** y no `FOR UPDATE`: este chocaría con cada fila que apunta a la bodega, la bitácora entre ellas.
- **`cerrar` va en el ingreso** y no en una ruta aparte sin sesión: el PIN se comprueba una vez y todo pasa junto o no pasa.
- **`id` es una sesión** y no el `dispositivo`: quien lo leyera podría hacerse pasar por ese celular ante el tope.
- **Un tope de 5 en la base**, con un disparador: no. Lo cuida el candado, y una regla ahí obligaría a repetir el plan en dos lugares.
- **Preguntar antes de cerrar el otro en Básico**: no. S4 ya lo decidió, y el cerrado lo explica.

## Lo que enseñó la sonda (PostgreSQL 16)

Dos prototipos, ya descartados: el primero sobre `652bbbe`; el segundo, con las mismas reglas, sobre `114978d`.

- Con uno abierto, ocho a la vez: entraron 4. Ocho con el mismo `cerrar`: entró 1. En Básico, 100 rondas de dos a la vez: siempre quedó uno.
- 200 rondas de A cierra a B, B cierra a A y otro que entra, la mitad con un cambio de PIN: siempre se cerró uno solo y no hubo trabas.
- 1 500 bodegas al azar, 90 000 operaciones de una en una y otras a la vez, contra una segunda implementación en memoria: listas, motivos, bitácora y tope, iguales; ningún error de la base, y ningún dueño afuera, tampoco las 49 veces que entró habiendo seis.
- **La cuenta mira cuántos había**, y no solo si pasan de 5. Con la primera regla, si alguna vez hay seis, el dueño no entraba ni eligiendo uno. Puede haberlos si alguien vuelve a estar activo con sesiones sin cerrar: es de la 023, abajo.
- Con 100 000 sesiones cerradas: ver, 2 ms; abrir y cerrar, 4 ms.
- La suite de Rust entera pasó, menos las 28 de `tasks.md`; con la cuenta corregida se repitieron solo las de acceso. La de la app, con lo de F1 y la fila de Ajustes, pasó menos una.
- `Brand` y `Model` ya vienen en `Platform.constants` de React Native: no hace falta otra dependencia.
- Con el esqueleto solo, clippy está limpio en los cuatro crates, y en las pruebas de tres. **Las de `datos` no compilan hasta T1**: `Alta` y 16 llamadas a `abrir_sesion`.

## Tamaño y corte

Unas 150 líneas de servidor, una pantalla y un estado de «Ingreso». Si se alarga, el corte es el mensaje de por qué se cerró. Mutantes: unos 35.

## Listo para lo que sigue

- **014**: `cerrada_en` y `motivo_cierre` dicen desde cuándo contar los 3 días. Un celular cerrado prueba quién era con su token. Al aceptarle la cola, la frase «Si le faltan ventas por enviar…» cambia.
- **020**: activar Básico cierra todos menos el último celular del dueño, en la misma transacción que cambia el plan. `mb_plataforma` necesita permiso para `plan` y `pago_hasta`.
- **021**: restablecer un PIN toma el candado, cierra todo y quita `conocido`.
- **022**: el tope sale de `Plan`.
- **023**: quitar a alguien cierra sus sesiones en la misma transacción, o al reactivarlo reviven. La lista dice de quién es cada celular, y en Básico un vendedor no debe sacar al dueño. Quitar a uno, o cambiarle el rol, toma el candado, y `cerrar_celular` vuelve a mirar el rol con él.
- **024**: `celular_cerrado` lleva una sesión en `objeto`: su modelo se busca ahí.

## Riesgos

- Una app alterada puede copiar el `dispositivo` de otra y las dos cuentan como una. Es usar el plan de más, no ver datos ajenos: igual hace falta el PIN. Las dos se cierran juntas.
- Quien tiene en la mano un celular abierto del dueño puede cerrar los otros. Vuelven a entrar con el PIN.
- Un celular robado que no se conecta sigue mostrando nombres y deudas. La pregunta lo dice; el remedio es la clave de la pantalla.
- Quien ya sabe el PIN entra aunque la bodega esté llena, cerrando uno. El remedio es cambiarlo.
- Borrar la app y volver a instalarla cuenta como otro celular hasta que se cierre el viejo, o 90 días.
- En Android, el modelo a veces es un código que nadie reconoce. Ayudan el último uso y cuándo entró.

## Checklist de la fábrica

- [x] ¿Acceso nuevo a datos de bodegas? Sí, dos rutas y `cerrar`: CA-5, CA-7 y CA-14.
- [x] ¿Sin internet? No funciona y lo dice antes: CA-20.
- [x] ¿Dinero? No.
- [x] ¿Espera algo de afuera? Base y candado: 503 en 3 s, CA-15. App: 10 s por pedido.
- [x] ¿Texto de una persona? El modelo, que puede venir alterado: CA-11.
- [x] ¿Secretos? Token y PIN: CA-16, CA-21 y CA-24.
- [x] ¿Datos en la dirección? Solo el `id` de un celular, hacia el servidor: CA-24.
- [x] ¿Qué crece? Las sesiones, con su tope de 30 al día por persona. Una escritura cada 10 minutos por celular. Un 409, nada.
- [x] ¿Quien viene de la versión anterior? CA-15 y CA-25.
- [x] ¿Función con permisos propios? Ninguna.
- [x] ¿Alguien escribe mirando un dato que puede cambiar? El tope, el plan y la sesión de quien cierra: todo con el candado, CA-2, CA-3 y CA-8.
