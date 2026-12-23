# 028 · El papel, letra por letra

Lo generó el prototipo de la función, y de aquí salen las pruebas. El `|` del final marca el ancho: no se imprime. Las horas son de Lima.

## Cómo se arma

De arriba abajo. Lo que no toca, no sale.

| Renglón | Cuándo |
| --- | --- |
| Nombre de la bodega, como está escrito, al centro y en negrita | siempre |
| Fecha y hora de la venta: `22/12/2026   10:42 a. m.`, con día y mes de dos cifras y la hora sin cero delante: `05/01/2027   4:05 p. m.` | siempre |
| Uno vacío, `VENTA ANULADA` en negrita y cuándo se anuló | anulada |
| Raya | siempre |
| Cada línea: `3 x Gaseosa 500 ml`, `0.571 kg Papa amarilla` u `Otro monto`, y su importe sin «S/» | siempre, en el orden de la venta |
| Raya | siempre |
| `Suma` y `Redondeo`, con `-` | si hubo redondeo |
| `TOTAL` en negrita, con «S/» | siempre |
| `Pagó en efectivo` y `Vuelto` (`0.00` si pagó justo) | efectivo. Si pagó menos que el total del servidor, sin `Vuelto` |
| `Pagó con Yape o Plin` · `Pagó con tarjeta` | esos medios, sin monto |
| Raya | siempre |
| `¡Gracias por su compra!` y uno vacío | si no está anulada |
| `No es boleta ni factura.` | siempre |

- **Ancho**: 32 letras en papel de 58 mm y 48 en el de 80.
- **El importe va a la derecha del primer renglón** y su columna queda libre en los demás. El nombre se parte entre palabras, con 2 espacios desde el segundo renglón; una palabra más larga que el renglón se corta donde llegue.
- El precio por unidad o por kilo no sale: RF-118 pide el importe.

## Papeles exactos

CO-01, pagado con S/ 20.00, en 58 y en 80 mm:

```text
         Bodega Rosita          | negrita
    22/12/2026   10:42 a. m.    |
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

```text
                 Bodega Rosita                  | negrita
            22/12/2026   10:42 a. m.            |
------------------------------------------------|
1 x Leche Gloria 400 g                      4.50|
3 x Gaseosa 500 ml                          9.00|
5 x Pan francés                             1.50|
0.571 kg Papa amarilla                      2.00|
------------------------------------------------|
TOTAL                                   S/ 17.00| negrita
Pagó en efectivo                           20.00|
Vuelto                                      3.00|
------------------------------------------------|
            ¡Gracias por su compra!             |
                                                |
            No es boleta ni factura.            |
```

677 g de papa a S/ 3.50 el kilo, pagado con S/ 5.00 y anulado 25 minutos después:

```text
         Bodega Rosita          | negrita
    22/12/2026   10:40 a. m.    |
                                |
         VENTA ANULADA          | negrita
    22/12/2026   11:05 a. m.    |
--------------------------------|
0.677 kg Papa amarilla      2.37|
--------------------------------|
Suma                        2.37|
Redondeo                   -0.07|
TOTAL                    S/ 2.30| negrita
Pagó en efectivo            5.00|
Vuelto                      2.70|
--------------------------------|
    No es boleta ni factura.    |
```

Bodega `Bodega y Bazar «El Señor de Milagros» 🙏`, con 2 de `Detergente en polvo Bolívar Active Duo con olor floral 900 g` (60 letras), 150 g de queso, «Otro monto» y un producto llamado `🍫🍫`, con Yape:

```text
  Bodega y Bazar "El Señor de   | negrita
           Milagros"            | negrita
    22/12/2026   11:59 p. m.    |
--------------------------------|
2 x Detergente en polvo    31.80|
  Bolívar Active Duo con        |
  olor floral 900 g             |
0.15 kg Queso               3.30|
Otro monto                  1.50|
1 x Producto                1.00|
--------------------------------|
TOTAL                   S/ 37.60| negrita
Pagó con Yape o Plin            |
--------------------------------|
    ¡Gracias por su compra!     |
                                |
    No es boleta ni factura.    |
```

```text
     Bodega y Bazar "El Señor de Milagros"      | negrita
            22/12/2026   11:59 p. m.            |
------------------------------------------------|
2 x Detergente en polvo Bolívar Active Duo 31.80|
  con olor floral 900 g                         |
0.15 kg Queso                               3.30|
Otro monto                                  1.50|
1 x Producto                                1.00|
------------------------------------------------|
TOTAL                                   S/ 37.60| negrita
Pagó con Yape o Plin                            |
------------------------------------------------|
            ¡Gracias por su compra!             |
                                                |
            No es boleta ni factura.            |
```

La prueba. Cada renglón numerado va con sus letras; el 3 sale `3   Compro maiz, pina y cafe?`:

```text
         Bodega Rosita          | negrita
      Esto es una prueba.       |
--------------------------------|
1  ¿Compró maíz, piña y café?   | letras 1
2  ¿Compró maíz, piña y café?   | letras 2
3  ¿Compró maíz, piña y café?   | letras 3
--------------------------------|
```

## Qué letras se imprimen

`limpiar(texto)` deja solo lo que está del espacio a `~` en ASCII y las 19 de la tabla. Así una letra es siempre un byte, y ningún texto escrito por una persona puede dar una orden a la impresora.

1. Se junta cada letra con su tilde (NFC).
2. Se cambia lo parecido: comillas `“ ” „ « »` por `"`, `‘ ’ ´` y el acento grave por `'`, rayas y puntos medios `– — − · •` por `-`, `…` por `...`, `×` por `x`, `½ ¼ ¾` por `1/2 1/4 3/4`, `€` por `EUR`, y `ß ø æ œ` por `ss o ae oe`, también en mayúscula. Las demás fracciones igual: `⅓` es `1/3`. Un número pegado a una fracción se separa: `1½` es `1 1/2`.
3. Un control o cualquier espacio raro pasa a espacio.
4. De lo demás queda lo que tenga de ASCII al separarlo (NFKD): `ç` es `c`. Si no tiene nada, se quita.
5. Los espacios seguidos quedan en uno, y se quitan los de las puntas.

| Llega | Se imprime |
| --- | --- |
| `Piña` + `1B 40` + `1D 56 00` | `Piña @ V` |
| «n» y su tilde por separado (U+0303) | `Piña` |
| `Café  “Altomayo”` y una taza | `Café "Altomayo"` |
| `½ kilo × 2 – oferta…` | `1/2 kilo x 2 - oferta...` |
| `Ç ã ö ø` | `C a o o` |
| Texto al revés: U+202E y `abc` | `abc` |
| `Магазин`, `中文` o 🍫 | nada: en un producto, `Producto`; en el nombre de la bodega, ese renglón no sale |

## Órdenes y bytes

`1B 40` (empezar de cero) · `1C 2E` (salir del modo chino, que en muchas se come las tildes) · renglones · `1B 64 04` (avanzar 4) · solo en 80 mm, `1D 56 42 00` (cortar).

- Con las letras 1 va `1B 74 02` (tabla PC850) y con las 2, `1B 74 10` (Windows 1252), antes del primer renglón que las use. Con las 3 no se pide tabla y todo es ASCII.
- Negrita: `1B 45 01`, el renglón, `1B 45 00`. Cada renglón termina en `0A`.
- No sale ninguna otra orden, ni ningún otro byte menor que `20`, ni `7F`.

| Letra | á | é | í | ó | ú | ü | ñ | Á | É | Í | Ó | Ú | Ü | Ñ | ¡ | ¿ | ° | º | ª |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | A0 | 82 | A1 | A2 | A3 | 81 | A4 | B5 | 90 | D6 | E0 | E9 | 9A | A5 | AD | A8 | F8 | A7 | A6 |
| 2 | E1 | E9 | ED | F3 | FA | FC | F1 | C1 | C9 | CD | D3 | DA | DC | D1 | A1 | BF | B0 | BA | AA |
| 3 | a | e | i | o | u | u | n | A | E | I | O | U | U | N | ␠ | ␠ | o | o | a |

`␠` es un espacio.

| Papel | Letras | Ancho | Renglones | Bytes | SHA-256, primeras 16 |
| --- | --- | --- | --- | --- | --- |
| CO-01 | 1 | 32 | 15 | 462 | `4cbd6afb28ae9021` |
| CO-01 | 2 | 32 | 15 | 462 | `4b55f9ebaf64af8b` |
| CO-01 | 3 | 32 | 15 | 459 | `37fd0d67d8e0d4e6` |
| CO-01 | 1 | 48 | 15 | 658 | `ba0220bad56ba4a4` |
| 677 g, anulada | 1 | 32 | 15 | 459 | `4df4d0bb84282d5f` |
| Nombres difíciles | 1 | 32 | 17 | 496 | `f323e84b316d821e` |
| Nombres difíciles | 3 | 48 | 15 | 614 | `6035a00a71a9138c` |
| Prueba | 1 | 32 | 7 | 227 | `a45d73150e25f386` |

**Lo más largo que puede salir**, 200 líneas de `9999 x` y S/ 999999.99:

| Nombre | Ancho | Renglones | Bytes |
| --- | --- | --- | --- |
| «Leche Gloria 400 g» | 32 | 411 | 8530 |
| «Leche Gloria 400 g» | 48 | 211 | 10262 |
| de 60 letras, sin espacios | 32 | 811 | 20730 |
| de 60 letras, sin espacios | 48 | 611 | 23462 |
