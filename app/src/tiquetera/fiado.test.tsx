// Imprimir un fiado desde sus pantallas (spec 010, CA-30 y CA-31; plan.md, «Pantallas»: 08e y 26b).
// El papel puede quedar en el mostrador: no dice a quién se le fió ni cuánto debe.
import { avanzar, conEspacioComun } from '../acceso/tests/apoyo';
import { CARMEN, CLIENTES } from '../clientes/tests/clientes';
import { fiandoCo01, persona } from '../clientes/tests/pantallas';
import { dice, nombresEnOrden } from '../ventas/tests/anular';
import { yaVendida } from '../ventas/tests/hechas';
import { boton, elegir, HOY, pulsar, seLee } from '../ventas/tests/pantallas';
import { CO_01_COMPLETO, fiadoA } from '../ventas/tests/ventas';
import {
  abrirRuta,
  dejarElegida,
  PAPEL_CO_01,
  papel,
  preparar,
  terminar,
  type Todo,
} from './tests/pantallas';
import { muchoDespues } from './tests/tiquetera';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);
jest.mock('expo', () =>
  jest.requireActual<typeof import('./tests/expo')>('./tests/expo').expoConTiquetera(),
);

let todo: Todo;
beforeEach(() => {
  todo = preparar();
  todo.servidor.clientes = CLIENTES;
});
afterEach(async () => {
  expect(todo.servidor.violaciones).toEqual([]);
  await terminar(todo);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

/** El de CO-01 en efectivo, con un renglón en lugar de los dos del pago. */
const PAPEL_FIADO = [
  ...PAPEL_CO_01.slice(0, 9),
  'Fiado. Queda por pagar.',
  ...PAPEL_CO_01.slice(11),
];
const sinNadaDeElla = () => {
  const escrito = conEspacioComun(papel(todo.bluetooth).join('\n'));
  expect(escrito).not.toMatch(/Carmen|29\.50|12\.50|987/);
};

async function fiarle() {
  await fiandoCo01(todo.servidor);
  await elegir(persona('Sra. Carmen'));
  await pulsar('Fiar S/ 17.00 a Sra. Carmen');
  await seLee('Venta registrada');
}

it('desde «Venta lista»: los botones de 08e sin «Anular venta», y su papel', async () => {
  await dejarElegida();
  await fiarle();
  await boton('Imprimir');
  expect(nombresEnOrden()).toEqual(['Nueva venta', 'Imprimir', 'Ir al inicio']);
  await pulsar('Imprimir');
  await avanzar(3000);
  expect(papel(todo.bluetooth)).toEqual(PAPEL_FIADO);
  sinNadaDeElla();
  dice('Le fiaste a Sra. Carmen');
});

it('con «siempre» sale solo, una vez', async () => {
  await dejarElegida({ siempre: true });
  await fiarle();
  await muchoDespues();
  expect(todo.bluetooth.envios).toHaveLength(1);
  expect(papel(todo.bluetooth)).toEqual(PAPEL_FIADO);
});

it('desde «Venta», más tarde', async () => {
  await dejarElegida();
  const id = yaVendida(todo.servidor, 1, 1700, CO_01_COMPLETO, { pago: fiadoA(CARMEN), hora: HOY });
  await abrirRuta(todo.servidor, `/ventas/${id}`);
  await seLee('Fiaste');
  await pulsar('Imprimir');
  await avanzar(3000);
  expect(papel(todo.bluetooth)).toEqual(PAPEL_FIADO);
  sinNadaDeElla();
});
