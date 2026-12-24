# 012 · Mensajes por WhatsApp

Nivel: C · Estado: aprobada · Requerimientos: RF-028, RF-033, RF-113, RF-050, RF-061, RF-118 (la leyenda), RNF-09, HU-06; `03b`, «Fiados»

## Objetivo

Que quien vende le mande a su cliente el detalle de su compra, o le recuerde lo que debe, con el mensaje ya escrito y sin sacar cuentas.

## Alcance

Solo la app. El servidor, la base y el contrato de la API no cambian.

- «Enviar detalle por WhatsApp» en «Venta lista» (P8) y en «Venta» (26).
- «Recordar por WhatsApp» en «Cuenta» (P15), con la pregunta si es un horario restringido.

La app abre WhatsApp con el texto puesto. **Lo envía siempre la persona**, que antes puede corregirlo.

## Fuera de alcance

- Lista de compras: 017. PIN temporal: 021. Avisar de un pago o una anulación, recordarles a varios, programar o anotar un recordatorio: nadie lo pidió.
- Ocultar a un cliente: 026.

## Nivel de riesgo

1. Dinero o stock mal guardado: no. No se guarda nada.
2. Datos de otra bodega o costos: no. Ninguna ruta ni consulta nueva.
3. Nadie lo notaría: sí. Un monto viejo o un feriado que falta sale en un mensaje, y la bodega no se entera.
4. Muchas combinaciones: no. Un mensaje sale de una venta o de una deuda.

Un sí: C, igual que M14. Sin ataque ni reservados. Por ser datos de personas, CA-3, CA-5 y CA-9 llevan prueba propia.

## Criterios de aceptación

Textos, montos y fechas exactos: `contrato/valores.md`.

**Detalle de una venta**

- CA-1 (RF-028): Dada CO-01 pagada con S/ 20.00, cuando se toca «Enviar detalle por WhatsApp», entonces WhatsApp se abre con el mensaje de `valores.md`, letra por letra. Lo mismo con 677 g de papa y redondeo 0.07, con «Otro monto», con Yape, con tarjeta y fiada.
- CA-2: En «Venta lista» y en «Venta», la misma venta da el mismo mensaje.
- CA-3: Si fue fiada a alguien con celular, abre su chat. En lo demás, WhatsApp pregunta a quién. Ningún detalle lleva el nombre del cliente, cuánto debe ni un costo.
- CA-4: Una venta anulada, una no aceptada y, en «Venta», una por enviar no ofrecen el botón.

**Recordar una deuda**

- CA-5 (RF-033): Dada la Sra. Carmen, con celular 987 654 321 y S/ 29.50 de deuda, un martes a las 10:00 a. m., cuando se toca «Recordar por WhatsApp», entonces se abre el enlace exacto de `valores.md`, dirigido a ella y sin su nombre.
- CA-6: Con S/ 12.50 en el servidor y un fiado de S/ 17.00 por enviar, el mensaje dice S/ 12.50, y la pantalla lo avisa.
- CA-7: Si en el servidor no debe o tiene a favor, el botón no sale. Si debe y no tiene celular, está apagado y dice cómo agregarlo. Con un pago suyo sin confirmar (011), también se apaga y lo dice.
- CA-8 (RF-113): Los 15 casos de «Horario restringido». Si lo es, primero sale la pregunta: «Mejor después», y atrás, la cierran sin abrir nada; «Recordarle ahora» abre WhatsApp. El detalle de una venta nunca pregunta.

**En los dos**

- CA-9: Si WhatsApp no se abre, la pantalla lo dice y nada más cambia. Ni el texto ni el celular aparecen en lo que escribe la app; tampoco el error de Android, que trae el enlace entero.
- CA-10 (RF-050): Sin internet, los botones están apagados con su motivo y se encienden solos.
- CA-11: Dos toques seguidos abren WhatsApp una vez; al volver, el botón responde otra vez. En los primeros 600 milisegundos de la pregunta, «Recordarle ahora» no responde.
- CA-12: A 360×640, en «Venta lista» fiada, sin internet y con «Guardada en tu celular…», se ven sin desplazar el aviso y todos los botones, de 48 o más.

## Casos de oro que aplican

CO-01, CO-02 (677 g) y CO-06 (12.50 y 29.50) dan los montos.

## Preguntas abiertas

Ninguna detiene la spec. Para **antes de publicar**:

- La consulta que `03b` ya marca «?»: si el horario restringido alcanza a WhatsApp. RF-113 avisa y deja decidir a la persona.
- El 2026-12-17 se presentó al Congreso [un proyecto](https://www.elperuano.pe/noticia/311278-que-feriados-cambiarian-de-fecha-en-2027-conoce-la-propuesta-del-gobierno-sobre-el-calendario-nacional) que en 2027 pasaría seis feriados a lunes o martes. Hoy no es ley. Si se aprueba, se agregan.

## Decisiones del equipo (2026-12-23, reversibles)

- **El recordatorio no lleva el nombre.** Si el celular está mal anotado, un extraño no sabrá quién debe (`03b`). Además, el nombre es como lo llama el bodeguero, y puede no ser para que el cliente lo lea.
- **Sin celular no se recuerda.** Dejar elegir el chat permitiría avisarle a un tercero.
- **Trata de usted**, igual que el papel de la tiquetera.
- **Un fiado dice «Fiado. Anotado en su cuenta.»**, sin la deuda total: es un detalle, no un cobro. Por eso no pregunta por el horario.
- **Lleva «No es boleta ni factura.»**, por lo mismo que el papel (RF-118).
- **Necesita internet.** Sin él, WhatsApp lo mandaría horas después, con una deuda vieja o fuera de hora.
- **Con un pago sin confirmar no se recuerda**: se le cobraría a quien quizá acaba de pagar.
- **Vale la hora de Lima según el celular.** Un sábado, domingo o feriado es restringido todo el día.
- **La app no dice «enviado»**: no puede saberlo.
- **El botón lleva el globo de P8**, no el logo de WhatsApp, que es una marca.
