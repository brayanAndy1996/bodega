# 010 · Resultados

## Escenarios reservados

5 escenarios escritos antes del código, en su rama. SHA-256 del archivo: `9815d9532196242c0e5d4ef0b3019059016c5e612ff414676eeec7e57e15f1cf`. Pasan los 5 tal como se escribieron, a la primera; ninguno se tocó. Ya están en `api/crates/servidor/tests/base_escenarios_010.rs`, y con ellos dentro `base_stock.rs`, que exige la comprobación de saldos a toda prueba con base, sigue en verde (25 de 25).

## Verificación

2026-12-24, sobre `b7f3266`. Verificó un tester que no escribió el código. `98d5d21`, posterior, solo cambia la comprobación de GitHub.

**32 de los 33 criterios se cumplen. CA-25 no del todo, por el problema 1.** Quedan tres problemas por corregir, ninguno de dinero, y **dos pruebas en rojo a propósito**, una por el 1 y otra por el 3.

| Corrida | Comando | Salida |
| --- | --- | --- |
| Rust | en `api/`: `scripts/con-postgres.sh cargo test --workspace --locked`, corrida por el orquestador | 770 pasan, 0 fallan |
| Reservados | en `api/`: `scripts/con-postgres.sh cargo test -p servidor --locked --test base_escenarios_010 --test base_stock` | 5 y 25 pasan, 0 fallan |
| Plazos de CA-15 | en `api/`: `scripts/con-postgres.sh cargo test -p servidor --locked --test base_fiados -- pesada` | 1 pasa, 0 fallan |
| App | en `app/`: `npx jest --maxWorkers=2`, corrida por el orquestador antes de las pruebas de abajo | 6458 pasan, 0 fallan |
| App, con las pruebas de abajo | en `app/`: `npx jest --maxWorkers=2 --coverage` | 6465 pasan, 2 fallan: las dos en rojo de «Problemas», 1 y 3 |
| Orden | `npm run lint` · `npm run tipos` · `infra/ci/generados.sh`, por el orquestador; `eslint` y `tsc` otra vez con las pruebas nuevas; `cargo clippy -p servidor --all-targets --locked -- -D warnings` y `cargo fmt --all --check` | Limpio |
| Mutantes de Rust | `infra/ci/mutantes.sh`, en GitHub, sobre `b7f3266` | 98 % (51 de 52). El que quedó, un `Debug` sin datos, ya tiene prueba |
| Todo con Docker | nivel 2, en GitHub | rust, js, base, reglas, generados y apk, verde. «extremo» falló en «Repetir el fiado» por la comprobación, que mandaba otra hora, no por el producto. Corregida en `98d5d21`: verde en `1dee9c9` |
| Pantallas contra el dibujo | `node fotos.cjs 390` y `360` | 104 de 105 y 103 de 103; la que falla es «Problemas», 2 |
| Fiar, red, salir, dos navegadores, enlaces | `node flujo.cjs 390` y `360` | Los 7 casos pasan en los dos tamaños |
| Actualizar desde la 009 | `node antes.cjs`: programa y app de `652bbbe`, y después los de hoy | 22, 0 fallan |

Los `.cjs` son guiones temporales, como en la 009: la app exportada para web contra el programa real y PostgreSQL 16 temporal, con Playwright. No quedan en el repositorio. Las primeras corridas tuvieron fallas del propio guion (un botón con otro nombre, el orden de la lista a 360×640, una dirección que no existía); se corrigieron y se repitió cada caso. La red se corta, da 503 o pierde la respuesta por celular: «se pierde» es que el servidor hace el trabajo y su respuesta no llega. El almacén seguro es `localStorage` y el lector de pantalla, el botón de atrás y la tiquetera no existen ahí: solo están en las pruebas.

«App real» son esos guiones; `ca_…`, pruebas de Rust; `.test.ts` y `.test.tsx`, de la app.

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 Vectores | `vectores.rs`, `calculo.test.ts`, `ca_01_ca_02_un_fiado_no_se_redondea` | Cumplido |
| CA-2 CO-06 | `ca_02_co_06_dos_fiados_a_carmen`, `ca_02_co_06_dos_fiados_suman_la_deuda`. App real: 12.50 y 17.00 son 29.50 en la base, y bajan 3 gaseosas y 5 panes | Cumplido |
| CA-3 Repetir | `ca_03_*` en `datos` y `servidor`. App real: con la respuesta perdida, una fila | Cumplido |
| CA-4 Dos celulares | `ca_04_*`. App real: dos navegadores fían a la vez, 12.50 pasa a 33.50 con dos filas más | Cumplido |
| CA-5 Atrasadas y otro total | `ca_05_una_atrasada_y_una_con_otro_total`, `ca_02_ca_05_la_tabla_de_lucia` | Cumplido |
| CA-6 Rechazos | `ca_06_*` en `datos` y `servidor`, `base_aislamiento.rs` | Cumplido |
| CA-7 Crear y corregir | `ca_07_*` en `dominio`, `datos` y `servidor`. App real: respuesta perdida, cortada y otra vez, un solo cliente | Cumplido |
| CA-8 Bajar cambios | `ca_08_*`. App real: la deuda que fía otro celular aparece antes de 30 segundos | Cumplido |
| CA-9 Páginas | `ca_09_*` | Cumplido |
| CA-10 La base sola | `ca_10_*`, `adversarial_permisos.rs` | Cumplido |
| CA-11 Siempre cuadra | Corre tras cada prueba con base; `ca_11_cada_descuadre_*`. App real: 0 descuadres | Cumplido |
| CA-12 No se anula | `ca_12_*`. App real: «Venta» no trae el botón | Cumplido |
| CA-13 Nadie delata | `ca_13_un_nombre_no_sale_de_su_tabla`, `ca_13_debug_*`. App real: ni el registro del servidor ni la bitácora dicen un nombre o un celular | Cumplido |
| CA-14 Vendedor y costos | `ca_14_*`, `costos.rs` | Cumplido |
| CA-15 Plazos y migrar | `pesada_ca_15_cinco_mil_clientes_y_doscientos_mil_fiados`, `ca_15_si_la_base_no_responde`, `ca_15_migrar_una_base_de_la_009`. App real: ninguna fila cambió en once tablas, dos de ellas vacías, y la app de la 009 sigue vendiendo | Cumplido |
| CA-16 Tres toques | App real: 3 toques. A 360×640 los cuatro medios, las dos personas, lo que deberá y el botón se ven y se tocan sin desplazar, también sin internet. `fiar.test.tsx` | Cumplido |
| CA-17 Nadie elegido, lista quieta | App real: botón apagado al empezar; con dos deudas nuevas que bajan, la lista no se mueve; dos iguales dicen «cel. termina en 666» y «sin celular». `fiar.test.tsx` | Cumplido |
| CA-18 Lo que debe y deberá | App real: «Ya debe S/ 12.50» y «Con esta deberá S/ 29.50» | Cumplido |
| CA-19 Buscar entre 5 000 | `clientes.test.ts`, `hoja-clientes.test.tsx`, `fiados.test.tsx` | Cumplido |
| CA-20 Cliente nuevo | App real: vuelve elegida y con la venta igual; un nombre repetido ofrece a esa persona. `desde-cobrar.test.tsx`, `formulario.test.tsx` | Cumplido |
| CA-21 Sin internet | App real: fía, dice «Deudas de ayer, 6:40 p. m.», y «+ Cliente nuevo» se enciende solo a los 5 segundos | Cumplido; ver «Problemas», 2 |
| CA-22 La deuda que se ve | App real: 12.50 pasa a 23.00 y no salta al entrar, tras un corte y un 503. `adversarial-fiar.test.ts`, `useClientes.test.ts` | Cumplido |
| CA-23 «Fiados» | App real: S/ 46.20, en su orden; sin internet, también | Cumplido |
| CA-24 «Cuenta» | App real: lo por enviar primero, abre la venta y vuelve. `cuenta.test.tsx`, `useCuenta.test.ts` | Cumplido |
| CA-25 Corregir | App real: se ve enseguida, también con un fiado trabado; el 409 deja lo escrito y guardar otra vez lo deja | **En parte**: «Problemas», 1 |
| CA-26 Al salir | App real, byte por byte en 8 archivos y el almacén: ni nombres ni celulares; el fiado sigue, dice a quién al volver y entra una vez; con otra bodega, nada de la anterior. La deuda, en `clientes-guardados.test.ts` | Cumplido |
| CA-27 Solo el identificador | App real: en el celular queda el `cliente_id` y ningún nombre. `clientes-guardados.test.ts`, `cliente.test.ts` | Cumplido |
| CA-28 Si la app muere | `fiado.test.ts`, `clientes-guardados.test.ts` tras cada operación. App real: dos toques, una venta | Cumplido |
| CA-29 Enlaces | App real: seis direcciones con datos inventados no eligen ni llenan nada. Ningún nombre en una dirección | Cumplido; ver «Problemas», 3 |
| CA-30 Ni se anula ni es Yape | `fiado-pantallas.test.tsx`. App real: en «Venta lista», «Inicio», «Ventas» y «Venta» | Cumplido |
| CA-31 El papel | `papel-fiado.test.ts`, letra por letra | Cumplido |
| CA-32 La barra | `barra.test.tsx`. App real: «Escanear» al centro en los dos tamaños | Cumplido |
| CA-33 Desde la app anterior | App real, con la app de la 009: siguen la venta a medias, la cola y el catálogo, los clientes bajan solos y esa venta a medias se puede fiar. `desde-la-009.test.ts` | Cumplido |

## Problemas

Ninguno pierde dinero, stock ni fiados.

1. **Un nombre recién corregido puede volver al anterior hasta por 30 segundos** (baja; lo trajo la corrección de C1; prueba en rojo). Pide tres cosas a la vez: un fiado suyo que no logra entrar, que otro celular le haya fiado, y corregirlo mientras la lista espera a ese envío. `mostrarCorregido` conserva la `version` de antes, y la página que ya venía en camino, con el nombre viejo, le gana. La próxima bajada lo arregla. Corregirlo otra vez en ese rato da un 409 de más. Arreglo: en `bajarTodosLosClientes`, si el que ya se tiene lleva una `edicion` mayor, conservar su nombre, celular y `edicion`. Probado en una copia: pasan las 541 pruebas de esa parte. Prueba: `useClientes.test.ts`, «una lista pedida antes de corregirla…».
2. **A 390×844 sin internet, «Buscar otro cliente» queda entero debajo del botón de fiar** (media: con más de tres clientes, parece que no hay a quién más). Empieza en el punto 767 y el botón, en el 768. Hay que desplazar para verlo. El dibujo muestra 2 personas; `plan.md` dice 3 desde 750 de alto y no pensó en la nota. **Conviene seguir el dibujo**: `useAQuien(bajo || sinInternet ? 2 : 3)` en `cobrar.tsx`. Probado en una copia: queda entre 707 y 755, y se ve entero. No tiene prueba en rojo porque las de Jest calculan el alto por lo bajo y no lo notan.
3. **En «Cuenta» de alguien que no existe, la barra flota a media pantalla y tapa «Ver mis fiados»** (media: es la única salida que ofrece, y se llega con un enlace viejo o ajeno; prueba en rojo). Pasa en los dos tamaños. En `cuenta/[id].tsx` lo de arriba no llena el alto. Arreglo: darle `flex: 1`. Probado en una copia: queda como el dibujo. Prueba: `medidas.test.tsx`, «15b no existe: la barra queda abajo…».

Visto y aceptado por `valores.md`: con la respuesta perdida, si se abre la app y la bajada llega antes que el reenvío, el fiado se suma dos veces hasta que el reenvío conteste. Se vio 44.00 en lugar de 33.50 mientras la red seguía perdiendo las respuestas; al volver, 33.50.

## Las correcciones de C1

Se revisó `b7f3266`. Hace lo que dice, salvo el problema 1.

- **`leerSesion` borra el catálogo sin esperar**: no choca con un ingreso rápido. El borrado y la apertura van por la misma fila, y el borrado se pide antes; hay prueba. Si la sesión guardada está dañada y no vacía, no borra: queda para cuando alguien entre. Muy raro.
- **`recibirCliente`**: la copia espera a que salgan los fiados de esa persona, y se aplica en el mismo instante, también si el fiado no se acepta. Solo vive en memoria: si la app muere, la trae la bajada; hay prueba.
- **`borrarArchivo`**: si el archivo no se deja cerrar, vacía las tablas de clientes. Hay prueba al salir y con `sesion_cerrada`.

Se agregaron 9 pruebas en la app: 4 de corregir a quien tiene un fiado trabado (`useClientes.test.ts`), 3 en `clientes-guardados.test.ts` y 2 de la barra en `medidas.test.tsx`. Y una en Rust, `ca_13_imprimir_un_cliente_no_dice_quien_es`: el cliente del contrato se imprime sin nombre, y nada lo probaba. `expo-sqlite.ts`, el simulado, ahora puede fallar al cerrar.

Se pusieron 13 errores a propósito en esa corrección, de a uno, en una copia. Con las pruebas nuevas se detectan 11. Los otros dos no cambian lo que se ve: olvidar `base` después de cerrar en vez de antes, y conservar en memoria una copia de otra sesión, que igual no se usa.

## Cobertura por archivo

Líneas. Rust con `-C instrument-coverage`, sin las pruebas `pesada_…`; TypeScript con `jest --coverage`.

- Rust, nuevos: 100 % en `dominio/src/clientes.rs`, `datos/src/clientes.rs` y `servidor/src/clientes.rs`. En `contratos/src/clientes.rs` la única función que corre es la que imprime sin nombre: estaba en 0 y ahora la cubre la prueba nueva; no se volvió a medir.
- Rust, cambiados: 100 % en `dominio/src/acceso.rs`, `datos/src/hechas.rs`, `servidor/src/hechas.rs` y `servidor/src/ventas.rs`; `datos/src/ventas.rs`, 99 %; `servidor/src/fallo.rs`, 98 %.
- App, nuevos: 100 % en `fiados.tsx`, `cuenta/[id].tsx`, `cliente/nuevo.tsx`, `FormularioCliente.tsx`, `Inicial.tsx`, `clientes.ts`, `clientes/textos.ts`, `useClientes.ts`, `calculo/deuda.ts`, `AQuien.tsx`, `FilaDeCliente.tsx`, `HojaClientes.tsx` y `useAQuien.ts`; `useCuenta.ts`, 99 %; `cliente/[id].tsx`, 91 %.
- App, cambiados: 100 % en `cobrar.tsx`, `venta-lista.tsx`, `por-enviar.tsx`, `ventas/[id].tsx`, `ventas.ts`, `Barra.tsx`, `Destacado.tsx`, `ConHoja.tsx`, `papel.ts`, `recados.ts`, `Boton.tsx` y `cliente/src/acceso.ts`; `catalogo.ts`, 99 %; `sesion.ts` y `ventas/textos.ts`, 98 %; `inicio.tsx`, 96 %.
- Con Rust instrumentado fallan 22 pruebas de ingreso, registro, PIN y conexión, porque comprobar un PIN tarda más que su plazo y da 503. Ninguna es de esta spec, y sin instrumentar pasan.

## Diferencias con el diseño

Comparadas a 390×844 las 21 imágenes de 07b, 07c, 08f, 02g, 14b, 15b, 24b, 26c y 28, y las cuatro de 360×640. Los textos son iguales.

- **07b sin internet** y **15b no existe**: «Problemas», 2 y 3.
- **08f**: el título y las tarjetas, de 5 a 9 puntos más arriba.
- **14b**: la lista, unos 3 más arriba; sin internet, 5 más abajo.
- **15b**: «Todavía no le has fiado.», 12 puntos más separado del título; los movimientos, 7 menos de alto cada uno.
- **28 repetido**: la letra del aviso es un poco más gruesa y más roja: la de los avisos de siempre.
- **A 360×640** se miraron una por una. «Cobrar» con internet va 9 puntos más arriba. En «Fiados» dos con el mismo nombre ocupan cinco renglones cada uno, legibles. En la hoja, «cel. termina en 321» pasa a otro renglón. Un nombre de 14 letras ya se corta en el botón: «Fiar S/ 10.50 a Rosa inventa…»; entero está arriba, marcado. En «Fiados» sin internet se ve solo la primera persona.
- No se pudo comparar «Imprimir» en 08f y 26c: la web no imprime. Sin tiquetera, «Volver al inicio» ocupa el renglón.
- No están dibujados «Fiados» sin lista, el 409 al corregir ni el aviso sin respuesta: siguen el mismo estilo.

## Solo en un celular real

El botón de atrás en «Cobrar» con la hoja abierta; el teclado sobre «Cliente nuevo» y la hoja; el lector de pantalla en «¿A quién le fías?»; la letra grande; el modo avión de verdad; que Android no copie los archivos a la cuenta de Google; y el papel. Lo demás, en la tabla «Para `POR-PROBAR.md`» de `tasks.md`.

## Revisión final (R1)

2026-12-24, sobre `1dee9c9`: el diff entero desde `infra/ci/base-mutantes`. **Devuelta por un cambio en la app**; lo demás, aprobado.

- Los problemas 1, 2 y 3 se corrigieron en `ad36b81`, después de la verificación. El 2 y el 3 están bien. **El 1 quedó a medias**: la regla que conserva el nombre corregido está en la bajada y no en `guardarClientes`. Con dos fiados de la misma persona en la cola, la respuesta del primero, anterior a la corrección, devolvía «Sra. Carmen» hasta que el segundo saliera. Reproducido con una prueba en una copia. Con la regla en los dos lados, pasan esa prueba y las otras 771 de clientes y fiar. Falta hacerlo en el repositorio.
- `recibirCliente` no lo sufre por sí solo: si hay fiados por enviar guarda la copia de mayor `version`, y si no los hay, la lista ya tiene la corregida.
- **CA-17, al irse la señal**: se ven 2 personas y no 3, y si la elegida era la tercera pasa al segundo lugar. Se acepta. El orden no cambia, a quién se eligió tampoco, el botón dice su nombre y la nota de sin internet ya corre la lista. Dejar 3 taparía «Buscar otro cliente».
- Servidor: la fila de la cuenta se copia de la venta, el cliente de la respuesta sale de la misma transacción, la cuenta se lee de una sola foto de la base, y ninguna ruta ni error lleva un nombre a donde no debe. Sin cambios.
- La 011 se ajustó al código real: `plan.md`, `tasks.md` y su esqueleto.
