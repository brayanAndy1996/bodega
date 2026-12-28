# 018 · Resultados

## Escenarios reservados

Ninguno: nivel C, sin ataque.

## Verificación

2026-12-28, sobre `4fabf52` (después solo entraron `e79544d` y `a66054b`, que no tocan código). Verificó un tester que no escribió el código. No agregó pruebas ni cambió código.

Los criterios se cumplen en lo que se puede probar sin un celular. No hay problemas de producto altos ni medios. **Queda abierto el control de mutantes de Rust**, que todavía no dio resultado (ver «Problemas», 1).

| Corrida | Comando | Salida |
| --- | --- | --- |
| Rust, entera | por el orquestador | 1280 pasan, 0 fallan |
| App, entera | por el orquestador | 8842 pasan en 225 archivos, 0 fallan |
| Orden | clippy, fmt, lint, tipos y generados, por el orquestador | Limpio |
| Cobertura de lo nuevo en la app | por el orquestador | 100 % de líneas (la de Rust no se midió aparte) |
| Errores puestos a propósito en la app | por el orquestador | 14 de 14 detectados |
| Versión web contra el servidor real | `node flujo.cjs` | 65 bien, 4 fallan: son de la web, no de la app (abajo) |
| «Escanear», 5 segundos y sin internet | `node extra.cjs` | 9 bien, 0 fallan |
| Estados, tres tamaños | `node estados.cjs` | Teclado y letra de 14, sin fallos; 6 avisos de palabra partida (ver «Problemas», 3) |
| PDF de 200, leído con ZBar | `python3 -I leer.py` | 2399 de 2400 lecturas (ver «Problemas», 2) |
| Medidas de la primera y la última etiqueta | `python3 -I medir.py` | Todas como «Medidas» |
| Servidor por HTTP | `node cien.cjs`, `node nombres.cjs` | Ver «Por criterio» |
| Base de la 017 con datos | `scripts/con-postgres.sh bash migra.sh` | Ninguna diferencia |
| Android | en `app/`: `npx expo export --platform android --max-workers 1 --output-dir <carpeta temporal>` | Sale 0: `entry-….hbc`, 3.8 MB, 1552 módulos |
| «App para instalar», en GitHub | `gh run view 52199103438` | En verde; los 14 permisos, iguales a los de la corrida anterior (`51491795467`) |

El servidor se compiló de nuevo, en una carpeta de compilación aparte. Para que preguntara a un Open Food Facts de mentira en `127.0.0.1`, se armó un programa de prueba: es `servidor/src/main.rs` copiado, con la dirección tomada de una variable, sobre el crate `servidor`. El programa `servidor` de verdad se usó sin contacto (base de la 017 y CA-13). Nada salió a Open Food Facts.

La versión web se armó en una copia de la app, con `react-native-web` y con cuatro cosas de mentira: el almacén seguro, el lector de la cámara (`BarcodeDetector`), `expo-file-system` y `expo-sharing`. Los PDF de 24 etiquetas y de un producto son los que la app entregó al menú de compartir; los de 200 se pidieron por HTTP. Los guiones quedan en la carpeta temporal del verificador, no en el repositorio.

Las 4 comprobaciones que fallan en `flujo.cjs`: la web no expone «encendida/apagada» de la llave ni «marcado» del tamaño (3; en las capturas se ven bien), y al abrir un enlace le agrega una `/` al final (1).

## Por criterio

«Web» es la corrida contra el servidor real. Las pruebas nombradas son de las corridas del orquestador.

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 200 etiquetas y medidas | `pdfinfo`: 5 hojas A4 (595.276 × 841.89), 5 carta (612 × 792), 200 páginas de 141.732 × 70.866 puntos (50 × 25 mm). A 1200 puntos por pulgada: líneas de recorte en x 5/55/105/155/205 (carta 8/58/108/158/208), 12 horizontales de 11 a 286 (carta 11, de 14.7 a 264.7); barras de 13 cifras de 8.0 a 43.62, de 8 cifras de 12.5 a 37.61; alto de 12.4 a 21.0; igual en la primera y la última. `base_etiquetas.rs` | Cumplido |
| CA-2 Un lector las lee | `base_etiquetas.rs`, con ZXing. Además, con ZBar 0.23 sobre páginas dibujadas por poppler: 100 códigos de 13 y 100 de 8 cifras, tres tamaños, a 150, 203, 300 y 203 achicada a 94 % | Cumplido (ver «Problemas», 2) |
| CA-3 «Barras» | `dominio/tests/etiquetas.rs` y `productos/barras.test.ts` | Cumplido |
| CA-4 Letra y nombres | `pdffonts`: Poppins SemiBold y Bold incrustadas. `pdftotext` saca, fila por fila, los cinco nombres de la tabla (con ñ, tildes, «—», «…» y sin el emoji) y `S/ 99999.99 el kilo` | Cumplido |
| CA-5 Lo que no sirve | 0 etiquetas, 201, 201 sumando, cantidad 0 y repetido: 422 `etiquetas_invalidas`. No existe y de otra bodega: 404 `producto_no_existe`. Sin sesión: 401 | Cumplido |
| CA-6 El vendedor | Con un vendedor creado en la base temporal: 200; la página dibujada y el texto son idénticos a los del dueño (los archivos difieren en 3 bytes) | Cumplido |
| CA-7 No frena a otra bodega | 20 pedidos de 200 a la vez: los 20 dan 200 (de 0.2 a 2.9 s) y otra bodega guarda un producto en 12 ms | Cumplido |
| CA-8 Nombre que llega | `base_nombres.rs` y `dominio/tests/etiquetas.rs`. Web: «Leche evaporada Vaquita 400 g», «Galletas de soda Crujix 6 x 34 g», el de `<b>` da `null`, el largo se corta en «…y extracto» | Cumplido |
| CA-9 Lo que se envía | El simulador recibió `GET /api/v3.6/product/<código>?fields=code,product_name_es,product_name,brands,quantity` y solo `accept`, `user-agent: MiBodega/0.1.0 (contacto@ejemplo.com)` y `host`, en las 18 preguntas. La app hizo 5 pedidos y salieron 5 | Cumplido |
| CA-10 Sin preguntar afuera | Sin sesión 401; mal escrito, «hola» y `%FF`, 422; el que empieza en 2, `null`; ninguno salió | Cumplido |
| CA-11 Fallas de afuera | 302, 301, 500, no es JSON, más de 64 KB, `code` de otro y corte: `null` en 10 ms o menos; a los 4.5 s: `null` en 3007 ms. La redirección no se siguió | Cumplido |
| CA-12 Cuánto se pregunta | `base_nombres.rs`, fila por fila (también las 20 bodegas). Web: la 6.ª pregunta de una bodega no sale; la 13.ª del minuto no sale; tras un 429 no sale nada; lo recordado responde a otra bodega sin preguntar; el 500 se vuelve a preguntar | Cumplido |
| CA-13 Sin contacto | Sin la variable y vacía: arranca y `null`. Con espacio, 3 letras, paréntesis o 101 letras: sale 1, «NOMBRES_CONTACTO no sirve: escribe un correo o una página». Con 5: arranca | Cumplido |
| CA-14 «Etiquetas» | Web: los cuatro propios en orden y en 0; con 12, 8 y 4, «Crear 24 etiquetas»; con 224 lo avisa y apaga el botón; 201 no entra | Cumplido |
| CA-15 «Imprimir etiqueta» | Web: uno de fábrica sale bajo «Este producto», en 1, «Crear 1 etiqueta» | Cumplido |
| CA-16 Compartir | Web: `Etiquetas.pdf`, `application/pdf`, con `overwrite`; dice «Listo…», no que se imprimió; sin espacio y sin poder compartir dicen lo suyo | Cumplido en la web; falta el menú de un celular |
| CA-17 El tamaño queda | Web: tras «Salir» y volver a entrar sigue «Etiquetera» | Cumplido |
| CA-18 Sin internet | Web: «Etiquetas» se ve, el botón se apaga y dice que necesita internet; en «Producto nuevo» no sale ningún pedido ni aparece nada | Cumplido |
| CA-19 El nombre solo | Web: no pide antes de salir de la casilla; escaneado en el formulario y traído de «Escanear», enseguida; no reemplaza lo escrito; «Guardar» no espera; al cambiar el código se borra; a los 5 s deja de esperar y la respuesta tardía no entra. Se guardó con el nombre que llegó | Cumplido |
| CA-20 De dónde viene | Web: la frase con su enlace a `…/product/<código>`; en «Ajustes», la nota con los dos enlaces | Cumplido |
| CA-21 Apagados | Web: con la llave apagada no sale ningún pedido | Cumplido |
| CA-22 App de antes | `etiquetas/sin-modulo.test.tsx` y `compartir.test.ts`. En la web solo se simuló «no se puede compartir» | Cumplido en pruebas; falta la app instalada de antes |
| CA-23 A 360×640 con teclado | Con 403 de alto visible, en las cuatro casillas se ven la casilla y el botón. También a 360×500 y 390×544 | Cumplido en la web; falta un celular real |
| Botones de 48 y letra de 14 | Ninguna letra de menos de 14 y ningún botón nuevo de menos de 48. «Volver» y «Editar» miden 46 más borde y «Por unidad / Por kilo» 44 más 2 de toque, como antes | Cumplido |
| Ningún nombre partido | Ver «Problemas», 3. En «Etiquetas» y «Detalle», ningún nombre de verdad se parte | Cumplido en lo de la 018 |
| Cobertura de 90 % | Orquestador: 100 % de líneas de lo nuevo en la app | Cumplido en la app |
| Mutantes en 80 % | GitHub | **Sin resultado todavía** |

## Base de la 017 actualizada

Sembrada con el programa de la 017 (3 productos, 1 venta) y abierta con el de hoy (`servidor migrar` y `servidor`, sin contacto). No hay migración: en las 16 tablas, el número de filas y su contenido son los mismos. La sesión de antes sirve, `GET /v1/productos` responde lo mismo, ya se pueden pedir sus etiquetas y los nombres dan `null`.

El registro del servidor, con todas las fallas de afuera, solo deja líneas como «Fallo: Open Food Facts no contestó», «…contestó con un error», «…contestó demasiado», «…algo que no se entiende» y «…pide esperar». Ni códigos, ni contacto, ni datos de la bodega.

## Problemas

1. **Medio, del control, no del producto. Los mutantes de Rust no midieron.** En la corrida `52199103464`, las partes 1 y 2 fallaron antes de mutar: `ca_07_un_pedido_cortado_al_dibujar_no_frena_de_mas_ni_de_menos` (`base_etiquetas.rs`) falla en GitHub. Para verlo: `gh api repos/<dueño>/<repo>/actions/jobs/161416490715/logs`. Ya está anotado en `HALLAZGOS.md` y se está corrigiendo; falta subirlo y que nivel 2 quede en verde.
2. **Bajo. A 150 puntos por pulgada, ZBar no leyó 1 de 200 códigos de 8 cifras** (A4, etiqueta 160, `57948416`). ZXing sí lo lee, ZBar también al doblar la imagen, y a 203 y 300 los lee todos. CA-2 pide ZXing. Lo dirá el papel impreso.
3. **Bajo, viene de antes. En «Productos», a 360 de ancho, «Acondicionador» se parte** («Acondicionado / r») junto a un precio de S/ 99999.99. Sale en 2 de los 6 avisos; los demás son solo de una palabra de 14 «W», inventada para forzarlo. La 018 no tocó esas filas. Pasos: crear «Acondicionador» a 99999.99 y abrir «Productos» a 360.

## Diferencias con el diseño

Comparados los 13 estados de `docs/diseno/` a 390×844, 360×800 y 360×640. Coinciden en orden, textos, cifras y disposición. La hoja A4 sale como «papel de etiquetas».

Para que el usuario mire:

- **11f**: en el dibujo «Open Food Facts» es el enlace; en la app se toca la frase entera. Tocar el texto de ayuda abre el navegador.
- **10f**: la leche de la prueba no tiene costo, así que sale «Falta lo que te costó».
- **09g y 18f**: otros productos y sin tiquetera conectada.
- **Nombres o precios muy largos** en «Etiquetas»: las cantidades bajan a un renglón propio, y en la muestra de arriba el nombre termina en «…».

## Solo en un celular real

El menú de compartir, imprimir, leer lo impreso con la cámara, una etiquetera, la app instalada antes de la 018, el teclado de Android, la letra grande y el lector de pantalla, y Open Food Facts de verdad. El paso de Docker no se corrió aquí. Está en `POR-PROBAR.md`, filas de la 018.
