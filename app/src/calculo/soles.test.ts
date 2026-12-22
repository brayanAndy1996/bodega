// El precio escrito (spec 004, CA-10; valores.md, «Precio escrito»): céntimos enteros o el aviso.
// Y cómo se escribe un monto (spec 006, plan.md, «Pantallas»): «S/» y la cifra no se separan.
import { centimos, escribirSoles, leerSoles } from '.';

it.each<[number, string]>([
  [450, 'S/\u00a04.50'],
  [5, 'S/\u00a00.05'],
  [0, 'S/\u00a00.00'],
  [1500, 'S/\u00a015.00'],
  [99999999, 'S/\u00a0999999.99'],
])('CA-21 (006) · %i se escribe con un espacio que no corta', (monto, texto) => {
  expect(escribirSoles(centimos(monto))).toBe(texto);
});

it('CA-21 (006) · un monto ya escrito se vuelve a leer igual', () => {
  expect(leerSoles('S/\u00a04.50')).toBe(450);
});

it.each<[string, number]>([
  ['4.5', 450],
  ['4,50', 450],
  ['S/ 4.50', 450],
  [' s/4.5 ', 450],
  ['0004.50', 450],
  ['4', 400],
  ['4.', 400],
  ['0.5', 50],
  ['0,05', 5],
  ['99999.99', 9999999],
  // Con `parseFloat` y `* 100` salen 434.999…, 114.999… y 28.999…
  ['4.35', 435],
  ['1.15', 115],
  ['0.29', 29],
])('CA-10 · «%s» son %i céntimos', (texto, centimos) => {
  expect(leerSoles(texto)).toBe(centimos);
});

it.each(['', '   ', 'S/'])('CA-10 · «%s» da «vacio»', (texto) => {
  expect(leerSoles(texto)).toBe('vacio');
});

it.each(['0', '0.00'])('CA-10 · «%s» da «cero»', (texto) => {
  expect(leerSoles(texto)).toBe('cero');
});

it.each([
  ['100000', '100000'],
  ['400 cifras', '4'.repeat(400)],
])('CA-10 · %s da «alto»', (_, texto) => {
  expect(leerSoles(texto)).toBe('alto');
});

it.each([
  '.5',
  '4 50',
  '4.505',
  '1,500',
  '1,234.50',
  '-4',
  '4e3',
  '4.5.0',
  'S/. 4.50',
  '４.50', // el 4 de ancho completo
])('CA-10 · «%s» da «forma»', (texto) => {
  expect(leerSoles(texto)).toBe('forma');
});
