# 014 · Resultados

## Escenarios reservados

5 escenarios escritos antes del código, sin que quien programó los viera. SHA-256 del archivo como se escribió: `92cc5caa5ad7f71e36dc85947dd1962e492ac63c953d5eed463ac2ff2b10acd0`. A la primera pasaron 2 y fallaron 3. En los tres falló el escenario, no el código ni la spec: se escribieron antes de dos reglas de `valores.md`. Son dos cambios en su montaje, y ningún paso, monto ni motivo esperado cambió:

- `el_celular_que_cerro_el_dueno`: el guion mueve al pasado las horas que la base acaba de escribir, y no conocía `sesiones.apartada_en`, que llegó en C1. El cierre salía con la hora de hoy. Se agregó esa columna a las que mueve.
- `la_semana_de_los_dos_celulares` y `el_celular_de_mano_en_mano`: «2 ms de más» en una venta hecha tras un cierre con el celular en hora. Esperaban la hora del celular; desde `c311056`, una hora después de escribirlos, esa venta queda con la calculada, que cuenta lo que tardó el pedido. Se le dio el mismo margen que ya tenían las de reloj corregido.

Ya están en `api/crates/servidor/tests/base_escenarios_014.rs`. Pasan los 5, dos veces. SHA-256 de ahora: `4aea6b444d522529d59c87ea13d1bc5cc27fc300b23d02a907273dc1a61cbb52`.

## Verificación

2026-12-27, sobre `149da5a`. Verificó un tester que no escribió el código.

| Corrida | Comando | Salida |
| --- | --- | --- |
| Rust, entera | en `api/`: `scripts/con-postgres.sh cargo test --workspace --no-fail-fast`, por el orquestador, sin los reservados | 1106 pasan, 0 fallan |
| Reservados | en `api/`: `scripts/con-postgres.sh cargo test -p servidor --locked --test base_escenarios_014` | 5 pasan, 0 fallan |
| App | en `app/`: `npx jest --maxWorkers=2`, por el orquestador | 8183 pasan en 194 archivos, 0 fallan |
| Orden | lint, tipos, clippy, fmt y generados, por el orquestador | Limpio |
| Mutantes de Rust | `infra/ci/mutantes.sh`, en GitHub, sobre `149da5a` | 100 %: mueren 98 de 98 (mínimo, 80 %). Se probaron 141; 43 no compilan y no cuentan |
| Todo con Docker | en GitHub, sobre `149da5a` | Verde: reglas, rust, base, js, generados, extremo y mutantes |
| Recorridos | `node flujo.cjs ancho alto`, a 390×844, 360×800 y 360×640: ocho recorridos | 166 comprobaciones bien en cada tamaño, 0 fallan |
| Lo agregado en Rust | en `api/`: `scripts/con-postgres.sh cargo test -p servidor -p datos --locked --test base_escenarios_014 --test base_stock --test base_marcadas` | 5, 25, 36, 16 y 23 pasan, 0 fallan (los dos últimos archivos están en los dos crates) |
| Lo agregado en la app | en `app/`: `npx jest --selectProjects app --testPathPatterns 'ventas/useMarcadas\|acceso/entrega-pases'` | 78 pasan, 0 fallan; 9 son nuevas |
| Cada estado | `node estados.cjs`, en los tres tamaños | 195 comprobaciones bien, 0 fallan |
| Actualizar | `node actualizar.cjs`: servidor y app de la 013 (`c47030a`), y después los de hoy | 32 bien, 0 fallan |
| 45 marcadas | `node paginas.cjs` | Llegan las 45; ver el problema 1 |

Los `.cjs` son guiones temporales, como en la 013: la app exportada para web contra el programa real y PostgreSQL 16 temporal, con Playwright. No quedan en el repositorio. La web no sabe su modelo: el guion lo agrega. En «Cada estado», las respuestas que hacen falta para llegar a él se ponen al pasar el pedido; en los recorridos contesta siempre el servidor, y el guion solo corta o demora la red. Para que pase el tiempo se corren las horas en la base.

«App real» son esos guiones. `ca_…`, pruebas de Rust: `base_horas_de_venta`, `base_token_cerrado` y `base_marcadas` en `servidor`; `base_entregas` y `base_marcadas` en `datos`; `horas` en `dominio`.

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 Qué hora vale | `ca_01_la_tabla_que_hora_vale` en `dominio` y por la ruta, `ca_01_los_5_minutos_al_milisegundo_por_los_dos_lados`; reservado `el_reloj_que_cada_uno_corrige` | Cumplido |
| CA-2 Tras un cierre | `ca_02_la_tabla_tras_un_cierre`, `ca_02_en_que_orden_se_rechaza`, `ca_02_fuera_de_plazo_no_guarda_nada_y_repetir_la_que_entro_si_vale`. App real: a las 73 horas, 422 y ninguna fila | Cumplido |
| CA-3 Básico | `ca_03_en_basico_el_cerrado_entrega_sus_seis`, `ca_03_alternar_dos_en_basico_no_marca`. App real: seis ventas alternando dos, una vez cada una, stock exacto y sin marca | Cumplido |
| CA-4 El retirado | `ca_04_un_retirado_con_ocho_ventas`, `ca_04_las_8_del_retirado_van_marcadas_y_a_su_nombre` | Cumplido |
| CA-5 No recibe nada | `ca_05_entrega_sin_recibir_nada`, `ca_05_las_demas_rutas_dan_401`, `el_token_cerrado_solo_vende`. App real: 201 con `productos: []`; las listas, 401 | Cumplido |
| CA-6 PIN y 90 días | `ca_06_cambiar_el_pin_corta_la_entrega`, `ca_06_cuales_no_entregan`, `cambiar_el_pin_en_medio_de_la_entrega`. App real: con el PIN cambiado no entra ninguna | Cumplido |
| CA-7 De qué sesión es | `ca_07_lo_de_antes_es_de_quien_lo_vendio`, `ca_07_la_tabla_de_quien_recien_entro`, `ca_07_un_ingreso_descartado_no_cuenta`, `la_tolerancia_no_le_quita_ventas_a_nadie`; reservado `el_celular_de_mano_en_mano` | Cumplido |
| CA-8 Veinte en la fila | `ca_08_veinte_en_la_fila_y_otro_servidor_lo_cierra`, `ca_08_veinte_en_la_fila_del_mismo_servidor` | Cumplido |
| CA-9 Llegó tras contar | `ca_09_llego_despues_de_contar`, `ca_09_que_ventas_no_se_marcan`, `ca_09_dos_leches_que_llegan_tras_contar_40` | Cumplido |
| CA-10 La lista | `ca_10_los_seis_motivos_en_su_orden`, `ca_10_cuarenta_y_cinco_en_tres_paginas`, `ca_10_45_en_tres_paginas_aunque_entre_otra` | Cumplido |
| CA-11 Revisar | `ca_11_revisar_hasta_donde_vio`, `ca_11_una_que_entra_a_la_vez_queda_nueva`, `ca_11_uno_enorme_no_esconde_la_siguiente` | Cumplido |
| CA-12 Solo el dueño | `ca_12_solo_el_dueno_y_solo_lo_suyo`, `base_aislamiento.rs` | Cumplido |
| CA-13 La base lo impide | `ca_13_la_base_rechaza_marcas_y_cierres_que_no_van`, `ca_13_un_descuadre_de_las_marcas_nuevas_se_nota`, `los_permisos_son_exactamente_estos` | Cumplido |
| CA-14 Plazos | `pesada_ca_14_doscientas_mil_ventas`, `pesada_ca_14_con_la_base_congelada` | Cumplido |
| CA-15 Migrar | `ca_15_migrar_una_base_de_la_013`. App real: ninguna fila cambió en sus tablas; las dos ya marcadas, una anulada, salen como nuevas | Cumplido |
| CA-16 «Ingreso» entrega | `entrega.test.ts`, `entrega-ingreso.test.tsx`, `entrega-bienvenida.test.tsx`. App real: cada estado de su tabla, sin escribir el PIN, y desde la bienvenida tras «Salir» con seis | Cumplido |
| CA-17 Cada una una vez | `entrega.test.ts`. App real: la tercera de seis entra y su respuesta se pierde, se cierra la app y al abrirla salen las demás: 6 ventas, S/ 1.80, stock exacto | Cumplido |
| CA-18 Con 401 y sin pase | `entrega-pases.test.tsx`, `de-otra-bodega.test.tsx`. App real: PIN cambiado, pase perdido, dos bodegas y pases que no se leen | Cumplido |
| CA-19 Fuera de plazo | `entrega-ingreso.test.tsx`, `por-enviar.test.tsx`. App real: dos, con sus líneas y el mensaje; Inicio, Ventas, Ventas por revisar, Fiados y Ajustes no se abren sin sesión | Cumplido |
| CA-20 Código desconocido | `entrega.test.ts`, `cliente.test.ts`. App real: 418 con código nuevo queda «no aceptada»; una página web y un 503, no | Cumplido |
| CA-21 Los avisos | `marcadas-pantalla.test.tsx`. App real: ninguno, nuevas y revisadas | Cumplido |
| CA-22 La pantalla | `marcadas-textos.test.ts`, `marcadas-pantalla.test.tsx`. App real: 45 al bajar, abre «Venta» y vuelve | Cumplido; ver problema 1 |
| CA-23 «Ya revisé las 3» | `useMarcadas.test.ts`, `marcadas-pantalla.test.tsx`. App real: respuesta perdida, se dice, repetir sirve, dos toques un pedido; sin internet, apagado | Cumplido |
| CA-24 Ya estaba | `en-las-cuentas.test.ts`. App real: «Inicio», «Ventas por enviar», «Ajustes», «Ingreso», la bienvenida y «Venta lista» | Cumplido |
| CA-25 Enlaces | `marcadas-pantalla.test.tsx`. App real: abrir `/marcadas` no revisa, y ninguna dirección llevó un token | Cumplido |
| CA-26 Desde la 013 | `pases.test.tsx`, `cierre-guardado.test.ts`. App real: `pases` sin bodega, la recibe al cerrarse, y las dos en cola entran una vez | Cumplido |

### Cuánto tarda

«Ingreso» prueba cada 30 segundos y al volver a la app. Con la señal de vuelta y sin tocar nada empezó a enviar a los 30 s. El celular cerrado sale a «Ingreso» en 2 a 3 s después de recuperar la señal.

## Problemas

Ninguno alto ni medio. Bajos, para decidir en R1:

1. **Si la lista se refresca mientras baja la página 2, esa página se descarta y no se vuelve a pedir sola.** Confirmado en la app real con 45: se baja hasta el final, y con la página en camino se toca «Ya revisé las 45», o se vuelve a la app pasado un minuto. Quedan 20, sin rueda ni aviso, y parece que no hay más. Seguir bajando, o subir un poco y bajar, no la trae; subir dos pantallas y bajar, sí, y llegan las 45. Si en medio llegó otra venta no pasa. Por qué: `recibir`, en `app/src/ventas/marcadas.ts`, suelta `pedidoDeMas`, y la lista avisa «llegó al final» una sola vez por cada alto. Arreglo: si había una página en camino y queda `hay_mas`, pedirla otra vez desde ahí. No se pierde ninguna venta y el botón dice el número bueno; pero se marcan 45 habiendo visto 20.
2. **«Ventas por enviar» se contradice sin sesión y tras un 401**: arriba, «Se envían solas cuando hay internet y la app está abierta.»; tras tocar «Enviar ahora», debajo, «Se enviarán cuando vuelvas a entrar.» Antes de tocarlo solo se lee lo primero, que no es cierto. También si solo algunas pueden salir. `valores.md` pide que la pantalla diga lo mismo que «Ingreso».
3. **«Ajustes» con ventas de otra bodega** sigue diciendo arriba «Tus datos están guardados en internet. Si pierdes o cambias tu celular, entra con tu número y tu PIN.» Lo de la otra bodega no está guardado.
4. **Volver desde «Venta» dejó dos veces la lista vacía**, con 45 y tocando justo al terminar de bajar; al mover la lista aparece, en su lugar. En otros 4 intentos con calma volvió bien, y «Ventas» también. La web esconde la pantalla de atrás de otra forma que Android: mirar en un celular real.

La app de la 013 contra el servidor nuevo no llegó a entregar ninguna de las 2 al cerrarla: el 401 de la lista llegó antes. No las pierde. Al actualizarla dice «Se enviarán cuando vuelvas a entrar», y salen. `plan.md` ya lo decía.

## Lo que nadie más había revisado: `e2273de`

Leído entero. Hace lo que dicen `plan.md` y `valores.md`.

- **El pase que faltaba**: con un pase de una sesión anterior y sin el de ahora, al salir se agrega primero, con el número vacío y su bodega. Las ventas salieron con el token de su sesión, y al volver a entrar ese pase se fue.
- **Textos por partes**: 1 venta que puede salir y 2 sin pase. Sin conexión, enviando y al quedar las otras dos, los tres textos exactos; ninguna salió con el token de la otra bodega.

## Errores a propósito

Los mutantes de GitHub no tocan SQL ni TypeScript. Se pusieron a mano, de a uno, en una copia.

**SQL**, 51 en `entregas.rs`, `marcadas.rs`, `ventas.rs` y `celulares.rs`, contra las pruebas de la 014. Se detectaban 45; con lo agregado, 48.

- Al nombrar qué producto se había contado, nada probaba que recibir, cambiar de forma o crear no cuentan. Ya lo prueba `ca_10_no_nombra_lo_que_no_se_conto`.
- Los otros 3 suben un cierre al milisegundo siguiente en lugar de bajarlo. `valores.md` no dice nada de eso.

**App**, 44 en `sesion.ts`, `entrega.ts` y `marcadas.ts`, contra las pruebas de la entrega, los pases y las marcadas. Se detectaban 28; con 9 pruebas nuevas, 39.

- En `entrega-pases.test.tsx`: entrar otra vez a la misma bodega reemplaza al suyo aunque no se pueda leer la cola; al cerrarse, si no se pueden leer los pases no se escribe encima; y un cierre que llega tarde no los toca.
- En `useMarcadas.test.ts`: revisadas en otro celular, las de más abajo tampoco siguen nuevas; con todas bajadas, refrescar no dice que hay más; 25 que llegan con la página siguiente en camino no dejan un hueco; el 401 de esa página; la que no se vio sigue nueva si la lista de después se pierde; y el reloj una hora atrás.
- Los 5 que quedan: el reloj que retrocede al decidir qué vio, que igual cae en la lista de ahora; quitar las repetidas de una página y olvidar al cambiar de sesión, que otra línea también impide; el aviso de la app que no se suelta al dejar de entregar, sin efecto a la vista; y olvidar cuál se anuló si una página pedida antes llega después, un hueco menor.

## Cobertura por archivo

Líneas. Rust con `-C instrument-coverage`, sin las pruebas `pesada_…`; TypeScript con `jest --coverage`. Todo pasa del 90 %.

- Rust, nuevos: 100 % en `dominio/src/horas.rs`, `datos/src/entregas.rs`, `datos/src/marcadas.rs` y `servidor/src/marcadas.rs`. `contratos/src/marcadas.rs` solo tiene tipos.
- Rust, cambiados: 100 % en `datos/src/celulares.rs`, `servidor/src/ventas.rs` y `servidor/src/hechas.rs`; 99 % en `datos/src/ventas.rs`, `servidor/src/fallo.rs` y `servidor/src/lib.rs`; `servidor/src/sesion.rs`, 98 %; `datos/src/lib.rs`, 93 %.
- App, nuevos: 100 % en `entrega.ts`, `useEntrega.ts`, `marcadas.ts`, `useMarcadas.ts`, `PorRevisar.tsx`, `TarjetaEntrega.tsx`, `VentasDelCelular.tsx`, `useHaySesion.ts` y `app/marcadas.tsx`.
- App, cambiados: 100 % en `sesion.ts`, `celulares.ts`, `Olvido.tsx`, `Iconos.tsx`, `SinSenal.tsx`, `ventas.ts`, `textos.ts`, `ajustes.tsx`, `index.tsx`, `ingreso.tsx`, `por-enviar.tsx`, `venta-lista.tsx` y `ventas/index.tsx`; `ventas/[id].tsx`, 99 % o más; `inicio.tsx`, 96 %.
- `cliente/src/acceso.ts` no se pudo medir, como en la 013: está fuera de `app/`. Lo prueban `cliente.test.ts` y `marcadas-cliente.test.ts`.
- Con Rust instrumentado fallan 19 pruebas de ingreso, registro y celulares, como en la 013: comprobar un PIN tarda más que su plazo. Sin instrumentar pasan.

## Diferencias con el diseño

Comparadas con su dibujo a 390×844: 34 (4), 02h, 25b (2), 20c (5), 01c, 24c (2) y 32b; a 360×640, 34, 20c y 01c. Los demás estados se miraron en los mismos tamaños. En los tres, todo se alcanza, ningún texto se corta y los botones miden 48 o más. Manda `valores.md`.

- **34**: el punto de las nuevas es marrón oscuro y en el dibujo es naranja (`#c77700`). Sin internet, el aviso no trae el icono de la señal tachada. Sin ninguna, la frase deja «verás aquí.» sola en el segundo renglón.
- **20c a 390×844 y 360×800**: «¿Olvidaste tu PIN?» sale cerrado; en el dibujo está abierto.
- **02h**: «3 ventas por revisar. Toca para verlas.» va seguido y parte en otro lugar.
- **24c**: la tarjeta gris y los márgenes, 2 a 4 puntos distintos.
- **32b**: con «Cuando tenga internet…», como ya se dijo en `valores.md`.
- **Sin dibujo, para que el usuario las mire**: «Ajustes» con «Ventas de otra bodega · 2 ventas por enviar» y con «1 venta ya estaba en tus cuentas · Toca para verla.», la nota gris de «Inicio», «En este celular faltan enviar…», los textos por partes, y todos los motivos con nombres largos. Se leen enteros. «Venta lista» dice que ya estaba en las cuentas en rojo; en las demás pantallas va en gris.
- **A 360×640**: en «Ajustes» con una fila más, «Salir» queda debajo y se llega al desplazar; en «Ingreso» con dos avisos se ve «Ingresar» entero.

## Solo en un celular real

El lector de pantalla, la letra grande, el botón de atrás, el modo avión de verdad, la app en segundo plano y el almacén seguro cuando falla. Volver al mismo lugar en «Ventas por revisar» con muchas (problema 4). Lo demás, en la tabla «Para `POR-PROBAR.md`» de `tasks.md`.
