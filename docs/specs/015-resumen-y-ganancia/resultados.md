# 015 · Resultados

## Escenarios reservados

Ninguno: nivel B. Hubo un ataque corto (`servidor/tests/adversarial_resumen.rs` y `app/src/resumen/adversarial-resumen.test.tsx`).

## Verificación

2026-12-27, sobre `94056fd`. Verificó un tester que no escribió el código. No hizo falta agregar pruebas.

| Corrida | Comando | Salida |
| --- | --- | --- |
| App, entera | en `app/`: `npx jest --maxWorkers=2`, por el orquestador | 8420 pasan en 206 archivos, 0 fallan |
| App, lo que toca la 015 | en `app/`: `npx jest --maxWorkers=1 --selectProjects app --coverage --testPathPatterns 'src/(resumen\|ventas\|clientes\|productos\|calculo\|tiquetera)/'` | 7266 pasan en 172 archivos, 0 fallan |
| Rust, entera | en `api/`: `scripts/con-postgres.sh cargo test --workspace`, por el orquestador, sobre `7b00edc`; más `adversarial_resumen`, 6 de 6 | 1165 pasan, 0 fallan |
| Datos | en `api/`: `scripts/con-postgres.sh cargo test -p datos --locked --no-fail-fast --test base_resumen --test base_resumen_azar --test base_migracion` | 25, 4 y 12 pasan, 0 fallan |
| Servidor | en `api/`: `scripts/con-postgres.sh cargo test -p servidor --locked --no-fail-fast --test base_resumen --test adversarial_resumen --test base_aislamiento --test base_token_cerrado --test costos -- --test-threads 1` | 12, 6, 4, 13 y 6 pasan, 0 fallan |
| Orden | lint, tipos, clippy, fmt y generados, por el orquestador | Limpio |
| Mutantes de Rust | `infra/ci/mutantes.sh`, en GitHub, sobre `33200bb` | 100 % (40 de 40) |
| Versión web contra el servidor real | `node flujo.cjs` | 75 comprobaciones bien, 0 fallan |
| Base de la 014 actualizada | `bash subir.sh` | 18 comprobaciones bien, 0 fallan |
| Capturas | `node estados.cjs`, a 390×844, 360×800 y 360×640 | Sin errores en la página; ver «Diferencias» |

Los `.cjs` y `subir.sh` son guiones temporales, como en la 014: la app de `94056fd` exportada para web contra el programa real y PostgreSQL 16 temporal (`con-postgres.sh`, sin Docker), con Playwright. No quedan en el repositorio.

## Por criterio

Comandos: «Datos», «Servidor» y «App» de la tabla de arriba. Salida: todas las pruebas nombradas pasan.

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 El martes | Datos y Servidor: `ca_01_el_martes_de_la_bodega` en los dos | Cumplido |
| CA-2 Casos sueltos y más vendidos | Datos: `ca_02_un_pago_no_es_una_venta`, `_un_fiado_pagado_con_redondeo`, `_lo_devuelto_es_de_ventas_de_antes`, `_ventas_de_un_dia`, `_co_05_el_ultimo_costo`, `_los_mas_vendidos`, `_los_empatados_van_en_orden_de_bytes`, `_el_que_cambio_de_nombre_y_de_forma`. Servidor: `ca_02_fiados_y_sus_pagos`, `_anuladas_redondeos_y_costos`, `_mas_vendidos` | Cumplido |
| CA-3 Sin costo | Datos: `ca_03_sin_costo_no_se_sabe_y_escribirlo_despues_no_cambia_nada`, `ca_03_costar_cero_o_ganar_cero_no_es_no_saber`. App: «CA-3 · ganancia vacía» | Cumplido |
| CA-4 Redondeos | Datos: `ca_04_el_redondeo_se_resta_una_vez_por_venta`, `ca_04_el_redondeo_de_un_pago_va_en_su_dia` | Cumplido |
| CA-5 Anular y atrasadas | Datos: `ca_05_la_que_llega_tarde_suma_en_su_dia`, `_las_marcadas_de_otro_dia`, `_anular_baja_el_dia_de_la_venta`. Servidor: `ca_05_atrasadas_y_anuladas_en_su_dia`. Web: ver abajo | Cumplido |
| CA-6 Medianoche y periodos | Datos: `ca_06_la_medianoche_de_lima`, `_los_periodos`, `_los_primeros_dias_de_enero`, `_hoy_es_el_de_lima`. Servidor: `ca_06_la_medianoche_de_lima` | Cumplido |
| CA-7 Quién ve qué | Servidor: `ca_07_sin_ganancia_ni_senal_de_costos`, `ca_07_quien_puede_mirar`, `ningun_rodeo_le_dice_al_vendedor_si_hay_costos`, `quien_deja_de_ser_dueno_en_la_fila_no_ve_la_ganancia`, `al_tomar_el_turno_…`, `costos.rs` y `base_token_cerrado.rs` | Cumplido |
| CA-8 Cada bodega lo suyo | Datos: `ca_01_dos_bodegas_con_los_mismos_identificadores`. Servidor: `ca_08_cada_bodega_solo_lo_suyo` y `base_aislamiento.rs` | Cumplido |
| CA-9 Un solo instante | Datos: `ca_09_lo_que_pasa_en_medio_no_entra`, `ca_09_mientras_otro_vende_cada_respuesta_es_de_un_instante`. Servidor: `con_todo_repetido_y_a_la_vez_cada_cosa_cuenta_una_vez` | Cumplido |
| CA-10 Siempre cuadra | La segunda cuenta corre al terminar cada prueba con base (`datos/tests/comun`, `servidor/tests/comun`). Datos: `ca_10_si_el_resumen_dice_otra_cosa_la_prueba_falla`, `ca_10_cada_descuadre_del_resumen_se_dice`, `ca_10_bodegas_al_azar_1` a `4`. Servidor: `ca_10_cada_descuadre_se_nota` | Cumplido |
| CA-11 Plazos | Servidor: `pesada_ca_11_doscientas_mil_ventas` (las dos rutas en 0.5 s o menos, con 30 pedidos a la vez la otra bodega vende en menos de 1 s) y `pesada_ca_11_con_la_base_congelada` (503 en 3 s). La prueba exige los plazos; no imprime los tiempos | Cumplido |
| CA-12 Migrar | Datos: `ca_12_migrar_una_base_de_la_014_no_cambia_filas_ni_permisos`. Además, con el programa de `586ccd2` y datos: ver abajo | Cumplido |
| CA-13 Cómo se llega | App: `resumen/pantalla.test.tsx`, «cómo se llega y los periodos» (4). Web: desde la barra | Cumplido |
| CA-14 Textos | App: `resumen/pantalla.test.tsx`, «el martes». Web: los textos en el servidor real y en las capturas | Cumplido |
| CA-15 Barras | App: `calculo/resumen.test.ts` y «CA-15 · las barras». Web: el lector oyó «… sábado S/ 9.00, hoy S/ 21.00»; con las cifras del martes miden 62, 51, 80, 88, 54, 77 y 58 | Cumplido |
| CA-16 Quien no es dueño | App: `useResumen.test.ts` (3) y `pantalla.test.tsx`. Captura con 403: dos cuadros, sin avisos de costo | Cumplido |
| CA-17 «Hoy vendiste» | App: `resumen/inicio.test.tsx` y `useResumen.test.ts`, «algo cambió» y «ventas en la cola» (50 ventas, un pedido). Web: tras cobrar y anular, «Resumen» cambió sin recargar | Cumplido |
| CA-18 Por enviar y sin internet | App: `pantalla.test.tsx`, `inicio.test.tsx`, `useResumen.test.ts`. Web: «Falta enviar 1 venta.» y «Sin contar 2 por enviar» sin sumarse; sin cifras, «Probar de nuevo»; se vendió sin señal | Cumplido |
| CA-19 Cambia el día | App: «CA-19» en `useResumen`, `pantalla` e `inicio`. Web: al mover un día el reloj del celular sin señal, no quedó ninguna cifra | Cumplido |
| CA-20 «Lo más vendido» | App: `inicio.test.tsx`, «CA-20». Web: salen con el precio del catálogo y «Ver todos» abre «Productos» | Cumplido |
| CA-21 Nada se guarda | App: `resumen/celular.test.tsx` y `useResumen.test.ts`, «al cambiar de cuenta» | Cumplido |
| CA-22 A 360×640 | App: `resumen/medidas.test.tsx` (22). Captura a 360×640: vendido y sus tres cuadros se ven sin desplazar, también con los dos avisos | Cumplido |
| Botones de 48 y letra de 14 | Medidos en la web en los tres tamaños: ningún botón de menos de 48 ni letra de menos de 14 | Cumplido |
| Cobertura de 90 % | Ver abajo | Cumplido |
| Mutantes en 80 % | GitHub sobre `33200bb`: 100 % (40 de 40) | Cumplido |

## La versión web contra la suma a mano

Costos: leche 3.80 (anotado desde «Llegó más»: 12 por 45.60), gaseosa 2.00; el pan sin costo. Se hizo con los pasos del README: 2 leches en efectivo, fiado de 2 gaseosas y 1 leche, 5 panes en efectivo, cobro de 8.50 en efectivo, 1 leche en efectivo anulada. Después, un segundo celular vendió sin señal 3 gaseosas en efectivo con el reloj un día atrás, el dueño lo cerró y se entregó.

| A mano | Vendido | Ventas | Ganancia | Efectivo |
| --- | --- | --- | --- | --- |
| Hoy | 9.00 + 10.50 + 1.50 = 21.00 | 3 | 1.40 + 2.70 = 4.10 | 9.00 + 1.50 + 8.50 = 19.00 |
| 7 días y mes, con la de ayer | 30.00 | 4 | 4.10 + 3.00 = 7.10 | 19.00 + 9.00 = 28.00 |

- «Inicio», «Resumen» y «Ver ventas» dieron esas cifras. Sin costo 1.50, fiado 10.50 y de pagos 8.50.
- La de ayer entró con fecha de ayer y marcada: «Hoy» no cambió, «7 días» y «Este mes» sí, y la barra del sábado quedó en 9.00.
- Al anularla: «Anulaste S/ 9.00 en efectivo de ventas de antes…» en «Hoy», y «7 días» volvió a 21.00 sin esa frase.

## Base de la 014 actualizada

Sembrada con el programa de `586ccd2` (9 ventas de 4 meses y días distintos, 3 anuladas, un fiado y un pago), migrada con el de `94056fd`.

- Ninguna fila cambió en 14 tablas, y la sesión de antes sirve.
- A mano (vendido, ventas, efectivo, de pagos, fiado, devuelto, ganancia, sin costo), igual a lo que respondió:
  - Hoy: 13.50, 2, 9.50, 5.00, 0.00, 19.50, 2.10, 0.00.
  - 7 días: 30.60, 5, 14.60, 5.00, 12.00, 15.00, 6.10, 5.15.
  - Este mes: 75.60, 6, 59.60, 5.00, 12.00, 15.00, 13.10, 5.15.
- Barras 0, 0, 0, 12.00, 0, 5.10 y 13.50, y los más vendidos de los tres periodos, también.

## Cobertura por archivo

Líneas. TypeScript con `jest --coverage` de la corrida de arriba; Rust con `-C instrument-coverage`, con los archivos de prueba del resumen y los de sesiones, sin las `pesada_…`.

- Rust, nuevos: `datos/src/resumen.rs` y `servidor/src/resumen.rs`, 100 %. `contratos/src/resumen.rs` solo tiene tipos.
- Rust, cambiados: `servidor/src/filas.rs`, 100 %; `servidor/src/sesion.rs`, 95 %; `servidor/src/lib.rs`, 94 %.
- App, nuevos: 100 % en `calculo/resumen.ts`, `app/resumen.tsx`, `useResumen.ts`, `Piezas.tsx`, `TarjetaHoy.tsx`, `LoMasVendido.tsx` y `PorEnviar.tsx`; `resumen/resumen.ts`, 100 %; `resumen/textos.ts`, 97 %.
- App, cambiados: 100 % en `Barra.tsx`, `Iconos.tsx`, `clientes/pagos.ts` y `app/ventas/index.tsx`; `ventas/ventas.ts`, 99 %; `useVentasDelDia.ts` y `app/inicio.tsx`, 97 % o más.
- `cliente/src/acceso.ts` no se mide (está fuera de `app/`). Lo prueba `resumen/cliente.test.ts` (25).
- Con Rust instrumentado fallan 3 pruebas de «ocho a la vez» (`base_acceso`, `base_celulares`), como en la 013 y la 014: comprobar un PIN tarda más que su plazo. Sin instrumentar pasan (12 y 22).

## Problemas

Ninguno alto ni medio. Bajos:

1. **Los pasos del README, «Cómo probar el resumen y la ganancia», saltan botones.** Se repite siguiéndolos en una bodega nueva:
   - Paso 3: tras «Llegó más» hay que escribir «¿Cuánto llegó?» y tocar «Sumar 12 al stock» (con el número que sea). Solo dice «escribe cuánto pagaste».
   - Paso 5: en una bodega sin clientes hay que tocar «+ Cliente nuevo», escribir el nombre y «Guardar cliente»; el botón final no es «Confirmar venta» sino «Fiar S/ 10.50 a Cliente de prueba».
   - «Si no hay internet, sale: «Para ver tu resumen necesitas internet.»» Solo sin cifras todavía; si ya se habían visto, quedan con «Sin internet. Puede faltar lo último que se vendió.»
   - Los demás textos y botones están tal cual. El paso 1 (Docker) no se pudo correr aquí.
2. **En la web, a 360 de ancho, «en efectivo» de S/ 100000.00 sale cortado («100000.…»)** en «Resumen». La web no achica la letra (`adjustsFontSizeToFit` no funciona ahí); Android sí debería. Con S/ 12345.60 se lee entero. Mirar en un celular real.

## Diferencias con el diseño

Comparadas con P1: 16b (hoy, abajo, 7 días, sin costo, pérdida, sin ventas, sin internet, sin cifras, sin ganancia y 360×640) y 02i (normal, por enviar y 360×640). Coinciden en orden, textos, cifras y medidas. A 360, «Sin código de barras» y «Toca para agregar» van en un renglón; el «+» va arriba; hay 12 entre la casilla, la tarjeta, el título y «Lo más vendido»; a 390×844 «Lo más vendido» se ve entero sin desplazar.

Para que el usuario mire:

- **Periodos de 48 de alto y no 44**, a propósito: lo de abajo baja unos puntos.
- **Barras claras algo más grises** que en el dibujo: la app usa el verde de `tokens.json` al 38 % (en pantalla `#a0c6b9`) y el dibujo `#9fcfbb` (`#9fceba`). La raya gris de un día en 0 se ve casi igual.
- **Monto largo**: «Vendiste» y los cuadros quitan «S/» (se lee «123456.70» y «12345.60 pérdida»); «Inicio» conserva «S/» y quita el dibujo de la canasta.
- **Nombre largo**: en «Lo que más vendiste» va en dos renglones con «…» y la cantidad debajo; en «Lo más vendido», hasta tres con «…».
- **«Lo más vendido» de un producto por kilo** muestra «S/ 22.00» sin «el kilo», como en el dibujo (el lector sí lo dice).
- Sin dibujo: «Inicio» y «Resumen» con montos y nombres largos.

## Solo en un celular real

El lector de pantalla, la letra grande, que la letra se achique en los cuadros, el botón de atrás, el modo avión de verdad y la app en segundo plano. La web no es Android: las capturas sirven para comparar, no para dar por vistas esas cosas. Lo demás, en la tabla «Para `POR-PROBAR.md`» de `tasks.md`.
