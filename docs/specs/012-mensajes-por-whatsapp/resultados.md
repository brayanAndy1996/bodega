# 012 · Resultados

Nivel C: sin ataque ni escenarios reservados.

## Verificación

2026-12-24, sobre `751490b`. Verificó un tester que no escribió el código ni las pruebas.

**De los 12 criterios, 11 se cumplieron a la primera. CA-9 no del todo, por el problema 1**, corregido después en `9a62361` y `fdf5255`: hoy se cumplen los 12. No hubo ninguna diferencia de texto ni de dinero. Lo demás de la tabla se corrió sobre `751490b`.

| Corrida | Comando | Salida |
| --- | --- | --- |
| Rust | en `api/`: `scripts/con-postgres.sh cargo test --workspace`, corrida antes en `9a548f6`; `api/` no cambió desde entonces (`git diff 9a548f6 HEAD --stat`) | 883 pasan |
| App, lint y tipos | `npm run lint && npm run tipos && npm test`, corrida antes en este código | 7105 pasan; lint y tipos limpios |
| Lo de la spec | en `app/`: `npx jest src/mensajes --maxWorkers=2` | 5 archivos, 137 pasan, 0 fallan |
| App real, enlaces | `node enlaces.cjs` y `python3 -I comparar.py` | 41 comprobaciones bien, 0 fallan; 17 de 17 enlaces iguales, letra por letra |
| App real, capturas | `node fotos.cjs` | Los 14 estados, y 9 capturas a 750–800 de alto |
| Después del arreglo, `9a62361` | en `app/`: `npx jest src/mensajes --maxWorkers=2`; app exportada otra vez y `node aviso.cjs` | 141 pasan, 0 fallan; ver el problema 1 |
| Después del segundo, `fdf5255` | app exportada otra vez y `node aviso3.cjs` | 32 comprobaciones bien, 0 fallan |
| Android | en `app/`: `npx expo export --platform android` | Termina con 0; un paquete `.hbc` de 3.5 MB |

«App real»: la app exportada para web contra el programa real y PostgreSQL 16 temporal, con Playwright. Los `.cjs` y `.py` son guiones temporales y no quedan en el repositorio. `window.open` se reemplaza para guardar el enlace (o fallar, como si no hubiera WhatsApp) y la tiquetera es de mentira. **WhatsApp no se abrió de verdad**; el botón de atrás y el lector de pantalla no existen ahí.

`comparar.py` arma cada enlace esperado con los bloques de texto de `valores.md`, sin usar nada de la app, y lo compara entero con el que se abrió.

| Criterio | Evidencia (`.test.ts` y `.test.tsx` de `app/src/mensajes/`, dentro de los 137) | Estado |
| --- | --- | --- |
| CA-1 El detalle | `textos.test.ts`, 15 casos «CA-1»; `pantallas.test.tsx`, «CA-1 y CA-2». App real: CO-01, 677 g, «Otro monto», Yape, tarjeta y fiada, iguales a `valores.md` | Cumplido |
| CA-2 Las dos pantallas | Los mismos. App real: CO-01 y 677 g, cobradas en la pantalla, dan el mismo enlace en «Venta lista» y en «Venta» | Cumplido; ver «Visto» |
| CA-3 A quién | `pantallas.test.tsx`, «CA-3 · fiada a quien…» (4 casos). App real: a Carmen, `wa.me/51987654321`; a Julio y de contado, sin número | Cumplido |
| CA-4 Cuándo no | `pantallas.test.tsx`, «CA-4 · cuándo no se ofrece» (4 casos). App real: anulada, rechazada con 422 y, en «Venta», por enviar: sin botón | Cumplido |
| CA-5 Recordar | `whatsapp.test.ts`, «letra por letra»; `pantallas.test.tsx`, «CA-5». App real, martes 10:00: igual, carácter por carácter, al enlace escrito en `valores.md` | Cumplido |
| CA-6 Por enviar | `pantallas.test.tsx`, «CA-6». App real, 12.50 en el servidor y 17.00 en la cola: el enlace dice S/ 12.50 y la pantalla lo avisa | Cumplido |
| CA-7 No se puede | `pantallas.test.tsx`, «CA-7» (6 casos, con saldo a favor). App real: sin deuda no hay botón; con un pago sin confirmar, apagado y lo dice | Cumplido |
| CA-8 Horario | `horario.test.ts`, los 15 casos y los 16 feriados; `pantallas.test.tsx`, «CA-8» (9 casos, con atrás). App real: feriado, «Mejor después» y «Recordarle ahora» | Cumplido |
| CA-9 No se abre | `whatsapp.test.ts` y `pantallas.test.tsx`, «CA-9». App real: lo dice en las tres; en la consola solo salen los avisos del navegador por las redes cortadas a propósito (503, 422, sin internet), nada de la app; el registro del servidor no dice nombres ni celulares | Cumplido, tras el problema 1 |
| CA-10 Sin internet | `pantallas.test.tsx`, «CA-10» (3 casos). App real: «Venta lista» y «Cuenta» apagados con su motivo, y tocarlos no abre nada; «Cuenta» se enciende sola. «Venta», en la captura `26e-venta-sin-internet` | Cumplido |
| CA-11 Dos toques | `pantallas.test.tsx`, «CA-11» (4 casos). App real: doble toque abre una vez; antes de 600 ms «Recordarle ahora» no responde | Cumplido |
| CA-12 360×640 | `medidas.test.tsx`, «CA-12» (10 casos, con 48 de tocable). Captura `08h-venta-lista-fiada-sin-internet-360x640`: aviso y botones sin desplazar | Cumplido |

## Problemas

1. **En un celular de 750 de alto, «No se pudo abrir WhatsApp» quedaba escondido** (media). **Corregido en `9a62361` y `fdf5255`** (sus pruebas, en `ce5a690` y `d89d09b`): con menos de 830 de alto el recuadro va antes que las filas. A 360×750 quedaba entero detrás de la barra de abajo, a 360×780 se cortaba y, con el primer arreglo (menos de 800), a 360×800 no se veía «celular.».

   Comprobado en la app real, en «Venta lista», de contado y fiada, con tiquetera y sin ella: el recuadro entero y todos los botones se ven a 360×800, 360×820, 384×800 y 360×830 (16 de 16), con `fdf5255`; a 360×750, 360×780 y 390×844, con `9a62361`.

## Visto y sin cambiar

- **Con el reloj del celular mal puesto** (más de 5 minutos), «Venta lista» pone la hora del celular y el servidor la corrige (`hora_corregida`), así que el mensaje desde «Venta» llevaría otra fecha. Visto en la base: celular 22 a las 10:42, guardada el 24 a las 05:09. La diferencia entre los dos mensajes se deduce del código; no se capturó. Pasa igual con el papel desde la 028.
- **Con el servidor caído pero con internet** (503), una venta por enviar deja encendidos WhatsApp y «Anular venta». El detalle sale bien, con los datos del celular.

## Lo que nadie más había revisado

Se leyeron enteros los seis archivos de `app/src/mensajes/` y lo que cambió en `venta-lista.tsx`, `ventas/[id].tsx`, `cuenta/[id].tsx`, `Boton.tsx` y `BotonImprimir.tsx`. Hacen lo que dicen `plan.md` y `valores.md`, salvo el problema 1. Los arreglos de `9a62361` y `fdf5255` también se leyeron.

## Diferencias con el diseño

Los 14 estados, cada uno junto a su dibujo, con los datos del dibujo (salvo «sin celular», con Don Julio, y las fechas de los pagos, que pone el servidor). Los textos, el orden y los colores son iguales.

- **26e**: los botones van unos 12 puntos más arriba; sin internet, unos 20, y queda más aire entre «Anular venta» y «WhatsApp y anular necesitan internet».
- **08h a 390×844**: el título y las tarjetas, de 4 a 10 puntos más arriba.
- **08h fiada sin internet a 360×640**: «Guardada en tu celular…» ocupa más y «Nueva venta» va 13 puntos más arriba. Se ve todo.
- **Renglones que parten en otro lugar**, porque el dibujo los empareja: «sin celular» («arriba.» queda solo), «falta enviar» («se llevó.») y el consejo de la pregunta a 360×640 («feriado.»).
- **15d**: todo 2 puntos más arriba.
- En la web no se imprime: «Imprimir» se vio con la tiquetera de mentira.

## Solo en un celular real

Que WhatsApp se abra con el texto entero, el chat del número, sin WhatsApp instalado, el botón de atrás, el lector de pantalla y la letra grande. Están en `POR-PROBAR.md`.
