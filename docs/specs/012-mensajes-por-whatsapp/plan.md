# 012 · Plan

Solo cambia la app. Ninguna dependencia nueva.

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `app/src/mensajes/` | Nuevo: `horario.ts`, `textos.ts`, `whatsapp.ts`, `useWhatsapp.ts`, `BotonWhatsapp.tsx`, `PreguntaHorario.tsx` |
| `app/src/app/` | `venta-lista`, `ventas/[id]`, `cuenta/[id]` |

**Cambian estas pruebas anteriores**: `app/src/ventas/venta-lista.test.tsx`, que dice que no hay WhatsApp; y las de «Venta lista», «Venta» y «Cuenta» que cuentan botones o leen por qué uno está apagado.

## Contratos (solo dentro de la app)

```ts
// app/src/mensajes/horario.ts · pura
type Restringido = 'feriado' | 'sabado' | 'domingo' | 'noche' | 'madrugada'
horarioRestringido(instante: number): Restringido | null       // en hora de Lima
// app/src/mensajes/textos.ts · puras
mensajeDeVenta(venta: VentaDePapel): string                    // la de la 028, armada con deEsteCelular o delServidor
mensajeDeDeuda(bodega: string, deuda: Centimos): string
// app/src/mensajes/whatsapp.ts
enlaceDeWhatsapp(celular: string | null, texto: string): string
abrirWhatsapp(celular: string | null, texto: string): Promise<'abierto' | 'fallo'>   // nunca lanza ni escribe el error
// app/src/mensajes/useWhatsapp.ts
useWhatsapp(): { abrir(celular: string | null, texto: string): void; fallo: boolean }   // dos toques, una vez
```

- El celular de un fiado sale de `useClientes().de(cliente_id)`; si no está, `null`.
- El recordatorio usa `loQueDebe(deudaGuardada)`, leída al tocar. Nunca la deuda que se ve.
- La hora se mira al tocar el botón.
- `mensajeDeVenta` no recalcula: copia los montos de `VentaDePapel`.
- La espera de 600 milisegundos es el gancho de la 011.

## Pantallas

Con el estilo de P8, P15, 08g, 15c, 26 y 26d. Por revisar por el usuario. Los textos, en `valores.md`.

**Botón**: claro, de 52 de alto, con el globo de P8 y el texto en verde.

**Venta lista** (08e, 08g)
- Orden: «Nueva venta»; «Enviar detalle por WhatsApp», ancho entero como en P8; la fila «Imprimir» e «Ir al inicio», o «Volver al inicio» sin tiquetera; «Anular venta».
- Con menos de 750 de alto, una sola fila bajo «Nueva venta»: «WhatsApp», «Imprimir» e «Inicio», cada uno con su dibujo encima. Sin tiquetera, los otros dos. El lector dice «Enviar detalle por WhatsApp».
- Sin internet, WhatsApp y «Anular venta» se apagan juntos, y abajo queda una sola línea: «WhatsApp y anular necesitan internet».
- Si WhatsApp no se abre, un recuadro rojo donde va el de imprimir.
- Estados: en efectivo, con tiquetera; sin tiquetera; no se abrió; **a 360×640**: fiada, sin internet y con la nota «Guardada en tu celular…», y en efectivo con internet.

**Venta** (26b, 26d)
- «Enviar detalle por WhatsApp», «Imprimir» y «Anular venta», de arriba abajo. Con la pregunta de anular puesta, no se ve.
- Sin internet, el texto bajo «Anular venta» es el mismo de «Venta lista»; la nota de arriba no cambia.
- Estados: normal; sin internet.

**Cuenta** (15c)
- «Recordar por WhatsApp» debajo de «Registrar pago», como en P15. Debajo, una sola frase gris, de uno o dos renglones, lo primero que se cumpla de «Bajo el botón». Sin internet, uno para los dos botones.
- Si WhatsApp no se abre, el recuadro rojo va entre el botón y «Movimientos».
- Estados: normal; sin celular; con un fiado por enviar; sin internet; no se abrió.

**La pregunta** (hoja sobre «Cuenta», como la de 26)
- Título «¿Recordarle ahora?»; el motivo en 18; «Es un horario restringido para cobrar.»; y el consejo en gris.
- «Recordarle ahora», claro con borde verde; debajo, «Mejor después», verde y lleno.
- Estados: feriado; de noche, a 360×640.

## Decisiones y alternativas descartadas

- **El enlace es `https://wa.me/`**: es el que documenta WhatsApp y el que aprobó la arquitectura. `whatsapp://send` avisaría si no está instalado, pero no hallé documentación oficial para Android.
- **Los feriados fijos van en una lista, y Jueves y Viernes Santo, en una tabla hasta 2030.** Calcular la Pascua no ayuda si una ley mueve un feriado; agregar una fecha, sí.
- **Total en negrita con asteriscos**, y nada más: un nombre que lleve `*` desarmaría el resto.

## Lo que enseñó la sonda

- En el código de React Native instalado, cuando `openURL` falla, el error lleva el enlace entero: el celular y la deuda. De ahí CA-9.
- El detalle más largo, 200 líneas con nombres de 60 letras, tiene unas 16 500 letras y 80 000 dentro del enlace. **No se probó** si WhatsApp lo recibe entero.
- Son 16 feriados, los mismos que cuenta El Peruano para 2027.

## Listo para lo que sigue

- **017**: `abrirWhatsapp(null, texto)` y `BotonWhatsapp` sirven para la lista de compras.
- **023**: un vendedor sin lápiz no puede agregar el celular; su texto debe decir que lo pida al dueño.
- **026**: anonimizar quita el celular, y con eso el recordatorio.

## Riesgos

- Si no hay WhatsApp, Android abre el enlace en el navegador: el mensaje queda en su historial. Aceptado.
- Un pago recibido en otro celular tarda hasta 30 segundos en llegar. Lo cubre «Si ya pagó…».

## Checklist de la fábrica

- [x] ¿Acceso nuevo a datos de bodegas? No.
- [x] ¿Sin internet? Lo dice antes: CA-10.
- [x] ¿Dinero? Solo se copia: CA-1, CA-5 y CA-6.
- [x] ¿Espera algo de afuera? No: abre otra app y sigue.
- [x] ¿Texto de una persona? Nombres ya limpios, codificados en el enlace.
- [x] ¿Secretos? No. Datos personales: CA-3, CA-5 y CA-9.
- [x] Datos en la dirección, algo que crece, versión anterior, permisos propios, dato que puede cambiar: nada. No se guarda ni se escribe.
