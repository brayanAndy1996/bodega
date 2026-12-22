# ADR 0005 · El dinero se calcula en el celular y el servidor lo recalcula

Estado: aceptado (Puerta 2) · 2026-12-22

## Contexto

El celular calcula el total en TypeScript y el servidor lo recalcula en Rust. Deben coincidir al céntimo. Cuando la venta llega, el dinero ya se cobró.

## Opciones

1. **Vectores compartidos** y total oficial del servidor.
2. **Un solo código**: compilar `dominio` para el celular.
3. **Aceptar lo cobrado** y solo verificar.

## Decisión

Opción 1.

- `dominio` genera `vectores/calculo.json`: los casos de oro, los bordes del catálogo de ataques y miles de casos al azar con semilla fija.
- La suite de Rust comprueba que el archivo guardado es el que genera. La de TypeScript ejecuta todos los casos.
- El servidor recalcula desde los hechos: producto, modo, cantidad o monto pedido, precio aplicado y medio de pago.
- **Si difieren**: la venta entra. Vale el total del servidor, se guarda el declarado, queda marcada para el dueño y al registro van las dos cifras. No se rechaza: rechazarla borraría de las cuentas una venta que ocurrió.
- **El registro todavía no dice la versión de la app** (spec 006): aún no viaja en ningún pedido. Va con «versiones viejas», en la publicación. Tampoco dice qué venta fue: eso está en `ventas`, con su marca.

## Consecuencias

- Por un defecto honesto, la caja puede diferir en céntimos de lo anotado. Queda a la vista.
- Con un celular alterado, la cuenta muestra lo que debió cobrarse: el faltante se nota.
- Cambia `ATAQUES.md`: de «recalcula y rechaza» a «guarda S/ 17.00 y marca».
- Cada regla vive en dos implementaciones; el CI obliga a cambiarlas juntas.
- La opción 2 se descarta: requiere módulos nativos y pierde Expo Go. No comprobé si Expo 58 ejecuta WebAssembly.
- La opción 3 se descarta: un total falso entraría como bueno.
