// El dibujo de cada producto según su nombre (spec 004, CA-20; valores.md, «Dibujo»).
import { existsSync } from 'node:fs';
import path from 'node:path';

import { dibujoDe } from './dibujo';

/** La tabla de valores.md, palabra por palabra. */
const TABLA: Record<string, string[]> = {
  leche: ['leche', 'yogurt'],
  queso: ['queso'],
  huevo: ['huevo'],
  arroz: ['arroz'],
  baguette: ['pan'],
  galleta: ['galleta'],
  chocolate: ['chocolate'],
  gaseosa: ['gaseosa', 'cola', 'coca', 'inca'],
  jugo: ['jugo', 'nectar', 'refresco'],
  lata: ['salsa', 'atun', 'conserva'],
  jabon: ['jabon', 'detergente', 'champu', 'shampoo'],
  papelh: ['papel'],
  papa: ['papa'],
  tomate: ['tomate'],
  lechuga: ['lechuga'],
  zanahoria: ['zanahoria'],
  pimiento: ['pimiento', 'aji'],
  platano: ['platano'],
  limon: ['limon'],
  naranja: ['naranja'],
  palta: ['palta'],
  manzana: ['manzana'],
};
const CASOS = Object.entries(TABLA).flatMap(([dibujo, palabras]) =>
  palabras.map((palabra) => [palabra, dibujo] as const),
);

it.each(CASOS)('CA-20 · «%s» da %s', (palabra, dibujo) => {
  expect(dibujoDe(palabra)).toBe(dibujo);
  expect(dibujoDe(`Marca ${palabra.toUpperCase()} 1 kg`)).toBe(dibujo);
});

it.each<[string, string]>([
  // Con «s» o «es» al final.
  ['Huevos de corral', 'huevo'],
  ['Galletas surtidas', 'galleta'],
  ['PAPAS amarillas', 'papa'],
  ['Panes de yema', 'baguette'],
  ['Limones', 'limon'],
  ['Atunes', 'lata'],
  // Sin tildes ni mayúsculas.
  ['Atún en aceite', 'lata'],
  ['Champú', 'jabon'],
  ['Néctar de durazno', 'jugo'],
  ['PLÁTANO de seda', 'platano'],
  ['Ají amarillo', 'pimiento'],
  ['Jabón de ropa', 'jabon'],
  // La primera palabra del nombre que esté en la tabla.
  ['Salsa de tomate', 'lata'],
  ['Leche con chocolate', 'leche'],
  ['Chocolate con leche', 'chocolate'],
  ['Galleta de chocolate', 'galleta'],
  ['Jugo de naranja', 'jugo'],
  ['Leche Gloria 400 g', 'leche'],
  // Se separan por todo lo que no sea letra ni cifra.
  ['Coca-Cola 500 ml', 'gaseosa'],
  ['Pack(leche+cereal)', 'leche'],
  // La palabra entera, no un pedazo.
  ['Papaya', 'canasta'],
  ['Vela misionera', 'canasta'],
  ['Compañía', 'canasta'],
  ['Pancito', 'canasta'],
  ['Colador', 'canasta'],
  ['Cocada', 'canasta'],
  ['Escoba', 'canasta'],
  ['', 'canasta'],
])('CA-20 · «%s» da %s', (nombre, dibujo) => {
  expect(dibujoDe(nombre)).toBe(dibujo);
});

it('CA-20 · cada dibujo de la tabla existe en docs/diseno/iconos', () => {
  const carpeta = path.resolve(__dirname, '../../../docs/diseno/iconos');
  for (const dibujo of [...Object.keys(TABLA), 'canasta']) {
    expect(existsSync(path.join(carpeta, `${dibujoDe(TABLA[dibujo]?.[0] ?? 'nada')}.webp`))).toBe(
      true,
    );
  }
});
