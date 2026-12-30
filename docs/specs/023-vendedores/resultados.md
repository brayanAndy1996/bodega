# 023 · Resultados

## Verificación

2026-12-30, sobre `7a57599`. Verificó un tester que no escribió nada de esto y no cambió código ni pruebas.

Los 23 criterios se cumplen en lo que se puede probar sin Docker, GitHub ni un celular. **Falta algo antes de cerrar**: un escenario reservado falla y deja la suite en rojo. El código hace lo que dice `valores.md`; es la prueba la que quedó vieja. Además, quedan seis detalles bajos.

| Corrida | Comando | Salida |
| --- | --- | --- |
| Escenarios reservados | `scripts/con-postgres.sh cargo test -p servidor --test base_escenarios_023 --test base_escenarios_023_compras --no-fail-fast` | 4 pasan, 1 falla (abajo) |
| Rust, entera | `scripts/con-postgres.sh cargo test --workspace --no-fail-fast` | 1971 pasan, 1 falla (la misma), 26 minutos |
| App, entera | `npm test -w app -- --maxWorkers=2` | 10530 pasan en 282 archivos, 0 fallan, 13 minutos |
| Panel, entero | `npm test -w panel` | 686 pasan en 14 archivos, 0 fallan |
| Orden | `cargo fmt --all --check` · `cargo clippy --workspace --all-targets -- -D warnings` · `npm run lint` · `npm run tipos` · `npm run build -w panel` | Limpio, los cinco |
| Generados | `infra/ci/generados.sh` | «Generados al día.» |
| La historia entera: app web, panel construido y servidor | `… node historia.cjs`, dos veces | 106 bien, 0 fallan, las dos |
| README, tocando lo que dice | `… node readme23.cjs` | 24 bien, 0 fallan |
| Base de la 022, con dueño superusuario y sin él | `… python3 migra23.py` y `… migra23.py otro` | 28 y 28 bien, 0 fallan |
| Tiempos por la ruta | `… python3 tiempos.py` | 17 bien, 0 fallan |
| El guion de nivel-2, sin Docker | `… node infra/ci/vendedores.mjs` | Termina bien |
| Las imágenes | `node fotos-a.cjs`, `fotos-b.cjs` y `fotos-panel.cjs` | 27 de 27 contra su dibujo |
| Errores puestos a mano | `… python3 errores.py` | 92 de 99 detectados (abajo) |

«…» es `scripts/con-postgres.sh`: PostgreSQL 16 temporal. El servidor es el programa compilado; el panel, el de `npm run build`; la app, la misma exportada para web, a la que se le reemplazó lo que solo existe en un celular: el almacén seguro, los archivos y compartir. Los guiones eran temporales y se borraron; quedan las capturas. Todo es inventado.

## Los escenarios reservados

Se corrieron primero. Se escribieron antes de varias decisiones que hoy están en `valores.md`.

| Archivo | Escenario | Resultado |
| --- | --- | --- |
| `base_escenarios_023` | `una_semana_en_el_mostrador` · `de_una_bodega_a_otra` · `el_plan_sube_y_baja` | Pasan |
| `base_escenarios_023_compras` | `la_mercaderia_de_quien_se_fue` | Pasa |
| `base_escenarios_023_compras` | `una_semana_de_mercaderia` | **Falla**, línea 470 |

**Es la prueba, no el código ni la spec.** El dueño anota 12 jabones de «Distribuidora de ejemplo» sin monto, y los completa sin decir a quién se los compró. La prueba espera que el proveedor siga. `valores.md`, «Completar», dice lo contrario desde `44eb35f`, y al repetir desde `cc52132`: «sin él la compra queda sin proveedor, aunque antes tuviera uno».

Comprobado en una copia, con la prueba puesta al día en tres líneas: pasa entera, también el stock, la ganancia y la lista del final.

1. En `completa`, `mismo_proveedor` es `proveedor == suya.proveedor`.
2. En `completa`, `suya.proveedor = proveedor`.
3. `m.completa(&dueno, 9, 1_000, Some(DISTRIBUIDORA))` da 409 y no 200.

## Por criterio

Los nombres son de pruebas que pasan en las corridas de arriba. «D» es `datos/tests/`, «S» es `servidor/tests/`, «V» es `app/src/vendedores/`, «G» es `app/src/gastos/`. «Historia» es la de más abajo, con su paso.

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 Agregar a María | S `base_vendedores::ca_01_…`, cuatro: que entre, el PIN errado, nombre y celular, y el orden de los errores. Historia, 1 | Cumplido |
| CA-2 Dar un código | D `base_vendedores::ca_02_…`, catorce, y dos carreras; S `base_vendedores::ca_02_…`, nueve; S `base_vendedores_programa::ca_02_sin_pin_se_cifra_igual` | Cumplido |
| CA-3 Número con cuenta | D `ca_03_…`, siete, tres de ellas carreras; S `ca_03_…`, cuatro. Historia, 9 | Cumplido |
| CA-4 Qué hace cada uno | S `base_que_hace_cada_uno`, cinco: recorren `openapi.json` con los dos roles y comparan dos bodegas, con y sin costos | Cumplido |
| CA-5 Un mismo celular | V `mismo-celular.test.tsx` y `adversarial-cambio-de-cuenta.test.tsx`; S `base_quitar::ca_05_…`. Historia, 7 | Cumplido |
| CA-6 Quitar | D `base_vendedores_quitar::ca_06_…` y `base_vendedores_ventas::ca_06_…`; S `base_quitar::ca_06_…`, cinco. Historia, 5: la app sale en 4 segundos y entran las 8 | Cumplido |
| CA-7 Al volver no revive nada | D `ca_07_devolverle_el_acceso_…` y `ca_07_lo_de_un_token_de_antes_…`; S `ca_07_al_volver_no_revive_ninguna_sesion` | Cumplido |
| CA-8 Cien rondas | D `base_vendedores_carreras::ca_08_…` y `base_vendedores_puede::ca_08_…`; S `base_mientras_lo_quitan`, ocho, con `ca_08_toda_ruta_que_escribe_tiene_su_fila`, y `quien_escribe`, dos | Cumplido |
| CA-9 Cambiar de plan | D `base_vendedores_plan::ca_09_…`, siete; S `base_quitar::ca_09_…`, cinco. Historia, 8 | Cumplido |
| CA-10 Los topes | S `ca_10_el_vendedor_once`, `ca_10_dos_a_la_vez_por_el_ultimo_lugar`, `ca_10_el_codigo_veintiuno`, `ca_10_con_cinco_celulares_conserva_su_codigo`; D `ca_10_…`, seis | Cumplido; una prueba débil («Problemas», 5) |
| CA-11 Sin el PIN del dueño | S `ca_11_sin_su_pin_nadie_da_acceso`, `ca_11_un_vendedor_no_se_da_acceso`, `ca_11_el_pin_cambio_mientras_esperaba` | Cumplido |
| CA-12 «Salir» | D `ca_12_…`, cinco; S `ca_12_…`, dos; V `mismo-celular.test.tsx`. Historia, 7 | Cumplido |
| CA-13 Secretos | S `base_vendedores_programa::ca_13_…`, dos, y `pesada_ca_13_lo_pagado_no_se_escribe`. Historia, 10 | Cumplido |
| CA-14 Migrar y tiempos | D `base_vendedores_migracion`, cuatro; `base_compras_migracion::ca_14_…`, dos; `pesada_ca_14_con_once_mil_sesiones_…`. Abajo, «Base de la 022» y «Tiempos» | Cumplido |
| CA-15 Textos | V `lista`, `agregar`, `persona`, `otras-pantallas`, `tope-con-nombres` y `medidas.test.tsx`; G `completar` y `anular-compra`; `panel/src/tests/vendedores.test.tsx`. Las 27 imágenes | Cumplido |
| CA-16 Lo que no ve | V `no-ve.test.tsx`: todas las pantallas, también por un enlace. Historia, 2: 17 pantallas y 6 enlaces; en toda ella los celulares de los vendedores no pidieron ninguna ruta `/v1/dueno/` | Cumplido |
| CA-17 El código se va | V `agregar.test.tsx` «CA-17», ocho; `adversarial-codigo-y-pin.test.tsx`. Historia, 1: no queda en lo guardado ni en la dirección | Cumplido |
| CA-18 «Salir» y «Ventas por enviar» | `app/src/ventas/salir-e-intentos.test.tsx`, diez. Historia, 7: «Ya se enviaron. Toca «Salir» para salir.» | Cumplido |
| CA-19 Completar | D `base_compras::ca_19_…`; S `base_compras::ca_19_…`; G `completar.test.tsx`. Historia, 4 | Cumplido |
| CA-20 Anular | D `base_compras::ca_20_…`, `base_compras_azar`, 200 bodegas, y `base_compras_carreras::ca_20_cien_rondas_…`; CO-08 en D y S. Historia, 4 | Cumplido |
| CA-21 El costo anulado | D `ca_21_ninguna_consulta_ve_un_costo_anulado` y otras dos; S `ca_21_…`. Los errores puestos en `valen` y `se_completa` se notan | Cumplido |
| CA-22 María no lo nota | D `ca_22_…`, dos; S `ca_22_…`, dos; `adversarial_compras::maria_no_distingue_lo_que_hizo_el_dueno`. Historia, 4 | Cumplido |
| CA-23 La lista | D `ca_23_…`, cuatro; S `ca_23_la_lista_por_la_ruta`; G `lista` y `completar.test.tsx` | Cumplido |
| Cobertura de 90 % | Abajo | **Dos archivos de la app, por debajo** («Problemas», 2) |
| Mutantes en 80 % | Abajo: 92 %, 115 de 124 | Cumplido aquí; decide GitHub |

## La historia, con el servidor real

Sin respuestas inventadas: hasta cuatro celulares y el panel.

1. El dueño agrega a María. Con el PIN errado no se guarda nada. WhatsApp se abre con el mensaje y ella pega el mensaje entero.
2. María recorre 17 pantallas y 6 enlaces del dueño: ningún costo, ganancia ni gasto, tampoco en las respuestas ni en lo guardado.
3. Vende con señal y tres veces sin señal: entran solas, a su nombre y sin marca.
4. Anota 6 panes. El dueño ve «La anotó María», la completa con S/ 1.50 y la anula: 49 menos 1 vendido menos 6 son 42, y el costo vuelve a S/ 0.17. María repite su llegada: 200, sin sumar.
5. Con 8 ventas sin enviar, el dueño la quita. Al volver la señal, su app sale en 4 segundos y dice por qué. Las 8 entran una vez, marcadas.
6. Le devuelve el acceso: entra con su PIN de antes. La quita otra vez y ella vende sin señal: entran marcadas.
7. En el celular del dueño, él recorre todo, sale y entra María. No queda ningún costo. Su token queda solo en el almacén seguro, ya cerrado: con él saldrían sus ventas por enviar (014). «Salir» con dos ventas en cola avisa, y al enviarse cambia en verde.
8. Desde el panel pasa a Básico: María sale en 4 segundos con su mensaje y su venta de antes entra sin marca. Al deshacer sigue sin acceso hasta que el dueño le da otro código.
9. Un número con cuenta en otra bodega se rechaza. Luis entra con el suyo y tres celulares venden a la vez. María registra su propia bodega con su número, y el dueño ya no puede devolverle el acceso. Si a María la quitan mientras guarda una llegada, sale y no suma nada. Si al dueño le cierran la sesión mientras agrega a alguien, va a «Ingresar» y no se crea nadie.
10. Se buscaron los 5 códigos, los 13 tokens, los PIN, la contraseña del panel y los nombres y celulares de los vendedores. No están en el registro del servidor, que tiene una sola línea, ni en el de PostgreSQL, la bitácora, las direcciones o la consola. La base guarda solo huellas.

Ninguna venta se repitió, y el stock es la suma de su libro.

## Base de la 022

Sembrada con el programa de `f66ce2e`: tres bodegas, una en «Solo ver», con ventas, un fiado, gastos, compras con y sin monto, y vendedores puestos a mano, uno ya sin acceso.

Tras `servidor migrar`, dos veces, las 20 tablas son iguales fila por fila. Hay una tabla nueva, `compras_anuladas`, y cuatro columnas. Los 9 costos que nacieron de una llegada quedan unidos a ella, y los 6 escritos a mano, no. Las sesiones siguen; el vendedor de antes entra con su PIN y sale como «Vendedor». Sus compras se completan y se anulan. Sin superusuario ni `BYPASSRLS`, lo mismo.

**El programa de la 022 abre la base nueva**: entra, vende, muestra el resumen y anota llegadas. Tampoco ve un costo anulado: lo esconde la base. Dos límites:

- Quien no creó su PIN recibe 503 al ingresar, y no 401.
- El costo de una llegada que anota ese programa no queda unido a ella («Problemas», 3).

## Tiempos

Por la ruta, 100 pedidos de casi todos, con 200 000 ventas en un año, 40 000 llegadas en un mes, 4 000 anuladas, 305 vendedores y 55 000 sesiones. El programa va sin optimizar.

| Qué | Mediana | 95 de 100 | La peor |
| --- | --- | --- | --- |
| Vender, un vendedor · el dueño | 17 · 16 ms | 23 · 20 ms | 65 · 65 ms |
| Cinco celulares vendiendo a la vez | 46 ms | 71 ms | 100 ms |
| Lista de vendedores | 26 ms | 53 ms | 99 ms |
| Lista de compras, las dos primeras páginas | 44 ms | 57 ms | 126 ms |
| Completar · anular una compra | 15 · 15 ms | 18 · 18 ms | 83 · 82 ms |
| Anotar una llegada, un vendedor | 20 ms | 25 ms | 73 ms |
| Resumen del dueño · de un vendedor | 150 · 104 ms | 175 · 122 ms | 188 · 148 ms |
| Dar un código | 49 ms | 54 ms | 55 ms |
| Quitar a alguien con 11 000 sesiones, tres veces | 253 ms | — | 255 ms |

Con las 200 000 ventas en 70 días, casi 2 900 al día, el resumen del dueño toma 470 ms y a veces 590. Esa consulta es de la 015 y la 023 no la cambió; una bodega no vende tanto.

## Errores puestos a mano

De uno en uno, en una copia: 12 en la migración 0020, 24 en la 0021 y 63 en las consultas de `vendedores`, `permisos`, `entregas`, `compras`, `gastos` y `stock`. Las pruebas notan 92.

Se notan todos los de permisos, los `CHECK`, `se_completa` y la unión de los costos de antes; que `valen` no restrinja o deje ver todo; y todos los de quitar, bajar de plan y salir.

Los siete que nadie nota:

| Error | Por qué |
| --- | --- |
| Unir un costo con su llegada sin mirar el producto | Da igual: cada `version` es de un solo producto |
| `valen` sin `llegada_id IS NULL` | Da igual: sin llegada no hay ninguna anulada que calce |
| `valen` sin mirar la bodega | Da igual: `mb_tienda` solo ve las anuladas de la suya |
| Anular sin mirar la forma de venta de hoy | Da igual: el cambio de forma ya cuenta como corrección posterior |
| Dar un código sin mirar que el dueño siga activo | Da igual: lo que lo desactiva también cierra su sesión |
| Soltar un número con un candado más fuerte | Casi igual: quien no creó su PIN no tiene sesiones que lo esperen |
| **Falta prueba**: ordenar la lista sin mirar tildes ni mayúsculas | «Problemas», 4 |

Se buscaron en 17 suites de `datos` y 13 de `servidor`, y los tres dudosos, en otras 18.

## Cobertura por archivo

Líneas. La de Rust, con `dominio` y `datos` enteros y `servidor` sin sus suites de etiquetas, nombres, avalancha y escenarios viejos: es un mínimo.

| Archivo cambiado | Líneas |
| --- | --- |
| `dominio/src/celulares` · `contratos/src/` | 100 % |
| `datos/src/`: `acceso` · `bitacora` · `compras` · `entregas` · `permisos` · `stock` | 100 % |
| `datos/src/`: `vendedores` · `codigos_de_pin` · `suscripcion` · `ventas` | 98.8 % · 99.2 % · 99.6 % · 99.6 % |
| `datos/src/`: `celulares` · `gastos` · `lib` | 95.0 % · 94.5 % · 94.4 % |
| `servidor/src/`: `vendedores` · `compras` · `celulares` · `gastos` · `hechas` · `intentos` · `marcadas` · `pagos` · `pin_olvidado` · `productos` · `stock` · `ventas` | 100 % |
| `servidor/src/`: `acceso` · `clientes` · `fallo` · `fotos` · `lib` · `sesion` | 99.7 % · 99.3 % · 98.4 % · 94.8 % · 99.6 % · 98.5 % |
| `app/src/acceso/CampoPin` · `app/src/vendedores/PreguntaQuitar` | **80 %** · **84.6 %** |
| `app/src/gastos/`: `PreguntaAnular` · `HojaCompra` · `useMes` · los demás | 92.0 % · 92.6 % · 98.8 % · 100 % |
| `app/src/app/`: `cliente/[id]` · `vendedores/nuevo` · `vendedores/[id]` · `gastos` · los otros once | 92.3 % · 95.6 % · 97.7 % · 98.0 % · 100 % |
| `app/src/vendedores/useVendedores` · `app/src/acceso/sesion` · `app/src/ventas/ventas` · los demás de la app | 95.7 % · 98.9 % · 99.7 % · 100 % |
| `cliente/src/acceso.ts` | 91.8 %, al menos: medido con una parte de la suite |

Con el medidor fallaron pruebas que en la corrida normal pasan, porque ahí todo va más lento.

## Mutantes

Los que da `cargo-mutants` 27.1.0 para lo cambiado desde `infra/ci/base-mutantes`, como `infra/ci/mutantes.sh`: 265. 141 no compilan. De los otros 124 mueren 115, el 92 %.

| Crate | Probados | Mueren |
| --- | --- | --- |
| `dominio` | 2 | 2 |
| `datos` | 111 | 105 |
| `servidor` | 9 | 8 |
| `contratos` | 2 | 0 |

Con la suite entera cada uno tomaba más de 5 minutos. Para no tardar un día, los aplicó un guion, primero con las suites de su archivo y después con las de esta spec: 11 de `datos` y 15 de `servidor`. Lo que muere con ellas muere también con todas. `contratos` se probó solo con las de `servidor`.

Los nueve que sobreviven:

- **Seis** vacían un texto interno que nadie muestra: cuatro `Debug` y los de dos errores.
- **Uno** es el de «Problemas», 5.
- **Dos** dan igual: tomar cualquier rechazo de la base por un número ajeno, porque ahí no hay otro posible; y esperar o no a devolver un código cuando ya falló la base.

## Pantallas

Las 27 se capturaron de nuevo, a 390 × 844 o 360 × 640, con respuestas inventadas. Orden, textos y colores coinciden, y no hay nada cortado. Las diferencias:

- **De 1 a 8 puntos** de alto. En «Vendedores» sin internet, el dibujo queda unos 20 puntos más arriba.
- **48 Vendedores**: el círculo de Rosa es naranja y no verde.
- **48 y 49 a 360 × 640**: dos frases parten el renglón en otro lugar. El navegador no conoce el reparto parejo que se pide a Android.
- **18h**: «Salir» va en dos renglones partidos distinto, y bajo la tarjeta sale además el crédito de los nombres automáticos, que ya estaba.
- **10i, 11i, 12e y 16d** tienen otros datos: sin foto, vacías o sin desplazar.

Lo que no tiene dibujo se miró a los dos tamaños: la hoja con monto, los avisos, «Mi plan», «Olvidé mi PIN», la cuenta sin celular, «Solo ver» y el panel. Con la letra al 130 % y 360 de ancho, el código sale «1234 5678 90…» en la web. En Android el texto se achica solo; hay que mirarlo en un celular.

## README

Se siguieron «Cómo dar acceso a un vendedor», «Cómo probar los vendedores con dos celulares» y «Cómo completar lo que pagaste y anular una compra», tocando lo que dicen. Los textos citados son los de la app. El segundo celular salió en 7 segundos. Sin Docker ni Expo Go, los pasos 1 y 2 se hicieron con el programa y la app web. No hay nada que corregir.

## Problemas

Ninguno alto ni medio en el código.

1. **Frena el cierre, prueba vieja.** `una_semana_de_mercaderia` falla y la suite entera queda en rojo. Arriba están las tres líneas.
2. **Bajo, falta prueba.** `CampoPin.tsx` está en 80 % y `PreguntaQuitar.tsx` en 84.6 %, bajo el 90 % pedido. Son dos líneas en cada uno: marcar la casilla que se está escribiendo, y el botón de atrás de Android en «¿Quitarle el acceso…?». Tampoco se prueba agregar un vendedor o darle un código con la sesión del dueño ya cerrada; en la historia funciona bien.
3. **Bajo.** Una llegada con costo que guarda el programa de la 022 sobre la base ya migrada queda sin unir. Si después se anula, el costo de esa compra sigue siendo el de hoy. Puede pasar en los segundos entre migrar y encender el programa nuevo, o si se vuelve al anterior. Pasos: migrar, anotar con el programa viejo 10 por S/ 50.00, volver al nuevo y anularla: sigue en S/ 5.00. Se corrige en «Editar».
4. **Bajo, prueba débil.** Nadie nota si «Vendedores» ordena sin cuidar tildes ni mayúsculas. El código está bien. Pasos: en `mirar`, ordenar por `u.nombre`; «Ángela» queda al final y todo pasa.
5. **Bajo, prueba débil.** Nadie nota si un vendedor, con más de cinco celulares ya abiertos, no puede usar un código en el que ya tenía. El código está bien. Pasos: en `crear_pin_con_codigo`, `quedarian >= habia` en lugar de `>`.
6. **Bajo.** A quien le quitaron el acceso, «Ingresar» le ofrece «Cerrar mi cuenta en los otros celulares» y le dice «Márcalo si perdiste un celular o te sacan apenas entras». A esa persona no le sirve: ya no puede entrar. Pasos: quitar a María y mirar su celular.
7. **Bajo, control.** El control de los roles no deja que el tester escriba en `POR-PROBAR.md`, aunque la tarea V1 lo pide. No se rodeó: las filas las pasó el orquestador.

## Lo que no se pudo probar aquí

- **Con Docker**: la orden del README tal cual, el paso nuevo de nivel-2 y `docker compose` desde cero y sobre los volúmenes de la 022.
- **En GitHub**: los mutantes con la suite entera y los dos niveles del CI.
- **En un celular**: `whatsapp://send`, pegar el mensaje, el almacén seguro, el botón de atrás, la letra grande del sistema y el lector de pantalla.
- **La memoria de la app** tras cambiar de cuenta: se miró lo guardado, lo que se ve y lo que se pide. Lo demás lo cubre `mismo-celular.test.tsx`.
- **Los 3 días sin señal** no se esperaron: los cubren las pruebas de `servidor`, que corren el reloj.
- Otro navegador que no sea Chromium.

Las filas para el celular ya están en `docs/specs/POR-PROBAR.md`.
