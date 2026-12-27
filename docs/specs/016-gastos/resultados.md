# 016 · Resultados

## Escenarios reservados

Ninguno: nivel C, sin ataque.

## Verificación

2026-12-27, sobre `d36d5c4`. Verificó un tester que no escribió el código. No hizo falta agregar pruebas.

| Corrida | Comando | Salida |
| --- | --- | --- |
| Rust, entera | en `api/`: `scripts/con-postgres.sh cargo test --workspace`, por el orquestador | 1208 pasan, 0 fallan |
| App, entera | en `app/`: `npx jest --maxWorkers=2`, por el orquestador | 8537 pasan en 212 archivos, 0 fallan |
| Orden | lint, tipos, clippy, fmt y generados, por el orquestador | Limpio |
| Gastos en Rust | en `api/`: `scripts/con-postgres.sh cargo test -p dominio -p datos -p servidor --locked --no-fail-fast --test gastos --test base_gastos -- --test-threads 2` | dominio 5, datos 19 y servidor 13 pasan (incluidas las 3 `pesada_…`), 0 fallan |
| Lo de antes que toca | en `api/`: `scripts/con-postgres.sh cargo test -p datos -p servidor --locked --no-fail-fast --test base_migracion --test adversarial_permisos --test base_catalogo --test base_aislamiento --test costos --test base_resumen --test base_token_cerrado -- --test-threads 2` | datos: 6, 3, 12 y 25; servidor: 4, 12, 13 y 7. 0 fallan |
| App, lo que toca la 016 | en `app/`: `npx jest --maxWorkers=1 --selectProjects app --coverage --testPathPatterns 'src/(gastos\|resumen\|ventas)/'` | 3372 pasan en 98 archivos, 0 fallan |
| Versión web contra el servidor real | `node flujo.cjs` | 85 comprobaciones bien, 0 fallan |
| Base de la 015 actualizada | `bash subir.sh` | 23 comprobaciones bien (10 al sembrar, 13 al mirar), 0 fallan |
| Capturas | `node estados.cjs`, a 390×844, 360×800 y 360×640 | Sin errores en la página; ver «Diferencias» |
| Avisos con el teclado y 120 gastos | `node extra.cjs` | 9 comprobaciones bien, 0 fallan; ver «Problemas» |
| Android | en `app/`: `npx expo export --platform android --max-workers 1 --output-dir <carpeta temporal>` | Sale 0: `entry-….hbc`, 3.7 MB, 1506 módulos |
| Mutantes de Rust | `infra/ci/mutantes.sh`, en GitHub | 96 % (56 de 58), sobre `2f545b8` |

Los guiones `*.cjs` y `subir.sh` viven en la carpeta temporal del verificador y usan el programa real y PostgreSQL 16 temporal (`con-postgres.sh`, sin Docker), con Playwright. No quedan en el repositorio.

## Por criterio

Los nombres de prueba son de las corridas de arriba; todas pasan. «Datos» y «Servidor» son `datos/tests/base_gastos.rs` y `servidor/tests/base_gastos.rs`.

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 Los gastos de la bodega | Datos: `ca_01_los_gastos_de_la_bodega`, `_los_meses_vecinos`, `_los_bordes_de_cada_periodo`, `_el_cambio_de_anio`. Servidor: `ca_01_los_gastos_en_el_resumen_y_en_su_lista`, `_sin_ventas_o_sin_ganancia_van_igual` | Cumplido |
| CA-2 Repetir no suma | Datos: `ca_02_repetir_no_anota_otro`, `_diez_a_la_vez`. Servidor: `ca_02_anotar_repetir_y_quitar`, `_diez_a_la_vez_un_201`. Web: ver CA-13 | Cumplido |
| CA-3 Quitar | Datos: `ca_03_quitar_y_no_revivir`, `_diez_quitando_a_la_vez`. Servidor: `ca_02_anotar_repetir_y_quitar`. Web: la fila queda con quién y cuándo, y deja de sumar | Cumplido |
| CA-4 Qué fechas valen | Datos: `ca_04_la_medianoche_de_lima`, `_que_fechas_valen`. Dominio: `gastos.rs`. Servidor: `ca_04_las_fechas_por_la_ruta` | Cumplido |
| CA-5 Lo que no sirve | Dominio: `gastos.rs`. Servidor: `ca_05_lo_que_no_sirve` | Cumplido |
| CA-6 Cada bodega lo suyo | Datos: `ca_06_dos_bodegas_con_los_mismos_identificadores`. Servidor: `ca_06_cada_bodega_solo_lo_suyo` y `base_aislamiento.rs` | Cumplido |
| CA-7 Solo el dueño, y el concepto no sale | Servidor: `ca_07_solo_el_dueno`, `pesada_ca_07_pierde_el_rol_esperando_turno`, `pesada_ca_07_el_concepto_no_va_al_registro`, `costos.rs` (`ca_07_un_gasto_sembrado_se_denuncia`). Datos: `ca_07_el_concepto_no_se_muestra`, `_borrar_la_bodega_se_lleva_sus_gastos`, `adversarial_permisos.rs`. En la base actualizada, `mb_plataforma` no tiene ningún permiso sobre `gastos` | Cumplido |
| CA-8 Las compras | Datos: `ca_08_las_compras_de_la_bodega`, `_el_dia_de_una_compra_es_el_de_lima`. Servidor: `ca_08_las_compras_por_la_ruta`. Web: tres «Llegó más» | Cumplido |
| CA-9 Páginas | Datos: `ca_09_ciento_veinte_gastos`, `_ciento_veinte_compras`, `_el_orden_de_los_gastos`. Servidor: `ca_09_las_paginas_por_la_ruta`. Web: con 120 gastos, bajando se ven los 120 y la suma S/ 120.00 | Cumplido |
| CA-10 Plazo y migrar | Servidor: `pesada_ca_10_con_la_bodega_llena` (200 000 movimientos, 3 000 llegadas, 2 000 gastos; exige la mediana de 5 en 0.5 s o menos en las dos listas, el resumen, anotar y quitar; no imprime los tiempos). Datos: `ca_10_migrar_una_base_de_la_015_no_cambia_filas_ni_permisos`. Además, con los programas reales: ver abajo | Cumplido |
| CA-11 La tarjeta | App: `gastos/tarjeta.test.tsx` (8). Web: la tarjeta cambió al volver, sin esperar el minuto (1.6 s con la navegación) | Cumplido |
| CA-12 Tres toques y el monto | App: `gastos/anotar.test.tsx`, «CA-12» (2). Web: tras tocar «Luz» el cursor queda en el monto; a 360×640 con 403 de alto visible, monto y botón enteros y sin tapar | Cumplido; con un aviso puesto, ver «Problemas» |
| CA-13 No se anota dos veces | App: `anotar.test.tsx`, «CA-13» (9). Web: dos toques, una fila; respuesta perdida, el segundo toque manda el mismo `id` y dice «Ya estaba anotado: S/ 2.00 de Agua.» | Cumplido |
| CA-14 Quitar pregunta antes | App: `gastos/quitar.test.tsx` (9 de CA-14). Web: «Sí, quitar» tocado enseguida no quitó; «No» mide y cae igual que «Anotar gasto» (y=768, 350×56 a 390×844) | Cumplido |
| CA-15 Sin internet | App: `lista.test.tsx` y `quitar.test.tsx`, «CA-15» (3). Web: «Necesita internet», lo escrito sigue, el botón se apaga y se enciende solo; con lista, «Sin internet. Puede faltar lo último que anotaste.» | Cumplido |
| CA-16 Nada se guarda | App: `gastos/celular.test.tsx` (7). Web: en `localStorage`, `sessionStorage`, IndexedDB y OPFS no está el concepto anotado ni el proveedor (el catálogo sí está) | Cumplido |
| Botones de 48 y letra de 14 | Medidos en la web en los tres tamaños: ninguna letra de menos de 14. «Cerrar» y «Volver» miden 46 más 1 de borde tocable, como en las demás pantallas | Cumplido |
| Cobertura de 90 % | Ver abajo | Cumplido |
| Mutantes en 80 % | GitHub | Cumplido: 96 % |

## La versión web contra la suma a mano

Se anotaron en la app: Luz 86.40 (hoy), Bolsas 12.00 (hoy), Pasajes al mercado 14.50 (5 días antes, el 22) y una Luz mal escrita de 8.64 (ayer). Por la ruta: Alquiler 350.00 (1 de diciembre) y Agua 41.30 (30 de noviembre). Vendido: 2 leches y 5 panes, S/ 10.50 en efectivo; ganancia S/ 1.40.

| A mano | Hoy | 7 días (21 al 27) | Este mes |
| --- | --- | --- | --- |
| Con la mal escrita | 86.40 + 12.00 = 98.40 | 98.40 + 14.50 + 8.64 = 121.54 | 121.54 + 350.00 = 471.54 |
| Tras quitarla | 98.40 | 112.90 | 462.90 |

«Resumen» dio esas seis cifras. «Vendiste S/ 10.50» y «S/ 1.40 ganancia» no cambiaron con ningún gasto. Antes de anotar, la tarjeta decía «No anotaste gastos.» en los tres periodos. «Noviembre» trajo 1 gasto, S/ 41.30.

Compras con «Llegó más»: 12 leches por 45.60, 20 kg de papa por 45.00 y 50 panes sin monto. «Compras» dijo «Compraste S/ 90.60», «3 compras», «1 sin lo que pagaste»; tocar una abre su producto.

## Base de la 015 actualizada

Sembrada con el programa de `35104b4` (2 productos, 2 llegadas, 4 ventas; 44 filas en 15 tablas) y migrada con el de `d36d5c4`.

- Tabla nueva: solo `gastos`. Ninguna fila de antes cambió; `_sqlx_migrations` suma una.
- Los permisos de antes son los mismos. En `gastos`, `mb_tienda` lee, agrega 6 columnas y cambia `quitado_en` y `quitado_por`; `mb_plataforma`, nada.
- La sesión de antes sirve. El resumen es igual salvo `gastos: 0`. Las 2 llegadas de antes salen en «Compras» (S/ 45.60, 1 sin monto), y ya se puede anotar.

## Cobertura por archivo

Líneas. TypeScript con `jest --coverage` de la corrida de arriba. Rust con `-C instrument-coverage`, con `gastos`, `base_gastos`, `base_aislamiento`, `costos`, `base_resumen` y `base_migracion`, sin las `pesada_…`.

- Rust, nuevos: `datos/src/gastos.rs`, `servidor/src/gastos.rs` y `dominio/src/gasto.rs`, 100 %.
- Rust, cambiados: `datos/src/resumen.rs`, 100 %; `dominio/src/dia.rs`, 97 % (falta la salida de un texto de mes mal armado); `servidor/src/resumen.rs`, 99 %; `servidor/src/lib.rs` y `filas.rs`, 94 %. `servidor/src/fallo.rs` queda bajo en este recorte porque sus otros errores los prueban otros archivos.
- App, nuevos: 100 % en `HojaGasto.tsx`, `TarjetaGastos.tsx`, `gastos/gastos.ts`, `gastos/textos.ts` y `useAtras.ts`; `useMes.ts`, 99 %; `app/gastos.tsx`, 98 %; `PreguntaQuitar.tsx`, 94 %.
- App, cambiados: `resumen/Piezas.tsx`, `app/resumen.tsx`, `ventas/Flechas.tsx` y `TarjetaSuma.tsx`, 100 %.
- `cliente/src/acceso.ts` no se mide (está fuera de `app/`); lo usan las pruebas de la app.

## Problemas

Ninguno alto ni medio. Uno bajo:

1. **A 360×640, con el teclado abierto, un aviso de la hoja tapa la casilla del monto.** Visto en la web, quitando a la pantalla el alto del teclado (403 visibles).
   - Se repite: «Gastos y compras», «Anotar gasto», «Luz», y sin escribir el monto tocar «Anotar gasto». Igual con 0, con 100000 y sin concepto.
   - Pasa: «Escribe cuánto gastaste.» y el botón ocupan el sitio de la casilla. Hay que desplazar la hoja, o escribir (el aviso se va).
   - Falta mirarlo en un celular real.

## Diferencias con el diseño

Comparadas con P1: 16c (con y sin gastos), 35 (gastos, compras, ninguno, sin internet y 360×640), 36 (anotar, sin respuesta y 360×640) y 37. Coinciden en orden, textos, cifras y disposición.

Para que el usuario mire:

- **36 a 360×640 con el teclado**: bajo el monto asoma cortado el rótulo «¿Cuándo fue?», por encima del botón; en el dibujo no se ve. Los seis para tocar se deslizan y «Alquiler» queda cortado en el borde; al deslizar se llega a «Bolsas».
- **Barras de «Resumen» algo más grises** que en el dibujo (ya pasaba en la 015).
- **Sin dibujo, montos y textos largos**: nada sale cortado. Un concepto o nombre de 40 letras va en 3 a 5 renglones y una compra queda muy alta; en la tarjeta de la suma la cantidad baja bajo el monto; «Anotar gasto de S/ 99999.99» va en dos renglones a 360. En la casilla el concepto largo se ve por partes.

## Cómo probar los gastos (para el README)

Sirve para ver que anotas y quitas gastos, que ves tus compras y que **Resumen** los cuenta. Usa datos inventados. Las cifras de abajo salen si la bodega no tiene otros gastos.

1. Levanta el servidor con `docker compose -f infra/docker-compose.yml up -d --build` y corre `npm run app`, como en **Cómo empezar**.
2. Entra con tu cuenta de prueba.
3. Toca **Resumen** y baja hasta **Gastos**. Dice «No anotaste gastos.». Toca **Anotar un gasto**: se abre **Gastos y compras**.
4. Toca **Anotar gasto** y toca **Luz** (o escribe en **¿En qué gastaste?**). Escribe 86.40 en **¿Cuánto?**, deja «Hoy» en **¿Cuándo fue?** y toca **Anotar gasto de S/ 86.40**. Sale «Listo. Anotaste S/ 86.40 de Luz.».
5. Anota uno de ayer: toca **Anotar gasto**, toca **Pasajes**, escribe 14.50, toca una vez la flecha de la izquierda junto a «Hoy» (pasa a decir «Ayer») y toca **Anotar gasto de S/ 14.50**.
6. Toca la flecha de arriba a la izquierda para volver a **Resumen**. En **Hoy**, **Gastos** dice S/ 86.40; en **7 días** y **Este mes**, S/ 100.90 (si hoy es día 1, ayer cuenta en el mes pasado). Debajo dice «No están restados de tu ganancia ni de tu efectivo.», y tu ganancia no cambió.
7. Toca **Ver gastos** y toca el de **Pasajes**. Sale **¿Quitar este gasto?**. Toca **No**: sigue ahí. Tócalo otra vez y toca **Sí, quitar**: sale «Quitaste el gasto.» y la suma baja.
8. Anota una compra: vuelve a **Resumen**, toca **Productos**, toca un producto y toca **Llegó más**. Escribe en **¿Cuánto llegó?**, en **¿Cuánto pagaste por todo? (opcional)** y en **¿A quién le compraste? (opcional)**, y toca **Sumar N al stock** (N es lo que llegó).
9. Entra otra vez a **Gastos y compras** (por **Resumen**, en la tarjeta **Gastos**) y toca **Compras**. Arriba dice **Compraste** con lo pagado; una compra sin monto sale con «—» y se cuenta como «sin lo que pagaste». Las compras no suman en **Gastos**.
10. Las flechas junto a **Este mes** llevan a otros meses que tengan algo.
11. Pon el celular en modo avión. Con la lista a la vista, sal de la app y vuelve: en un momento avisa «Sin internet. Puede faltar lo último que anotaste.» y bajo **Anotar gasto** dice «Necesita internet». Si entras sin haber visto la lista, dice «Para ver tus gastos necesitas internet.».

## Solo en un celular real

El teclado de Android sobre la hoja a 360×640 (la web no lo tiene: se imitó achicando la pantalla), el lector de pantalla, la letra grande, el botón de atrás, el modo avión de verdad y la app en segundo plano. El paso 1 de «Cómo probar» (Docker) no se pudo correr aquí. Lo demás, en `POR-PROBAR.md`.
