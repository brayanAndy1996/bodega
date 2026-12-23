// El aviso de stock por kilo (spec 008, CA-20; contrato/valores.md, «Sin stock»). `avisoDeStock`
// recibe el producto y todo lo que se lleva; dónde y cuántas veces sale lo prueban las pantallas.
import { AVISO_DE_STOCK_POR_KILO } from '../tests/valores-kilo';
import { AVISO_DE_STOCK } from '../tests/valores-venta';
import { avisoDeStock } from './textos';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

it.each(AVISO_DE_STOCK_POR_KILO)(
  'CA-20 · $stock g (contado: $contado) y se llevan $lleva: $aviso',
  ({ stock, contado, lleva, aviso }) => {
    const producto = { stock, contado, se_vende_por: 'kilo' as const };
    const gramos = lleva.reduce((suma, g) => suma + g, 0);
    expect(avisoDeStock(producto, gramos)).toBe(aviso);
  },
);

it.each(AVISO_DE_STOCK)(
  'por unidad sigue igual: $stock (contado: $contado) y se llevan $lleva: $aviso',
  ({ stock, contado, lleva, aviso }) => {
    const producto = { stock, contado, se_vende_por: 'unidad' as const };
    expect(avisoDeStock(producto, lleva)).toBe(aviso);
  },
);
