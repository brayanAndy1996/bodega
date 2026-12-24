# 012 · Plan

Solo cambia la app. Ninguna dependencia nueva.

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `app/src/mensajes/` | Nuevo: `horario.ts`, `textos.ts`, `whatsapp.ts`, `useWhatsapp.ts`, `BotonWhatsapp.tsx`, `PreguntaHorario.tsx` |
| `app/src/app/` | `venta-lista`, `ventas/[id]`, `cuenta/[id]` |
| `app/src/acceso/{Iconos,Boton}.tsx` · `app/src/tiquetera/BotonImprimir.tsx` | El globo, `chat` en `docs/diseno/generar/kit.py`; el botón chico, con su dibujo encima; «Imprimir» en esa forma |

**Cambian estas pruebas anteriores**, en `app/src/`:

| Qué dicen | Dónde |
| --- | --- |
| Que no hay WhatsApp | `ventas/venta-lista.test.tsx`; `clientes/cuenta.test.tsx`, «todavía no ofrece…» |
| Qué botones hay y en qué orden | `ventas/{fiado-pantallas,anular-fiado}.test.tsx`; `tiquetera/{fiado,sin-modulo,venta-lista,venta-hecha}.test.tsx`; `ventas/venta-lista.test.tsx`; `clientes/cuenta.test.tsx` (también «sin celular») |
| «Necesita internet» bajo «Anular venta» | `ventas/{pantallas-009,anular-fiado,anular-pantalla}.test.tsx`; `tiquetera/fiado.test.tsx` |
| Medidas de «Venta lista» y «Cuenta» | `medidas*.test.tsx` y `*-medidas.test.tsx` |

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

- El celular de un fiado sale de `useClientes().de(cliente_id)`; si no está, `null`. El nombre de la bodega, de la sesión: `useSesion` en «Venta lista», `useCatalogo` en las otras dos.
- El recordatorio usa `loQueDebe(deudaGuardada)`, leída al tocar, igual que la hora. Nunca la deuda que se ve.
- `mensajeDeVenta` no recalcula: copia los montos de `VentaDePapel`. Por kilo, `cuanto` termina en `kg`. `vuelto` es 0 si pagó justo, y `null` si faltó.
- `horario.ts` usa `diaDeLima`, de `ventas/textos.ts`.
- `useWhatsapp` responde otra vez 1 segundo después de abrir, o en el acto si falló. El aviso rojo se va al tocar de nuevo.
- La espera de 600 milisegundos es `useSinApuro`, de `ventas/`. La pregunta se monta como `HojaPago`: atrás la cierra, el lector no lee lo de atrás, y al cerrarla «Cuenta» no responde 0.3 segundos (`useReposo`).
- El pago sin confirmar es `duda`, que «Cuenta» ya tiene.

## Pantallas

Los 14 estados están dibujados en `docs/diseno`, por revisar por el usuario: 08h (5), 26e (2), 15d (5) y 31 (2). Los textos, en `valores.md`.

**Botón**: claro, de 52 de alto, con el globo de P8 y el texto en verde.

**Venta lista** (08h)
- Orden: «Nueva venta»; «Enviar detalle por WhatsApp», ancho entero como en P8; la fila «Imprimir» e «Ir al inicio», o «Volver al inicio» sin tiquetera; «Anular venta».
- Con menos de 750 de alto, una sola fila bajo «Nueva venta»: «WhatsApp», «Imprimir» e «Inicio», con su dibujo encima. Sin tiquetera, los otros dos. **La app real ocupa algo más que el dibujo** (`resultados.md` de la 011).
- Se apagan juntos con el `sinSenal` que ya apaga «Anular venta»; abajo, una sola línea para los dos.
- Si WhatsApp no se abre, un recuadro rojo donde va el de imprimir.

**Venta** (26e)
- «Enviar detalle por WhatsApp», «Imprimir» y «Anular venta», de arriba abajo. Con la pregunta de anular puesta, no se ve.
- Sin internet, el mismo texto bajo «Anular venta»; la nota de arriba no cambia.

**Cuenta** (15d)
- «Recordar por WhatsApp» debajo de «Registrar pago». Debajo, una sola frase gris: lo primero que se cumpla de «Bajo el botón». Sin internet, una para los dos botones.
- Si WhatsApp no se abre, el recuadro rojo va debajo del botón; después, las notas que la 011 pone sobre «Movimientos».

**La pregunta** (31, hoja sobre «Cuenta»)
- Título «¿Recordarle ahora?»; el motivo en 18; «Es un horario restringido para cobrar.»; y el consejo en gris.
- «Recordarle ahora», claro con borde verde; debajo, «Mejor después», verde y lleno.

## Decisiones y alternativas descartadas

- **El enlace es `https://wa.me/`**: el que documenta WhatsApp. De `whatsapp://send` no hallé documentación oficial para Android.
- **Los feriados van en listas**, con Semana Santa hasta 2030: una ley puede mover uno.
- **Solo el total va en negrita**: un nombre con `*` desarmaría el resto.

## Lo que enseñó la sonda

- En React Native, cuando `openURL` falla, el error lleva el enlace entero. De ahí CA-9.
- El detalle más largo tiene unas 16 500 letras, 80 000 en el enlace. **No se probó** si WhatsApp lo recibe entero.

## Listo para lo que sigue

- **017**: `abrirWhatsapp(null, texto)` y `BotonWhatsapp` sirven para la lista de compras.
- **023**: un vendedor sin lápiz no puede agregar el celular; su texto debe decir que lo pida.
- **026**: anonimizar quita el celular, y con eso el recordatorio.

## Riesgos

- Sin WhatsApp, Android abre el enlace en el navegador y queda en su historial. Aceptado.
- Un pago en otro celular tarda hasta 30 segundos: lo cubre «Si ya pagó…».

## Checklist de la fábrica

- [x] ¿Acceso nuevo a datos de bodegas? No.
- [x] ¿Sin internet? Lo dice antes: CA-10.
- [x] ¿Dinero? Solo se copia: CA-1, CA-5 y CA-6.
- [x] ¿Espera algo de afuera? No: abre otra app y sigue.
- [x] ¿Texto de una persona? Nombres ya limpios, codificados en el enlace.
- [x] ¿Secretos? No. Datos personales: CA-3, CA-5 y CA-9.
- [x] Lo demás: nada.
