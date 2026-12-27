# 017 · Resultados

## Escenarios reservados

Ninguno: nivel C, sin ataque.

## Verificación

2026-12-27, sobre `5201125`. Verificó un tester que no escribió el código. No agregó pruebas ni cambió código.

Los criterios se cumplen. El problema medio de «Avisos» (nombres partidos a media palabra) se corrigió y se volvió a medir; quedan dos problemas bajos, que vienen de antes, y los mutantes todavía corren en GitHub.

| Corrida | Comando | Salida |
| --- | --- | --- |
| Rust, entera | en `api/`: `scripts/con-postgres.sh cargo test --workspace`, por el orquestador | 1228 pasan, 0 fallan |
| App, entera | en `app/`: `npx jest --maxWorkers=2`, por el orquestador | 8717 pasan en 219 archivos, 0 fallan |
| Orden | lint, tipos, clippy, fmt y generados, por el orquestador | Limpio |
| Cobertura de lo nuevo | por el orquestador | 100 % de líneas |
| Versión web contra el servidor real | `WEB=http://127.0.0.1:19771 node flujo.cjs` | 59 comprobaciones bien, 0 fallan |
| Base de la 016 actualizada | `scripts/con-postgres.sh bash subir-dentro.sh` | 22 comprobaciones bien (10 al sembrar, 12 al mirar), 0 fallan |
| Capturas y teclado | `WEB=… node estados.cjs`, a 390×844, 360×800 y 360×640 | 56 comprobaciones bien, 0 fallan; ver «Problemas» y «Diferencias» |
| 120 productos, medianoche | `WEB=… node extra.cjs` | 8 comprobaciones bien, 0 fallan |
| «Mantequilla» por ancho, antes del arreglo | `WEB=… node manteq.cjs` | Se partía en 3 de 9 casos |
| Filas de «Avisos», con el arreglo | `WEB=… node filas.cjs` | 48 comprobaciones bien, 0 fallan |
| Palabras largas, con el arreglo | `WEB=… node filas-mayus.cjs` | 84 comprobaciones bien, 0 fallan (con 108 fallaban 5) |
| Capturas y teclado, con el primer arreglo (108) | `WEB=… node estados.cjs` | 56 comprobaciones bien, 0 fallan |
| Android | en `app/`: `npx expo export --platform android --max-workers 1 --output-dir <carpeta temporal>` | Sale 0: `entry-….hbc`, 3.7 MB, 1516 módulos |
| Mutantes de Rust | `infra/ci/mutantes.sh`, en GitHub | En curso: falta el resultado |

El servidor se compiló de nuevo desde cero para esta verificación (`cargo build -p servidor` con una carpeta de compilación aparte). Los guiones `*.cjs` y `subir-dentro.sh` viven en la carpeta temporal del verificador y usan PostgreSQL 16 temporal (sin Docker) y Playwright. No quedan en el repositorio. La versión web se armó en una copia de la app con `react-native-web` y un almacén seguro de prueba.

## Por criterio

Las pruebas nombradas son de las corridas de arriba y todas pasan. «Servidor» es `servidor/tests/base_avisos.rs`, «dominio» es `dominio/tests/vencimiento.rs`, y los archivos de la app están en `app/src/avisos/`. «Web» es la corrida contra el servidor real.

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 Guardar los dos datos | Servidor: `ca_01_guardar_los_dos_datos`, `_sin_ninguno_se_responde_igual_que_antes`, `_por_la_ruta_del_dueno`. Web: se crearon 8 productos en la app; en la base quedan los valores escritos a mano (gaseosa `5` y `2027-01-05`; leche sin día, `2027-03-31`); «Editar» los trae; vaciarlos los borra y sube `edicion` | Cumplido |
| CA-2 Lo que no sirve | Dominio: `ca_02_los_topes_de_la_fecha`, `_del_minimo`. Servidor: `ca_02_…` (6). Web, por HTTP: mínimo 0 y 100000 dan 422 `minimo_invalido`; 2019-12-31 y 2100-01-01, 422 `vencimiento_invalido`; 29/02/2027 y mínimo 1.5, 400 `pedido_invalido` | Cumplido |
| CA-3 Qué fecha queda | Dominio: `ca_03_que_fecha_queda_fila_por_fila`. Servidor: `ca_03_que_fecha_queda_por_las_dos_rutas`, `_precio_y_fecha_suben_la_edicion_una_vez`. Web: con 5 gaseosas que vencen el 05/01 llegan 24 del 20/03 y queda el 05/01; el yogur vendido del todo recibe sin fecha y queda sin ninguna | Cumplido |
| CA-4 Repetir una llegada | Servidor: `ca_04_repetir_una_llegada_con_fecha`. Base actualizada: repetir la llegada de antes da 200; repetirla con fecha, 409 `ya_guardado` | Cumplido |
| CA-5 El vendedor y los costos | Servidor: `ca_05_el_vendedor_ve_los_dos_datos_y_ningun_costo` | Cumplido |
| CA-6 Migrar | `datos/tests/base_avisos.rs`: `ca_06_migrar_una_base_de_la_016_deja_los_dos_vacios`. Además, con los programas reales: ver abajo | Cumplido |
| CA-7 Qué se avisa | `avisos.test.ts`, «CA-7»; `pantallas.test.tsx`, «CA-7». Web, con la tabla de `valores.md` entera: 6 se acaban y 5 vencen en su orden, 2 sin contar, campana 10. Con 16 días no avisa y con 15 sí | Cumplido |
| CA-8 «Avisos» | `pantallas.test.tsx` y `filtros.test.tsx`, «CA-8»; `llegada.test.tsx`, «la fecha en Detalle». Web: textos y orden; tocar la gaseosa abre su producto; sin nada y sin productos dice lo suyo | Cumplido |
| CA-9 Filtros | `filtros.test.tsx`, «CA-9». Web: «Se acaban · 6», «Por vencer · 5»; buscar no cambia los números; vacíos | Cumplido |
| CA-10 Al instante | `pantallas.test.tsx`, «CA-10»; `avisos.test.ts`, «hoy es el día de Lima». Web: con las ventas cortadas se vendieron 3 de 8 gaseosas (mínimo 5); el servidor seguía en 8 y «Avisos» ya decía «Quedan 5». Con reloj simulado, a las 23:59 la campana no avisa y 61 s después dice 1 | Cumplido |
| CA-11 La lista de compras | `lista.test.ts` (3); `pantallas.test.tsx`, «CA-11 y CA-12». Web: el enlace abierto es, letra por letra, el escrito a mano (abajo). Con 120 van 100 y «y 20 más», sin precios ni cantidades | Cumplido |
| CA-12 Sin internet | `pantallas`, `formulario` y `llegada.test.tsx`, «CA-12». Web: «Avisos» y «Detalle» se ven; el botón de la lista se apaga y dice «Necesita internet»; guardar y recibir dicen que lo necesitan | Cumplido |
| CA-13 La fecha escrita | `fecha.test.ts` (tres grupos), `formulario` y `llegada.test.tsx`, «CA-13». Web: debajo se lee «Vence el 31 de marzo de 2027, en 99 días.»; «Ese día no existe. Revísalo.» | Cumplido |
| CA-14 El mínimo | `formulario.test.tsx`, «CA-14 y CA-1». Web: al pasar a kilo la casilla se vacía y lo dice; si otro celular cambió el producto, el aviso termina en «, avisa con 7, vence el 1 de febrero de 2027» | Cumplido |
| CA-15 Catálogo de antes | `pantallas.test.tsx`, «CA-15». No se repitió en la web | Cumplido |
| CA-16 A 360×640 con teclado | `formulario`, `llegada` y `pantallas.test.tsx`, «CA-16». Web, con 403 de alto visible: 20 combinaciones (nuevo, editar y «Llegó mercadería»; con el cursor en la casilla o en otra) y en todas se ven enteros y sin tapar las casillas, el aviso y el botón. Un nombre de 40 letras no choca con los botones | Cumplido en la web; falta un celular real |
| CA-17 3 000 productos | `avisos.test.ts`, «CA-17»: exige 50 ms o menos (no imprime el tiempo) | Cumplido |
| Botones de 48 y letra de 14 | Medidos en los tres tamaños: ninguna letra de menos de 14 y ningún botón nuevo de menos de 48. «Volver», «Cerrar» y «Editar» miden 46 más borde, y «Por unidad / Por kilo» 44 más 2 de toque, como antes | Cumplido |
| Cobertura de 90 % | Orquestador: 100 % de líneas de lo nuevo | Cumplido |
| Mutantes en 80 % | GitHub | Pendiente |

## El enlace, escrito a mano

Con el arroz en 0, las galletas en 15 (mínimo 15) y la gaseosa en 5 (mínimo 5):

```text
https://wa.me/?text=Bodega%20Rosita%0ALista%20de%20compras%20%C2%B7%2027%20de%20diciembre%20de%202026%0A%0A-%20Arroz%20Coste%C3%B1o%201%20kg%0A-%20Galletas%20Soda%20x%206%0A-%20Gaseosa%20500%20ml
```

La campana fue 0 sin productos, 4 al crearlos, 5 tras vender, 4 al recibir arroz y 3 al recibir galletas.

## Base de la 016 actualizada

Sembrada con el programa de `c54a77f` (3 productos, 1 llegada, 4 ventas, 1 gasto; 45 filas en 16 tablas) y actualizada con el de hoy, igual que en producción: `servidor migrar` y luego `servidor`.

- Ninguna tabla nueva. Quitando las tres columnas nuevas, ninguna fila cambió; `_sqlx_migrations` suma una.
- `minimo` y `vence` quedan vacíos; ninguna `version`, `edicion` ni stock cambió.
- No se quita ningún permiso. Los nuevos son solo de esas columnas, para `mb_tienda` y el dueño de la base; `mb_plataforma`, ninguno.
- La sesión de antes sirve y `GET /v1/productos` responde exactamente lo mismo. Ya se puede poner mínimo y fecha a un producto de antes, y recibirlo deja la fecha más próxima.

## Problemas

Ninguno alto ni medio abierto. Dos bajos, de antes (2 y 3).

1. **Corregido (era medio). En «Avisos», la etiqueta apretaba el nombre y lo partía a media palabra** («Manteq / uilla» a 360 con «Venció hace 2 días»; con stock enorme, hasta la cifra).
   - Arreglo, en `app/src/app/avisos.tsx` (sobre `5201125`): el nombre y lo de debajo tienen un ancho de partida de 123 por la escala de letra, y si la etiqueta no entra a su lado baja de renglón.
   - Medido a 360×640, 360×800, 390×844 y 411×891, con «Mantequilla», «Desinfectante», «MANTEQUILLA CON SAL», un nombre de 60 letras y 9999.999 kg, y con vencidos hace 1, 2, 12 y 2186 días: en 160 filas (10 por tamaño y fecha) ninguna palabra ni cifra se parte, todas miden 76 o más, se tocan enteras y nada se sale de la fila ni de la pantalla. Tocar la etiqueta abre el producto.
   - Las capturas y el teclado se repitieron: 56 bien, 0 fallan. Se repitieron antes de subir el ancho de 108 a 123; con 123 se repitieron las filas. La letra grande no se pudo probar en la web.
2. **Bajo, viene de antes. En «Inicio», los productos sin código parten «Mantequilla»** («Mantequill / a», a 390 y a 360). La 017 no tocó esa cuadrícula.
3. **Bajo, viene de antes. En «Detalle», un nombre de 60 letras junto a un precio de S/ 99999.99** queda en una columna angosta y muy larga. Caso extremo.
4. **Corregido (era bajo). Una sola palabra de unas 14 letras todavía se partía** con 108 de ancho de partida («Acondicionador», «DESINFECTANTE»). Con 123, medido a 360×640, 360×800, 390×844 y 411×891, con «Acondicionador», «DESINFECTANTE», «MANTEQUILLA» y «CHOCOLATE SUBLIME»: en 280 filas ninguna palabra se parte.

## Diferencias con el diseño

Comparados los 16 estados (17b, 02j, 09f, 11e, 12d y 10e) a tres tamaños, con los productos de la tabla y el martes 22 de diciembre. Coinciden en orden, textos, cifras y disposición.

Para que el usuario mire:

- **17b, etiqueta larga (aceptada)**: cuando no entra al lado del nombre («Faltan registrar 2», «Venció hace 2 días»), baja a un renglón propio bajo lo de debajo; en el dibujo va a la derecha.
- **Mantequilla** sale con la canasta; en el dibujo, con una caja.
- **02j**: la cuadrícula de «Inicio» tiene otros productos que el dibujo (los de la tabla de avisos); la campana dice 10.
- **12d a 360×640**: al abrir se ve lo de arriba; al desplazar queda como el dibujo.
- **«Se acaban» vacío** dice solo «Se acaban», sin número, como pide `valores.md`.

Nombres y montos largos: en «Productos», «Llegó mercadería» y «Editar» nada sale cortado. En «Inicio», un nombre de 60 letras termina en «…», como antes.

## Solo en un celular real

El teclado de Android (aquí se imitó achicando la pantalla), la letra grande, el lector de pantalla, WhatsApp abriéndose de verdad, el modo avión y la app en segundo plano al cambiar de día. El paso 1 (Docker) no se corrió aquí. Está en `POR-PROBAR.md`, filas de la 017.
