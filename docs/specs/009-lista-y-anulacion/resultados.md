# 009 · Resultados

## Escenarios reservados

6 escenarios escritos antes del código, en su rama. SHA-256 del archivo: `c01f2a51e957487feae111a92708283d0baccdee0393ecd1ad000d47c11a5b42`. Pasan los 6 tal como se escribieron, dos veces de dos; ninguno se tocó. Ya están en `api/crates/servidor/tests/base_escenarios_009.rs`, y con ellos dentro `base_stock.rs`, que exige la comprobación de saldos a toda prueba con base, sigue en verde (25 de 25).

## Verificación

2026-12-23, sobre `ad91ad0`. Verificó un tester que no escribió ni el código ni las pruebas.

**Los 25 criterios se cumplen.** De CA-22 («no las pinta todas») falta la confirmación en un celular: «Problemas», 1. Los mutantes de Rust, 100 %.

| Corrida | Comando | Salida |
| --- | --- | --- |
| Rust | en `api/`: `scripts/con-postgres.sh cargo test --workspace --locked`, corrida por el orquestador sobre `ad91ad0` | 661 pasan, 0 fallan |
| Reservados | en `api/`: `scripts/con-postgres.sh cargo test -p servidor --locked --test base_stock --test base_escenarios_009` | 25 y 6 pasan, 0 fallan |
| Plazos de CA-13 | en `api/`: `scripts/con-postgres.sh cargo test -p servidor --locked --test base_lista --test base_anulacion --test adversarial_anular -- pesada` | 4 pasan, 0 fallan |
| Orden de Rust | `cargo fmt --all --check` · `cargo clippy -p servidor --all-targets --locked -- -D warnings` | Limpio |
| App, con las pruebas de abajo | en `app/`: `npx jest --maxWorkers=2` · `npm run lint` · `npm run tipos` | 5182 pasan, 0 fallan; sin avisos |
| Mutantes de Rust | `infra/ci/mutantes.sh`, en GitHub | 100 %: 49 de 49, sobre `ad91ad0` |
| Pantallas contra el dibujo | `node fotos.cjs`, a 390×844 y a 360×640 | 132 comprobaciones, 0 fallan |
| Anular, red, cola, dos navegadores, enlaces | `node anular.cjs 390` y `360` | 114 en cada tamaño, 0 fallan |
| 2 000 ventas | `node anular.cjs 390 'dos mil ventas'` y `360`, con la lista de Android | 5 en cada tamaño, 0 fallan; «Problemas», 1 |
| Actualizar desde la 008 | `node antes.cjs`: programa y app de `ecc5edc`, y después los de hoy | 26, 0 fallan |

Los `.cjs` son guiones temporales: la app exportada para web contra el programa real y PostgreSQL 16 temporal, con Playwright. No quedan en el repositorio. Las primeras corridas tuvieron fallas del propio guion (ventas de antes de crear la bodega, el cupo de registros por conexión, no esperar los 600 milisegundos); se corrigieron y se repitió entero.

**Cómo se probó la app en la web.** Como en la 008: `expo-sqlite` de verdad y, solo en la copia, el almacén seguro en `localStorage`. La red se corta, se demora o pierde la respuesta por celular: «se pierde» es que el servidor hace el trabajo y su respuesta no llega. Lo que quedó se mira en la base. El botón de atrás de Android no existe en la web: solo está en las pruebas.

«App real» son esos guiones; `ca_…`, pruebas de Rust; `.test.ts`, de la app.

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 CO-01 | App real: anulada, vuelven 24, 24, 24 y 3 000 g, con una fila y cuatro `anulacion`. `ca_01_*` en `datos` y `servidor` | Cumplido |
| CA-2 Repetir | App real: respuesta perdida y repetida, una anulación; dos navegadores a la vez, una y un aviso. `ca_02_*` | Cumplido |
| CA-3 Qué vuelve | `ca_03_*`, fila por fila y con las carreras | Cumplido |
| CA-4 De qué día se resta | `ca_04_co_05_*`, `ca_04_co_02_anulada_el_dia_queda_en_cero` | Cumplido |
| CA-5 La suma | `ca_05_*`. App real: S/ 27.10, 3 ventas y «1 anulada de S/ 2.30, no suma», en su lugar | Cumplido |
| CA-6 Páginas | `ca_06_*`. App real: 2 000 ventas, cuatro por segundo, en 40 páginas, cada una una vez | Cumplido |
| CA-7 Días | `ca_07_*`. App real: «‹» y «›» se apagan donde no hay | Cumplido |
| CA-8 Rechazos | `ca_08_*` en `dominio/tests/dia.rs`, `hechas.rs` y `base_anulacion.rs`. App real: ajena, inventada y mal escrita dicen lo mismo | Cumplido |
| CA-9 Nadie delata | `ca_09_*`, `base_aislamiento.rs`, `costos.rs` | Cumplido |
| CA-10 La base sola | `ca_10_*`, `base_catalogo.rs`, `adversarial_permisos.rs` | Cumplido |
| CA-11 Siempre cuadra | Corre tras cada prueba con base; `ca_11_cada_descuadre_*`. App real: 0 descuadres | Cumplido |
| CA-12 Reenviar una anulada | `ca_12_enviada_otra_vez_sigue_anulada`, `ca_12_reenviar_una_anulada` | Cumplido |
| CA-13 Plazos | `pesada_ca_13_cualquier_pagina_en_medio_segundo`, `pesada_ca_13_cien_anulaciones_*`, `pesada_una_venta_muy_antigua_se_anula_en_un_segundo`, `pesada_abrir_una_venta_antigua_*` | Cumplido |
| CA-14 Base congelada y migrar | `ca_14_*`. App real: ninguna fila cambió en diez tablas, dos de ellas vacías; la app de la 008 vende igual contra el servidor de hoy | Cumplido |
| CA-15 Toques | App real: 2 y 4. Pares de toques a 40, 120, 300 y 700 ms y 15 seguidos en el mismo punto: 0 anulaciones; «Sí, anular» no responde al empezar | Cumplido |
| CA-16 La pregunta | App real: S/ 2.30 y no 2.37, los tres medios, «ayer» y «Se contó…». `devolver.test.ts` | Cumplido |
| CA-17 En la cola | App real: con el envío demorado, a los 3 segundos dice qué hacer y no pide anular; al entrar, el botón sale solo. La que ya había entrado se anula una vez | Cumplido |
| CA-18 Sin internet | App real: lo dice arriba, apagado en las dos pantallas, y al volver la señal se enciende y se abre solo | Cumplido |
| CA-19 Mala señal | App real: cortada, 503 y respuesta perdida; la pregunta sigue. Muerta en medio, al abrir dice «Anulada hoy» y cuánto había que devolver | Cumplido |
| CA-20 Al anular | App real: el stock sube y no cambia tras la siguiente bajada; tachada en la lista y en «Inicio»; de «Venta lista», «Listo» va a «Inicio» | Cumplido |
| CA-21 Ya la anuló otro | App real: no dice «Devuelve», y dice que se pregunte antes | Cumplido |
| CA-22 Días y 2 000 ventas | App real: los tres nombres del día; 40 páginas y 109 filas a la vez como mucho con la lista de Android | Cumplido; ver «Problemas», 1 |
| CA-23 Por enviar | App real: «Falta enviar 1 venta. No está en esta suma.», también en otro día | Cumplido |
| CA-24 Nada se guarda | `ventas-del-dia.test.ts` mira todo lo escrito; `desde-la-008.test.ts`. App real: la «Última venta» de la 008 se lee | Cumplido |
| CA-25 Enlaces | App real: cuatro direcciones con parámetros inventados, ninguna pregunta; en mayúsculas funciona igual | Cumplido |

## Las correcciones tras el ataque

Se revisó `git diff ee558dc ad91ad0 -- app api`. Hacen lo que dicen y no rompen nada. El índice nuevo no lo toca vender: `motivo` va vacío en una venta y la condición lo deja fuera. Queda un caso sin cubrir: «Problemas», 2.

Faltaban pruebas. Se agregaron 13 y todas pasan sin tocar el código. Lo que cuidan se rompió a propósito y fallan, salvo «Probar de nuevo», la del celular lleno y la de «Ya la anoté», que no se rompieron:

- `en-las-cuentas.test.ts` (8): `enCuentas` sigue tras cerrar y abrir la app, tras «Ya la anoté», tras «Probar otra vez» con y sin internet, y con el celular lleno; una que de verdad no entró sigue diciendo que no hace falta anularla; la marca de «Última venta» llega al archivo, y no cae en otra.
- `venta-pantalla.test.tsx` (2): un enlace en mayúsculas a una venta de la cola; «Probar de nuevo».
- `desde-la-008.test.ts` (1): si otra venta se guarda justo entonces, la marca no cae en la nueva.
- `ventas-pantalla.test.tsx` (1): al volver la señal la lista se pide sola, una vez.
- `ventas-del-dia.test.ts` (1): una segunda página vieja no revive una anulada cuando no hay señal para pedir la primera. `listaDe`, del servidor simulado, ahora también da páginas siguientes.

## Problemas

Ninguno pierde dinero, stock ni ventas.

1. **La lista larga se pone lenta y se atasca en la versión web** (baja; no se vio con la lista de Android). Con 2 000 ventas y bajando a 4 000 puntos por segundo, desde unas 800 filas pinta entre 700 y 1 200 a la vez, y puede quedarse quieta al final sin traer más. La causa es `gap` en `contentContainerStyle` de `app/src/app/ventas/index.tsx`: la lista de la web calcula cada fila sin esos 12 puntos y se equivoca más cuanto más baja. La de Android calcula desde la última fila medida: puesta en la misma página, trae las 2 000 con 79 filas como mucho a 390×844. Con un separador en lugar de `gap`, también la web queda en 79. «Productos» y «Ventas por enviar» usan el mismo `gap`. Pasos: 2 000 ventas en un día, abrir «Ventas» en la web y bajar sin parar.
2. **Una venta que la app de la 008 dejó rechazada por «ya se había guardado con otros datos» sigue diciendo «no entró a tus cuentas»** (baja). `enCuentas` se anota al llegar el rechazo, y esas ya lo tenían. No deja anularla aunque sume en la lista. Según el código, «Probar otra vez» lo arregla; eso no se corrió. Pasos: con la app de la 008, que el servidor rechace una así; actualizar y abrirla en «Venta». El mismo identificador con otros datos casi no puede pasar, y ninguna app está publicada.

Después de esta verificación: el 1 se corrigió en «Ventas» con un separador; el 2 se aceptó, porque ninguna app está publicada.

## Errores puestos a propósito

38 de a uno, en una copia temporal, en el cliente, `hechas.ts`, `ventas.ts`, `textos.ts`, `useVentasDelDia.ts` y las cuatro pantallas. **Se detectan los 38.** Con las pruebas que había se escapaban al menos cuatro, que cubren las nuevas: `enCuentas` no se guarda en el archivo, la marca cae en otra venta, la lista no se pide al volver la señal y una página vieja revive una anulada.

## Cobertura por archivo

Líneas. Rust con `-C instrument-coverage`; TypeScript con `jest --coverage`.

- Rust, de los que cambió la spec: 100 % en `dominio/src/dia.rs`, `datos/src/hechas.rs`, `datos/src/ventas.rs`, `servidor/src/hechas.rs` y `servidor/src/ventas.rs`; `servidor/src/lib.rs`, 99 %; `servidor/src/fallo.rs`, 98 %; `datos/src/lib.rs`, 92 %. Los de `contratos` son solo tipos. Se midió sin las pruebas `pesada_…`.
- Cliente y app, de los que cambió la spec: 100 % en `cliente/src/acceso.ts`, `hechas.ts`, `ventas.ts`, `textos.ts`, `useVentasDelDia.ts`, `BotonAnular.tsx`, `PreguntaAnular.tsx`, `ventas/index.tsx`, `venta-lista.tsx`, `por-enviar.tsx`, `Boton.tsx`, `Encabezado.tsx` y `recados.ts`; `ventas/[id].tsx`, 97 % antes de la prueba de «Probar de nuevo», que toca lo que faltaba; `inicio.tsx`, 96 %.
- Con el código instrumentado fallan 21 pruebas de ingreso, registro, PIN y conexión, por lentitud, como en la 006 y la 008. Ninguna es de esta spec, y sin instrumentar pasan todas.

## Diferencias con el diseño

Comparadas a 390×844 las doce imágenes de 25, 26, 08d y 02e. Los textos son iguales y ninguna diferencia impide usar la app.

- **25**: cada fila mide 68 puntos y no 72, y la tarjeta de la suma, 5 menos: la cuarta fila queda 18 más arriba. Los dibujos de «sin internet» y «vacía», 12 más arriba.
- **26**: la pregunta empieza 2 o 3 puntos más arriba, y la sombra de su tarjeta blanca se corta a los lados. «Venta anulada», 4 menos de alto. Lo demás, a 1 o menos.
- **08d y 02e**: de 4 a 8 puntos en «Venta lista» y 2 en «Inicio».
- **A 360×640** se miraron las capturas una por una. «Sí, anular» y «No» se ven siempre, también con todos los avisos y el de mala señal. En la lista, un nombre largo se corta y se pierde cuántos más: «Leche Gloria 400 g y 3 …»; el plan lo pide en un renglón. En «Venta lista» sin internet, las filas del pago piden desplazarse.
- No están dibujados «Inicio» sin venta de hoy, «Última venta» anulada, el aviso de mala señal, el de «ya estaba anulada» ni «Venta» sin internet: siguen el mismo estilo.

## Solo en un celular real

El botón de atrás de Android y el gesto de volver, sobre todo mientras dice «Anulando…»; 2 000 ventas bajando con el dedo; el lector de pantalla sobre la pregunta; la letra grande; el modo avión de verdad; y si el pulgar encuentra «Anular venta». Lo demás, en la tabla «Para `POR-PROBAR.md`» de `tasks.md`.
