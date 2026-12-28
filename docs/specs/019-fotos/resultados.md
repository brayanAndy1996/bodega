# 019 · Resultados

## Verificación

2026-12-28. Servidor sobre `c01f387`, con su código sin cambios hasta `7bead57`; app sobre `7bead57`. Verificó un tester que no escribió nada de esto y no cambió código ni pruebas.

**Después de esta verificación (C2):** los problemas 1 a 6 quedaron corregidos y con prueba, y otro agente los revisó; el 7 se aceptó, porque el servidor se publica antes que la app. Sobre `5eca9de`: Rust 1401 pasan, app 9162 pasan, 0 fallan. Lo de abajo es como se encontró.

Los criterios se cumplen en lo que se puede probar sin un celular y sin Docker. No hay problemas altos ni medios. Quedan siete bajos: cuatro de pantalla, dos de pruebas y uno de texto.

| Corrida | Comando | Salida |
| --- | --- | --- |
| Rust, entera y con los reservados | `scripts/con-postgres.sh cargo test --workspace --no-fail-fast` | 1399 pasan, 0 fallan |
| Reservados | `… cargo test -p servidor --test base_escenarios_019` | 5 pasan, 0 fallan |
| App, entera | `npx jest --maxWorkers=2 --coverage` | 9095 pasan en 239 archivos, 0 fallan |
| Orden | `cargo fmt --all --check`, `cargo clippy … -D warnings`, `npm run lint`, `npm run tipos` | Limpio |
| Servidor real, fila por fila | `… python3 basico.py` | 54 bien, 0 fallan |
| Matarlo con `kill -9` | `… python3 matar.py` | 62 bien, 0 fallan |
| Base de la 018, carga y disco trabado | `… python3 migra.py` | 16 bien, 0 fallan |
| Errores puestos a mano | `… python3 errores.py` | 22 de 29 detectados (abajo) |
| App web contra el servidor real | `node flujo.cjs` | 88 comprobaciones; 2 fallan, y ninguna es de la app (CA-19 y CA-20) |
| Los 13 estados, tres tamaños | `node estados.cjs` | Ningún error de página; ver «Problemas», 1 y 2 |
| Los mismos con la letra 1.3 veces más grande | `LETRA=1.3 node estados.cjs` | Ver «Problemas», 3 |
| Android | `npx expo export --platform android` | Sale 0: 3.9 MB, 1569 módulos |

El servidor es el programa compilado, con una base temporal y una carpeta temporal. La app web se armó en una copia, con `react-native-web` y cinco cosas de mentira: el almacén seguro, los archivos, la cámara, el selector y el achicador, que ahí sí recorta con el navegador. Los guiones quedan en la carpeta temporal del verificador. Todo es inventado y cada imagen se hizo con código o con los dibujos del repositorio.

## Reservados

`servidor/tests/base_escenarios_019.rs`, con SHA-256 `db78745f3c9c496c0020df39457ecbc0ff2e8a703db84ca9beaa2254580d6974`, comprobado antes de copiarlo. Los cinco pasan sin tocarlos: la semana del celular apagado, el celular perdido y el prestado, la noche en que el disco no borraba, el último lugar para una foto y la tarde de los cortes.

## Por criterio

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 Poner y ver | `basico.py`: 200, sube `version` y no `edicion`, sale en la lista solo en el suyo. `GET`: JPEG de 600 × 600, `image/jpeg`, `nosniff`, `no-store`. El vendedor: `ca_01_el_dueno_y_el_vendedor_ponen_una_foto` | Cumplido |
| CA-2 Qué se acepta | `basico.py`: 599 × 600, 1200 × 1200, vacía, PNG, HTML, cortada, sin los 2 últimos bytes, con un ZIP pegado, CMYK, 153 601 bytes y la bomba de 65 500: 422, y base y carpeta iguales. Pegado con `FF D9` después: 200 y no se guarda. El resto, `imagen.rs` | Cumplido |
| CA-3 Datos ocultos | Abajo, «Leer lo guardado» | Cumplido |
| CA-4 Poner y quitar | `basico.py`: poner, repetir sin escribir, cambiar, quitar, quitar otra vez, y las dos 409. La misma dos veces a la vez: 200, 200 y un archivo | Cumplido |
| CA-5 Dos celulares | `basico.py`, servidor real: 100 rondas, `{(200, 409): 100}`, siempre con el producto de ahora. Repetir con ese `antes`: 200 | Cumplido |
| CA-6 Ajeno | `basico.py`: ver, poner y quitar lo de otra bodega, igual que lo que no existe: 404. Con `..` o `/`: 400 o 404. Sin sesión, 401 en las tres. Cerrada mientras esperaba: `ca_06_cerrada_mientras_esperaba_…` | Cumplido |
| CA-7 Topes | `migra.py`: la 3 001 da 409 «Tu bodega ya tiene 3000 fotos…». `basico.py`, en un disco de 50 MB: 503 `sin_lugar_para_fotos` y vender da 201. El resto, `base_fotos_topes.rs` | Cumplido |
| CA-8 Si se corta | Abajo, «Matar el servidor» | Cumplido |
| CA-9 Avalancha | `migra.py`: 100 envíos a medio subir, 100 enteros y 500 de ver; 20 ventas de dos bodegas, la más lenta en 20 ms. Los 100 enteros de esa bodega reciben 503, como dicen los topes. `pesada_ca_09_…` | Cumplido |
| CA-10 Disco congelado | `migra.py`: `strace` demora 20 s la lectura. Ver da 503 en 2.5 s, y otros 30 a la vez también; el PIN entra en 47 ms, vender toma 18 ms y otra bodega pone la suya en 90 ms. `pesada_ca_10_…`, también al poner | Cumplido |
| CA-11 `FOTOS_CARPETA` | `basico.py`. Sin ella, sale 1: «falta la variable FOTOS_CARPETA». Vacía, que no existe, sin permiso o que es un archivo, sale 1: «FOTOS_CARPETA no sirve: el servidor no puede escribir en esa carpeta». No la crea. Al arrancar otra vez, las fotos siguen; `0700` y `0600` | Cumplido, menos recrear el contenedor: lo corre nivel-2 |
| CA-12 Base de la 018 | Abajo | Cumplido |
| CA-13 Con 3 000 | `migra.py`: poner 91 ms, cambiar 85, ver 4. `pesada_ca_13_…` | Cumplido |
| CA-14 Registro | Después de todas las fallas, solo hay líneas como «Fallo: el disco, al borrar las que sobran (NotADirectory)» y «Fallo: el disco no respondió a tiempo, al leer una foto». Se buscaron bodega, productos, fotos, sesiones, celular, nombre y ruta: nada | Cumplido |
| CA-15 «Foto» y el formulario | Web: tomar y elegir vuelven con lo escrito; antes de guardar no sale nada; cambiar y quitar valen al guardar; salir sin guardar no deja nada | Cumplido en la web |
| CA-16 Lo que se envía | Web: 600 × 600 y menos de 7 KB desde 3000 × 4000, 4000 × 3000 y 200 × 150; no queda nada en `ImagePicker/` ni `ImageManipulator/`. La de 12000 × 9000, `reducir.test.ts` | Cumplido en pruebas; el achicador de verdad, en un celular |
| CA-17 El producto entra y la foto no | Web: cortada, respuesta perdida, 409 al poner y al quitar. Siempre un producto, una foto y un archivo. También el aviso nuevo, «su foto es esta» | Cumplido |
| CA-18 Permisos | Web: con el permiso negado para siempre se elige de la galería y se guarda. `expo prebuild`: el manifiesto quita `RECORD_AUDIO` y no nombra ubicación ni `READ_MEDIA_` | Falta «App para instalar» en GitHub |
| CA-19 Dónde se ve | Web: «Productos», «Inicio», su búsqueda, «Detalle» y el formulario muestran la foto; «Venta actual», «Etiquetas», «Resumen» y «Avisos», el dibujo. «Escanear», en las capturas. En la web «Foto del producto» sale dos veces, porque cada imagen son dos elementos. `donde-se-ve.test.tsx` | Cumplido |
| CA-20 Una sola bajada | Web: tres fotos, tres pedidos; al reabrir y sin internet, ninguno. Con 3 000 y 0.3 s por foto, bajar hasta el final pide 274, de a 2. Con un servidor que contesta en 4 ms las filas alcanzan a pedir la suya al pasar: 2 930, ninguna repetida | Cumplido |
| CA-21 No queda ninguna | Web: «Salir», sesión cerrada, otra bodega, abrir sin sesión con restos, y una que llega después de «Salir». `morir.test.tsx`, paso por paso | Cumplido en la web |
| CA-22 Dañada o borrada | Web: las dos se bajan otra vez, una sola. Con 404, el dibujo y un pedido en 35 s | Cumplido |
| CA-23 Versiones anteriores | Web contra el programa de la 018: el producto se guarda y dice «…pero la foto no. La app envió algo que el servidor no entiende. Actualiza la app.» App sin los módulos: `sin-modulo.test.tsx` | Cumplido en pruebas; falta la app instalada de antes |
| CA-24 A 360 × 640 | Web: en todos los estados se llega a cada botón | Cumplido en la web |
| Botones de 48 y letra de 14 | Ninguna letra de menos de 14 y ningún botón nuevo de menos de 48. «Volver», la luz y el lápiz miden 46, y «Por unidad / Por kilo», 44, como antes | Cumplido |
| «Mantequilla» y «Acondicionador» enteros | «Acondicionador» a S/ 99999.99, entero en «Productos», «Inicio», «Escanear» y «Detalle». «Mantequilla», entera en la cuadrícula y en «Productos» | **No cumplido en «Lo más vendido»**: «Problemas», 1 |
| Cobertura de 90 % | Abajo | Cumplido |
| Mutantes en 80 % | GitHub sobre `3d95101`: 91 %, 109 de 119. También recrear el contenedor (CA-11) y «App para instalar» (CA-18) | Cumplido |

## Leer lo guardado

Se envió una foto hecha con código, con ubicación, marca, modelo, autora, descripción, orientación, miniatura, un texto XMP y un comentario. Lo que quedó en la carpeta se leyó con otros programas:

| Programa | Lo que llegó | Lo que quedó |
| --- | --- | --- |
| `identify -verbose` (ImageMagick) | `Profile-exif: 1256 bytes`, `Profile-xmp`, `GPSLatitude`, `Make`, `Artist`, `comment`… | Sin `Profiles` y sin ninguna de esas propiedades; `Quality: 75` |
| Pillow | Tramos `APP1`, `APP1`, `COM`, `APP0` | Solo `APP0`, el que dice que es un JPEG |

Dentro del archivo guardado hay un solo comienzo de JPEG: no queda la miniatura. `GET` entrega esos mismos bytes. No hay `exiftool` en esta máquina.

## Matar el servidor

`strace` lo mata con `SIGKILL` al entrar a cada llamada; en la base, un disparador la detiene para matarlo justo ahí. En las diez: la foto que dice la base está y se abre, el siguiente «poner» de **otro** producto deja en la carpeta solo las que se usan, repetir el pedido cortado da 200 y la otra bodega sigue igual.

| Murió | Base | Carpeta |
| --- | --- | --- |
| Paso 2: al listar, o al borrar lo que sobra | la de antes | la de antes |
| Paso 3: al crear el `.tmp` | la de antes | la de antes |
| Paso 3: al escribirlo, al forzarlo o al cambiarle el nombre | la de antes | la de antes y un `.tmp` |
| Paso 3: al forzar la carpeta | la de antes | las dos |
| Paso 4: al cambiar la base | la de antes | las dos |
| Paso 4: al confirmar | la nueva | las dos |
| Paso 5: al borrar la de antes | la nueva | las dos |

Además, 150 cortes al azar durante «poner»: nunca faltó el archivo de la foto que dice la base, y al final la carpeta era igual a la base.

## Base de la 018

Sembrada con el programa de `3d294f4`: dos bodegas, 6 productos, una venta, un fiado y una llegada. Tras `servidor migrar`, dos veces, las 15 tablas tienen las mismas filas y el mismo contenido, y ningún producto tiene foto. La sesión de antes sirve y la lista responde lo mismo. Una app anterior que edita sin mandar `foto` la conserva. El programa de la 018 también abre la base nueva.

## Errores puestos a mano

De uno en uno, en una copia: 12 en las consultas, 6 en `archivos.rs` y 11 en `fotos.rs`. Las pruebas notan 22. Los otros 7:

| Error | Por qué nadie lo nota |
| --- | --- |
| `hay_foto` y `fotos_en_uso` sin `bodega_id = $1` (2) | La base igual separa las bodegas con su regla por fila: el resultado no cambia |
| No forzar el archivo o la carpeta al disco (2) | Solo se vería con un corte de luz. `strace` muestra que las dos llamadas se hacen |
| El registro lleva el texto del error de disco | Ese texto, en Linux, no trae la ruta: «Not a directory (os error 20)» |
| **Falta prueba**: `producto_con_codigo` sin `foto` | «Problemas», 5 |
| **Falta prueba**: lo que tarda en subir cuenta como espera | «Problemas», 6 |

## Cobertura por archivo

Líneas, corriendo solo las pruebas de fotos. En Rust se midió con `-Cinstrument-coverage` y `llvm-cov`, desde la carpeta temporal.

| Archivo | Líneas |
| --- | --- |
| `datos/src/fotos.rs` · `servidor/src/archivos.rs` | 100 % · 100 % |
| `servidor/src/fotos.rs` | 96.6 % |
| `app/src/fotos/`: `CajaDeFoto` · `reducir` · `guardadas` | 94.8 % · 98.4 % · 98.5 % |
| `app/src/fotos/`: `Camara`, `FotoDeProducto`, `disco`, `textos` | 100 % |
| `app/src/app/foto.tsx` · `inicio.tsx` | 97.7 % · 97.1 % |
| `Formulario`, `TarjetaProducto`, `recados`, `escanear`, `producto/[id]` · `catalogo` | 100 % · 99.6 % |

La de la app es de la suite entera.

## Problemas

Ninguno alto ni medio.

1. **Bajo. En «Lo más vendido», a 360 de ancho, «Mantequilla» se parte** («Mantequill / a»). F2 corrigió la cuadrícula de arriba, pero no esta lista. A 390 sale entera. Pasos: crear «Mantequilla» sin código, vender cuatro, abrir «Inicio» a 360 y bajar.
2. **Bajo. En la cuadrícula de «Inicio», dos nombres vecinos se leen como uno solo.** A 360 quedan 3 puntos entre «Mantequilla con sal» y «Pan francés», o «Mantequilla», menos que el espacio entre dos palabras: se lee «Mantequilla Pan francés». A 390 son 5.6 y también cuesta. El dibujo de arriba ayuda, pero el renglón no. Además el último nombre queda a 8 puntos del borde, fuera del margen de 20. Pasos: crear «Huevo», «Mantequilla», «Mantequilla con sal» y «Pan francés» sin código y abrir «Inicio» a 360.
3. **Bajo. Con letra grande (1.3) a 360 × 640**, en «Foto» la frase «Pon el producto dentro del cuadro» pasa a dos renglones y queda encima del borde del cuadro; con un aviso abajo, el cuadro baja a 103 puntos y la frase lo tapa. Los botones sirven. En la cuadrícula, «Mantequilla» se vuelve a partir, también a 390. Se imitó agrandando la letra de la web: falta verlo en un celular.
4. **Bajo. «…su foto es esta» puede salir sin ninguna foto a la vista.** Si el formulario está bajado al tocar «Guardar producto», el aviso habla de una foto que quedó arriba, y «Quitar foto» tampoco se ve. Pasos: a 360 × 640, editar un producto con foto; elegir otra mientras otro celular la cambia; guardar (409); guardar otra vez y perder la respuesta; «Quitar foto»; bajar hasta el final; guardar.
5. **Bajo, prueba débil.** Nadie nota si el producto que va en el 409 por código repetido sale sin su `foto`. El código está bien.
6. **Bajo, prueba débil.** Nadie nota si lo que tarda en subir la foto se descuenta de los 5 segundos de espera. El código está bien. Se vería solo con la fila de guardar ocupada: quien sube despacio recibiría 503.
7. **Bajo, texto.** Con un servidor anterior la app dice «Actualiza la app», y lo que falta actualizar es el servidor. No pasa si se publica primero el servidor.

## Diferencias con el diseño

Comparados los 13 estados a 390 × 844, 360 × 800 y 360 × 640. Coinciden en orden, textos y disposición. Para que el usuario mire:

- **38, preparando**: con la cámara sale solo «Preparando la foto…», sin la foto apagada detrás. Con la galería sale como el dibujo.
- **38, sin permiso**: el recuadro es 66 puntos más alto, porque ocupa el lugar de «Tomar foto».
- **02k**: a 390, «Pan francés» va en un renglón y no en dos; «Bolsa chica» sale con una canasta.
- **10g, 09h, 03g**: otros productos y sin costo; por eso sale «Falta lo que te costó».
- **11g**: el botón de abajo va sobre el fondo, sin el panel blanco del dibujo, como en el resto de la app.

## Lo que no se pudo probar aquí

- **En GitHub**: los mutantes, recrear el contenedor (nivel-2) y los permisos del archivo ya compilado («App para instalar»). La rama todavía no se subió.
- **En un celular**: la cámara y el selector de verdad, el tamaño y la orientación de lo que toman, 108 megapíxeles en memoria, el celular lleno, una app instalada antes de la 019, el lector de pantalla y la letra grande. Está en `POR-PROBAR.md`, filas de la 019.
- Un corte de luz de verdad, y un disco que se llena mientras se escribe: el segundo, solo con el disco simulado de las pruebas.
