// El precio escrito (spec 004, CA-10; valores.md, «Precio escrito»): céntimos enteros o el aviso.
import { leerSoles } from '.';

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
