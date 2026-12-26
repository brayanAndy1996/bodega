# 013 · Resultados

## Escenarios reservados

6 escenarios escritos antes del código, sin que quien programó los viera. SHA-256 del archivo como se escribió: `e96d9cea4e0efa350894c7a9d31ce380b52ae4ba961c9ecac0a10bc008dac412`. Pasan los 6, a la primera. Se escribieron antes de precisar `valores.md` (cerrar también las vencidas y las de inactivos, `cerrar` propio y el motivo guardado): nada chocó.

Ya están en `api/crates/servidor/tests/base_escenarios_013.rs`, con un solo cambio de nombre: `Casa::nueva` pasó a `Mundo::nuevo`. Con el nombre de antes fallaba `ca_14_ninguna_prueba_con_base_se_la_salta`, de `base_stock.rs`, que reconoce por su nombre a quien lleva la comprobación de saldos. Ningún paso ni valor cambió. SHA-256 de ahora: `7595583527692a2502fe1945917ff92ba26f6d3414c4cad30742c13ad2da953a`.

## Verificación

2026-12-24 y 26, sobre `1aea79c`. Verificó un tester que no escribió el código. `bce2c6d`, posterior, solo cambia documentos.

**Los 27 criterios se cumplen.** No quedó ninguna prueba en rojo. Lo de abajo son observaciones bajas.

| Corrida | Comando | Salida |
| --- | --- | --- |
| Rust, entera | en `api/`: `scripts/con-postgres.sh cargo test --workspace --no-fail-fast`, por el orquestador, sin lo agregado aquí | 979 pasan, 0 fallan |
| Reservados y lo agregado en Rust | en `api/`: `scripts/con-postgres.sh cargo test -p servidor -p datos --locked --test base_escenarios_013 --test base_stock --test base_celulares_carreras` | 6, 25, 36 y 11 pasan, 0 fallan (`base_stock` está en los dos crates) |
| Ataque, aislamiento y cierre | en `api/`: lo mismo con `-p servidor`, `--test base_aislamiento --test base_cerrar_celular --test adversarial_celulares` | 4, 19 y 11 pasan, 0 fallan |
| App | en `app/`: `npx jest --maxWorkers=2 --coverage`, sobre `bce2c6d` | 7468 pasan, 0 fallan |
| Lo agregado en la app | en `app/`: `npx jest --maxWorkers=2 --selectProjects app --testPathPatterns acceso/celulares-pantalla` | 32 pasan, 0 fallan; 3 son nuevas |
| Orden | clippy y generados, por el orquestador; con lo agregado, `cargo clippy -p datos -p servidor --all-targets --locked -- -D warnings`, `cargo fmt --all --check`, `eslint` de esa prueba y `tsc` | Limpio |
| Mutantes de Rust | `infra/ci/mutantes.sh`, en GitHub, sobre `bce2c6d` | Verde en sus 3 partes: 100 % (52 de 52) |
| Todo con Docker | nivel 2, en GitHub, sobre `bce2c6d` | Verde: base, rust, js, extremo, reglas y generados |
| Seis celulares | `node seis.cjs`, a 390×844, 360×800 y 360×640 | 78 comprobaciones bien en cada tamaño, 0 fallan |
| Cada estado de `plan.md` | `node estados.cjs`, en los tres tamaños: 21 estados | Todo se alcanza, nada queda tapado ni cortado, y los botones miden 48 o más |
| Actualizar | `node antes.cjs`: servidor de la 011 (`b7be481`) y app de la 012 (`dcfc4bd`), y después los de hoy | 21 bien, 0 fallan |

Después, con todo lo agregado, el orquestador repitió Rust entera: 986 pasan, 0 fallan. La app entera, con el arreglo del ingreso tardío (R1): 7481 pasan, 0 fallan.

Los `.cjs` son guiones temporales, como en la 011: la app exportada para web contra el programa real y PostgreSQL 16 temporal, con Playwright. No quedan en el repositorio. La web no sabe su modelo: el guion lo agrega al pasar el pedido. El lector de pantalla, el botón de atrás y la letra grande no existen ahí: solo están en las pruebas. En la pregunta, la medición marca «tapado» lo que está detrás de la hoja: es lo que debe pasar.

«App real» son esos guiones; `ca_…`, pruebas de Rust, en `datos` y `servidor`; `.test.ts` y `.test.tsx`, de la app.

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 El sexto | `ca_01_entran_cinco_y_el_sexto_no`, `ca_01_cuarenta_rechazos_no_gastan_nada`, `ca_01_repetir_el_registro_con_la_bodega_llena`. App real: el rechazo no deja sesión ni fila de bitácora | Cumplido |
| CA-2 Ocho a la vez | `ca_02_ocho_a_la_vez_y_entran_cuatro`, `ca_02_con_uno_abierto_de_ocho_entran_cuatro` | Cumplido |
| CA-3 Básico | `ca_03_en_basico_entra_el_nuevo_y_sale_el_anterior`, `ca_03_dos_en_el_mismo_segundo_en_basico`, `ca_03_en_basico_dos_a_la_vez_dejan_uno`. App real: queda uno, y el anterior lee «Entraron con tu cuenta…» | Cumplido |
| CA-4 El plan | `ca_04_nace_en_negocio_y_el_plan_vale_desde_el_siguiente_ingreso`, `ca_04_un_ingreso_que_espera_ve_el_plan_nuevo`, `ca_04_un_plan_que_no_se_conoce`; reservado `el_mes_en_basico` | Cumplido |
| CA-5 Entrar cerrando | `ca_05_el_dueno_entra_cerrando_uno`, `ca_05_ocho_a_la_vez_con_el_mismo_elegido`, `ca_05_con_uno_ajeno_o_que_no_existe_no_entra`, `ca_01_ca_05_un_vendedor_no_ve_la_lista_ni_cierra`. App real | Cumplido |
| CA-6 La lista | `ca_06_la_lista_dice_lo_que_hay_en_su_orden`, `ca_06_el_id_es_de_una_sesion_que_sirve`, `ca_06_ca_07_un_vendedor_no_ve_ni_cierra` | Cumplido |
| CA-7 Cerrar | `ca_07_cerrar_saca_a_todos_los_de_ese_celular`, `ca_07_con_el_id_de_antes_tambien_se_cierra`, `ca_07_uno_ajeno_y_uno_que_no_existe_son_iguales`, `ca_07_uno_que_ya_habia_salido`. App real: con la respuesta perdida y repetido, una sola fila | Cumplido |
| CA-8 Cruzados | `ca_08_dos_que_se_cierran_a_la_vez`, `ca_08_mezclado_con_ingresos_y_cambios_de_pin`, `ca_08_los_tres_toman_primero_el_candado`, y una nueva; ver «Las consultas» | Cumplido |
| CA-9 Conocido | `ca_09_un_celular_cerrado_sigue_siendo_conocido`, `ca_09_un_celular_cerrado_sigue_siendo_conocido_hasta_cambiar_el_pin` | Cumplido |
| CA-10 90 días y 10 minutos | `ca_10_noventa_dias_sin_uso_no_ocupan_lugar`, `ca_10_los_de_una_persona_inactiva_no_ocupan_lugar`, `ca_10_el_uso_se_anota_cada_diez_minutos` | Cumplido |
| CA-11 Modelos | `ca_11_los_modelos_de_la_tabla`, `ca_11_los_modelos_al_ingresar`, `ca_11_los_modelos_al_registrarse` | Cumplido |
| CA-12 El motivo | `ca_12_el_motivo_solo_lo_sabe_quien_trae_ese_token`, `ca_12_casi_ese_token_no_dice_nada`, `ca_12_el_motivo_de_cada_cierre`. App real: los tres mensajes | Cumplido |
| CA-13 Mientras envía | `ca_13_cerrar_un_celular_que_esta_enviando`, `ca_13_la_venta_ya_estaba_en_la_fila`, `una_venta_que_ya_esperaba_se_cruza_con_el_cierre_de_otro_servidor` | Cumplido |
| CA-14 Permisos | `los_permisos_son_exactamente_estos`, `base_aislamiento.rs`, `ca_05_ca_14_un_cerrar_que_no_vale_se_pasa_por_alto` | Cumplido |
| CA-15 Plazos y migrar | `pesada_ca_15_cien_mil_sesiones_cerradas`, `ca_15_con_la_base_congelada`, `ca_15_ca_25_migrar_una_base_de_la_011`. App real: ninguna fila cambió en 14 tablas y las sesiones sirven | Cumplido |
| CA-16 Nada se escribe | `ca_16_ni_el_modelo_ni_los_tokens_salen_en_lo_que_escribe`, `ca_11_el_modelo_queda_en_la_sesion_y_no_en_la_bitacora` | Cumplido |
| CA-17 Se envía el modelo | `modelo.test.ts`, `modelo-pantallas.test.tsx`. App real: la web no lo sabe, no lo manda y entra | Cumplido |
| CA-18 La lista en la app | `celulares-pantalla.test.tsx`, `celulares.test.ts`. App real y capturas | Cumplido |
| CA-19 La pregunta | `celulares-pantalla.test.tsx`, `useCelulares.test.ts`. App real: sin respuesta se dice, y repetir sirve | Cumplido |
| CA-20 Sin internet | `celulares-pantalla.test.tsx`, `useCelulares.test.ts`. App real: apagados y con su porqué | Cumplido |
| CA-21 El tope al ingresar | `tope.test.tsx`, `adversarial-celulares.test.tsx`. App real: otra lista, cortada y 503 con lo elegido marcado, «Volver» sin PIN | Cumplido |
| CA-22 Lista vacía | `tope.test.tsx`. App real, con un vendedor | Cumplido |
| CA-23 En 60 segundos | `cierre-pantallas.test.tsx`, `cierre-guardado.test.ts`, `cierre.test.ts`. App real: ver «Cuánto tarda». La venta por enviar entró una vez, el stock quedó exacto y la venta a medias siguió | Cumplido |
| CA-24 Enlaces | `enlaces-celulares.test.tsx`. App real: la dirección solo lleva `cerrada=si` | Cumplido |
| CA-25 Desde la 012 | `celulares-pantalla.test.tsx`. App real: sigue adentro sin internet, con su cola, que sale una vez; en la lista es «Celular sin nombre» | Cumplido |
| CA-26 Al azar | `ca_26_bodegas_al_azar_1` a `_4`, 50 cada una | Cumplido |
| CA-27 A 360×640 | `medidas-celulares.test.tsx`, también con letra grande. App real: los 21 estados | Cumplido |

### Cuánto tarda en salir el cerrado

La app pregunta cada 30 segundos. En los tres tamaños: 29.5 s desde «Inicio», 26 s desde «Cobrar», 24 s un vendedor en la lista, 27 s tras cambiar el PIN y 29 s en Básico. La app de la 012, 24.4 s.

## Problemas

Ninguno medio ni alto. Bajos, para decidir en R1:

1. **Un vendedor ve la fila «Celulares con tu cuenta»** en Ajustes, y adentro lee «Eso solo lo puede ver el dueño.» con «Probar de nuevo», que nunca servirá. Hoy no hay vendedores: es de la 023. Arreglo: con `solo_dueno`, el aviso sin ese botón.
2. **La app de la 012 con la bodega llena dice «No hay conexión con el servidor»**: no conoce el 409 nuevo, y no se puede entrar en ese celular hasta cerrar otro. Nadie usa todavía la app; importa si algún día el servidor se actualiza antes que los celulares. También pasó en la 011.
3. **Un ingreso que llega tarde, con otra bodega ya abierta, no se guarda, pero su sesión queda abierta en el servidor**: ocupa un lugar en la primera bodega hasta que la cierren o pasen 90 días. El mismo celular vuelve a entrar sin ocupar otro. Visto al leer el código, sin probarlo. Arreglo: enviar «Salir» con ese token.

## Lo que nadie más había revisado

Se leyeron enteros los arreglos de C1. Hacen lo que dicen `plan.md` y `valores.md`.

- **El PIN en segundo plano**, en «Ingreso»: con la lista a la vista y con la respuesta en camino, el número queda, el PIN no, y se puede ingresar otra vez. En la app real y en las pruebas. Una llamada (`inactive`) no lo borra.
- **`en_su_turno`**, al cerrar y al cambiar el PIN: espera hasta 5 s en la fila y 2.5 s en la base, menos que los 10 s de la app. La fila del PIN ya se soltó antes de tomar la de la bodega, así que no se traban.
- **Errores a propósito en la app**: 17, de a uno, en una copia. Se detectaban 9. Con 3 pruebas nuevas en `celulares-pantalla.test.tsx` se detectan 11: la pregunta que se quedaba, y lo que el lector alcanza detrás en Android. La tercera cubre el botón de atrás con la pregunta puesta, que nada probaba.
- Los 6 que quedan: «Cerrando…» que se queda y cambiar de pregunta mientras cierra no se ven, porque otra línea también lo impide; mirar siempre la sesión guardada no cambia nada en las pruebas; la rueda junto al aviso, y el botón que no se libera en una pantalla que ya se dejó (2), son huecos menores sin prueba.

### Las consultas

Los mutantes de GitHub no tocan SQL. Se pusieron a mano 31 errores en las consultas de `datos/src/celulares.rs`, en una copia, contra `base_celulares`, `base_celulares_azar`, `base_celulares_carreras`, `base_cerrar_celular` y los reservados. Se detectaban 27. De los otros 4:

- `FOR UPDATE` en lugar de `FOR NO KEY UPDATE` era un hueco de las pruebas. Ya tiene la suya, `ca_08_una_fila_que_apunta_a_la_bodega_no_frena_el_candado`, y con ese error falla.
- Dos solo cambian el desempate entre dos sesiones del mismo celular abiertas en el mismo microsegundo, y uno redondea el último uso un milisegundo hacia arriba. `valores.md` no dice nada de eso.

## Cobertura por archivo

Líneas. Rust con `-C instrument-coverage`, sin las pruebas `pesada_…`; TypeScript con `jest --coverage`.

- Rust, nuevos: 100 % en `dominio`, `datos` y `servidor`, `src/celulares.rs`. `contratos/src/celulares.rs` solo tiene tipos.
- Rust, cambiados: 100 % en `contratos/src/acceso.rs`, `datos/src/acceso.rs` y `datos/src/bitacora.rs`; 99 % en `servidor/src/acceso.rs`, `fallo.rs` y `lib.rs`; `servidor/src/sesion.rs`, 98 %; `datos/src/lib.rs`, 93 %.
- App, nuevos: 100 % en `DatosCelular.tsx`, `FilaDeCelular.tsx`, `TopeDeCelulares.tsx`, `celulares.ts`, `modelo.ts`, `useCelulares.ts` y `app/celulares.tsx`. `PreguntaCerrar.tsx` tenía 83 %; con la prueba del botón de atrás, 100 %.
- App, cambiados: 100 % en `Encabezado.tsx`, `Fondo.tsx`, `Iconos.tsx`, `navegacion.ts`, `ajustes.tsx`, `cobrar.tsx`, `ingreso.tsx`, `tiquetera.tsx`, `Formulario.tsx`, `recados.ts`, `useCatalogo.ts` y `useCosto.ts`; `cambiar-pin.tsx`, `registro.tsx` y `Hoja.tsx`, 98 %.
- `cliente/src/acceso.ts` no se pudo medir: está fuera de `app/` y `jest` no lo cuenta. Lo prueba `cliente-celulares.test.ts`.
- Con Rust instrumentado fallan 19 pruebas de ingreso, registro y celulares, como en la 011: comprobar un PIN tarda más que su plazo. Sin instrumentar pasan. La número 20 era la de `base_stock.rs`, ya dicha.

## Diferencias con el diseño

Comparadas con su dibujo a 390×844: 18e (2), 32 (7), 33 (4) y 20b; a 360×640, 32 llena y 33. Los estados sin dibujo se miraron a 360×640. Manda `valores.md`.

- **32, solo este**: la imagen decía debajo «No hay otro celular abierto.» y la app no. La frase se había quitado de `valores.md` y no está en `fuente/`: la imagen era vieja. En R1 se sacó otra vez.
- **32, la pregunta**: con «Cuando tenga internet», como manda `valores.md`; la hoja queda 24 puntos más alta. La sombra de la caja blanca se corta en los bordes.
- **33 a 360×640**: el botón va 6 puntos más arriba.
- Algunas frases parten en otro lugar, y «PIN.» o «celular.» queda sola en el segundo renglón: Ajustes, recién cerrado y sin internet.
- **A 360×640, con el aviso encima del botón**, la quinta fila queda debajo y se llega desplazando 76 a 83 puntos. A 360×800 caben las cinco.
- **20b a 360×640 y 360×800**: «Ingresar» queda más abajo de lo que se ve, al desplazar. Ya pasaba con el aviso de antes; lo cambia el dibujo de la 014.

## Solo en un celular real

El lector de pantalla, la letra grande, el botón de atrás, el modo avión de verdad, el modelo que dice cada marca y la app en segundo plano. Lo demás, en la tabla «Para `POR-PROBAR.md`» de `tasks.md`.
