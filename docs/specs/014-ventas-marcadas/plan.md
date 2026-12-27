# 014 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/src/marcadas.rs` | Tipos de la lista y de la revisión (en el esqueleto) |
| `api/crates/dominio/src/horas.rs` | Hora que vale, tolerancia y plazo (firmas en el esqueleto) |
| `api/crates/datos/` | `migrations/0012_marcadas.sql` (en el esqueleto); `src/entregas.rs` y `src/marcadas.rs`, nuevos; `src/ventas.rs`: usar `momento` y las marcas |
| `api/crates/servidor/src/` | `marcadas.rs`, nuevo; `ventas.rs` y `sesion.rs`: quién envía, con el mensaje de la 013 si no sirve; `hechas.rs`: compartir cómo se arma `VentaDeLista`; `fallo.rs`, en el esqueleto |
| `cliente/src/acceso.ts` | Dos funciones, el código desconocido y el fiado sin `cliente` |
| `app/src/acceso/` | `sesion.ts`: la bodega en `pases`; `celulares.ts`: la frase de la pregunta |
| `app/src/ventas/` | `entrega.ts`, `useEntrega.ts`, `marcadas.ts`, `useMarcadas.ts`, `PorRevisar.tsx`, `TarjetaEntrega.tsx` y `VentasDelCelular.tsx`, nuevos; `ventas.ts`, `textos.ts` |
| `app/src/app/` | `marcadas.tsx`, nueva; `ingreso`, `por-enviar`, `inicio`, `ventas/index` |

## Contratos

`contrato/esqueleto.patch` se aplica con `git apply --3way`. Su OpenAPI, completo y sobre `c47030a`, es `contrato/openapi.json`. Rutas nuevas: `ver_ventas_marcadas` y `revisar_ventas_marcadas`.

```ts
// cliente/src/acceso.ts
ventasMarcadas(url, token, despuesDe?: string): Promise<Resultado<VentasMarcadas>>
revisarMarcadas(url, token, hasta: number): Promise<Resultado<Revisadas>>
// app/src/acceso/sesion.ts
pasesConBodega(): Promise<{ bodega: string; token: string }[]>   // del más nuevo al más antiguo
// app/src/ventas/entrega.ts · nunca lanza
type Entrega = { estado: 'enviando' | 'esperando' | 'al_entrar' | 'listo'; faltan: number; entregadas: number }
abrirEntrega(): Promise<void>;  cerrarEntrega(): void            // sin sesión; llena las mismas `Ventas`
// app/src/ventas/useEntrega.ts
useEntrega(): Entrega | null                                     // null: no hay nada que decir
// app/src/ventas/useMarcadas.ts
useMarcadas(): { ventas: VentaMarcada[]; nuevas: number; estado: 'cargando' | 'lista' | 'sin_conexion' | 'solo_dueno'
  mensaje: string | null; hayMas: boolean; masFallo: boolean; traerMas(): void; refrescar(): void
  revisar(): Promise<{ estado: 'listo' } | { estado: 'sin_respuesta' } | { estado: 'fallo'; mensaje: string }> }
// app/src/ventas/textos.ts
porQue(marcada: VentaMarcada): string[]                          // un texto por motivo
```

- `entrega.ts` usa el envío de `ventas.ts`; no se escribe otro. `verVentas()` da la cola y las no aceptadas también sin sesión, y nunca la venta a medias.
- `revisar` envía el `hasta` de la primera página que se veía un segundo antes.
- Una respuesta de otra sesión se descarta.

**Ojo: esto compila y dice mentira.**
- En el esqueleto, `Venta.momento` va en `None` y nadie lo mira: la hora sigue limitada a la creación de la bodega, y un token cerrado recibe 401. Lo prueban CA-1 a CA-7.
- Con el token cerrado hay que vaciar `productos` **y** `cliente`. El compilador no avisa del segundo: CA-5 fía.
- `Sesion` guarda en el pedido lo que dijo la base, y para ella un token cerrado no sirve. Quien entrega se busca aparte, solo en la ruta de vender.
- Revisar es una escritura: va `en_su_turno`. Quién envía y quién vendió se leen antes de la fila.
- Al abrir `ventas.db`, la app borra la venta a medias y la última de otra bodega: la entrega no puede.
- Un `guardarEnCatalogo` sin productos igual pide las listas. Con el token cerrado es lo que lleva a «Ingreso»: no se quita.
- «Ventas por enviar» se queda si se abrió sin sesión. Si la sesión se cierra con ella a la vista, va a «Ingreso», como las demás.

## Pantallas

Con el estilo de 02e, 20b, 24 y 25. Las dibuja otra persona antes de F2, «por revisar por el usuario», con el número que siga libre. Todo texto está en `valores.md`, «Textos en la app».

**Ventas por revisar** (nueva, `/marcadas`)
- «Volver» y el título. Partes «Nuevas» y «Ya las revisaste», cada una solo si tiene.
- Una tarjeta por venta. Arriba, la fila de «Ventas» (25): «Leche Gloria 400 g y 3 más», debajo «hoy, 10:42 a. m. · Efectivo», a la derecha «S/ 17.00» y «›». Después de una línea, un párrafo por motivo, de 15, con un punto ámbar delante; en las revisadas, gris. Toda la tarjeta se toca y abre «Venta». Una anulada, como en 25: tachada y «Anulada».
- Con lector: «Venta por revisar, S/ 17.00, hoy, 10:42 a. m.» y los motivos.
- Fijo abajo, el botón verde; encima, el aviso si hay. Sin nuevas, no sale.
- Estados: tres nuevas y una revisada, con un motivo distinto cada una; una con dos motivos y varios productos; ninguna; sin internet, con lista; **y a 360×640** la primera. Cargando y sin internet sin lista, como en 25, sin dibujo.

**Inicio** (02e): una nota que se toca, con «›», debajo de la de no aceptadas y del mismo tamaño, en ámbar. Estado: tres nuevas.

**Ventas** (25): una fila bajo la suma, con el mismo icono y «›». Estados: con nuevas; ya revisadas.

**Ingreso** (20b): entre el aviso de por qué se cerró y las casillas, una tarjeta con la nube y su texto. Reemplaza al dibujo y al saludo: el botón tiene que verse **a 360×640**. La de no aceptadas va en rojo y se toca. Estados: enviando; sin conexión con el aviso «Entraron con tu cuenta…»; al entrar; listo; una no aceptada.

**Bienvenida** (01b, nueva: 01c): si hay algo que decir de las ventas de este celular, va en el lugar del dibujo de la canasta, 16 debajo de «Empezar» y «Ya tengo cuenta», de borde a borde y con las mismas piezas que «Ingreso». «Vende aunque se vaya el internet» sigue al final. Todo va en la misma columna, nada flota: a 360×640 los dos botones y la tarjeta se ven sin desplazar, y si no cabe lo demás, se desplaza. Mientras no haya nada que decir, la canasta. Estados: sin conexión; **a 360×640**, al entrar con una no aceptada.

**Ventas por enviar** (24): sin sesión, igual, y «Volver» regresa a «Ingreso». Estado nuevo: la que ya estaba en las cuentas, en gris y no en rojo.

## Decisiones y alternativas descartadas

- **La sesión en que se vendió la busca el servidor, por celular y hora.** Que la app guardara un token por venta obligaría a conservar varios y a mandar uno de más; y las ventas que ya están en cola no lo tienen.
- **La misma ruta para el token cerrado**, y no una de entregas: la app sin actualizar también entrega.
- **La hora se calcula en `dominio`** y ya no en la consulta: son dos reglas con borde, y así se prueban sin base.
- **Lo que hace falta de `sesiones` se lee antes del candado**, con `mb_plataforma`. Si la cierran mientras la venta hace fila, se hizo antes del cierre: entra sin marca, y es verdad.
- **`revisadas_hasta` en `bodegas`** y no una fila por venta: una `version` alcanza, porque lo que llega después siempre lleva una mayor.
- **Un código `fuera_de_plazo`**: descartado. La app sin actualizar la enviaría para siempre.
- **Rechazar o marcar lo vendido tras 3 días sin conexión con la sesión abierta**: descartado. Es de la bodega y ocurrió.

## Lo que enseñó la sonda (PostgreSQL 16)

Un prototipo del servidor entero y de la app sin sus dibujos, ya descartado, sobre `c47030a` (013 cerrada):

- «Tras un cierre» salió fila por fila por la ruta, con cuatro motivos; las otras rutas, 401; con el PIN cambiado, 401. Un fiado con el token cerrado sube la deuda y no trae `cliente`.
- **Con «la última sesión que empezó antes», como decía esta spec, un ingreso descartado (013) rechazaba con 422 una venta buena.** Con la regla nueva entra a nombre de quien la hizo.
- 20 ventas en la fila y el cierre detrás: entran las 20, sin marca.
- Con 200 000 ventas, 20 000 marcadas y 50 000 sesiones cerradas en un celular: listar, 8 a 31 ms; vender una de otra sesión, 57 a 81; revisar, 5 a 7. Una página de una línea por venta, 6 KB.
- Leer la hora de inicio de la sesión con `floor` deja ventas una fracción de milisegundo antes de ella. Hay que subir al milisegundo.
- **En las pruebas viejas, casi todo lo que falló fue el montaje**: siembran la sesión y el conteo «ahora» y venden «hace 10 minutos». Está en `tasks.md`.
- La comprobación de `llego_tras_contar` en «Siempre cuadra» parte de los conteos, que son pocos. Partiendo de cada venta, con 200 000 pasa de 5 segundos.

**Dónde puede chocar el esqueleto**: calza con `c47030a` y con todo lo que siga sin cambiar `api/`. La migración es la 0012. En `fallo.rs`, `mensaje` va al lado de `cierre`, que también cambia solo el texto. `mover_deuda` y la 0009 a la 0011 no se tocan.

## Lo que cambió el ataque (C1)

En `0012_marcadas.sql`, que todavía no se ha subido, al final. El esqueleto no la trae: manda esto.

```sql
-- Cuándo el dueño le quitó el acceso al celular de esa sesión. También en las que ya estaban cerradas:
-- si no, con el token de una salida anterior se entregaría sin marca.
ALTER TABLE sesiones ADD COLUMN apartada_en timestamptz;
GRANT UPDATE (apartada_en) ON sesiones TO mb_plataforma;
```

- `datos/src/celulares.rs`, `cerrar_dispositivo`: además de lo de hoy, siempre, `UPDATE sesiones SET apartada_en = now() WHERE bodega_id = $1 AND dispositivo = $2 AND apartada_en IS NULL`. La bitácora sigue contando solo las que cerró el primero.
- `datos/src/entregas.rs`, `entrega`: `apartado` es `coalesce(s.apartada_en, CASE WHEN s.motivo_cierre IN ('cerrado_por_el_dueno', 'retirado') OR NOT u.activo THEN s.cerrada_en END)`.
- `quien_vendio`: la regla 3, después de leer la fila. `situar` no cambia.
- `datos/src/{ventas,marcadas}.rs`, `se_conto_despues` y `lineas_marcadas`: la hora del último conteo con `ORDER BY version DESC LIMIT 1`, y esa se compara. **No basta con buscar desde el más nuevo uno que cumpla**: medido con 20 ventas de 200 líneas y 8 000 conteos por producto, si la marca es por uno y los otros nueve se contaron antes, así toma 4.8 s; con el último, 17 ms.

Descartado: cambiar el motivo de las ya cerradas (borra por qué se cerraron, y diría que el acceso se quitó otro día); y la tolerancia de 5 minutos siempre (le quitaría sus últimas ventas a quien salió un minuto antes de que entre otra persona).

**En la app** (ocho hallazgos; las reglas están en `valores.md`):

| Dónde | Qué |
| --- | --- |
| `ventas/ventas.ts` | `bodegasPorEnviar(): Promise<string[] \| null>`, las que tienen ventas sin rechazo (`null`: no se pudo leer). `leerParaEntregar` lee toda la cola, primero las que tienen pase. `Ventas.deOtras: number`, contado al leer la de la sesión |
| `acceso/sesion.ts` | `guardarSesion` conserva los pases que diga `bodegasPorEnviar`. `pasesConBodega` no cambia; la entrega necesita además saber si no se pudieron leer |
| `ventas/entrega.ts` | `pasesSinSesion` distingue tres: hay sesión, no se pudo leer, y los pases, aunque sean ninguno. Solo el primero no abre el archivo; el segundo pone `ilegible` y se vuelve a probar |
| `ventas/entrega.ts`, `ventas/textos.ts` | `Entrega` suma `alEntrar: number`, cuántas de `faltan` no salen hasta volver a entrar. `estado` es `al_entrar` solo si son todas |
| `app/index.tsx`, `app/ingreso.tsx` | La bienvenida abre la entrega. Las dos muestran las mismas piezas: van en un solo componente de `ventas/`, no copiadas |
| `app/por-enviar.tsx`, `app/ajustes.tsx` | Decide `sesionGuardada` y no `leerSesion`. Lo de otra bodega |
| `ventas/marcadas.ts`, `useMarcadas.ts`, `app/marcadas.tsx` | El `hasta` de un segundo antes. `sin_respuesta` sin texto: lo arma la pantalla con las `nuevas` de ahora. Pedir al volver la señal pasa al hook, y la pantalla deja de tener el suyo |

Descartado: entregar lo de otra bodega con una sesión abierta. Metería dos tokens, dos colas y dos cierres en el envío de cada venta, para algo que sale solo al tocar «Salir».

## Lo que cambia la revisión (R1)

Tres problemas bajos de V1, en la app, y uno de R1, en `dominio`. Las reglas y los textos están en `valores.md`.

| Dónde | Qué |
| --- | --- |
| `ventas/marcadas.ts`, `recibir` | Lo que decide si la página en camino sirve es la última de la lista, no si hay ventas debajo |
| `app/por-enviar.tsx`, `ventas/textos.ts` | El texto de la tarjeta sale de `useEntrega()` (`faltan` y `alEntrar`) y no del toque. `textoDeEntrega` queda para «Ingreso» y la bienvenida |
| `ventas/ventas.ts` | Con el 401, las ventas de ese token dejan de estar `trabada` |
| `app/ajustes.tsx` | Los dos textos de la nube miran `deOtras` |
| `dominio/src/horas.rs`, `situar` | Mira el plazo solo si `al_enviar` no es menor que `al_vender`. La hora, las marcas y las firmas no cambian |

## Tamaño y corte

Unas 350 líneas de servidor, una pantalla y la entrega. Si se alarga, el corte es la revisión: sin ella la lista sirve y «Inicio» no avisa. Mutantes: unos 50.

## Listo para lo que sigue

- **015**: `dia` ya es confiable. Una marcada cuenta como las demás.
- **022**: el fin de la gracia entra a `situar` como otro cierre; vale el primero. Decide su frase y si «solo ver» recibe `productos`: esa sesión sigue abierta.
- **023**: retirar cierra las sesiones con motivo `retirado` y pone `apartada_en` en todas las de esa persona, también las ya cerradas: así siguen marcando si la reactivan, y con la hora buena. Una venta ya queda a nombre de quien la hizo en ese celular. Conviene guardar también quién la entregó: una app alterada puede elegir la hora de otro.
- **024**: `ventas.dispositivo` y `sesiones.modelo` dicen de qué celular vino una marcada.
- **026**: un fiado a un cliente oculto o anonimizado merece su marca: se agrega al `CHECK` y a `Motivo`.
- **Publicación**: un token cerrado escribe ventas hasta 90 días. Cuenta para el tope de escrituras por bodega.

## Riesgos

- **Aceptado**: quien roba un celular y toca «Salir» antes de que el dueño lo mire puede inventar ventas «de antes», sin marca, hasta 90 días. Hace falta una app alterada; con la sesión abierta ya podía hacer lo mismo y más; no ve nada de la bodega; y el dueño las ve en «Ventas» y las anula. Lo corta cambiar el PIN o, si es de un vendedor, retirarlo. Marcar todo lo que llega tras «Salir» marcaría lo normal. En Básico pasa sin tocar «Salir»: al entrar en otro, el celular perdido se cierra por `otro_celular`, que no marca. El remedio es el mismo.
- **Aceptado** (R1): un celular más de 3 días adelantado que corrige su hora y tarda en enviar hasta que la hora real alcanza la falsa. Para entonces `reloj` ya no es menor que `hora` y, con la sesión cerrada, da 422. El servidor no puede distinguirlo de una venta hecha fuera de plazo. Queda a la vista para el cuaderno.
- Si a un celular le cerraron la sesión sin señal, siguió vendiendo, y otra persona entra en él menos de 5 minutos después de una venta que no alcanzó a entregarse, esa queda a nombre de quien entró, a la hora del ingreso (también si ya es otro día) y sin marca. Casi nunca: «Ingreso» la entrega antes.
- Quien tiene un celular robado puede inventar ventas y fiados hasta 3 días después del cierre. Quedan marcados y se anulan; cambiar el PIN lo corta.
- Un celular prendido con una fecha vieja que cae justo entre dos sesiones suyas ve rechazada una venta real. Queda a la vista para el cuaderno.
- Con `reloj` menor que `hora` no hay plazo (R1). Quien altere la app puede usarlo, y no gana nada: con un token cerrado ya podía declarar una hora de antes del cierre, sin plazo y a veces sin marca. Así la venta va siempre marcada y con la hora en que llega. Cambiar el PIN lo corta igual.
- Si nadie vuelve a abrir la app en el celular cerrado, sus ventas no salen. Tampoco las de otra bodega mientras haya una sesión abierta: «Ajustes» y «Ventas por enviar» lo dicen.

## Checklist de la fábrica

- [x] ¿Acceso nuevo a datos de bodegas? Sí, dos rutas y el token cerrado: CA-5 a CA-7 y CA-12.
- [x] ¿Sin internet? Revisar lo pide y lo dice: CA-23. La entrega espera y lo dice: CA-16.
- [x] ¿Dinero? Solo se copia lo guardado. CO-09 y CO-10.
- [x] ¿Espera algo de afuera? Base: 503 en 3 s, CA-14. App: 10 s por pedido.
- [x] ¿Texto de una persona? Ninguno nuevo.
- [x] ¿Secretos? El token cerrado sigue en el almacén seguro, donde ya estaba: CA-25.
- [x] ¿Datos en la dirección? Un identificador de venta, hacia el servidor.
- [x] ¿Qué crece? Nada nuevo: una columna por venta y un número por bodega.
- [x] ¿Quien viene de la versión anterior? CA-15 y CA-26. Con el servidor nuevo, una app de la 013 entrega lo que alcance antes de ir a «Ingreso»; un fiado así puede quedar por enviar hasta que vuelva a entrar.
- [x] ¿Función con permisos propios? Ninguna.
- [x] ¿Alguien escribe mirando un dato que puede cambiar? Revisar dice hasta dónde vio: CA-11.
