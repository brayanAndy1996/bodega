# 021 · Resultados

## Verificación

2026-12-29, sobre `88320fc`. Verificó un tester que no escribió nada de esto y no cambió código ni pruebas.

Los 21 criterios se cumplen en lo que se puede probar sin Docker, GitHub ni un celular. No hay problemas altos ni medios. Quedan ocho bajos: uno de la app, uno del README y seis de pruebas.

| Corrida | Comando | Salida |
| --- | --- | --- |
| Rust, entera y con los reservados | `scripts/con-postgres.sh cargo test --workspace --no-fail-fast` | 1675 pasan, 0 fallan |
| Reservados, tres veces | `… cargo test -p servidor --test base_escenarios_021` | 5 pasan, 0 fallan, cada vez |
| App, entera | `npx jest --maxWorkers=2` | 9474 pasan en 247 archivos, 0 fallan |
| Panel, entero | `npx vitest run` | 655 pasan en 12 archivos, 0 fallan |
| Orden | `cargo fmt --all --check`, `cargo clippy … -D warnings`, `npm run lint`, `npm run tipos`, `npm run build`, `infra/ci/generados.sh` | Limpio |
| Servidor compilado, por la ruta | `… python3 api.py` | 136 bien, 0 fallan |
| La historia entera: app web, panel construido y servidor | `… python3 web21.py historia.cjs` | 88 y 3 bien, 0 fallan |
| Los estados del panel | `… python3 web21.py panel21.cjs` | 144 y 2 bien, 0 fallan |
| Los estados de la app | `… python3 web21.py app21.cjs` | 119 y 2 bien, 0 fallan |
| Base de la 020, con dueño superusuario y sin él | `… python3 migra.py` y `… migra.py otro` | 13 bien y 13 bien, 0 fallan |
| README, con `npm run panel` | `… python3 web21.py readme.cjs` | 25 y 2 bien, 0 fallan |
| Errores puestos a mano | `… python3 errores.py S`, `R`, `P` y `A` | 63 de 71 detectados (abajo) |

El servidor es el programa compilado, con base temporal y `CONTACTO_WHATSAPP=900000009`. La cuenta se creó con `servidor administrador ejemplo` en un terminal de verdad (`pty`). El panel es el de `npm run build`, servido con `vite preview`, en Chromium. La app es la misma exportada para web, a la que se le reemplazó lo que solo existe en un celular: el almacén seguro, los archivos y compartir. Los guiones quedan en la carpeta temporal del verificador. Todo es inventado.

## Reservados

`servidor/tests/base_escenarios_021.rs`, con SHA-256 `7d06e5f47a74f224a5f3c4e5d71032fb08960eb35de9c4c44620dd13ec36b839`, comprobado antes y después de copiarlo. Los cinco pasan sin tocarlos: tres veces solos, una sin carga con las demás carreras, cuatro con la máquina cargada y una en la suite entera. El que su autor no volvió a correr también pasa.

## Por criterio

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 Crear | `api.py`: 201, 12 cifras, `vence` a 24 horas justas; ninguna fila cambia fuera del código, la bitácora del panel y el tope; el PIN y las sesiones siguen. Liberada: 409. Sin cuerpo y con `{}`, 201; `[]`, `{"a":1}`, `null` y un texto, 400 | Cumplido |
| CA-2 Usar | `api.py`: entra el nuevo y no el de antes; las demás sesiones suyas, 401 con el texto exacto, y sus tokens ya no dan ventas, resumen ni clientes; el vendedor sigue; una sola fila `pin_restablecido`; con un 422 el código no se gasta | Cumplido |
| CA-3 24 horas y una vez | `api.py`: con 23:59:59, 201; con 24:00:00, 401; también adelantando el reloj. Veinte a la vez: `{201: 1, 401: 19}`. Crear otro anula el anterior; cambiar el PIN, no | Cumplido |
| CA-4 El mismo 401 | `api.py`: 12 maneras de fallar, el mismo cuerpo letra por letra y las mismas cabeceras. Medianas de 60: entre 4.2 y 4.4 ms | Cumplido |
| CA-5 Nadie se lo impide | `api.py`: número bloqueado, 30 ingresos gastados, `{401: 1000}` desde 100 conexiones, y el dueño entra a la primera. Desde una conexión, 30 veces 401 y luego 429 | Cumplido |
| CA-6 Ventas por enviar | `historia.cjs`: la app con 6 ventas sin enviar pasa a «Ingreso»; con el PIN nuevo la base tiene `9\|9\|2790`: esas 6 y las 3 del otro celular, una vez. `api.py`, por la ruta: `6\|6` | Cumplido |
| CA-7 Bodega llena | `api.py`: con cinco de vendedores el PIN da 409 y el código entra; en Básico queda uno | Cumplido |
| CA-8 Celular robado | `api.py`: con tres pedidos que cierran sin parar, como antes lo sacan 20 de 20; con la opción, 100 de 100 entra, sigue y cambia su PIN. Con la app: `historia.cjs` | Cumplido |
| CA-9 Cerrar los demás | `api.py`: cinco cerrados, cinco filas, también el del vendedor; con PIN errado o si entra un vendedor, ninguno; llena, sin 409; sin el campo no viene la cuenta | Cumplido |
| CA-10 Liberar | `api.py` y `historia.cjs`: 401 con su texto; no vuelve a entrar; la dueña se registra y empieza vacía; la venta pendiente del intruso entra sola en la bodega de antes; repetir, 200 y una fila | Cumplido |
| CA-11 Con pagos | `api.py`: con un pago, y deshecho, 409. Cien rondas: 53 liberada y sin pago, 47 pagada y con dueño. Liberar, usar y crear a la vez, 60 rondas: nunca queda una persona, una sesión ni un código | Cumplido |
| CA-12 Bitácora y tope | `api.py`: el 21, 429; los 404 y 409 no gastan; treinta a la vez, veinte; a las 24 horas se puede otra vez | Cumplido |
| CA-13 Permisos | `api.py`: sin token, inventado, cerrado, de dueño o de vendedor, 401 en las dos. `mb_tienda`, con `psql`: leer, cambiar, agregar, borrar y vaciar, `permission denied` | Cumplido |
| CA-14 Qué queda escrito | Abajo | Cumplido |
| CA-15 El contacto | `api.py`: sin la variable, vacío o con espacios, `{"whatsapp": null}`; seis formas mal escritas: no arranca, dice el texto exacto y no lo muestra | Cumplido |
| CA-16 Base de la 020 y tiempos | Abajo. Con 11 001 sesiones, diez veces: usar un código, 0.20 a 0.27 s; entrar cerrando, 0.04 a 0.05 s | Cumplido |
| CA-17 Pantallas | Abajo, «Pantallas» | Cumplido |
| CA-18 Pegar y volver | `historia.cjs`: se pegó el mensaje que copió el panel y quedaron los 12 números; uno pegado sobre otro deja el último; ir y volver borra solo los PIN; con la respuesta perdida, el aviso exacto | Cumplido; falta el portapapeles de un celular |
| CA-19 La opción | `app21.cjs`: sale solo a quien sacó el servidor, y apagada; cinco enlaces no la encienden, y uno con código no pone nada | Cumplido |
| CA-20 El código se va | `panel21.cjs`: al salir, al recargar, a los 30 minutos (a los 29:50 sigue), con «Atrás» y «Adelante», y al ir a otra página y volver. No está en la dirección, el historial ni lo guardado | Cumplido |
| CA-21 Se encienden al marcar | `panel21.cjs`: los dos, y «Crear código» se apaga al desmarcar | Cumplido |
| Cobertura de 90 % | Abajo; dos archivos quedan por debajo | Ver «Cobertura» |
| Mutantes en 80 % | Los corre GitHub | Pendiente |

**Renovar al administrador** con códigos sin usar: la orden a medias no cambia nada; terminada, no queda ninguno, los seis dan 401, la sesión de antes da 401 al crear y al liberar, y el tope empieza de cero. En la app, «Ese código no sirve», y el PIN de siempre entra.

## Qué queda escrito

Se buscaron 1 290 datos: todos los códigos (juntos y de a cuatro), los PIN, la contraseña, su clave, los tokens, los celulares y el contacto.

- **Servidor**: su registro tiene una línea, «Escuchando en el puerto 8080».
- **Base**: en el volcado no hay códigos, tokens, contraseña ni contacto; en las bitácoras, ningún celular. PostgreSQL anotó además las consultas con sus parámetros: ningún código ni token llega hasta ahí. Como control, los celulares sí salen.
- **Panel**: `localStorage`, `sessionStorage`, cookies, bases, caches, dirección e historial, sin nada. En la carpeta del navegador, 57 archivos, tampoco. A WhatsApp solo llega `https://wa.me/51900000001`.
- **App**, cuatro celulares: ni códigos, ni PIN, ni contacto en lo guardado, la base local, la dirección o la consola.
- **Portapapeles**: queda el mensaje, como dice la spec. La app no escribe nada ahí.

## Base de la 020

Sembrada con el programa de `311fb7f`: dos bodegas, ventas, un fiado, una llegada, un PIN cambiado, errores de PIN, el administrador con dos sesiones, un pago deshecho y otro vigente. Tras `servidor migrar`, dos veces, las 19 tablas son iguales fila por fila y columna por columna, y `codigos_de_pin` está vacía. Las sesiones de la app y del panel siguen; un código funciona; la que tuvo pagos no se libera; renovar borra los códigos. El programa de la 020 también abre la base nueva. Con `migra_sin_poder`, sin superusuario ni `BYPASSRLS`, lo mismo.

## Errores puestos a mano

De uno en uno, en una copia con su propia carpeta `target`: 34 en las consultas y la migración, 15 en Rust, 12 en la app y 10 en el panel y el cliente. Las pruebas notan 63. Los otros ocho:

| Error | Por qué nadie lo nota |
| --- | --- |
| Mirar el código sin ver si la persona sigue activa | Al usarlo se mira otra vez |
| Contar el celular propio al cerrar los demás | Solo cuentan los que de verdad se cerraron, y ese no |
| No devolver un 409 al tope de códigos | El 404 y el 409 salen antes de contar; solo cambia si se libera en ese mismo instante |
| **Falta prueba**: cifrar el PIN sin mirar antes el código | «Problemas», 3 |
| **Falta prueba**: unos códigos salen más que otros | «Problemas», 4 |
| **Falta prueba**: la sesión del panel que se cierra al guardar | «Problemas», 5 |
| **Falta prueba**: un 503 al crear el código | «Problemas», 6 |
| **Falta prueba**: borrar el código si «Crear mi PIN nuevo» queda debajo de otra pantalla | «Problemas», 7 |

## Carreras con la máquina cargada

`carga.sh`: las diez suites con carreras, una vez sin carga y cuatro con 8 procesos que no paran en 4 núcleos; `base_codigos_renovar`, diez veces más. Ninguna falla.

**La de cien rondas**, de 100 órdenes, cuántas entraron primero: libre, de 53 a 54; todo en un solo núcleo con 6 procesos más, de 54 a 57; con 24 procesos en 4 núcleos, de 21 a 32. Que la máquina sea lenta no la hace fallar: el atraso se acomoda solo. Con muchísima carga sí se acerca al mínimo de 10, porque el atraso llega a cero y ya no puede bajar. No falló ninguna de las 24 veces.

## Cobertura por archivo

Líneas, corriendo solo las pruebas de esta spec; en la app, las de `src/acceso`.

| Archivo | Líneas |
| --- | --- |
| `servidor/src/`: `pin_olvidado` · `ayuda` · `codigos` | 100 % · 100 % · 100 % |
| `datos/src/`: `codigos_de_pin` · `celulares` | 99.0 % · 98.9 % |
| `app/src/`: `crear-pin` · `pin-olvidado` · `ingreso` · `codigo` · `ayuda` · `AvisoAlEntrar` · `Escribirnos` · `OpcionCerrar` · `Olvido` | 100 % |
| `app/src/app/`: `registro` · `cambiar-pin` | 98.3 % · 97.6 % |
| `panel/src/`: `OlvidoPin` · `Liberar` · `Bodega` · `sesion`, y `cliente/src/panel.ts` | 100 % |
| `panel/src/Hoja.tsx` | 80 % |
| `app/src/acceso/NumeroConCuenta.tsx` | 77.8 % |

En `Hoja.tsx` falta «Escape»: jsdom no lo sabe; en Chromium, cierra sin liberar. En `NumeroConCuenta.tsx`, el botón de atrás del celular: «Problemas», 8. En `panel.rs` y `administradores.rs`, lo que no se cubre es de la 020.

## Pantallas

Los 25 estados, con los mismos datos de los dibujos. Orden, textos, colores y disposición coinciden.

- **App, a 390 × 844 y 360 × 640, y con la letra 1.3**: ninguna letra de menos de 14, ningún botón de menos de 48, nada tapado, cortado ni partido. A 360 × 640 se ve sin desplazar «Escribir por WhatsApp» y, con el motivo más largo, «Ingresar».
- **Panel, a 390 × 844, 360 × 640 y 1280 × 800; con la letra y con el zoom al 200 %**: lo mismo. «Crear código» se ve siempre a 360 × 640.
- **Nombres**: uno de 40 letras baja de renglón entero; uno de 40 sin espacios se parte y no se sale.
- **Solo con el teclado, en el panel**: crear, copiar y terminar; el foco va al código al crearlo, y la pregunta empieza en «No».

## Problemas

Ninguno alto ni medio.

1. **Bajo. Tras «Cerramos 1 celular», cambiar el PIN no dice si cambió.** El botón «Cambiar mi PIN» de ese aviso vuelve a «Inicio», y «Listo. Tu PIN cambió.» espera en «Ajustes» hasta que alguien lo abra. A quien le robaron el celular no se le confirma nada. Pasos: que otro celular te saque; entrar marcando «Cerrar mi cuenta en los otros celulares»; en «Inicio», «Cambiar mi PIN» y cambiarlo.
2. **Bajo. README, «Cómo probar el PIN olvidado», del paso 7 al 8.** Al terminar el 7 la app está adentro, y «Prueba el mismo código otra vez» no dice que hay que salir y tocar otra vez **¿Olvidaste tu PIN?** y **Ya tengo mi código**.
3. **Bajo, prueba débil.** Nadie nota si el PIN se cifra antes de mirar el código. El código no lo hace. Si lo hiciera, un extraño gastaría los turnos del dueño. `pesada_ca_05_nadie_le_impide_usar_el_suyo` dice que lo notaría y pasa igual. Pasos: en `usar_codigo`, cifrar cuando `!sirve`.
4. **Bajo, prueba débil.** Nadie nota si los códigos que empiezan en 0 salen el doble. El código los sortea parejos. Pasos: en `codigo_de_pin_nuevo`, usar `numero % CODIGOS_DE_PIN`. `ca_01_las_doce_cifras_son_al_azar` suma los 12 lugares y ahí no se ve; sí, mirando solo el primero.
5. **Bajo, prueba débil.** Nadie nota si crear, liberar o activar con la sesión que se cierra justo al guardar dice 503 y no 401. En los dos casos no se guarda nada. Pasos: en `en_turno_del_panel`, quitar la rama de `se_cerro_el_panel`.
6. **Bajo, prueba débil.** Nadie nota si un 503 al crear el código deja de decir «No sabemos si se creó…». La prueba «un 503 se puede repetir» no mira el aviso. Pasos: en `OlvidoPin.tsx`, quitar `r.codigo === 'no_disponible'`.
7. **Bajo, pruebas que dependen de la máquina.** `ca_03_veinte_a_la_vez_y_sirve_uno` falló 7 de 7 veces con el medidor de cobertura, siempre por «ninguna ronda se cruzó»: cifrar toma ahí tanto que nunca se cruzan dos. La regla se cumplió en todas. Sin el medidor pasa, también con 24 procesos. La de cien rondas podría fallar por azar con mucha más carga. Y «Crear mi PIN nuevo» borra el código si queda debajo de otra pantalla, pero ninguna prueba lo mira: hoy nada la deja debajo.
8. **Bajo, falta prueba.** En «Mi número ya tiene cuenta», nadie prueba que el botón de atrás del celular vuelva al formulario. Solo se probó la flecha de la pantalla.

## README

Se siguieron «Cómo probar el PIN olvidado», del 1 al 11, «Cómo dar un código», «Cómo liberar un número», «Si olvidaste tu PIN» y «Si te roban o pierdes el celular», tocando solo lo que nombran. Los botones, los textos y lo que pasa calzan; el celular liberado volvió a «Ingresar» en 28 segundos. La única duda es «Problemas», 2. Lo que se hace con Docker se probó con el programa.

## Diferencias con el diseño

Para que el usuario mire; ninguna cambia algo que se usa.

- **Panel**: «Olvidó su PIN», «Liberar número», «Abrir su WhatsApp» y «Listo» miden 52 de alto y no 48; lo de abajo queda hasta 7 puntos más abajo.
- **App**: de 2 a 7 puntos de alto. En «Ingresar» y «Registro», los avisos rojos usan un rojo un poco más claro que el dibujo, como en el resto de la app.
- **Inicio a 360 × 640**, que no está dibujado: el aviso va debajo del buscador y no encima.
- Con la letra 1.3, los nombres de la barra de abajo de «Inicio» se tocan. Viene de antes; aquí se imitó en el navegador.

## Lo que no se pudo probar aquí

- **Con Docker**: el contacto en `infra/.env`, `docker compose` desde cero y sobre los volúmenes de la 020. Lo corre nivel-2.
- **En GitHub**: los mutantes.
- **En un celular**: pegar desde WhatsApp de verdad, que WhatsApp se abra, el botón de atrás, el almacén seguro, la letra grande del sistema y el lector de pantalla.
- **Con una persona**: si las dos cosas por comprobar bastan con un cliente de verdad.
- Otro navegador que no sea Chromium.
