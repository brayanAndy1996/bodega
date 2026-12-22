// Cómo se dice el stock (spec 005, CA-19 y CA-25; contrato/valores.md, «Cómo se dice» y «Sin
// contar»; spec 006, CA-34: primero se mira si está contado). Dónde va cada texto y su color se
// prueban en las pantallas.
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
  ['vender 2 sin contar', -2, false, 'Sin contar'],
  ['vender 2 ya contado en 0', -2, true, 'Faltan registrar 2'],
  ['anular esa venta', 0, false, 'Sin contar'],
  ['contar 10', 10, true, 'Quedan 10'],
  ['venderlos todos', 0, true, 'Agotado'],
])('CA-25 · %s: %i (contado: %s) dice «%s»', (_, stock, contado, texto) => {
  expect(textoDeStock({ stock, contado, se_vende_por: 'unidad' }).texto).toBe(texto);
});

it.each([0, 3, 500, -1, -2, -14, -500, -1000, -99999])(
  'CA-19 y CA-34 (006) · %i sin contar dice «Sin contar», en gris, por unidad y por kilo',
  (stock) => {
    for (const se_vende_por of ['unidad', 'kilo'] as const) {
      expect(textoDeStock({ stock, contado: false, se_vende_por })).toEqual({
        texto: 'Sin contar',
        tono: 'gris',
      });
    }
  },
);
