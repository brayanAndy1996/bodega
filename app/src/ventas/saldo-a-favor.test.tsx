// El saldo a favor en «Cobrar» (07d), su hoja (07e), «Venta lista» (08g) y «Fiados» (14c) (spec 011,
// CA-27; contrato/valores.md, «Textos con saldo a favor»). En «Cuenta», en
// `clientes/cuenta-pagada.test.tsx`.
import tokens from '../../../docs/diseno/tokens.json';
import { avanzar, conEspacioComun, escribir, prepararCelular } from '../acceso/tests/apoyo';
import { ANGEL, CARMEN, JULIO, LUCIA } from '../clientes/tests/clientes';
import {
  abrirEn,
  BUSCAR_CLIENTE,
  elegidos,
  FIADO,
  medidasDeSiempre,
  persona,
  quienes,
  TEXTO_010,
} from '../clientes/tests/pantallas';
import { TEXTO_011 as T } from '../clientes/tests/pantallas-pagos';
import { cerrarApp } from '../productos/tests/catalogo';
import { colorDe, enRojo, nombreLeido } from '../productos/tests/stock';
import { dice, diceEnOrden, noDice } from './tests/anular';
import {
  abrirInicio,
  botones,
  elegir,
  fila,
  HOY,
  irACobrar,
  opcion,
  pulsar,
  seLee,
  venderDeTodo,
} from './tests/pantallas';
import { irA, TIENDA_POR_KILO } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
});
afterEach(async () => {
  medidasDeSiempre();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

/** Le quedaron S/ 10.00 a favor, y es a quien se le fió hace menos. */
const A_FAVOR = { ...LUCIA, deuda: -1000, ultima_vez: HOY };
const CLIENTES = [A_FAVOR, CARMEN, JULIO, ANGEL];
const nuncaBajoCero = () => noDice('S/ -', 'S/ −', '-10.00', '−10.00', '-3.00', '−3.00');

/** Una venta de ese monto en «Cobrar», con «Fiado». */
async function fiando(total: number) {
  servidor.clientes = CLIENTES;
  const app = await abrirInicio(servidor, TIENDA_POR_KILO);
  await venderDeTodo(['otro', total]);
  await irACobrar();
  await elegir(FIADO);
  return app;
}

const CON_OTRO_FIADO: [number, string, string, string, number][] = [
  [1200, '12.00', 'Con esta deberá S/ 2.00', 'Ahora debe S/ 2.00', 200],
  [1000, '10.00', 'Con esta queda en cero', T.yaNoDebe, 0],
  [700, '7.00', 'Le quedarán S/ 3.00 a favor', 'Tiene S/ 3.00 a favor', -300],
];

describe('CO-07 · «Cobrar» y «Venta registrada»', () => {
  it.each(CON_OTRO_FIADO)('de %i: antes y después de fiarle', async (total, soles, antes, despues, queda) => {
    await fiando(total);
    dice('Tiene a favor S/ 10.00', 'Ya debe S/ 12.50');
    noDice('Sin deuda', antes);
    await elegir(persona('Lucía Peña'));
    expect(elegidos()).toEqual(['Lucía Peña']);
    diceEnOrden('Lucía Peña', 'Tiene a favor S/ 10.00', antes);
    // El lector de pantalla también lo dice.
    const leida = nombreLeido(await opcion(persona('Lucía Peña')));
    expect(leida).toContain('Tiene a favor S/ 10.00');
    expect(leida).toContain(antes);
    nuncaBajoCero();
    await pulsar(`Fiar S/ ${soles} a Lucía Peña`);
    await seLee('Venta registrada');
    dice('Le fiaste a Lucía Peña', despues);
    for (const otro of CON_OTRO_FIADO.map(([, , , texto]) => texto)) {
      if (otro !== despues) noDice(otro);
    }
    nuncaBajoCero();
    noDice('S/ 0.00');
    await avanzar(1000);
    dice(despues);
    expect(servidor.cliente(LUCIA.id).deuda).toBe(queda);
  });

  it('si queda debiendo, el monto va en su fila', async () => {
    await fiando(1200);
    await elegir(persona('Lucía Peña'));
    await pulsar('Fiar S/ 12.00 a Lucía Peña');
    await seLee('Venta registrada');
    expect(fila('Ahora debe', 'S/ 2.00')).toEqual(['Ahora debe', 'S/ 2.00']);
  });

  it('va en verde, y nadie viene elegido', async () => {
    await fiando(700);
    expect(colorDe(/^Tiene a favor/)).toBe(tokens.color.verde);
    expect(elegidos()).toEqual([]);
  });

  it('07e · en la hoja de buscar, igual', async () => {
    await fiando(700);
    await pulsar(TEXTO_010.buscarOtro);
    await escribir(BUSCAR_CLIENTE, 'lucia');
    await avanzar(300);
    expect(quienes()).toEqual(['Lucía Peña']);
    dice('Tiene a favor S/ 10.00');
    expect(nombreLeido(await opcion(persona('Lucía Peña')))).toContain('Tiene a favor S/ 10.00');
    noDice('Sin deuda');
    nuncaBajoCero();
  });
});

describe('14c · «Fiados»', () => {
  it('va con los que no deben, en verde, y «Te deben» no lo resta', async () => {
    await abrirEn(servidor, '/fiados', CLIENTES);
    // 12.50 y 8.50.
    diceEnOrden('Te deben en total', 'S/ 21.00', '2 clientes te deben');
    diceEnOrden('Sra. Carmen', 'S/ 12.50', 'Don Julio del 302', 'S/ 8.50', 'Lucía Peña', 'Tiene a favor', 'S/ 10.00');
    expect(quienes().slice(0, 2)).toEqual(['Sra. Carmen', 'Don Julio del 302']);
    expect(colorDe('S/ 10.00')).toBe(tokens.color.verde);
    expect(enRojo().map(conEspacioComun)).toEqual(['S/ 12.50', 'S/ 8.50']);
    const suya = botones(persona('Lucía Peña')).map(nombreLeido);
    expect(suya).toEqual([expect.stringMatching(/tiene a favor.*S\/ 10\.00/i)]);
    expect(suya[0]).not.toMatch(/debe|al día/i);
    nuncaBajoCero();
  });

  it('si todos están a favor o al día, nadie te debe', async () => {
    await abrirEn(servidor, '/fiados', [A_FAVOR, ANGEL]);
    dice('Nadie te debe.', 'Tiene a favor');
    nuncaBajoCero();
  });

  it('sigue en la lista aunque haya mucha gente al día, y se le busca', async () => {
    await abrirEn(servidor, '/fiados', CLIENTES);
    await escribir(BUSCAR_CLIENTE, 'lucia');
    await avanzar(300);
    expect(quienes()).toEqual(['Lucía Peña']);
    dice('Tiene a favor', 'S/ 21.00');
  });
});
