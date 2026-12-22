# 005 · Resultados

## Escenarios reservados

6 escenarios escritos antes del código, fuera del repositorio. SHA-256 del paquete: `f177ca9e1f614f36883e91e4cb8dfaa802ee117620aa1e9c18260c71e6f2ed65`. Quien los escribió comprobó que fallan sin implementación y que detectan 41 errores puestos a propósito.

En la verificación el SHA-256 es el mismo. Tal como se escribieron pasan 4 de 6. Los otros dos se detienen en un paso que el contrato cambió después de escribirlos, por el ataque: sin `costo_visto`, cambiar un costo que ya existe da 409, y cambiar solo el costo ya no sube `edicion` ni `version`. En una copia temporal se adaptó solo eso y se agregaron cuatro comprobaciones, para no revisar menos que antes: así pasan los 6, tres veces de tres. Los originales no se tocaron. La versión adaptada es la que quedó en la suite: `api/crates/servidor/tests/base_escenarios_005.rs`.

## Verificación

2026-12-22, sobre `310e92b`. Verificó un tester que no escribió ni el código ni las pruebas.

| Corrida | Comando | Salida |
| --- | --- | --- |
| Rust | en `api/`: `scripts/con-postgres.sh cargo test --workspace --locked --no-fail-fast`, tres veces | 387 pasan, 0 fallan, las tres veces |
| TypeScript | `npm run lint && npm run tipos && npm test` | Sin avisos; 2223 pasan, 0 fallan |
| Orden | `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`, `scripts/preparar-sql.sh --check`, `infra/ci/generados.sh` | Limpio; «Generados al día.» |
| Android | en `app/`: `npx expo export --platform android` | Termina |
| Mutantes | `infra/ci/mutantes.sh` | 100 %; abajo |
| Punta a punta | `con-postgres.sh python3 e2e.py`: programa real y PostgreSQL 16 temporal | 24 comprobaciones, 0 fallas |
| Base trabada | `con-postgres.sh python3 traba.py` | 3 comprobaciones, 0 fallas |
| Versión anterior | `con-postgres.sh python3 antes.py`: programa de `05a0cf0` y después el de hoy, sobre la misma base | 13 comprobaciones, 0 fallas |
| App | `con-postgres.sh bash app.sh`: app exportada para web contra el programa real, con Playwright (`flujo` a 390×844 y a 360×640, `extra` y `antesapp`) | 225 comprobaciones, 0 fallas |

Las cuatro últimas son guiones temporales de esta verificación: no quedan en el repositorio.

**Cómo se probó la app en la web.** Igual que en la 004: `expo-sqlite` de verdad (guarda en OPFS) y, solo en la copia, el almacén seguro en `localStorage`. Un intermediario entre la app y el programa corta la respuesta después de que el servidor guardó, la retiene o apaga la red, y anota cada pedido y respuesta. Las ventas, que llegan con la 006, se simularon con una fila en el libro. «Otro celular» es otro navegador con su propia sesión, o un pedido directo.

En la tabla, «app real» y «punta a punta» son esos guiones; los nombres `ca_…` son pruebas de Rust y los `.test.ts`, de la app.

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 Vectores | `ca_01_los_vectores_del_costo`, `ca_01_sin_resultado`, `ca_01_en_los_bordes_si_hay_resultado`; `costo.test.ts` recorre la misma regla `costo` | Cumplido |
| CA-2 Sin dividir | App real: las siete filas de la tabla «Costo» en Detalle, con «S/ 3.33», «S/ 0.17» y «menos de S/ 0.01». Pruebas `ca_02_*` (las tres juntas, S/ 10.00) | Cumplido |
| CA-3 Costo al recibir | Pruebas `ca_03_*` (3.80 pasa a 4.20). App real: sin lo pagado no aparece ni cambia un costo | Cumplido |
| CA-4 Recibir y repetir | Punta a punta: 201 con 96, una fila en cada tabla; repetir tras otra llegada, 200 y 100; cinco vueltas de 20 a la vez: un 201, diecinueve 200 y un movimiento. Pruebas `ca_04_*` | Cumplido |
| CA-5 Un dato cambiado | Punta a punta: cantidad, producto, pago, sin pago, proveedor, precio, por la otra ruta y como corrección: ocho 409 `ya_guardado`, nada cambia. Pruebas `ca_05_*` | Cumplido |
| CA-6 A la vez | Punta a punta: diez vueltas de 10 y 5 sobre 46, siempre 61. `ca_06_co_08_con_menos_2_llegan_10*` | Cumplido |
| CA-7 Precio, edición y costo visto | App real: precio nuevo desde la hoja sube `edicion`; si solo se movió el stock, editar entra; escribir S/ 4.00 mientras otro celular compra a S/ 4.30 avisa «Te cuesta S/ 4.30.», sigue valiendo la compra y el segundo toque guarda. Pruebas `ca_07_*` | Cumplido |
| CA-8 Corregir | Punta a punta: −6 con su motivo, bitácora 46 y 40, repetido con otro stock, 200. App real: con la respuesta retenida, un solo movimiento. Pruebas `ca_08_*` | Cumplido |
| CA-9 Stock cambiado | App real: llegan 5 mientras se cuenta, 409 y «La app decía 46 y ahora dice 51.»; el segundo toque deja 40. Punta a punta: diez vueltas de dos a la vez, un 201 y un 409; sin motivo en uno contado, 409. Pruebas `ca_09_*` | Cumplido |
| CA-10 Crear con stock | App real: 60 y S/ 0.55, una fila `al_crear` y su costo; dos toques, un envío; si se corta y se cambia el precio, avisa «, hay 60» o «, sin contar». Pruebas `ca_10_*` | Cumplido |
| CA-11 Costo exacto | App real: con 1000 entre 12, cambiar el nombre y volver a escribir 0.83 lo deja igual; con 4500 entre 20 000 g, también. Pruebas `ca_11_*` | Cumplido |
| CA-12 Unidad y kilo | App real: 36 unidades a kilo dejan −36, sin contar y sin costo; al volver reaparece S/ 0.83 y no el stock; con la hoja abierta, `forma_cambiada` vacía la casilla y dice «kilos». Pruebas `ca_12_*` | Cumplido |
| CA-13 Rechazos | Punta a punta: 29 pedidos malos con su código y mensaje, en orden; la bodega no sube de versión. Pruebas `ca_13_*` y `proveedores_con_trampa` | Cumplido |
| CA-14 Libro y permisos | La comprobación corre al terminar cada prueba con base; `ca_14_un_descuadre_*` la hacen fallar y `ca_14_ninguna_prueba_con_base_*` vigila que nadie se la salte. Punta a punta: 12 escrituras de `mb_tienda` y 4 lecturas de `mb_plataforma`, permiso denegado; al final de cada guion, todo stock es la suma de su libro | Cumplido |
| CA-15 Costos solo al dueño | `ca_15_ningun_costo_fuera_de_las_rutas_del_dueno` y `ca_15_un_costo_sembrado_se_denuncia`. Punta a punta: un vendedor recibe el mismo 403 en toda ruta de `/v1/dueno/`, exista o no el producto; recibe y corrige por la suya. App real: 97 y 100 respuestas de otras rutas, y los 409 del dueño, sin costos | Cumplido |
| CA-16 500 llegadas | Punta a punta: 4.3 s; otro celular guardó 149 veces en medio, la más lenta en 16 ms; quien baja recibe los 500. `pesada_ca_16_*` | Cumplido |
| CA-17 Migrar y bitácora | Abajo, «Quien tenía la versión anterior». Pruebas `ca_17_*` | Cumplido |
| CA-18 Cantidad escrita | `cantidad.test.ts` y `soles.test.ts`, toda la tabla. App real: 16 entradas con su aviso o lo que se lee («2 kilos y 500 gramos», «150 gramos») | Cumplido; falta el teclado de un celular |
| CA-19 Cómo se dice | App real: lista, escáner (escribiendo el número) y Detalle con 0, negativo, sin contar, kilos, sin costo y perdiendo; el rojo es solo de «Agotado» y «Falta registrar». `stock-lista.test.tsx`, `stock-detalle.test.tsx` | Cumplido |
| CA-20 Textos y estados | App real: todos los textos de «Pantallas» aparecieron, con otros nombres o cifras en los que llevan ejemplo. Sin internet, la hoja lo dice al abrir y el botón está apagado; al volver, se habilita en 4 s. Mientras se envía, «Cerrar» está apagado. `llegada.test.tsx`, `corregir.test.tsx`, `hojas.test.tsx` | Cumplido |
| CA-21 Sin respuesta | App real: se corta la respuesta, se cierra y se abre: está lo escrito; el segundo toque envía el mismo identificador, 201 y 200, una suma. Con otra cantidad, `ya_guardado`, «Ahora hay 103.» y solo «Entendido». `hojas.test.tsx` | Cumplido |
| CA-22 Cambia mientras se escribe | App real: a los 31 s, ya bajado el cambio, la hoja sigue comparando con lo que mostraba. En «Contar» no compara ni pregunta; si otro lo contó, lo dice y pide el motivo. `corregir.test.tsx` | Cumplido |
| CA-23 Nada guardado | App real, leyendo todos los bytes de OPFS antes de salir y al volver a entrar: ningún costo, pago ni proveedor en `catalogo.db`; tampoco en `localStorage`, `sessionStorage`, cookies, historial ni direcciones. Un volcado de la memoria tiene el proveedor escrito antes de «Salir» y no después. `stock-guardado.test.tsx`, `salir.test.ts` | Cumplido; el almacén seguro real, solo en un celular |
| CA-24 Catálogo anterior | App real: catálogo guardado por la app de la 004, abierto por la de hoy: abajo. `catalogo-anterior.test.ts` | Cumplido |
| CA-25 Contado | `ca_25_sin_contar`, `ca_25_vender_y_anular_no_cuentan`. App real: contar 0 lo deja en «Agotado»; punta a punta: enviar `contado`, 400 | Cumplido |
| Límites anteriores | `base_aislamiento.rs`, con las cinco operaciones nuevas. Con la base trabada, las cuatro escrituras y ver el costo dan 503 a los 2.5 s y no queda nada. App: letra de 14 o más y nada se sale de ancho; lo que se toca mide 48, salvo «Volver», «Cerrar» y «Editar producto» (46) y las formas de venta (44 de alto), como en la 004 | Cumplido |

## Mutantes

En esta máquina, sin nada más corriendo: 182 mutantes, 54 no compilan, mueren 128 de 128 (100 %). No sobrevive ninguno ni hay tiempos agotados. Se saltaron las 14 pruebas de la lista de lentas. Tardó 51 minutos; el plan estimaba 35 y pide partirlo si pasa de 50. En GitHub tardó 71: desde la 006 se reparte en tres máquinas.

Los 54 se revisaron aparte con `cargo mutants --check`: son errores de compilación de verdad, tipos que no admiten ese cambio. Los mutantes cubren solo Rust.

## Quien tenía la versión anterior

**Servidor.** Con el programa de `05a0cf0`: dos bodegas, 209 productos, cuatro sesiones (una cerrada) y 216 filas de bitácora. Tras migrar, `bodegas`, `usuarios`, `sesiones`, `intentos_ingreso`, `bitacora` y `productos` son idénticas en sus columnas de antes; todo queda en 0, sin contar y sin costo, y las tablas nuevas, vacías. Migrar otra vez no cambia nada. Las tres sesiones abiertas sirven y la cerrada no. Los pedidos de la app de la 004 crean y editan contra el servidor de hoy.

**App.** La app de la 004 guardó tres productos y editó uno contra el servidor nuevo. Al cambiarla por la de hoy sin internet, no muestra la lista vieja y dice «Tu celular perdió la lista guardada. Conéctate a internet para bajarla otra vez.»; con internet se rehace sola, sin pedir el PIN, y los tres dicen «Sin contar».

## Nada secreto

En los registros del programa y de PostgreSQL del guion de punta a punta no aparecen los tokens, el PIN, el celular ni el nombre de los productos. El programa solo escribió «Escuchando en el puerto …» y, con la base trabada, «Fallo: la base no respondió a tiempo». `costo_cambiado` no lleva montos, y `ca_17_un_costo_no_llega_al_registro` cubre el registro. Las direcciones de la app llevan solo el identificador del producto.

## Errores puestos a propósito

En la app, en una copia temporal, de a uno. Los 10 se detectan.

| Qué se rompió | Pruebas que fallan |
| --- | --- |
| La hoja usa otro identificador en cada envío | 33, de CA-4, CA-21 y otras |
| Al salir no se olvida lo pendiente | 5 de CA-21 y CA-23 |
| No se envía `costo_visto` | 8 de CA-7, CA-10, CA-20 y CA-23 |
| Un 0 sin contar dice «Agotado» | 24, de CA-19, CA-25 y otras |
| «2,500» kilos se lee con la coma de miles | 10 de CA-18 y CA-20 |
| Se acepta un catálogo guardado sin `stock` | 6 de CA-24 |
| La hoja compara con el stock de ahora y no con el que mostraba | 5 de CA-21 y CA-22 |
| Lo del dueño entra entero al catálogo | 3 de CA-23 |
| Sin internet el botón no se apaga | 6 de CA-20 |
| El costo se corta en vez de redondear | 94, los vectores de CA-1 |

## Cobertura por archivo

Líneas. Rust con `-C instrument-coverage`; TypeScript con `jest --coverage`.

- Rust, de los que cambió la spec: 100 % en `dominio/src/stock.rs`, `datos/src/{stock,productos,permisos,bitacora}.rs` y `servidor/src/{stock,productos}.rs`; `lib.rs` y `fallo.rs` del servidor, 98 %; `sesion.rs`, 97 %; `datos/src/lib.rs`, 91 %. `servidor/src/main.rs`, que no cambió, sigue en 79 %.
- App y cliente, de los que cambió la spec: 100 %, salvo `Hoja.tsx`, 96 % (dos líneas: el servidor cerró la sesión y no se pudo borrar, o ya es otra). `cliente/src/acceso.ts`, 100 %.
- Con el código instrumentado fallan 23 pruebas de ingreso y registro, que envían muchos PIN a la vez. Sin instrumentar pasan todas, tres de tres.

## Diferencias con el diseño

Comparadas a 390×844 las doce imágenes de 09c, 03c, 10c, 11c, 12c y 23. Los textos son iguales y ninguna diferencia impide usar la app.

- Todo queda entre 1 y 6 puntos más arriba o más abajo. El texto de las casillas empieza unos 2 puntos más a la izquierda, y el rojo de los avisos es algo más claro, como en la 003 y la 004.
- En 10c sin contar, «Escríbelo y verás cuánto ganas.» se parte una palabra antes.
- Por kilo, la app dice «el kilo» bajo el precio; en el fondo de la imagen «23 Contar» falta.
- **A 360×640:** en el producto nuevo y en las hojas, un aviso empuja el botón fuera de la vista y hay que desplazarse; el aviso queda a la vista, aunque los de tres renglones llegan justo al borde. «Guardar producto» también queda abajo al crear. Algunos montos se parten entre «S/» y la cifra: «ganas S/ / 0.10».

## Observaciones

- **Montos partidos en dos renglones:** pasa en celulares angostos, en la nota de «Llegó mercadería» y en el aviso de «cambió». Se arregla con un espacio que no se parta. Menor.
- **Costo viejo a la vista:** si un celular cambia solo el costo, otro que ya tiene abierto el detalle sigue mostrando el de antes hasta que sale y vuelve a entrar. Viene de que ese cambio no sube la `version`, decidido tras el ataque. Al editar se pide de nuevo, y `costo_visto` impide pisarlo. Menor.
- **Atrás del navegador:** mientras se envía, «Cerrar» está apagado, pero el atrás del navegador sí cierra la hoja. Lo enviado se guarda bien. Solo en la web, como en la 004.

## Solo en un celular real

El teclado sobre las hojas y si la hoja sube y baja, los teclados con coma y con punto, el modo avión, la letra grande, el lector de pantalla, el botón atrás de Android y el almacén seguro. Están en la tabla «Para `POR-PROBAR.md`» de `tasks.md`, salvo el botón atrás y el almacén seguro.

## Después de la verificación

La revisión final (R1) devolvió un cambio en la app: una entrega igual a otra que quedó sin respuesta decía «Listo» sin sumar. La corrección toca `Hoja.tsx`, `llegada/[id].tsx` y `cliente/src/acceso.ts`. Primero se vieron fallar 9 pruebas; con el código, `npm run lint`, `npm run tipos` y `npm test` en verde (2224) y la exportación de Android termina. No se repitieron las comprobaciones con la app en la web. Rust no cambió desde la verificación, salvo los 6 escenarios que pasaron a la suite: 393 en verde.
