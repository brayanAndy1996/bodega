# 022 · Resultados

## Verificación

2026-12-29 y 30, sobre `c2c134f`. Verificó un tester que no escribió nada de esto y no cambió código ni pruebas.

Los 22 criterios se cumplen en lo que se puede probar sin Docker, GitHub ni un celular. No hay problemas altos ni medios. Quedan cinco bajos: uno de la app, dos de pruebas y dos de dibujos.

| Corrida | Comando | Salida |
| --- | --- | --- |
| Rust, entera | `cd api && scripts/con-postgres.sh cargo test --workspace --no-fail-fast` | 1730 pasan, 0 fallan, 23 minutos |
| App, entera | `npm test -w app -- --maxWorkers=2` | 9788 pasan en 261 archivos, 0 fallan, 12 minutos. Ningún proceso murió por memoria |
| Panel, entero | `npm test -w panel` | 672 pasan en 13 archivos, 0 fallan |
| Orden | `cargo fmt --all --check` · `cargo clippy --workspace --all-targets -- -D warnings` · `npm run lint` · `npm run tipos` · `npm run build -w panel` | Limpio, los cinco |
| Generados | `infra/ci/generados.sh` | «Generados al día.» |
| La historia entera: app web, panel construido y servidor | `… python3 web21.py historia.cjs`, dos veces | 53 y 2 bien, 0 fallan, las dos |
| README, con `npm run panel` | `… python3 web21.py readme22.cjs` | 29 y 2 bien, 0 fallan |
| Base de la 021, con dueño superusuario y sin él | `… python3 migra22.py` y `… migra22.py otro` | 16 bien y 16 bien, 0 fallan |
| Tiempos por la ruta | `… python3 tiempos.py` | 5 bien, 0 fallan |
| Los guiones de nivel-2, sin Docker | `… python3 ci.py` | `panel.mjs` y `solo-ver.mjs` terminan bien |
| Las imágenes | `node fotos.cjs` | 25, sin nada cortado ni fuera de la pantalla |
| Errores puestos a mano | `… python3 errores.py M` y `T` | 36 de 41 detectados (abajo) |

«…» es `scripts/con-postgres.sh`: PostgreSQL 16 temporal. El servidor es el programa compilado; el panel, el de `npm run build`; la app, la misma exportada para web, a la que se le reemplazó lo que solo existe en un celular: el almacén seguro, los archivos y compartir. La base, el servidor y los celulares comparten un reloj que se adelanta. Los guiones eran temporales y se borraron; quedan las capturas. Todo es inventado.

## Por criterio

Los nombres son de pruebas que pasan en las corridas de arriba. «D» es `datos/tests/`, «S» es `servidor/tests/`, «P» es `app/src/plan/`.

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 `MiSuscripcion` | S `base_solo_ver::ca_01_mi_suscripcion_fila_por_fila`: las seis filas a las 00:00:00 y a las 23:59:59; vendedor, 403; sin sesión, 401. `ca_01_cambio_hoy_a_medianoche` y `ca_01_activar_se_ve_y_no_lleva_montos`. D `ca_01_…`, dos; `dominio`, `ca_01_de_022_…`, tres | Cumplido |
| CA-2 No entra | S `base_solo_ver::ca_02_en_solo_ver_no_se_guarda_nada_y_lo_demas_sigue`: las 14, con dueño y vendedor, y la base y la carpeta de fotos iguales antes y después; al día, los mismos 14 pedidos entran. `ca_02_el_403_va_despues_de_los_demas_errores`, `ca_02_una_foto_nueva_no_toca_el_disco`. Deja fuera `sesiones`, a propósito | Cumplido |
| CA-3 Toda operación tiene su fila | La misma prueba recorre `openapi.json` y comprueba que una ruta inventada, sin fila, se denuncia | Cumplido |
| CA-4 El pago repetido | S `ca_04_el_pago_repetido_entra_una_vez`; P `formularios.test.tsx`, «CA-4 · …» | Cumplido |
| CA-5 Ventas que llegan | `dominio/tests/solo_ver.rs`, tres; D `ca_05_…`, cuatro; S `ca_05_…`, dos. Historia, 6 y 9: la que llega activada entra sin marca; la de más de 3 días, 422 con su texto | Cumplido |
| CA-6 Nueve en la cola | S `ca_06_nueve_en_la_cola_y_tres_marcadas`, también con el token cerrado. Historia, 3: `9\|9\|3\|1530`, o sea 9 ventas, 9 distintas y 3 marcadas, 26 s después de volver la señal | Cumplido |
| CA-7 Las dos reglas | `dominio`, `ca_07_…`; D `ca_07_basta_que_una_rechace_…`; S `ca_07_celular_cerrado_y_solo_ver`, seis casos | Cumplido |
| CA-8 El tope | D `ca_08_la_2501_espera_y_al_activar_entra`, `ca_08_de_diez_a_la_vez_entra_solo_la_2500`; S `ca_08_el_tope_de_marcadas`; P `en-la-cola.test.tsx`. Historia, 10: con 2 499, entra una, la otra dice el mensaje del servidor y entra sola 28 s después de activar | Cumplido; una prueba débil («Problemas», 2) |
| CA-9 Al activar | D `ca_09_veinte_ventas_en_la_fila_mientras_se_activa`, `ca_09_cien_rondas_de_activar_mientras_se_vende`, `ca_09_lo_que_no_se_guardaba_entra_apenas_se_activa` | Cumplido |
| CA-10 Desde cuándo | D `base_solo_ver_desde`, cinco, con 400 fechas al azar. Historia, 7: tras deshacer empieza «2027-03-28 12» y no el 22, y las 3 de la cola entran sin marca | Cumplido |
| CA-11 Permisos | D `adversarial_permisos::ningun_rol_escapa_con_sql_directo`; `migra22.py`, con `psql`: `permission denied` en las cuatro | Cumplido |
| CA-12 Otra bodega | D `ca_12_con_una_bodega_en_solo_ver_otra_vende_igual`: con la primera quieta, trabada y vendiendo a la vez | Cumplido |
| CA-13 Migrar y tiempos | D `ca_13_migrar_una_base_de_la_021_…` y `ca_13_con_200_000_ventas_…`; abajo, «Base de la 021» y «Tiempos» | Cumplido |
| CA-14 Lo que se apaga | P `apagado`, `formularios`, `tarjeta` y `solo-ver`, una por pantalla, también ya abiertas y por un enlace. Historia, 4 | Cumplido |
| CA-15 El reloj | P `solo-ver.test.ts` «CA-15», `usePlan.test.ts` y `mi-plan.test.tsx`: 2 años adelante y atrás | Cumplido |
| CA-16 Venta a medias | P `tarjeta.test.tsx` «CA-16». Historia, 8: se dice, se cobra, entra una vez, y la siguiente no empieza | Cumplido |
| CA-17 Sin internet y volver | P `solo-ver.test.ts` y `tarjeta.test.tsx` «CA-17», `adversarial-*.test.tsx`. Historia, 4 y 6: recargar sin internet sigue en «Solo ver»; al activar, «Inicio» vuelve solo en 28 s | Cumplido, a 2 s del límite |
| CA-18 Avisos | P `avisos.test.tsx`. Historia, 2: día por día, a 6 días nada, y a 5, a 2, mañana, hoy, en gracia y el último día | Cumplido |
| CA-19 Textos | P `textos`, `mi-plan` y `tarjeta`; `textos.test.ts` lee los de `plan/`. Los textos de los 25 dibujos calzan | Cumplido |
| CA-20 «Mi plan» cambia | P `mi-plan.test.tsx` «CA-20», `usePlan.test.ts` | Cumplido |
| CA-21 Otra cuenta | P `usePlan.test.ts` y `solo-ver.test.ts` «CA-21»; `adversarial-pregunta.test.tsx` | Cumplido |
| CA-22 A 360 × 640 | P `medidas.test.tsx`. Captura de `02m-inicio-solo-ver-360x640`, con «Todavía no está activo.»: los dos botones enteros sobre la barra | Cumplido |
| Cobertura de 90 % | Abajo | Cumplido |
| Mutantes en 80 % | Abajo: 98 %, 53 de 54 | Cumplido aquí; decide GitHub |

## La historia, con el servidor real

Sin respuestas inventadas: dos celulares y el panel, del 1 de marzo al 2 de abril de 2027.

1. Los avisos salen el día que toca, con la fecha exacta.
2. Sin señal, 6 ventas el último día de gracia y 3 el siguiente. Al volver la señal entran las 9 una vez, con 3 marcadas, y la app queda en «Solo ver» sola.
3. En «Solo ver», «Anotar gasto» está apagado, y por la ruta da 403 con su mensaje y no guarda nada.
4. Se activa desde el panel: la app vuelve sola en 28 segundos, dice «Listo. Tu plan es Negocio, hasta el 25 de abril.» y anota.
5. Se deshace con 3 ventas en la cola de otro día: entran las 3 sin marca, y la app vuelve a «Solo ver».
6. Se vence con una venta a medias: se cobra y no empieza otra.
7. Una venta empezada a tiempo y cobrada pasados los 3 días no entra. El celular lo dice, y al activar entra con «Probar otra vez». Se activó en Básico, y ese celular quedó afuera, como debe.

Ninguna venta se repitió. Ni el servidor, ni el panel, ni la base guardaron un token ni la contraseña; el registro del servidor tiene una sola línea, «Escuchando en el puerto 8080».

## Base de la 021

Sembrada con el programa de `e6936f9`: cuatro bodegas, ventas con marcas de antes, fiados, gastos, un código de PIN, un pago vigente y otro deshecho, y una bodega sin plan hace un mes.

Tras `servidor migrar`, dos veces, las 20 tablas son iguales fila por fila y columna por columna. Hay dos columnas nuevas, las dos en `bodegas`, y ninguna tabla. La vencida queda en «Solo ver» desde que se instaló, y una venta suya de hace 20 días entra sin la marca. Las sesiones de la app y del panel siguen. El programa de la 021 también abre la base nueva: vende y activa. Sin superusuario ni `BYPASSRLS`, lo mismo.

Una cosa esperada: ese día, a la bodega con un pago vigente le sale `cambio_hoy`, como avisa `valores.md`.

## Tiempos

Por la ruta, 100 pedidos de cada uno, con 202 300 ventas, 2 300 de ellas marcadas, y 2 000 productos. El programa va sin optimizar.

| Qué | Mediana | 95 de 100 | La peor |
| --- | --- | --- | --- |
| Vender en «Solo ver» | 16.9 ms | 20.5 ms | 29.4 ms |
| Vender con el plan al día | 6.5 ms | 8.4 ms | 10.3 ms |
| Bajar la lista, primera página | 6.9 ms | 8.8 ms | 13.1 ms |
| «Mi plan» | 2.8 ms | 3.6 ms | 4.7 ms |

## Errores puestos a mano

De uno en uno, en una copia con su propia carpeta `target`: 24 en la migración 0019 y 17 en el tope y en lo que frena. Las pruebas notan 36.

- **Los 5 días**: 4 días, 6 días, un segundo más, y sumarlos en una zona con horario de verano. Los cuatro se notan.
- **`greatest`**: sin el de afuera, `least`, sin el de adentro y solo la prueba. Los cuatro se notan.
- **`suscripcion_en`**: que mover el plan no la escriba, que solo la escriba al pagar, y otra hora al instalar. Los tres se notan.
- **`SECURITY DEFINER` y `search_path`**: sin el primero, sin el segundo y con `public`. Los tres se notan.
- **Permisos y marcas**: todos se notan.
- **El tope**: 2 501, 2 499, 25 000, `>`, sin tope, contar las de otra vez, frenar a las que no llevan marca, contar recorriendo todo y mirarlo antes de tiempo. Todos se notan.

Los cinco que nadie nota:

| Error | Por qué |
| --- | --- |
| Que `suscripcion_en` nazca con una hora vieja en las bodegas nuevas | Da igual: su prueba siempre termina después. Pasó con la suite entera |
| Contar para el tope por la hora en que se hizo la venta | Da casi igual: una marcada se hizo después de que empezó «Solo ver» |
| Contar desde que se movió el plan | Da igual: entre eso y el inicio de «Solo ver» nada se marca |
| **Falta prueba**: que el tope cuente cualquier marca | «Problemas», 2 |
| **Falta prueba**: que se decida con la hora de después de esperar el turno | «Problemas», 3 |

Los últimos cuatro se buscaron en las suites de esta spec y en otras 15 del panel, las ventas, las fotos y la migración, no en todas.

## Cobertura por archivo

Líneas, con la suite entera de Rust y la de la app.

| Archivo cambiado | Líneas |
| --- | --- |
| `dominio/src/`: `dia` · `horas` · `suscripcion` | 100 % |
| `datos/src/`: `solo_ver` · `lib` · `suscripcion` · `ventas` · `marcadas` · `resumen` | 91.4 % · 94.0 % · 99.2 % · 99.7 % · 100 % · 100 % |
| `servidor/src/`: `suscripcion` · `ventas` · `marcadas` · `productos` · `stock` · `gastos` · `pagos` · `hechas` | 100 % |
| `servidor/src/`: `fotos` · `panel` · `fallo` · `lib` · `clientes` | 96.6 % · 98.3 % · 99.2 % · 99.1 % · 99.4 % |
| `app/src/plan/`: `TarjetaSoloVer` · los otros seis | 95 % · 100 % |
| `app/src/app/`: `inicio` · `gastos` · `ventas/[id]` · los otros nueve | 97.5 % · 97.6 % · 99.1 % · 100 % |
| `app/src/productos/`: `Hoja` · `catalogo` · `Formulario` y `SinTarjetas` | 96.6 % · 99.3 % · 100 % |
| `app/src/clientes/RegistrarPago` · `app/src/ventas/ventas` · los demás de `clientes`, `gastos`, `ventas`, `mensajes` y `acceso` | 99.0 % · 99.7 % · 100 % |
| `cliente/src/acceso.ts` | 97.8 % |

En `TarjetaSoloVer` falta el botón «Probar de nuevo» de quien no es el dueño: ninguna prueba lo toca. Es la misma función que el del dueño, que sí se prueba. En `solo_ver.rs` faltan tres líneas: el texto interno del error, que nadie muestra. Con el medidor fallaron 22 pruebas de registro y PIN por 503 o por falta de cruce: cifrar toma ahí demasiado, como ya se vio en la 021. Sin él pasan todas.

## Mutantes

Con `cargo-mutants` 27.1.0 sobre lo cambiado desde `e6936f9`, como `infra/ci/mutantes.sh`: 85 mutantes. 31 no compilan. De los otros 54 mueren 53, el 98 %.

| Crate | Probados | Mueren |
| --- | --- | --- |
| `dominio` | 30 | 30 |
| `datos` | 20 | 19 |
| `servidor` | 4 | 4 |

El que sobrevive cambia el texto interno del error de «Solo ver», que nadie muestra. Para no tardar un día, `datos` y `servidor` se probaron con las suites `base_solo_ver`, `_desde`, `_tope`, `_ventas`, `base_resumen`, `base_ventas` y `base_marcadas`. Lo que muere con ellas muere también con todas.

## Pantallas

El diseño tiene 25 imágenes y no 24: «Inicio» tiene 9. Las 25 se capturaron de nuevo sobre `c2c134f`, a 390 × 844 o 360 × 640, con respuestas inventadas iguales a los datos de los dibujos. Orden, textos, colores y botones apagados coinciden, y no hay nada cortado. Las diferencias:

- **De 1 a 4 puntos** de alto en casi todas. En «Mi plan» sin internet, el dibujo del celular queda unos 18 puntos más arriba. En «Escribir por WhatsApp» la letra es un poco más chica.
- **La tarjeta de «Solo ver»** parte los renglones en otro lugar: «Tu bodega está en / «Solo ver»» y no «Tu bodega está / en «Solo ver»». El navegador no conoce el reparto parejo que se pide a Android; hay que mirarlo en un celular.
- **10h Detalle**: lo de abajo queda unos 14 puntos más abajo, y la tarjeta del código toca la barra.
- **11h Producto nuevo**: el pie no tiene fondo blanco, y «En «Solo ver» no se puede anotar.» queda pegado a «Precio de venta» («Problemas», 4).
- **26f Venta**: sin «Imprimir», porque en la web no hay tiquetera.
- **34b**: el punto de cada motivo es de un ámbar más oscuro.
- Las fotos de los productos, la cantidad de la campana, los filtros y algunas horas cambian porque son otros datos.

## README

Se siguió «Cómo probar «Solo ver»» entero. La consulta se tomó del propio README y se corrió con `psql`, sin Docker: da `UPDATE 1`, y con el nombre mal escrito, `UPDATE 0`. Los textos citados son los de la app, y las fechas entre paréntesis de la tabla son las que salen. La app se enteró sola en 29 segundos al vencer y en 28 al activar. No hay nada que corregir.

## Problemas

Ninguno alto ni medio.

1. **Bajo. En «Inicio», «3 ventas por revisar» no aparece solo.** Al volver la señal entran las ventas marcadas, pero el aviso recién sale al ir a otra pantalla y volver, o al volver a la app: se esperaron 75 segundos. Viene de la 014, que las pide al mostrar la pantalla; aquí se nota más, porque en «Solo ver» el dueño se queda mirando «Inicio». Pasos: vender sin señal con la bodega ya vencida, quedarse en «Inicio» y conectar.
2. **Bajo, prueba débil.** Nadie nota si el tope de 2 500 cuenta cualquier venta marcada, y no solo las de «Solo ver». El código está bien. Con ese error, ventas con otro precio llenarían el tope. Pasos: en `llegadas_en_solo_ver`, quitar `AND 'en_solo_ver' = ANY (marcas)`. Las 30 que `ca_08_la_2501_…` siembra para esto no llevan ninguna marca.
3. **Bajo, prueba débil.** Nadie nota si «Solo ver» se decide con la hora de después de esperar el turno y no con la de empezar, como pide `valores.md`: «lo que empezó antes de la medianoche todavía entra». El código está bien. Pasos: en `Base::escribir`, `clock_timestamp()` en lugar de `now()`.
4. **Bajo, dibujo.** En «Producto nuevo» a 360 × 640, la línea de «Solo ver» se lee pegada a los campos, porque el pie no tiene fondo como en 11h. El pie ya era así antes de la 022. Pasos: abrir «Producto nuevo» en «Solo ver» a ese tamaño.
5. **Bajo, documentos.** `tasks.md` y `plan.md` dicen 24 imágenes, y son 25.

## Lo que no se pudo probar aquí

- **Con Docker**: la orden del README tal cual, el paso nuevo de nivel-2 y `docker compose` desde cero. Se corrió lo mismo con el programa y una orden que hace de Docker Compose.
- **En GitHub**: los mutantes con la suite entera y las dieciocho máquinas, y los dos niveles del CI.
- **En un celular**: Expo Go, la app con la pantalla apagada, el almacén seguro, WhatsApp, la tiquetera, la letra grande del sistema y el lector de pantalla. Está en `POR-PROBAR.md`.
- **Con una persona**: si los avisos asustan o estorban.
- Otro navegador que no sea Chromium.

## Después de verificar

Los cinco se corrigieron el 2026-12-30, con prueba los cuatro primeros. Las del 1 y el 4 se vieron fallar antes del arreglo, y las del 2 y el 3, con el error puesto. El arreglo de la app lo revisó A1: no encontró nada y dejó 41 pruebas más. No se comprobó que esas 41 fallen con el código roto. Las corridas finales están en `cierre.md`.
