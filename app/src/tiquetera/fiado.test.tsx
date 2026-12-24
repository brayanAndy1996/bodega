// Imprimir un fiado desde sus pantallas (spec 010, CA-30 y CA-31; spec 011, CA-28 y CA-29; docs/diseno
// 08g y 26d).
// El papel puede quedar en el mostrador: no dice a quién se le fió ni cuánto debe.
import { avanzar, conEspacioComun } from '../acceso/tests/apoyo';
import { CARMEN, CLIENTES } from '../clientes/tests/clientes';
import { escondidos, fiandoCo01, medidasDeSiempre, persona } from '../clientes/tests/pantallas';
import { cumpleLosLimites, elTexto, tapados } from '../clientes/tests/pantallas-pagos';
import { dice, nombresEnOrden } from '../ventas/tests/anular';
import { yaVendida } from '../ventas/tests/hechas';
import { boton, elegir, HOY, pulsar, seLee } from '../ventas/tests/pantallas';
import { CO_01_COMPLETO, fiadoA } from '../ventas/tests/ventas';
import {
  abrirRuta,
  dejarElegida,
  medidaDe,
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
  medidasDeSiempre();
  expect(todo.servidor.violaciones).toEqual([]);
  await terminar(todo);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

/** El de CO-01 en efectivo, con un renglón en lugar de los dos del pago. */
const PAPEL_FIADO = [
  ...PAPEL_CO_01.slice(0, 9),
  'Fiado. Anotado en su cuenta.',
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

it('desde «Venta lista»: los botones de 08e con «Anular venta», y su papel', async () => {
  await dejarElegida();
  await fiarle();
  await boton('Imprimir');
  // 012: entra el detalle por WhatsApp.
  expect(nombresEnOrden()).toEqual([
    'Nueva venta', 'Enviar detalle por WhatsApp', 'Imprimir', 'Ir al inicio', 'Anular venta',
  ]);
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

it('anulado desde «Venta»: el papel dice «Fiado.» y que está anulada, nunca a quién', async () => {
  await dejarElegida();
  const id = yaVendida(todo.servidor, 1, 1700, CO_01_COMPLETO, { pago: fiadoA(CARMEN), hora: HOY });
  await abrirRuta(todo.servidor, `/ventas/${id}`);
  await seLee('Fiaste');
  expect(nombresEnOrden().slice(-2)).toEqual(['Imprimir', 'Anular venta']);
  await pulsar('Anular venta');
  await avanzar(700);
  await pulsar('Sí, anular');
  await seLee('Venta anulada');
  expect(nombresEnOrden().slice(-2)).toEqual(['Listo', 'Imprimir']);
  await pulsar('Imprimir');
  await avanzar(3000);
  const renglones = papel(todo.bluetooth);
  expect(renglones.map((renglon) => renglon.trim())).toContain('VENTA ANULADA  [negrita]');
  expect(renglones).toContain('Fiado.');
  expect(renglones.join()).not.toMatch(/Anotado en su cuenta|Queda por pagar|Gracias/);
  sinNadaDeElla();
});

it('a 360 × 640, con tiquetera y sin internet, se ven los tres datos y todos los botones', async () => {
  medidaDe(360, 640);
  await dejarElegida();
  await fiandoCo01(todo.servidor);
  await elegir(persona('Sra. Carmen'));
  todo.servidor.cortado = true;
  await pulsar('Fiar S/ 17.00 a Sra. Carmen');
  await avanzar(3500);
  // 012: una sola línea para WhatsApp y «Anular venta», que también tiene que verse.
  await seLee('Guardada en tu celular', 'WhatsApp y anular necesitan internet');
  const mirar = [
    ...(await Promise.all(
      [/^Le fiaste a/, /^Guardada en tu celular/, '4 productos', 'Ahora debe', 'Hora', 'WhatsApp y anular necesitan internet'].map((texto) => elTexto(texto)),
    )),
    ...(await Promise.all(['Nueva venta', 'Enviar detalle por WhatsApp', 'Imprimir', 'Ir al inicio', 'Anular venta'].map(boton))),
  ];
  expect(escondidos(...mirar)).toEqual([]);
  expect(tapados(...mirar)).toEqual([]);
  cumpleLosLimites();
});
