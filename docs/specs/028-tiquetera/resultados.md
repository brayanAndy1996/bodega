# 028 · Resultados

## Verificación

2026-12-23, sobre `fc56b79`. Verificó un tester que no escribió ni el código ni las pruebas anteriores.

**22 de los 23 criterios se cumplen con lo que una máquina puede ver.** CA-21 lo confirma R1 al leer el Kotlin. CA-14 se cumplía a medias en un celular bajo y se corrigió: «Problemas», 1 y 2. Nada se probó en un celular ni con una tiquetera de verdad.

| Corrida | Comando | Salida |
| --- | --- | --- |
| App entera | en `app/`: `npx jest --maxWorkers=2 --selectProjects app`, con `modulo.test.ts` y antes de las otras cinco | 5558 pasan, 0 fallan |
| Tiquetera, con todas las nuevas | en `app/`: `npx jest --maxWorkers=2 src/tiquetera` | 392 pasan, 0 fallan |
| Orden | en `app/`: `npx eslint src/tiquetera` · `npx tsc --noEmit` | Limpio |
| Pantallas, papeles y sin módulo | `node fotos.cjs`, a 390×844 y a 360×640 | 214 comprobaciones, 0 fallan |
| Muerte de la app, cinco seguidas, sin internet | `node extra.cjs`, en los dos tamaños | 20 comprobaciones, 0 fallan |
| El archivo para instalar | `gh api repos/brayanAndy1996/bodega/actions/runs/51426600201/jobs` | En verde, sobre `68ed2c9` |

Los `.cjs` son guiones temporales: la app exportada para web contra el programa real y PostgreSQL 16 temporal, con Playwright. No quedan en el repositorio. Como en la 009, el almacén seguro va en `localStorage`. El módulo es falso: recibe lo mismo que el de verdad y contesta lo que se le pide; también son falsos el permiso y los ajustes de Android. El Kotlin no se ejecutó.

«App real» son esos guiones; `.test.ts`, las pruebas de `app/src/tiquetera/`.

| Criterio | Evidencia | Estado |
| --- | --- | --- |
| CA-1 CO-01 | `papel.test.ts`: renglones y bytes de la tabla. App real: vendida por la pantalla, sale igual a `papel.md` en 32 y en 48 | Cumplido |
| CA-2 Redondeo y medios | `papel.test.ts`, `venta.test.ts` | Cumplido |
| CA-3 Ancho y nombres | `papel.test.ts`. App real: los mismos bytes desde el celular y desde el servidor | Cumplido |
| CA-4 200 líneas | `papel.test.ts`: 811 renglones y 50 ms | Cumplido |
| CA-5 Anulada | `papel.test.ts`, `venta-hecha.test.tsx`. App real: 677 g anulada, igual a `papel.md` | Cumplido |
| CA-6 Leyenda y costos | `papel.test.ts`, `venta.test.ts` | Cumplido |
| CA-7 Ninguna orden ajena | `letras.test.ts`, `adversarial-papel.test.ts` | Cumplido |
| CA-8 Juegos de letras | `letras.test.ts` | Cumplido |
| CA-9 Elegir y guardar | `elegida.test.ts`, `tiquetera.test.tsx`. App real: la impresora primero, tocarla la guarda en 58 mm, y al quitarla no hay «Imprimir» | Cumplido |
| CA-10 La prueba | App real: el papel de `papel.md`; tocar «2» dice «Listo. Así saldrán tus papeles.» | Cumplido |
| CA-11 Permiso | `permiso.test.tsx`, `tiquetera.test.tsx`. App real: no lo pide antes de tocar; negado y negado para siempre | Cumplido; falta un Android |
| CA-12 Sin el módulo | `sin-modulo.test.tsx`. App real, con una tiquetera guardada: vende, no hay «Imprimir» y «Tiquetera» lo dice | Cumplido |
| CA-13 «Siempre» | `venta-lista.test.tsx`, `con-ventas.test.ts`. App real, con la tiquetera colgada: «Venta registrada» unos 400 ms después de confirmar, un papel, y «Nueva venta» al primer toque | Cumplido |
| CA-14 Si no sale | `venta-lista.test.tsx`, `venta-hecha.test.tsx`. App real: los cinco textos y sus botones | Cumplido tras `9554026`; ver «Problemas», 1, 2, 3 y 5 |
| CA-15 Toques | `fila.test.ts`. App real: 20 toques, un papel | Cumplido |
| CA-16 Plazos | `fila.test.ts`; `modulo.test.ts`: el Kotlin corta en 512, como cuenta la app | Cumplido; el Kotlin, por leer en R1 |
| CA-17 La app muere | `con-ventas.test.ts`. App real: al abrir está la venta y no se imprime nada | Cumplido |
| CA-18 «Inicio» lo dice | `inicio.test.tsx`. App real: lo dice, abre la venta y no vuelve | Cumplido; ver «Problemas», 4 |
| CA-19 Sin internet | `venta-hecha.test.tsx`. App real: se elige, se prueba y se imprime una por enviar | Cumplido |
| CA-20 Al salir | `inicio.test.tsx`, `adversarial-cuenta.test.ts`, `fila.test.ts` | Cumplido |
| CA-21 Se suelta | `fila.test.ts`: cada papel es una sola llamada. En el Kotlin, `finally` cierra siempre | Lo confirma R1 al leerlo, y dos celulares |
| CA-22 Enlaces | `tiquetera.test.tsx`, `sin-modulo.test.tsx`. App real: con datos en la dirección no elige ni imprime | Cumplido |
| CA-23 El archivo | Abajo; `modulo.test.ts` mira el manifiesto | Cumplido |

## Los papeles

Los cinco papeles de venta y el de prueba que da el código, leídos por el simulador, son iguales letra por letra a los de `contrato/papel.md`, y sus bytes, a los de su tabla. Los de CO-01 (32 y 48), el de 677 g anulada y el de prueba se sacaron además de la app andando y se leyeron con otro lector, escrito aparte: solo cambia la hora de la venta. Este salió de la app:

```text
         Bodega Rosita          | negrita
    23/12/2026   3:42 p. m.     |
--------------------------------|
1 x Leche Gloria 400 g      4.50|
3 x Gaseosa 500 ml          9.00|
5 x Pan francés             1.50|
0.571 kg Papa amarilla      2.00|
--------------------------------|
TOTAL                   S/ 17.00| negrita
Pagó en efectivo           20.00|
Vuelto                      3.00|
--------------------------------|
    ¡Gracias por su compra!     |
                                |
    No es boleta ni factura.    |
```

## El archivo para instalar

Corrida 51426600201, «App para instalar», trabajo 158908426147. Salieron bien «Generar el proyecto de Android», «Compilar», «Revisar permisos, direcciones y firma» y la subida de `mi-bodega.apk` (150 296 295 bytes). Desde `68ed2c9` no cambió nada de lo que compila en Android. De su registro:

- Permisos: `BLUETOOTH` con `maxSdkVersion='30'` y `BLUETOOTH_CONNECT`. Ni `BLUETOOTH_SCAN` ni ubicación. Los demás son de la cámara, internet y la app de desarrollo.
- Direcciones: el servidor de desarrollo es `localhost`, y la de la máquina que compila no está dentro.
- Firma: `fac61745dc0903786fb9ede62a962b399f7348f0bb6f899b8332667591033b9c`, la de pruebas de la plantilla. La revisión falla si es otra.
- Claves: el trabajo no recibe ninguna. No busca claves dentro del archivo, y aquí no se bajó para buscarlas.

## Las correcciones del orquestador

Se leyeron `41931b7`, `481f170` y el cambio de `NotaNoSalio`. Las tres hacen lo que dicen y no rompen nada.

- **Fracciones**: bien en `½ ¼ ¾` y de `⅐` a `⅞`, solas o pegadas a un número.
- **Tope**: conectar y cada trozo de 512, más dos reposos; siempre queda por encima de lo que el Kotlin puede tardar sin fallar.
- **Fila al entrar**: se vacía después de guardar la sesión nueva, y también corta el papel de una venta que se estaba por pedir.
- **Nota de «Inicio»**: tocarla marca las que se ven y las anteriores. Las más viejas no se anuncian nunca; es lo que pide el plan: «Solo la más nueva».
- **`cobrar.tsx`**: nada puede lanzar entre guardar la venta e ir a «Venta registrada». Lo que `deEsteCelular` calcula ya se calculó antes, al pintar y al confirmar; armar los renglones y los bytes ocurre después, dentro de un `try`.

15 errores puestos a propósito, de a uno, en una copia. Se escapaban 3: las fracciones de `⅐` a `⅞` pegadas a un número, salir de la cuenta antes de leer la tiquetera, y marcar visto un fallo con la pantalla tapada. Con las pruebas nuevas se detectan los 15.

Pruebas nuevas, 8: `modulo.test.ts` (3), «Volver» sin el módulo (2), una fracción, una en `fila.test.ts`, una en `inicio.test.tsx`; ninguna pidió tocar el código.

## Problemas

Ninguno pierde dinero, stock ni ventas. Los tres primeros se corrigieron en `9554026`; los revisó en la app web el tester, que no escribió el arreglo (`node arreglos.cjs`, en los dos tamaños).

1. **En un celular bajo, si la venta estaba por enviar, el fallo de la tiquetera no se veía** (media). Corregido: el recuadro rojo va primero. A 360×640, con vuelto, se ve entero con las cinco fallas, con y sin la nota «Guardada en tu celular…».
2. **A 360×640, el botón del recuadro quedaba cortado en `olvidada` y `sin_permiso`** (baja). Corregido: el visto va al lado del título, y el botón se ve entero sin desplazar. Nada se encima.
3. **Al anular, seguía en la pantalla el «Enviado» del papel anterior** (baja). Corregido, también con un fallo anterior; «Imprimir» saca después el papel de anulada. Si otro celular ya la había anulado, también se va (`39ce211`). **Queda un caso raro**: si se anula mientras el papel todavía sale, al terminar dice «Enviado», y ese papel era el de antes de anular.
4. **La nota de «Inicio» puede quedar arriba, fuera de la vista** (baja). Si se desplazó «Inicio» para vender, al volver sigue desplazado. La nota no se pierde: está al subir. Se vio a 360×640. Aceptado.
5. **A 390×844, sin internet y con vuelto, en `no_conecta` y `se_corto` la nota «Guardada en tu celular…» quedaba debajo de «Nueva venta»** (baja). La trajo el arreglo del 1. Corregido en `39ce211`: con los dos avisos a la vez el visto también se achica, y los dos se ven enteros sin desplazar.

## Cobertura por archivo

Líneas, con `jest --coverage` sobre las pruebas que tocan cada archivo.

- 100 %: `elegida.ts`, `imprimir.ts`, `papel.ts`, `textos.ts`, `venta.ts`, los cinco `.tsx` de `tiquetera/`, `tiquetera.tsx`, `cobrar.tsx`, `venta-lista.tsx`, `ventas/[id].tsx`, `ajustes.tsx`, `recados.ts` e `Iconos.tsx`.
- `inicio.tsx`, 96 %; `sesion.ts`, 93 %; `nativo.ts`, 91 %.

## Diferencias con el diseño

A 390×844 se compararon las veinte imágenes de 08e, 26b, 18d, 27 y 02f. Los textos son iguales y ninguna diferencia impide usar la app.

- **08e**: 4 puntos más arriba. **18d**: los renglones se cortan en otra palabra.
- **26b**: «Imprimir» y «Anular venta», 10 más arriba en una venta sin anular.
- **27, elegir**: cada aparato mide 60 puntos y no 72. **27, elegida**: hasta 11 más arriba. **27, esta app no imprime**: 16 más arriba.
- **27, tras la prueba**: la llave «Imprimir siempre» entra en la pantalla; el dibujo no la muestra.
- No están dibujados la prueba que falla, «Sin nombre», «Este celular no tiene Bluetooth.» ni «Listo. Así saldrán tus papeles.»: siguen el mismo estilo.
- **A 360×640** se miraron las 33 capturas una por una: lo hallado está en «Problemas». Lo demás se ve o se alcanza desplazando.

## Solo en un celular real

Todo lo de la tabla «Para `POR-PROBAR.md`» de `tasks.md`: el Kotlin, el permiso, los plazos, que se suelte la tiquetera y las letras en el papel. También Expo Go: aquí se probó la web sin módulo, que toma el mismo camino.
