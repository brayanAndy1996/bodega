// La lista de compras (spec 017: CA-11; contrato/valores.md, «La lista de compras»). El mensaje y el
// enlace están copiados de valores.md o codificados a mano.
import { listaDeCompras } from '../mensajes/textos';
import { enlaceDeWhatsapp } from '../mensajes/whatsapp';
import { EL_22 } from './tests/apoyo';

const DOS = ['Arroz Costeño 1 kg', 'Gaseosa 500 ml'];
const CABEZA = 'Bodega Rosita\nLista de compras · 22 de diciembre de 2026\n\n';
const numerados = (cuantos: number) =>
  Array.from({ length: cuantos }, (_, i) => `Cosa ${i + 1}`);

it('CA-11 · el mensaje de valores.md, letra por letra', () => {
  expect(listaDeCompras('Bodega Rosita', EL_22, DOS)).toBe(
    `${CABEZA}- Arroz Costeño 1 kg\n- Gaseosa 500 ml`,
  );
});

it('CA-11 · el enlace de valores.md, sin celular', () => {
  expect(enlaceDeWhatsapp(null, listaDeCompras('Bodega Rosita', EL_22, DOS))).toBe(
    'https://wa.me/?text=Bodega%20Rosita%0ALista%20de%20compras%20%C2%B7%2022%20de%20diciembre%20de%202026%0A%0A-%20Arroz%20Coste%C3%B1o%201%20kg%0A-%20Gaseosa%20500%20ml',
  );
});

it('CA-11 · los nombres con &, #, +, % o tildes llegan enteros y no parten el enlace', () => {
  const nombres = ['Jabón & lejía', 'Foco #100', 'Pilas AA 2+1', 'Piña 100% néctar'];
  const enlace = enlaceDeWhatsapp(null, listaDeCompras('Bodega Rosita', EL_22, nombres));
  expect(enlace.split('?text=')[1]).toBe(
    'Bodega%20Rosita%0ALista%20de%20compras%20%C2%B7%2022%20de%20diciembre%20de%202026%0A%0A' +
      '-%20Jab%C3%B3n%20%26%20lej%C3%ADa%0A-%20Foco%20%23100%0A-%20Pilas%20AA%202%2B1%0A' +
      '-%20Pi%C3%B1a%20100%25%20n%C3%A9ctar',
  );
  expect(enlace.match(/[?&#+]/g)).toEqual(['?']);
});

it.each([
  [99, 99, null],
  [100, 100, null],
  [101, 100, 'y 1 más'],
  [120, 100, 'y 20 más'],
  [350, 100, 'y 250 más'],
])('CA-11 · con %i van %i renglones', (cuantos, van, ultimo) => {
  const renglones = listaDeCompras('Bodega Rosita', EL_22, numerados(cuantos)).split('\n');
  const esperados = [...numerados(van).map((n) => `- ${n}`), ...(ultimo ? [ultimo] : [])];
  expect(renglones.slice(3)).toEqual(esperados);
});
