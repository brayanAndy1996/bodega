// Lo que dice la tarjeta de la entrega, letra por letra (spec 014, CA-16 y CA-18; contrato/valores.md,
// «Ingreso y bienvenida, con ventas en el celular»).
import type { Entrega } from './tests/marcadas';

const textoDeEntrega = (entrega: Entrega) =>
  jest.requireActual<{ textoDeEntrega: (e: Entrega) => string }>('./textos').textoDeEntrega(entrega);

it.each<[Entrega['estado'], number, number, string]>([
  ['enviando', 6, 0, 'Enviando 6 ventas… Deja la app abierta.'],
  ['enviando', 1, 0, 'Enviando 1 venta… Deja la app abierta.'],
  ['enviando', 8, 2, 'Enviando 6 ventas… Deja la app abierta. Otras 2 se enviarán cuando vuelvas a entrar.'],
  ['enviando', 7, 1, 'Enviando 6 ventas… Deja la app abierta. Otra se enviará cuando vuelvas a entrar.'],
  ['enviando', 3, 2, 'Enviando 1 venta… Deja la app abierta. Otras 2 se enviarán cuando vuelvas a entrar.'],
  ['enviando', 2, 1, 'Enviando 1 venta… Deja la app abierta. Otra se enviará cuando vuelvas a entrar.'],
  ['esperando', 6, 0, 'Faltan enviar 6 ventas. Se enviarán solas cuando haya internet. No borres la app.'],
  ['esperando', 1, 0, 'Falta enviar 1 venta. Se enviará sola cuando haya internet. No borres la app.'],
  ['esperando', 8, 2, 'Faltan enviar 8 ventas: 6 se enviarán solas cuando haya internet y 2, cuando vuelvas a entrar. No borres la app.'],
  ['esperando', 7, 1, 'Faltan enviar 7 ventas: 6 se enviarán solas cuando haya internet y 1, cuando vuelvas a entrar. No borres la app.'],
  ['esperando', 3, 2, 'Faltan enviar 3 ventas: 1 se enviará sola cuando haya internet y 2, cuando vuelvas a entrar. No borres la app.'],
  ['esperando', 2, 1, 'Faltan enviar 2 ventas: 1 se enviará sola cuando haya internet y 1, cuando vuelvas a entrar. No borres la app.'],
  ['al_entrar', 6, 6, 'Faltan enviar 6 ventas. Se enviarán cuando vuelvas a entrar. No borres la app.'],
  ['al_entrar', 1, 1, 'Falta enviar 1 venta. Se enviará cuando vuelvas a entrar. No borres la app.'],
])('%s, faltan %i y %i al entrar: «%s»', (estado, faltan, alEntrar, texto) => {
  expect(textoDeEntrega({ estado, faltan, alEntrar, entregadas: 3 })).toBe(texto);
});
