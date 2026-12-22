// Cómo se dice el stock (spec 005, CA-19 y CA-25; contrato/valores.md, «Cómo se dice» y «Sin
// contar»). Dónde va cada texto y su color se prueban en las pantallas.
import { textoDeStock } from '.';
import { STOCKS } from '../tests/valores-stock';

it.each(STOCKS)(
  'CA-19 · $stock $forma (contado: $contado) dice «$lista»',
  ({ stock, contado, forma, lista, tono }) => {
    expect(textoDeStock({ stock, contado, se_vende_por: forma })).toEqual({ texto: lista, tono });
  },
);

it.each<[string, number, boolean, string]>([
  ['crear sin stock', 0, false, 'Sin contar'],
  ['crear con 0', 0, true, 'Agotado'],
  ['vender 2 sin contar', -2, false, 'Faltan registrar 2'],
  ['anular esa venta', 0, false, 'Sin contar'],
  ['contar 10', 10, true, 'Quedan 10'],
  ['venderlos todos', 0, true, 'Agotado'],
])('CA-25 · %s: %i (contado: %s) dice «%s»', (_, stock, contado, texto) => {
  expect(textoDeStock({ stock, contado, se_vende_por: 'unidad' }).texto).toBe(texto);
});

it('CA-19 · un 0 sin contar nunca sale en rojo ni dice «Agotado»', () => {
  for (const se_vende_por of ['unidad', 'kilo'] as const) {
    const dicho = textoDeStock({ stock: 0, contado: false, se_vende_por });
    expect(dicho.tono).toBe('gris');
    expect(dicho.texto).not.toMatch(/agotado/i);
  }
});
