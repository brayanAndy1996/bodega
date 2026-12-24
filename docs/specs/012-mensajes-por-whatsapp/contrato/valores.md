# 012 · Valores exactos

Lo que aquí no aparece sigue como en `valores.md` de la 009 a la 011 y en `papel.md` de la 028. Nombres y celulares inventados. Los montos los escribe `escribirSoles`, y las horas, `escribirFechaEntera`, con sus espacios que no se cortan. Cada renglón termina en `\n`, menos el último.

## El detalle de una venta

CO-01, pagada con S/ 20.00:

```text
Bodega Rosita
22 de diciembre de 2026, 10:42 a. m.

1 x Leche Gloria 400 g: S/ 4.50
3 x Gaseosa 500 ml: S/ 9.00
5 x Pan francés: S/ 1.50
0.571 kg de Papa amarilla: S/ 2.00

*Total: S/ 17.00*
Pagó en efectivo S/ 20.00. Vuelto: S/ 3.00

¡Gracias por su compra!
No es boleta ni factura.
```

677 g de papa a S/ 3.50 el kilo, pagados con S/ 5.00:

```text
Bodega Rosita
22 de diciembre de 2026, 10:40 a. m.

0.677 kg de Papa amarilla: S/ 2.37

Suma: S/ 2.37
Redondeo: − S/ 0.07
*Total: S/ 2.30*
Pagó en efectivo S/ 5.00. Vuelto: S/ 2.70

¡Gracias por su compra!
No es boleta ni factura.
```

- Los nombres van enteros, como vienen: sin lo que la tiquetera les quita. Los espacios de «Yape o Plin» son comunes.
- Las líneas, en el orden de la venta. Por kilo suma «de»: `0.571 kg de …`, `1 kg de …`. «Otro monto» es `Otro monto: S/ 1.50`.
- `Suma` y `Redondeo`, solo si hubo redondeo. El signo y su espacio son los de `escribirRedondeo`.

El renglón después del total:

| Pagó | Dice |
| --- | --- |
| En efectivo, con vuelto | Pagó en efectivo S/ 20.00. Vuelto: S/ 3.00 |
| En efectivo, justo, o menos que el total del servidor | Pagó en efectivo. |
| Yape o Plin | Pagó con Yape o Plin. |
| Tarjeta | Pagó con tarjeta. |
| Fiado | Fiado. Anotado en su cuenta. |

## El recordatorio

```text
Hola. Le saluda Bodega Rosita.
Le recordamos que tiene S/ 29.50 por pagar.
Si ya pagó, no tome en cuenta este mensaje. ¡Gracias!
```

El monto es lo que debe **en el servidor**: con 12.50 ahí y 17.00 por enviar, dice S/ 12.50.

## El enlace

`https://wa.me/` + `51` y el celular + `?text=` + el texto con `encodeURIComponent`. Sin celular, `https://wa.me/?text=…`: WhatsApp pregunta a quién. El recordatorio de arriba, al 987 654 321:

```text
https://wa.me/51987654321?text=Hola.%20Le%20saluda%20Bodega%20Rosita.%0ALe%20recordamos%20que%20tiene%20S%2F%C2%A029.50%20por%20pagar.%0ASi%20ya%20pag%C3%B3%2C%20no%20tome%20en%20cuenta%20este%20mensaje.%20%C2%A1Gracias!
```

## Horario restringido

De 20:00 a 06:59, y todo el día los sábados, domingos y feriados. Se mira en este orden: feriado, sábado, domingo, hora.

| Hora de Lima | Resultado |
| --- | --- |
| martes 22/12/2026, 10:00 | libre |
| martes 22/12/2026, 19:59 | libre |
| martes 22/12/2026, 20:00 | `noche` |
| miércoles 23/12/2026, 06:59 | `madrugada` |
| miércoles 23/12/2026, 07:00 | libre |
| viernes 25/12/2026, 10:00 | `feriado` |
| sábado 26/12/2026, 10:00 | `sabado` |
| domingo 27/12/2026, 10:00 | `domingo` |
| lunes 28/12/2026, 07:00 | libre |
| viernes 01/01/2027, 05:00 | `feriado` |
| jueves 25/03/2027, 10:00 | `feriado` |
| viernes 26/03/2027, 21:00 | `feriado` |
| lunes 29/03/2027, 10:00 | libre |
| sábado 01/05/2027, 10:00 | `feriado` |
| martes 22/12/2026, 20:00, con el celular en otra zona horaria | `noche` |

**Feriados nacionales**, 16 al año:

- Fijos: 1 de enero, 1 de mayo, 7 y 29 de junio, 23, 28 y 29 de julio, 6 y 30 de agosto, 8 de octubre, 1 de noviembre, 8, 9 y 25 de diciembre.
- Jueves y Viernes Santo:

| Año | Días |
| --- | --- |
| 2026 | 2 y 3 de abril |
| 2027 | 25 y 26 de marzo |
| 2028 | 13 y 14 de abril |
| 2029 | 29 y 30 de marzo |
| 2030 | 18 y 19 de abril |

Un día no laborable solo para el Estado no cuenta.

## Textos de las pantallas

| Dónde | Texto |
| --- | --- |
| «Venta lista» y «Venta» | Enviar detalle por WhatsApp |
| «Venta lista» con menos de 750 de alto | WhatsApp · Imprimir · Inicio. El lector dice los nombres de siempre: «Enviar detalle por WhatsApp», «Imprimir», y «Ir al inicio» o, sin tiquetera, «Volver al inicio» |
| Las dos, sin internet, bajo «Anular venta» | WhatsApp y anular necesitan internet |
| «Cuenta» | Recordar por WhatsApp |
| No se abrió | **No se pudo abrir WhatsApp.** Revisa que esté instalado en este celular. |

**Bajo el botón de «Cuenta»**, lo primero que se cumpla:

| Pasa | Botón | Texto |
| --- | --- | --- |
| Sin internet | apagado | Necesita internet |
| No tiene celular | apagado | Para recordarle, agrega su celular con el lápiz de arriba. |
| Hay un pago suyo sin confirmar | apagado | Primero termina el pago que no sabemos si se anotó. |
| Falta enviar un fiado suyo | encendido | El mensaje dirá S/ 12.50: falta enviar S/ 17.00 que se llevó. |

**La pregunta**: «¿Recordarle ahora?», el motivo, «Es un horario restringido para cobrar.» y, en gris, «Mejor recuérdale de lunes a viernes, de 7 de la mañana a 8 de la noche, si no es feriado.» Botones: «Recordarle ahora» y «Mejor después».

| Resultado | Motivo |
| --- | --- |
| `feriado` | Hoy es feriado. |
| `sabado` | Hoy es sábado. |
| `domingo` | Hoy es domingo. |
| `noche` | Ya pasaron las 8 de la noche. |
| `madrugada` | Todavía no son las 7 de la mañana. |
