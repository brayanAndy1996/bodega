# 020 · Resultados

## Verificación

**Después de esta verificación (C2):** los cinco problemas bajos quedaron corregidos o con prueba. Sobre `311fb7f`: Rust 1545 pasan, app 9162, panel 487, 0 fallan. En GitHub, sobre `f773fc2`: todo en verde, con la orden y el panel en Docker, y mutantes al 98 %. Lo de abajo es como se encontró.

2026-12-28, sobre `f9bd15c`. Verificó un tester que no escribió nada de esto y no cambió código ni pruebas.

Los 22 criterios se cumplen en lo que se puede probar sin Docker ni GitHub. No hay problemas altos ni medios. Quedan cinco bajos: uno de pantalla con la letra muy grande y cuatro de pruebas que no notan un error puesto a mano.

| Corrida | Comando | Salida |
| --- | --- | --- |
| Rust, entera y con los reservados | `scripts/con-postgres.sh cargo test --workspace --no-fail-fast` | 1543 pasan, 0 fallan |
| Reservados | `… cargo test -p servidor --test base_escenarios_020` | 5 pasan, 0 fallan |
| App, entera | `npx jest --maxWorkers=2` | 9162 pasan en 239 archivos, 0 fallan |
| Panel, entero | `npx vitest run` | 481 pasan en 9 archivos, 0 fallan |
| Orden | `cargo fmt --all --check`, `cargo clippy … -D warnings`, `npm run lint`, `npm run tipos`, `npm run build`, `infra/ci/generados.sh` | Limpio |
| Servidor real, fila por fila | `… python3 api.py` | 119 bien, 0 fallan |
| Panel construido, en Chromium, contra el servidor real | `… python3 web.py flujo.cjs` | 49 bien, 0 fallan |
| Los 16 estados, tres tamaños, teclado y letra al 200 % | `… python3 web.py estados.cjs` | 84 bien, 22 fallan: 20 son «Problemas», 1; las otras 2, de la medida (abajo) |
| Base de la 019, con dueño superusuario y sin él | `… python3 migra.py` y `… migra.py otro` | 10 bien y 10 bien, 0 fallan |
| Pasos del README sin Docker | `… python3 web.py readme.cjs` | 13 bien, 0 fallan |
| El guion de GitHub, contra el servidor real | `node infra/ci/panel.mjs servidor administrador` | Sale 0 |
| Errores puestos a mano | `… python3 errores.py` | 45 de 52 detectados (abajo) |

El servidor es el programa compilado con `--release` y una base temporal. La cuenta se creó con `servidor administrador ejemplo` en un terminal de verdad (`pty`). El panel es el de `npm run build`, servido con `vite preview` y sus cabeceras. Los códigos los calcula un programa propio, desde la norma RFC 6238, uno en Python y otro en Node. Las fechas esperadas salen de otro cálculo en Python, escrito desde `valores.md`. Para adelantar el reloj, PostgreSQL y el servidor cargan una biblioteca de 15 líneas que suma segundos a la hora; el de la página lo adelanta el navegador. Los guiones quedan en la carpeta temporal del verificador. Todo es inventado.

## Reservados

`servidor/tests/base_escenarios_020.rs`, con SHA-256 `883f19ff411b23fb83e12b71e92c333e5ff2ce090c94e34212440f19ca175d8a`, comprobado antes y después de copiarlo. Los cinco pasan sin tocarlos.

## Por criterio

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 La orden | `api.py`: el texto exacto de `valores.md`; con usuario malo, 3 códigos malos, nadie que escriba o matada con `SIGKILL`, `0\|0\|0` filas; corrida otra vez, contraseña y sesiones de antes: 401, y no espera el bloqueo. En la base no están la contraseña ni la clave. Cortada en cada paso: `ca_01_cortada_en_cada_paso` | Cumplido |
| CA-2 Los tres datos | `api.py`: 201; usuario, contraseña o código errado, vacío o usado: el mismo 401, igual letra por letra; sin código, 400. Con mayúsculas, espacios y sin guiones entra. Un usuario que existe tarda 24.2 ms y uno que no, 24.9 | Cumplido |
| CA-3 Una sola vez | `api.py`: cinco ingresos a la vez con el mismo código: `{401: 4, 201: 1}` | Cumplido |
| CA-4 Topes | `api.py`: el error 11 da 429 `conexion_frenada`; veinte códigos a la vez: `{401: 5, 429: 15}` y una fila de bloqueo; tras 1 000 contraseñas erradas desde 100 conexiones, el administrador entra | Cumplido |
| CA-5 La sesión | `api.py`, reloj adelantado: a los 29:55 sigue, a los 30 minutos 401; pidiendo cada 20 minutos, vale a las 7:59:40 y a las 8 horas 401. «Salir» cierra solo la suya. `ca_05_cerrada_mientras_esperaba_no_cambia_nada` | Cumplido |
| CA-6 Ningún token cruza | `api.py`, leyendo las 39 operaciones con sesión de `openapi.json`: en las del panel, el de un dueño, uno cerrado, ninguno o uno inventado: 401. El del panel en las demás: 401; 17 dan antes el 400 si el cuerpo no se entiende, y con uno bueno, `ca_06_el_del_panel_no_sirve_en_las_demas`. Vendedor: `ca_06_en_el_panel_solo_sirve_el_del_panel` | Cumplido |
| CA-7 Qué se ve | `api.py`: plan, estado y último día de 125 bodegas, iguales al cálculo aparte; ningún campo de más; `no-store` | Cumplido |
| CA-8 Lo que la base niega | `api.py`, con `psql` y el rol `mb_plataforma`: `permission denied` en ventas, clientes, productos, costos, compras, gastos y las dos bitácoras; al escribir `plan` o `pago_hasta`, también al registrar. Cuentas: `los_permisos_son_exactamente_estos` | Cumplido |
| CA-9 Buscar | `api.py`: «Por vencer», «Solo ver» y «Todas» con las mismas bodegas y el mismo orden que el cálculo aparte; 125 en páginas de 50, 50 y 25, cada una una vez aunque entre otra en medio; 13 textos, con `%`, `_`, comillas, tildes y un celular pegado de WhatsApp | Cumplido |
| CA-10 Estado a medianoche | `api.py`, preguntando cada 20 ms de 23:59:55 a 00:00:02 de Lima: `activa` → `gracia` y `gracia` → `solo_ver`, justo a las 00:00:00 | Cumplido |
| CA-11 F1 a F12 | `api.py`, con el reloj en cada fecha y activando de verdad: las doce. Además, 1 380 fechas de `si_activas` iguales al cálculo aparte | Cumplido |
| CA-12 Activar y deshacer | `api.py`: once filas de la tabla, y la de repetir uno que hoy pasaría del tope, `ca_12_repetir_uno_que_llego_al_tope_no_se_pasa`; veinte iguales a la vez, un pago; pasada la medianoche, 409; 100 rondas de tres pestañas, y tras cada una la bodega es su última fila sin deshacer | Cumplido |
| CA-13 Al quedar en Básico | `api.py` y `flujo.cjs`: de `200 200 200` a `401 200 401`; el mensaje exacto; el que queda vende; el que se cerró entra otra vez, y su venta de antes entra sin marca. Si otro entra a la vez: `ca_13_si_otro_entra_a_la_vez_queda_uno` | Cumplido por la ruta; falta la app en un celular |
| CA-14 Una fila | `api.py`: activar tres veces y deshacer tres veces lo mismo deja dos filas. Ni el dueño de las tablas la cambia, borra o vacía; la de más de 2 años sí se borra | Cumplido |
| CA-15 No frena | `api.py`: 200 búsquedas, 200 activaciones y 200 ingresos errados a la vez; la vecina entra y vende sin parar, y lo más lento toma 69 ms. La activada: `pesada_ca_15_…` | Cumplido |
| CA-16 Registro | Abajo, «Qué queda escrito» | Cumplido |
| CA-17 Base de la 019 | Abajo | Cumplido |
| CA-18 Pantallas | Abajo, «Pantallas». `pantallas.test.tsx`, fila por fila | Cumplido |
| CA-19 Un nombre con HTML | `flujo.cjs`: registrada como `<img src=x onerror=alert(1)>`, se lee tal cual en la lista y en la ficha; no abre ninguna ventana. ESLint: `lint.test.ts` | Cumplido |
| CA-20 Vuelve a «Ingreso» | `flujo.cjs`: recargar; «Salir», también sin internet y con una respuesta en camino; un 401; 30 minutos en el reloj de la página, sin internet; el reloj que salta 31 minutos; 30 minutos en el del servidor. Ni «Atrás» ni «Adelante» muestran una bodega | Cumplido |
| CA-21 Sin respuesta | `flujo.cjs`: cortado antes de llegar, y luego guardado con la respuesta perdida dos veces: un solo pago. Deshacer, igual: una vez | Cumplido |
| CA-22 Cabeceras | `flujo.cjs`: las cuatro, letra por letra; en todo el recorrido, ningún aviso de la política en la consola. Dentro de otra página no abre, y otra página no puede usar la API | Cumplido |
| Cobertura de 90 % | Abajo | Cumplido |
| Mutantes en 80 % | GitHub sobre `f773fc2`: 98 %, 252 de 255 | Cumplido |

## Cortar la red en cada paso

Con el servidor real, cada pedido se cortó de dos maneras: antes de llegar, y con el trabajo hecho y la respuesta perdida.

| Paso | Lo que pasa |
| --- | --- |
| Entrar | El aviso, y la casilla del código vacía y enfocada; con el código siguiente entra |
| Lista, «Ver más», abrir una bodega | El aviso y «Probar de nuevo»; «Ver más» no pierde las 50 que ya se veían |
| Activar | «No sabemos si se guardó…», el formulario quieto; un solo pago. «Cancelar» trae la bodega, con el pago si se guardó |
| Deshacer | El aviso en la hoja; se deshace una vez |
| Salir | Va a «Ingreso» igual |
| Un pedido que nunca responde | Se corta a los 10 segundos |

Dos pestañas: las dos activan lo mismo, la segunda recibe «Esta bodega cambió…», ve el pago y no anota otro. Una confirma un «Deshacer» que la otra ya hizo, con un pago nuevo encima: el nuevo sigue.

## Qué queda escrito

Se buscaron la contraseña, la clave, todos los tokens, nombres, celulares, el usuario y lo buscado:

- **Servidor**: tras los 119 pasos y los tres recorridos, su registro tiene una sola línea, «Escuchando en el puerto 8080». El de `vite preview` y el de PostgreSQL no llevan ninguna contraseña, clave ni token.
- **Navegador**: `localStorage`, `sessionStorage`, cookies, bases y caches, vacíos; la dirección es siempre `/`; el historial no lleva ningún dato. En la carpeta del navegador, 58 archivos, tampoco. Como control, la dirección del panel sí sale en 3.

## Base de la 019

Sembrada con el programa de `3d95101`: dos bodegas, una en Básico y pagada con la orden de antes, tres celulares, cinco productos, tres ventas, un fiado, una llegada y un error de PIN. Tras `servidor migrar`, dos veces, las 15 tablas son iguales fila por fila y columna por columna, y las cuatro nuevas están vacías. Las sesiones de antes venden, la que ya estaba en Básico se ve así, y activarla y deshacer la devuelve a su plan y fecha. El programa de la 019 también abre la base nueva. Con otro dueño de las tablas, `migra_sin_poder`, sin superusuario ni `BYPASSRLS`, lo mismo.

## Errores puestos a mano

De uno en uno, en una copia: 20 en las consultas, 7 en la migración, 10 en Rust y 15 en el panel y el cliente. Las pruebas notan 45. Los otros 7:

| Error | Por qué nadie lo nota |
| --- | --- |
| Que en duda se mande lo escrito ahora | El formulario está quieto: es lo mismo |
| Que la página que llega tarde no mire de qué lista es | También mira desde dónde seguía. Quitando las dos cosas, 2 pruebas lo notan |
| El disparador sin tomar el candado | `mover_suscripcion` compara y rechaza: nunca queda mal, solo falla en lugar de esperar |
| **Falta prueba**: cuál pago es el último, por hora y no por número | «Problemas», 2 |
| **Falta prueba**: 30 minutos solo con la hora de la computadora | «Problemas», 3 |
| **Falta prueba**: la lista de antes, a la vista con el filtro nuevo | «Problemas», 4 |
| **Falta prueba**: activar sin la fila de accesos | «Problemas», 5 |

La primera corrida de la suite entera falló en `pesada_ca_02_el_tiempo_no_dice_si_el_usuario_existe` por culpa del verificador: usó la misma carpeta `target` que la copia, y Cargo tomó un servidor con uno de estos errores puesto. Desde cero, con otra carpeta, pasa: en la suite y seis veces más sola.

## Cobertura por archivo

Líneas, corriendo solo las pruebas de esta spec.

| Archivo | Líneas |
| --- | --- |
| `dominio/src/suscripcion.rs` · `servidor/src/codigos.rs` | 100 % · 100 % |
| `datos/src/`: `administradores` · `suscripcion` | 99.3 % · 99.1 % |
| `servidor/src/`: `administrador` · `panel` | 98.6 % · 98.3 % |
| `cliente/src/panel.ts` y `panel/src/`: otros doce archivos | 100 % |
| `panel/src/Deshacer.tsx` | 92.9 % |

Ninguna prueba carga `main.tsx`, que solo arranca la página; en Chromium sí corre. Sin cubrir: en `panel.rs`, devolver los códigos si la base falla justo al abrir la sesión. En `Deshacer.tsx`, «Escape»: jsdom no lo sabe; en Chromium, cierra sin deshacer. Con el medidor puesto, una prueba de `base_panel_ingreso`, de 24, falló y no se guardó cuál: esa corrida tardó 310 segundos y no 12. Sin él pasan todas, en la suite entera.

## Pantallas

Los 16 estados, con las mismas bodegas y fechas de los dibujos. Orden, textos, colores y disposición coinciden; la mayor diferencia es de 4 puntos.

- **A 390 × 844, 360 × 640 y 1280 × 800**: ninguna letra de menos de 14, ningún botón de menos de 48, nada se sale y ninguna palabra se parte. También con el zoom del navegador al 200 %.
- **Nombre de 40 letras**: baja de renglón entero en la lista, la ficha y el formulario. Uno de 40 letras sin espacios se parte y no se sale.
- **Solo con el teclado**: entrar, buscar, abrir, elegir plan y meses con las flechas, activar, deshacer, volver y salir, con el borde verde siempre a la vista. En la hoja, el teclado empieza en «No» y no sale de ella.
- **Solo la letra al 200 %**, en un celular: «Problemas», 1. Las 2 fallas que no son problema son la contraseña, que no cabe entera en su casilla y se desliza.

## Problemas

Ninguno alto ni medio.

1. **Bajo. Con la letra al doble, la fecha se sale de la pantalla.** «Pagado hasta el 30/12/2026» no baja de renglón: se corta la fecha y la página se desliza de lado, en «Bodegas», «Bodega» y «Activar». A 360 de ancho también se corta «Salir». Empieza al agrandar 1.7 veces a 360, y 1.9 a 390; hasta 1.6 cabe todo. La causa es `.frase { white-space: nowrap }`, y en «Salir», que el título y el botón no bajan. Pasos: a 360 × 640, agrandar solo la letra al 200 % y abrir «Bodegas». Se imitó en el navegador: falta verlo en un celular.
2. **Bajo, prueba débil.** Nadie nota si el pago que se puede deshacer se elige por la hora y no por el número. El código usa el número. Con la hora, dos pestañas a la vez podrían cambiar cuál es el último. Pasos: en `deshacer`, cambiar `x.numero > p.numero` por `x.en > p.en`.
3. **Bajo, prueba débil.** Nadie nota si los 30 minutos se cuentan solo con la hora de la computadora. El código mira además un reloj que no se atrasa. Pasos: en `quieto()`, de `sesion.ts`, dejar solo `Date.now()`.
4. **Bajo, prueba débil.** Nadie nota si al cambiar de filtro sigue a la vista la lista de antes hasta que llega la nueva. El código muestra «Cargando…». Pasos: en `Bodegas.tsx`, `const actual = lista;`.
5. **Bajo, prueba débil.** Nadie nota si activar no hace la fila de accesos de esa bodega. El candado de la base evita igual cualquier error; la fila solo evita ocupar conexiones esperando. Pasos: en `activar`, de `panel.rs`, pasar `None` en lugar de `Some(bodega)`.

## README

Se siguieron «Cómo abrir el panel» con `npm run panel`, «Cómo probar el panel» y «Cómo pasar una bodega de prueba a Básico», paso por paso: los nombres de los botones, los textos y lo que pasa calzan. La orden que crea la cuenta se probó con el programa y no con Docker; muestra lo que dice el README. La consulta del usuario perdido da el usuario. Ningún paso falla.

## Diferencias con el diseño

Para que el usuario mire; ninguna cambia algo que se usa.

- Hasta 4 puntos de alto: la ficha y las tarjetas de los pagos.
- **40, sin resultados**: mientras se escribe, la casilla lleva el borde verde del teclado, que el dibujo no tiene.
- **42, a 360 × 640**: bajado hasta el final, 6 puntos más arriba.

## Lo que no se pudo probar aquí

- **Con Docker**: `docker compose … run --rm administrador`, el reloj de Docker y los volúmenes de la 019. Lo corre nivel-2.
- **En GitHub**: los mutantes. La rama todavía no se subió.
- **Con una persona**: la app de códigos de verdad con la clave escrita a mano, un gestor de contraseñas, el lector de pantalla, otro navegador que no sea Chromium y la letra grande de un celular.
- **En la app de un celular**: el mensaje de cierre por el plan. Aquí se probó con sesiones de bodega abiertas por la ruta; la pantalla la cubre su suite.
- Una computadora suspendida de verdad: se adelantó el reloj de la página.
