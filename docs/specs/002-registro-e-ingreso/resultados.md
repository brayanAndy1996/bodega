# 002 · Resultados

## Escenarios reservados

6 escenarios escritos antes del código, fuera del repositorio. SHA-256 del paquete: `21414d4ba2b37492331ba2268749f773afbcad89c0b05199e931ab70b8f64bfb`. Quien los escribió comprobó que fallan sin implementación y que detectan 5 errores puestos a propósito.

El 2026-12-22 se comprobó que la huella no cambió y se corrieron sobre `7ba6ecc`: los 6 pasan. Pasaron a la suite con el cierre de la 003 (`base_escenarios_002.rs`).

## Verificación

2026-12-22, sobre `7ba6ecc`. Verificó un tester que no escribió ni el código ni las pruebas, en copias temporales del repositorio.

| Corrida | Comando | Salida |
| --- | --- | --- |
| Rust | en `api/`: `scripts/con-postgres.sh cargo test --workspace --no-fail-fast` | 91 pasan, 0 fallan |
| TypeScript | `npm run lint && npm run tipos && npm test` | Sin avisos; 726 pasan, 0 fallan |
| Orden | `cargo clippy … -D warnings`, `cargo fmt --check`, `infra/ci/generados.sh` | Limpio; «Generados al día.» |
| Punta a punta | Programa real con PostgreSQL 16 temporal: registrar, listar, salir, entrar, repetir, PIN errado, reinicio con la misma clave y con otra | Sin fallas |
| App | Exportada para web contra ese servidor, con Playwright a 390×844 y 360×640; almacén seguro simulado | Sin fallas |

«Punta a punta» y «App» son guiones temporales de esta verificación: no quedan en el repositorio.

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 Registro | Punta a punta: 201, token y «Bodega inventada»; en la base, `negocio`, `dueno`, `900480317` y prueba hasta 2027-01-07 05:00 UTC, medianoche de Lima del día 16. Pruebas `ca_01_*` (3) | Cumplido |
| CA-2 Celular, nombre y PIN | Una lista de PIN fáciles hecha aparte desde `valores.md` da 2199, y 2198 con 987654321. El servidor rechaza los 2199 y acepta la forma de 1503 más. 7 celulares que sirven y 10 rechazados; 3 nombres que sirven y 13 rechazados. Pruebas `ca_02_*` (9) | Cumplido |
| CA-3 Repetir | Punta a punta: 200 con el primer nombre; ocho a la vez, un 201 y siete 200, una bodega y ocho tokens que sirven. Pruebas `ca_03_*` | Cumplido |
| CA-4 Choques | Punta a punta: los tres choques dan 409 y las cuentas de filas no cambian; ocho bodegas con un celular, un 201 y siete 409, sin restos. Pruebas `ca_04_*` | Cumplido |
| CA-5 Ingreso | Punta a punta: PIN errado y celular sin cuenta dan el mismo cuerpo y las mismas cabeceras. Medianas de 20 intentos, tres vueltas: 27.9 y 27.4, 24.4 y 24.9, 24.0 y 24.2 ms. Pruebas `ca_05_*` | Cumplido |
| CA-6 Sesión | Punta a punta: 401 sin token, alterado, tras «Salir» y a los 90 días; con 89 funciona y se renueva; con 23 horas la fila no se escribe (`xmin` igual). Persona inactiva: pruebas `ca_06_*` | Cumplido |
| CA-7 Secretos | Mismo PIN, hashes distintos, con `m=19456,t=2,p=1` y sal de 16 bytes. Ni PIN, ni token, ni clave en un `pg_dump`, como texto o como bytes. Reinicio con otra clave: 401 | Cumplido |
| CA-8 Aislamiento por rutas | `base_aislamiento.rs` (4), que lee `cliente/openapi.json`. Aceptar a propósito una bodega ajena en la dirección hace fallar la prueba | Cumplido |
| CA-9 Permisos y claves | `ca_09_*` (4), `base_catalogo.rs` (3) y `adversarial_permisos.rs` (3). Abrir a propósito la regla de `productos` hace fallar dos | Cumplido |
| CA-10 Fallas | 400 en 4 cuerpos mal hechos, 16 385 bytes, identificador inválido y sin tipo. 503 en 2.0 a 2.6 s con la base caída, congelada y a mitad de una consulta. Cabecera, cuerpo o conexión sin terminar: corte a los 10.0 s. Apagado con pedidos a medias: 8.0 s. Los registros de 7 arranques no traen PIN, token, celular ni nombre. Base con celular repetido: `ca_10_*` | Cumplido, con un límite abajo |
| CA-11 Clave | Sin variable: «falta la variable CLAVE_PIN_ARCHIVO». Con 31 bytes o vacía: «la clave de los PIN debe tener 32 caracteres o más». Termina con código 1 y no la muestra | Cumplido |
| CA-12 Leche de ejemplo | App real: una tarjeta «Leche de ejemplo», «Por unidad», «S/ 4.50», también tras repetir el registro. Sin la variable, el servidor da la lista vacía. Con la lista vacía, la app dice «Todavía no tienes productos.» | Cumplido |
| CA-13 Sesión en la app | App real: al abrir entra directo; «Salir» lleva a la bienvenida; sin conexión avisa y no sale; una sesión vencida lleva al ingreso con su mensaje. `sesion.test.tsx` | Cumplido; falta el celular real |
| CA-14 Envíos | App real: PIN distintos, ningún pedido; dos toques, uno solo; si el servidor registró pero la respuesta se perdió, reintentar usa el mismo identificador y queda una bodega. Dato cambiado, identificador nuevo: `registro.test.tsx` | Cumplido |
| CA-15 Pantallas | Medidas en el navegador: todo lo que se toca mide 48 o más, salvo «Volver», que se dibuja de 46 como en el diseño y suma 1 de margen táctil por lado. Ninguna letra menor de 14, nada sin nombre, nada se sale de ancho. Capturas comparadas con 01b, 19, 20 y la tarjeta de 09 | Cumplido en navegador; falta el celular real |
| CA-16 Mutantes | `infra/ci/mutantes.sh` sobre `7ba6ecc`: 135 mutantes, 32 no compilan, mueren 95 de 103 (92 %). Sobreviven dos en `Token::texto` (nadie lo llama), tres textos de `motivo`, uno en `Celular::leer` (el «51» delante), uno en `Seguridad` (lo cubre `generados.sh`) y el plazo por defecto de `recibir_cuerpo`. El script sale con error bajo 80 %, probado con una herramienta simulada | Cumplido |

## Errores puestos a propósito

En una copia temporal, de a uno. Los 8 se detectan.

| Qué se rompió | Pruebas que fallan |
| --- | --- |
| La regla de `productos` deja ver todas las bodegas | `ca_09_mb_tienda_no_lee_ni_agrega_productos_de_otra`, `mb_tienda_no_ve_a_b_por_caminos_indirectos` |
| La lista acepta la bodega que venga en la dirección | `ca_08_con_la_sesion_de_a_no_se_toca_nada_de_b` |
| «Salir» responde 204 sin cerrar | `ca_06_salir_cierra_solo_esa_sesion` y dos más |
| Repetir el registro no compara el PIN | `ca_04_un_choque_da_409_y_no_cambia_nada`, `ca_08_con_la_sesion_de_a_no_se_toca_nada_de_b` |
| Sin cuenta, el ingreso responde sin calcular | `ca_05_pin_errado_y_celular_sin_cuenta_no_se_distinguen` y una más |
| El registro incluye el mensaje de PostgreSQL | `ca_10_el_motivo_no_trae_el_celular`, `ca_10_el_registro_del_programa_no_tiene_datos_de_nadie` |
| La app crea otro identificador en cada intento | 4 de «CA-14 · mala señal y reintento» |
| La app no borra la sesión tras `sesion_cerrada` | 2 de «CA-13 · sesión cerrada por el servidor» |

## Cobertura por archivo

Líneas. Rust con `-C instrument-coverage`; TypeScript con `jest --coverage`.

- Rust, 90 % o más en todos salvo dos: `servidor/src/main.rs`, 77 % (faltan `migrar`, `openapi` y el error al aceptar conexiones; los dos comandos se corrieron a mano), y `contratos/src/acceso.rs`, 67 % (`Token::texto`, que nadie llama).
- App, 93 % o más en las pantallas y en `sesion.ts`. Debajo de 90 %: `CampoPin.tsx`, 80 % (el foco de las casillas, que se vio en las capturas), y de la spec 001, `calculo.ts`, 89 %, y `tipos.ts`, 80 %.

## Diferencias con el diseño

Ninguna impide usar la app.

- Registro: la caja «15 días gratis» mide unos 4 puntos menos de alto y lo que sigue sube lo mismo.
- El celular se ve como lo escribe la persona, sin agruparlo en «987 654 321».
- Las casillas de texto son un poco más transparentes.
- A 360×640 hay que desplazarse para ver el final de 01b, 19 y 20. El aviso de error queda a la vista, sobre el botón.
- El borde negro del PIN en las capturas lo pone el navegador.

## Observaciones

- **Límite de CA-10:** el cálculo del PIN no cuenta en el plazo de la base. Con la base retenida, hasta 100 registros a la vez dan 503 en 2.6 s; con 200, el más lento tardó 3.36 s.
- **Pruebas sensibles a la carga:** con la máquina ocupada, 21 pruebas de la app fallaron una vez por el tope de 5 s de Jest; repetidas, pasaron. El tope quedó en 15 s. Con el código instrumentado, donde un PIN cuesta unas 12 veces más, fallaron `la_base_se_congela_con_conexiones_abiertas` y `una_avalancha_de_ingresos_no_deja_fuera_a_quien_vende`; sin instrumentar pasaron 5 de 5.

## Solo en un celular real

Ocho comprobaciones, en `docs/specs/POR-PROBAR.md`.
