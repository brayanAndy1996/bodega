// CA-20 · El stock que se ve al anular (spec 009; contrato/valores.md, «En el celular»): sube en
// ese momento y no salta con la siguiente bajada. Lo que falta enviar se sigue restando.
import { avanzar, prepararCelular } from '../acceso/tests/apoyo';
import { correr } from '../productos/tests/catalogo';
import { abrirPantalla, seVe, stocksPintados, stocksVistos } from './tests/app';
import { AHORA, lasHechas, yaVendida } from './tests/hechas';
import {
  confirmada,
  irA,
  laVenta,
  LECHE,
  llevar,
  PAPA_3,
  type Pedida,
  por,
  terminar,
  TIENDA_POR_KILO,
  YAPE,
} from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(async () => {
  jest.useFakeTimers();
  irA(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  await abrirPantalla();
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

async function vender(...pedidas: Pedida[]) {
  await llevar(laVenta(), ...pedidas);
  return confirmada(laVenta(), YAPE);
}
const anular = async (id: string) => {
  await expect(terminar(lasHechas().anular(id))).resolves.toMatchObject({ estado: 'anulada' });
  await avanzar(61_000);
};

it('vuelve en el mismo instante, por unidad y por kilo, y no salta', async () => {
  const id = await vender([LECHE, 2], ['a', PAPA_3, por(200)]);
  await anular(id);
  expect(stocksVistos(LECHE)).toEqual([24, 22, 24]);
  expect(stocksPintados(PAPA_3)).toEqual([3000, 2429, 3000]);
});

it('lo que falta enviar se sigue restando', async () => {
  const id = await vender([LECHE, 2]);
  const soltar = servidor.retener('vender');
  await vender([LECHE, 5]);
  expect(seVe(LECHE)?.stock).toBe(17);
  await expect(terminar(lasHechas().anular(id))).resolves.toMatchObject({ estado: 'anulada' });
  expect(seVe(LECHE)?.stock).toBe(19);
  soltar('normal');
  await correr();
  await avanzar(61_000);
  expect(stocksVistos(LECHE)).toEqual([24, 22, 17, 19]);
});

it('la de otro celular también sube aquí, con lo que él vendió', async () => {
  const id = yaVendida(servidor, 1, 900, [[LECHE, 2]]);
  servidor.otroCelularVende(LECHE.id, 3);
  await anular(id);
  expect(stocksVistos(LECHE)).toEqual([24, 21]);
});
