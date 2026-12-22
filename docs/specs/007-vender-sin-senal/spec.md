# 007 · Vender sin señal

Nivel: A · Estado: aprobada · Requerimientos: RF-050, RF-051, RF-052, RF-089, RF-092, RNF-04, RNF-09, HU-07; S2; CO-10; ADR 0006

## Objetivo

Que quien vende sin internet sepa cuántas ventas faltan enviar, cuánto tiempo le queda y qué hacer, sin asustarse y sin perder una venta.

## Alcance

Solo la app. **El servidor y el contrato no cambian**, y por eso no hay `contrato/`. Los valores y los textos exactos están en `plan.md`.

| Qué | Ya lo hace la 006 | Agrega la 007 |
| --- | --- | --- |
| Vender sin señal (RF-050) | Todo el recorrido, y el stock que se ve | Lo que dicen antes de fallar las demás pantallas |
| Envío solo, una vez (RF-051) | Orden, trabadas, no aceptadas, archivo dañado, morir en una venta | Que «Sin internet» se quite al volver la señal, y 500 ventas con cortes |
| Cuántas faltan (RF-052) | Un aviso de las no aceptadas | El número, el dinero, la lista y qué hacer con cada una |
| 3 días (S2) y reloj (RF-089) | Nada | Todo |
| App cerrada (RF-092) | Envía al abrirla | Decirlo donde se necesita |
| Pausas crecientes | Prueba cada 30 segundos | Nada: no hacen falta |

## Fuera de alcance

- Sesión cerrada con ventas en cola, plazo de 3 días en el servidor y lista de ventas marcadas: 014. Kilo y monto: 008. Fiar sin señal: 010. Producto oculto en cola: 026. Enviar con la app cerrada: no se promete.

## Nivel de riesgo

1. Dinero o stock: sí, una venta que nadie sabe que no entró.
2. Costos o datos ajenos: no, ningún acceso nuevo.
3. Nadie lo notaría: sí.
4. Combinaciones: sí, cortes, relojes y colas largas.

## Criterios de aceptación

**Cuántas faltan**

- CA-1: Sin internet y con ventas de S/ 17.00, 4.50 y 24.00, «Inicio» dice «Faltan enviar 3 ventas» y la lista suma S/ 45.50. Con internet, una venta que entra enseguida no muestra nada: el aviso sale solo si la más antigua espera hace 60 segundos o más; a los 59, no.
- CA-2: «Ventas por enviar» las muestra de la más antigua a la más nueva, con hora, productos, medio y total; tocar una abre sus líneas. Con 500 abre sin pintarlas todas. Se actualiza sola, y vacía lo dice.
- CA-3: «Enviar ahora» prueba una vez. Sin conexión dice qué hacer y no cambia nada; dos toques seguidos hacen un solo recorrido.
- CA-4: Una venta trabada (503 o una respuesta rara) dice que la app sigue probando. Si además es de hace 24 horas o más, dice a quién avisar. Una que solo falló por no haber red no sale como trabada.
- CA-5: Una no aceptada sale aparte y arriba, con su monto, sus líneas y el motivo. «Inicio» dice cuánto dinero no entró. No suma en las que faltan enviar.
- CA-6: «Probar otra vez» la envía con su mismo identificador y sus mismos datos. Si entra, desaparece; si no, vuelve a su lugar y lo dice; sin red, queda por enviar. Cerrar la app en medio no la pierde ni la repite.
- CA-7: «Ya la anoté» pregunta antes. Después deja de avisar en «Inicio», pero la venta sigue en el celular y en la lista, bajo «Anotadas aparte», con su suma. Ninguna acción borra una venta que el servidor no tiene.
- CA-8: «Venta lista» y «Ventas por enviar» dicen que se envían con la app abierta. La segunda y «Ajustes» dicen que no se borre la app ni sus datos. Sin nada por enviar, no.

**3 días**

- CA-9: Con el último contacto el lunes 21 a las 4:15 p. m. y sin internet: a las 47:59:59 nada; a las 48:00:00 avisa «hasta mañana, 4:15 p. m.», y desde la medianoche «hasta hoy»; a las 71:59:59 se vende; a las 72:00:00 no se empieza otra venta.
- CA-10: Lo bloqueado es **empezar** una venta. Con una a medias se agrega, se cambia, se cobra y se confirma, y la siguiente ya no empieza. Buscar, ver productos y ver lo pendiente siguen.
- CA-11: Solo se bloquea después de probar la conexión y fallar. Con internet, abrir la app tras 10 días no muestra el bloqueo en ningún momento. Si no se sabe cuándo fue el último contacto, se cuenta desde ahora.
- CA-12: Contacto es una respuesta del contrato, también un 503. No lo son una página web, un pedido sin respuesta ni abrir la app. Un servidor que falla y lo dice nunca bloquea.
- CA-13: Se sale con «Probar de nuevo» o solo, en 30 segundos o menos. Con 500 ventas en cola se desbloquea y se quita «Sin internet» con la primera respuesta, no al terminar de enviarlas.

**Reloj**

- CA-14: Sin internet, 10:00 minutos hacia atrás no hacen nada; 10:01 bloquean igual que CA-10, también si la app estaba cerrada. Poner bien la hora desbloquea sin internet. Cambiar de zona horaria no bloquea. Con internet no se ve nunca.
- CA-15: Vender el lunes, atrasar la hora 2 días y seguir sin internet: bloqueada enseguida, y también al cumplirse los 3 días. La cola queda intacta y al conectarse entra entera.

**Cada pantalla**

- CA-16: Sin internet, cada pantalla cumple la tabla «Sin señal, pantalla por pantalla»: avisa arriba, antes de llenar nada, y el botón está apagado. Al volver la señal se enciende solo y lo escrito sigue ahí.
- CA-17: Sin internet, «Productos» dice de cuándo es la lista. Al vender no se avisa por producto.

**La cola**

- CA-18 (RNF-04): 500 ventas de una gaseosa a S/ 3.00, con la app muriendo en 40 puntos al azar entre guardar, enviar, recibir y borrar: el servidor queda con 500 exactas por S/ 1500.00 y el stock baja 500.
- CA-19: Al volver la señal con 500: una por pedido, 501 pedidos en total si no se vende nada más. Mientras tanto se vende igual, la venta nueva entra al final y el stock que se ve no salta. «Salir» no espera más de 3 segundos a que se envíen.
- CA-20: Con el disco lleno, el segundo intento de «Confirmar venta» dice qué hacer y la venta sigue a medias. Con espacio otra vez, confirmar guarda una sola.
- CA-21 (CO-10): Hay 2 gaseosas a 3.00. Sin internet, un celular vende 2 y otro 1. Entran las dos: S/ 9.00 y stock −1.
- CA-22: Pasar un producto de unidad a kilo con una venta suya por enviar: primero se envía. Si no entra en 3 segundos, no se guarda, conserva lo escrito y dice que espere. Cambiarle solo el precio no espera.
- CA-23: Actualizar desde la app de la 006 conserva la venta a medias, la cola y las no aceptadas; los 3 días cuentan desde que se abre. Lo nuevo que se guarda son horas y si una venta ya se anotó: ni costos ni el token.

**Lo que dejó la revisión de la 006**

- CA-24: Salir con 500 ventas por enviar y volver a entrar: los productos salen con la primera bajada y se puede vender enseguida. Solo la primera lista, con todas sus páginas, se muestra sin esperar al envío; las bajadas siguientes esperan, como en la 006. Mientras sale esa primera lista, una venta que ya entró y cuya respuesta no llegó puede restarse dos veces hasta que su envío conteste: es lo que ya acepta la 006.
- CA-25: Escanear, sin tocar nada más, un producto recién creado en otro celular cuya bajada tarda 5 segundos: entra a la venta al aparecer, vibra y lo dice. Si la persona ya escaneó otro, tocó «Crear producto» o salió de la pantalla, no entra solo.
- CA-26: Tocar «Salir» mientras se envían ventas y que una reciba `sesion_cerrada` antes que «Salir»: la venta a medias se borra igual y las ventas por enviar quedan. Si no se tocó «Salir», la venta a medias sigue, como hoy.

Se mantienen los límites anteriores. No hay cambios en `api/crates/*/src`, así que no hay mutantes; la cobertura de 90 % se mide en los archivos de la app que cambian.

## Ataques que cubre

De «Cola sin internet»: apagar tras enviar 20 de 50 y atrasar la hora 2 días. Los demás de ese módulo ya los cubrió la 006 o son de la 014 y la 026.

Agrega: adelantar la hora y volver; cambiarla entre abrir y tocar; un wifi con página de ingreso que responde 200 a todo; un servidor que da 503 por 4 días; morir en «Probar otra vez» y en «Ya la anoté»; 500 ventas y salir de la cuenta a la mitad; borrar o dañar `catalogo.db` para que la cuenta de 3 días empiece de nuevo; y un enlace a «Ventas por enviar» sin sesión.

## Casos de oro que aplican

CO-10. CO-09 sigue en la 006.

## Preguntas abiertas

Ninguna.

## Decisiones del equipo (2026-12-22, reversibles)

- **Se bloquea empezar, no terminar.** Quien ya tiene al cliente delante cobra. Lo peor que pasa es una venta más.
- **Al abrir la app se puede empezar una venta hasta que falla el primer intento**, 10 segundos como máximo. Cerrándola y abriéndola en cada venta, o atrasando el reloj de a 10 minutos, alguien podría vender más de 3 días. Es incómodo, se nota y no engaña a las cuentas: el límite que vale lo pone el servidor (014). Bloquear antes de probar la conexión castigaría a quien sí tiene internet.
- **Un 503 cuenta como contacto**: la culpa es nuestra y nadie debe dejar de vender por eso.
- **Avisa desde los 2 días**: un aviso el primer día se dejaría de leer.
- **Arreglar la hora desbloquea sin internet**: es más de lo que pide RF-089 y ayuda a quien solo tiene mal el reloj.
- **Un reloj que se adelantó por error y volvió sí pide internet.** Perdonarlo dejaría vender más de 3 días con solo mover la hora.
- **Con internet no se cuenta lo que falta** hasta pasado un minuto: verlo parpadear en cada venta preocuparía sin razón.
- **Una venta no aceptada nunca se borra.** «Ya la anoté» solo la aparta: es dinero que no está en las cuentas.
- **La lista vieja se avisa en «Productos», no al vender.** Con un solo celular nadie más cambia los precios; con varios, vale lo cobrado y el servidor lo marca para el dueño.
- **Sin pausas crecientes.** Probar cada 30 segundos con la app a la vista es la misma carga de siempre; esperar más solo retrasaría el desbloqueo.
- **Una venta de otro celular que llega tarde y resta de lo recién contado se le dirá al dueño, en la 014.** El celular que cuenta no sabe si existe otro, y avisar siempre asustaría a quien tiene uno solo.
- **Lo que pasó a kilo con ventas en camino desde otro celular** también se le dice al dueño en la 014. A quien vendió no: cobró bien y no puede hacer nada.
- **Registro e ingreso dicen siempre que necesitan internet**, con señal o sin ella: antes de entrar la app no lo sabe.
