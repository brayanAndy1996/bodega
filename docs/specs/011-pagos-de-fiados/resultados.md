# 011 · Resultados

## Escenarios reservados

5 escenarios escritos antes del código, sin que quien programó los viera. SHA-256 del archivo: `28f44c6fea2f217bc21b9c5b52fa86b70f2f4f3871f94049d1dab726ac6ac849`. Pasan los 5 tal como se escribieron, a la primera; ninguno se tocó y ningún monto chocó con `valores.md`, tampoco con su segunda regla de redondeos. Ya están en `api/crates/servidor/tests/base_escenarios_011.rs`, y con ellos dentro `base_stock.rs`, que exige la comprobación de saldos a toda prueba con base, sigue en verde (25 de 25).

## Verificación

2026-12-24, sobre `b5dde3c`. Verificó un tester que no escribió el código. `f05db79`, posterior, solo cambia documentos.

**De los 31 criterios, 30 se cumplieron a la primera. CA-24 no del todo, por el problema 1**, que quedó con **una prueba en rojo a propósito** y se corrigió después, en `a903fa7`: hoy se cumplen los 31. No hubo ninguna diferencia de dinero.

| Corrida | Comando | Salida |
| --- | --- | --- |
| Rust | en `api/`: `scripts/con-postgres.sh cargo test --workspace --locked`, corrida por el orquestador en `b5dde3c` | 876 pasan, 0 fallan |
| Reservados y lo agregado en Rust | en `api/`: `scripts/con-postgres.sh cargo test -p servidor --locked --test base_escenarios_011 --test base_stock --test base_pagos_reglas`, y `-p datos --test base_anular_fiado` | 5, 25, 6 y 16 pasan, 0 fallan |
| Plazos de CA-18 | dentro de `base_pagos_reglas`: `pesada_ca_18_doscientos_mil_movimientos` | Pasa |
| App | en `app/`: `npx jest --maxWorkers=2`, corrida por el orquestador en `b5dde3c` | 6957 pasan, 0 fallan |
| App, con las 11 pruebas de abajo | en `app/`: `npx jest --maxWorkers=2 --coverage` | 6967 pasan, 1 falla: la prueba en rojo del problema 1 |
| App, después del arreglo | en `app/`: `npx jest --maxWorkers=3`, corrida por el orquestador en `0f87c40` | 6968 pasan, 0 fallan |
| Orden | lint, tipos y `infra/ci/generados.sh`, por el orquestador; `eslint` de `app/src/clientes`, `tsc`, `cargo clippy -p datos -p servidor --all-targets --locked -- -D warnings` y `cargo fmt --all --check`, otra vez con las pruebas nuevas | Limpio |
| Mutantes de Rust | `infra/ci/mutantes.sh`, en GitHub, sobre `b5dde3c` | 100 % (46 de 46) |
| Todo con Docker | nivel 2, en GitHub, sobre `b5dde3c` | Verde: base, rust, js, extremo, reglas y generados |
| Pagar, anular, cortes, dos navegadores, vendedor, enlaces | `node flujo.cjs 390` y `360` | 8 casos en los dos tamaños. A 360×640, 184 de 184. A 390×844, 5 casos bien a la primera; los otros 3 tropezaron con el guion, se corrigió y pasan 60 de 60 |
| Capturas | `node extra.cjs` | 32 comprobaciones bien; las 2 que fallaron eran una suma mal hecha en el guion (33.57, no 34.57) |
| Actualizar desde la 010 | `node antes.cjs`: programa y app de `3f5a5a5`, y después los de hoy | 26, 0 fallan |

Los `.cjs` son guiones temporales, como en la 010: la app exportada para web contra el programa real y PostgreSQL 16 temporal, con Playwright. No quedan en el repositorio. La red se corta, da 503 o pierde la respuesta por celular: «se pierde» es que el servidor hace el trabajo y su respuesta no llega. El lector de pantalla, el botón de atrás y la tiquetera no existen ahí: solo están en las pruebas.

«App real» son esos guiones; `ca_…`, pruebas de Rust; `.test.ts` y `.test.tsx`, de la app.

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 Vectores | `ca_01_los_veinticuatro_pagos_van_al_final`, `ca_01_los_casos_de_antes_no_cambian`, `calculo.test.ts` | Cumplido |
| CA-2 CO-06 | `ca_02_co_06_carmen_paga_una_parte`. App real: 22.50, 12.50 y 29.50 en la pantalla y en la base | Cumplido |
| CA-3 «Pagar» | `ca_03_la_tabla_de_pagar`, `ca_03_el_redondeo_es_una_fila_mas`, `ca_03_se_perdona_de_uno_a_nueve_centimos_y_nunca_diez` | Cumplido |
| CA-4 Repetir | `ca_04_repetir_un_pago_no_resta`, `ca_04_veinte_a_la_vez_anotan_uno`, `ca_04_el_mismo_identificador_con_otros_datos`, `ca_04_cortado_y_repetido_queda_uno_entero` | Cumplido |
| CA-5 Dos celulares | `ca_05_dos_pagos_de_quince_contra_veinte`, `ca_05_cuarenta_de_un_sol_contra_treinta`. App real: dos navegadores con 15.00 contra 20.00, uno entra y debe 5.00 | Cumplido |
| CA-6 Mientras le fían | `ca_06_pagar_mientras_le_fian`, `ca_06_veinte_fiados_y_veinte_pagos_a_la_vez`; reservado `cobran_los_dos` | Cumplido |
| CA-7 Rechazos | `ca_07_lo_ajeno_es_como_lo_que_no_existe`, `ca_07_lo_que_no_se_acepta`, `ca_07_un_pago_que_no_se_entiende_da_400`, `base_aislamiento.rs` | Cumplido |
| CA-8 Anular un pago | `ca_08_la_deuda_vuelve_con_su_redondeo`, `ca_08_veinte_anulaciones_a_la_vez`, `ca_08_un_vendedor_no_anula_un_pago`. App real: el vendedor lee «Solo el dueño puede anular un pago.», nada cambia, y su 403 es igual si el pago no existe | Cumplido |
| CA-9 CO-07 | `ca_09_co_07_lucia_queda_a_favor`. App real: 17.00, 7.00, −10.00 y 2.00; el stock vuelve a 24, 24, 24 y 3 000 g | Cumplido |
| CA-10 Qué redondeo se quita | `ca_10_la_tabla_de_que_redondeo_se_quita`, `ca_10_lo_perdonado_nunca_pasa_de_lo_fiado` y dos nuevas; ver «La consulta que devuelve» | Cumplido |
| CA-11 Anular un fiado | `ca_11_*` en `datos` y `servidor`. App real: con corte, 503 y respuesta perdida, una sola anulación | Cumplido |
| CA-12 Páginas | `ca_12_fiados_y_pagos_llegan_en_tres_paginas`; reservado `la_cuenta_que_cambia_mientras_se_lee` | Cumplido |
| CA-13 La base sola | `ca_13_la_base_rechaza_lo_que_no_cuadra`, `ca_13_una_bodega_se_va_con_sus_pagos`, `adversarial_permisos.rs` | Cumplido |
| CA-14 Siempre cuadra | Corre tras cada prueba con base; `ca_14_cada_descuadre_nuevo_hace_fallar_la_prueba`. App real: 0 descuadres al final de cada caso que mueve dinero | Cumplido |
| CA-15 Al azar | `ca_15_cuentas_al_azar_1` a `_4`, 500 cada una | Cumplido |
| CA-16 Vendedor y costos | `ca_16_el_vendedor_hace_lo_mismo_y_nada_delata_costos`, `ca_16_anular_una_que_no_es_fiada_responde_igual`. App real: un vendedor cobra y anula un fiado | Cumplido |
| CA-17 Nadie delata | `ca_17_un_nombre_no_sale_al_pagar_ni_al_anular`. App real: ni el registro del servidor ni la bitácora dicen un nombre o un celular | Cumplido |
| CA-18 Plazos y migrar | `pesada_ca_18_doscientos_mil_movimientos`, `ca_18_si_la_base_no_responde`, `ca_18_migrar_una_base_de_la_010`. App real: ninguna fila cambió en 13 tablas, dos de ellas vacías | Cumplido |
| CA-19 Tres toques | App real: 3 toques. `pagar.test.tsx`; a 360×640 con el teclado, `medidas-pagos.test.tsx` | Cumplido |
| CA-20 Antes de confirmar | App real y `pagar.test.tsx`, texto por texto | Cumplido |
| CA-21 Sin respuesta | App real: cortada, 503 y perdida, un pago cada vez; salir y volver abre el mismo monto; al recargar, el pago está. `pagos.test.ts`, `adversarial-pagos.test.ts` | Cumplido |
| CA-22 Con un fiado por enviar | App real, con una cola de la 010: «Por ahora puedes anotar hasta S/ 43.50.», y al salir, «Todo: S/ 54.00». `pagar.test.tsx`: nunca un vuelto ni «Quedará en cero» | Cumplido |
| CA-23 Sin internet | App real: se apaga, dice por qué, lo escrito sigue y se enciende solo. La hoja, `hoja-pago.test.tsx` | Cumplido |
| CA-24 En ese instante | `pagos.test.ts`, `pagar.test.tsx`, `cuenta-pagos.test.ts`. La deuda se pone al día siempre | Cumplido, tras el problema 1 |
| CA-25 «Cuenta» | App real: abre la venta y vuelve; tocar un pago abre su hoja. `cuenta-pagada.test.tsx`, `cuenta-pagos.test.ts` | Cumplido |
| CA-26 Dos toques | App real: dos toques en el punto de «Anular pago», y «Sí, anular» enseguida, no piden nada. `hoja-pago.test.tsx`, `anular-fiado.test.tsx` | Cumplido |
| CA-27 Saldo a favor | App real: «Cuenta», «Fiados», «Cobrar», su hoja y «Venta registrada», con las tres frases. `saldo-a-favor.test.tsx` | Cumplido |
| CA-28 Anular un fiado | App real: desde «Venta», con cortes, repetida y ya anulada desde otro lado, nunca dice «Devuelve». Desde «Venta lista», en la cola y no aceptada, `anular-fiado.test.tsx` | Cumplido |
| CA-29 El papel | `papel-fiado.test.ts`, letra por letra | Cumplido |
| CA-30 Enlaces | App real: con monto, medio e identificador en la dirección, la casilla sale vacía y ninguna hoja se abre. `pagar.test.tsx`, `cuenta-pagada.test.tsx` | Cumplido |
| CA-31 Al salir, y desde la 010 | App real: tras «Salir» no queda el pago a medias; con la app de la 010 siguen la lista, la cola y la venta a medias. `salir-con-pago.test.ts`, `desde-la-010.test.ts` | Cumplido |

## Problemas

1. **Si otro celular ya le cobró todo, no se dice que este pago no se anotó** (media). **Corregido en `a903fa7`** con el arreglo de abajo; en R1 lo leyó quien no lo escribió. Dos celulares cobran S/ 20.00 a la misma persona a la vez. El que pierde recibe el 409 y la deuda queda en cero, pero la pantalla pasa a «No te debe nada.» y se come el mensaje. Quien acaba de recibir los billetes puede creer que quedó anotado, y la persona pagó dos veces. Los datos están bien. `valores.md` manda mostrar el mensaje del servidor. Lo mismo pasa con «Este pago ya se había anotado, y después se anuló.» si ya no debe. Arreglo: en `RegistrarPago.tsx`, en «No debe», `problema ? <Aviso …>` en lugar de `problema?.mirarCuenta`. Probado en una copia: pasan las 161 pruebas de pagar y de cuentas. Prueba: `pagar.test.tsx`, «otro celular ya le cobró todo…».

Visto y sin efecto hoy: la app de la 010, contra el servidor nuevo, muestra un pago como «Se llevó fiado». La deuda sí está bien. Nadie usa todavía la app; importa si algún día se actualiza el servidor antes que los celulares.

## Lo que nadie más había revisado

Se leyeron enteros `pagos.ts`, `RegistrarPago.tsx` y `devolver`. Hacen lo que dicen `plan.md` y `valores.md`, salvo el problema 1.

- **`pagos.ts`**: 2 pruebas nuevas. Un 422 por cambiar solo el medio (8.57 con Yape sin respuesta, y después en efectivo) no borra la duda; con dos pagos en duda, primero el más antiguo, y cada uno se aclara por su lado.
- **«Todo»**: 8 pruebas nuevas, sin contar la del problema 1; casi nada lo probaba. Se suelta si la deuda sube o baja, no se vuelve a elegir solo, sigue elegido y se rehace al cambiar de medio, y una parte escrita no se borra. App real: con «Todo» tocado, otro celular le fía y el botón se apaga solo.
- **Errores a propósito**: 6 en la app, de a uno, en una copia. Las pruebas detectan los 6; 4 de ellos, solo las nuevas.

### La consulta que devuelve

Los mutantes de GitHub no tocan SQL. Se pusieron a mano 16 errores en la consulta de `devolver`, en una copia, contra `base_pagos_azar`, `base_anular_fiado`, `base_pagos` y los reservados. Se detectaban 13. De los otros 3, uno solo quita `MATERIALIZED` y no cambia el resultado, solo el plazo. Los otros 2 eran huecos de las pruebas, y no del código. Ya tienen la suya, con los montos hechos a mano:

- `ca_10_lo_perdonado_puede_ser_igual_a_lo_fiado`: con 0.03 fiados y 0.03 perdonados no se quita nada. Queda a favor 5.00, no 4.97.
- `ca_10_lo_que_ya_se_quito_no_cuenta_como_perdonado`: el redondeo que se va por la primera regla no cuenta en la segunda. Queda a favor 13.48, no 13.45.

## Cobertura por archivo

Líneas. Rust con `-C instrument-coverage`, sin las pruebas `pesada_…`; TypeScript con `jest --coverage`.

- Rust, nuevos: 100 % en `dominio/src/pagos.rs` y `servidor/src/pagos.rs`; `datos/src/pagos.rs`, 98 %. `contratos/src/pagos.rs` solo tiene tipos.
- Rust, cambiados: 100 % en `contratos/src/clientes.rs`, `datos/src/clientes.rs`, `datos/src/hechas.rs` y `servidor/src/hechas.rs`; `datos/src/ventas.rs` y `servidor/src/clientes.rs`, 99 %; `servidor/src/lib.rs`, 99 %; `servidor/src/fallo.rs`, 98 %; `datos/src/lib.rs`, 91 %.
- App, nuevos: 100 % en `pagos.ts`, `HojaPago.tsx`, `PagoAnotado.tsx`, `Nota.tsx` y `useSinApuro.ts`; `RegistrarPago.tsx`, 99 %; `pagar/[cliente].tsx`, 91 %.
- App, cambiados: 100 % en `cuenta/[id].tsx`, `fiados.tsx`, `venta-lista.tsx`, `ventas/[id].tsx`, `deuda.ts`, `clientes/textos.ts`, `useClientes.ts`, `recados.ts`, `papel.ts`, `FilaDeCliente.tsx`, `PreguntaAnular.tsx`, `hechas.ts`, `ventas/textos.ts`, `Fondo.tsx`, `Iconos.tsx` y `cliente/src/acceso.ts`; `useCuenta.ts`, 99 %.
- Con Rust instrumentado fallan 21 pruebas de ingreso, registro y PIN, como en la 010: comprobar un PIN tarda más que su plazo. Ninguna es de esta spec, y sin instrumentar pasan.

## Diferencias con el diseño

Comparadas con su dibujo a 390×844: 08g, 26d (4), 07d, 07e, 14c y «Pago anotado». A 360×640: 08g con su dibujo, y las demás sin él. 15c, 29 y 30 las comparó quien hizo esas pantallas. Los textos son iguales.

- **26d, la pregunta y recién anulada**: la frase parte en otro lugar, y «Lucía.» queda sola en el segundo renglón. En recién anulada, el cuadro verde es 11 puntos más alto.
- **08g a 390×844**: el título y las tarjetas, de 4 a 9 puntos más arriba.
- **08g a 360×640**: el visto y el título caben en una fila, con 12 puntos de sobra. Con «Guardada en tu celular…» todo ocupa más que en el dibujo: lo de arriba se desplaza 4 puntos, sin tapar nada, y «Nueva venta» va 9 más arriba.
- **07d y 07e**: «Tiene a favor S/ 10.00» en letra normal; en el dibujo, un poco más gruesa.
- **«Pago anotado» a 360×640**, sin dibujo: cabe entero, también con un nombre de dos renglones y redondeo.
- **Recién anulada a 360×640 con un nombre largo**, sin dibujo: «Fiado a» y lo que debe ahora quedan debajo de «Listo», al desplazar.
- No se pudo comparar «Imprimir» en 08g y 26d: la web no imprime. Sin tiquetera, «Volver al inicio» ocupa el renglón.

## Solo en un celular real

El teclado sobre «Registrar pago»; el botón de atrás en «Pago anotado» y con la pregunta puesta; el lector de pantalla; la letra grande, sobre todo el visto de 08g a 360×640; el modo avión de verdad, y el papel. Lo demás, en la tabla «Para `POR-PROBAR.md`» de `tasks.md`.
