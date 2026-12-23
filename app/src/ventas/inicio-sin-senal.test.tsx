// 02c Inicio (spec 007, CA-1, CA-4, CA-5 y CA-9; plan.md, «Inicio»): una sola nota de conexión, la
// primera que se cumpla de su tabla, y la de las no aceptadas.
import { act, screen } from 'expo-router/testing-library';

import { avanzar, prepararCelular } from '../acceso/tests/apoyo';
import {
  abrirInicio,
  agregar,
  botones,
  leido,
  lineas,
  pulsar,
  seLee,
  vender,
} from './tests/pantallas';
import {
  A_LAS_48,
  anotada,
  colaDe,
  conSenal,
  DOS_DIAS,
  idDeVenta,
  LISTA,
  LUNES,
  noAceptada,
  notasDeConexion,
  sinSenal,
  TEXTO_007 as T,
  tresVentas,
  ventaGuardada,
  vuelveLaSenal,
} from './tests/sin-senal';
import { GASEOSA, laVenta, TARJETA } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

/** El martes 22 a las 10:42 a. m. en Lima: el día siguiente al último contacto. */
const HOY = Date.parse('2026-12-22T15:42:00Z');
const SIN_SENAL_AL_VENDER = () => Array.from({ length: 200 }, () => 'sin_conexion' as const);

/** Confirma una venta sin pasar por «Cobrar». */
async function confirmarYa() {
  await act(() => void laVenta().confirmar({ medio: 'yape_plin' }));
  await avanzar(300);
}

const PENDIENTES = /enviar \d+ venta/;

describe('CA-1 · cuántas faltan', () => {
  it('sin internet dice «Faltan enviar 3 ventas», y tocarlo abre la lista', async () => {
    const app = await sinSenal(servidor, HOY, { cola: tresVentas(HOY) });
    await seLee(T.seguir, 'Faltan enviar 3 ventas.');
    expect(leido()).not.toContain('las ventas se guardan');
    expect(notasDeConexion()).toBe(1);
    await pulsar(/Faltan enviar 3 ventas/);
    expect(app.getPathname()).toBe('/por-enviar');
    await seLee('S/ 45.50');
  });

  it('sin internet y sin nada por enviar, la nota de siempre, que no se toca', async () => {
    await sinSenal(servidor, HOY);
    await seLee(T.sinVentas);
    expect(notasDeConexion()).toBe(1);
    expect(botones(/Sin internet/)).toEqual([]);
    expect(leido()).not.toMatch(PENDIENTES);
  });

  it('con internet, una venta que entra enseguida no muestra nada', async () => {
    await conSenal(servidor, HOY);
    servidor.retener('vender');
    await vender([GASEOSA, 1]);
    await confirmarYa();
    await avanzar(5000);
    expect(leido()).not.toMatch(PENDIENTES);
    expect(leido()).not.toContain('Falta enviar');
    expect(notasDeConexion()).toBe(0);
  });

  const esperando = (edad: number) => [
    ventaGuardada(1, 300, [[GASEOSA, 1]], { hora: HOY - edad }),
  ];

  it('con internet, a los 59 segundos no avisa', async () => {
    servidor.responder('vender', ...SIN_SENAL_AL_VENDER());
    // La app queda abierta medio segundo después de `HOY`.
    await conSenal(servidor, HOY, { cola: esperando(57_000) });
    await avanzar(500);
    expect(notasDeConexion()).toBe(0);
    expect(leido()).not.toContain('Falta enviar');
  });

  it('a los 60 segundos sí, y que se deje la app abierta; tocarlo abre la lista', async () => {
    servidor.responder('vender', ...SIN_SENAL_AL_VENDER());
    const app = await conSenal(servidor, HOY, { cola: esperando(60_000) });
    await seLee('Falta enviar 1 venta. Deja la app abierta hasta que terminen.');
    expect(notasDeConexion()).toBe(1);
    expect(leido()).not.toContain('Sin internet');
    await pulsar(/Falta enviar 1 venta/);
    expect(app.getPathname()).toBe('/por-enviar');
  });

  it('el aviso sale solo, sin tocar nada, al cumplirse el minuto', async () => {
    servidor.responder('vender', ...SIN_SENAL_AL_VENDER());
    await conSenal(servidor, HOY);
    await vender([GASEOSA, 1]);
    await confirmarYa();
    await avanzar(50_000);
    expect(leido()).not.toContain('Falta enviar');
    // Hasta 30 segundos después del minuto: lo que tarda la app en volver a mirar.
    await avanzar(41_000);
    await seLee('Falta enviar 1 venta. Deja la app abierta hasta que terminen.');
  });

  it('cuenta la más antigua, y suma también la de ahora', async () => {
    servidor.responder('vender', ...SIN_SENAL_AL_VENDER());
    const cola = [...esperando(120_000), ventaGuardada(2, 300, [[GASEOSA, 1]], { hora: HOY })];
    await conSenal(servidor, HOY, { cola });
    await seLee('Faltan enviar 2 ventas. Deja la app abierta hasta que terminen.');
  });

  it('con 120 lo dice con su número', async () => {
    servidor.responder('vender', ...SIN_SENAL_AL_VENDER());
    await conSenal(servidor, HOY, { cola: colaDe(120, GASEOSA, HOY) });
    await seLee('Faltan enviar 120 ventas. Deja la app abierta hasta que terminen.');
    expect(notasDeConexion()).toBe(1);
  });

  it('al enviarse la última, el aviso se quita solo', async () => {
    await sinSenal(servidor, HOY, { cola: tresVentas(HOY) });
    await seLee('Faltan enviar 3 ventas');
    await vuelveLaSenal(servidor);
    expect(notasDeConexion()).toBe(0);
    expect(leido()).not.toMatch(PENDIENTES);
    expect(servidor.ventas()).toHaveLength(3);
  });
});

describe('CA-4 · todas trabadas', () => {
  it('con internet dice que la app sigue probando, no que se espere', async () => {
    servidor.trabadas.add(idDeVenta(1));
    const cola = [ventaGuardada(1, 300, [[GASEOSA, 1]], { hora: HOY - 90_000 })];
    const app = await conSenal(servidor, HOY, { cola });
    await seLee('Falta enviar 1 venta. La app sigue probando.');
    expect(leido()).not.toContain('Deja la app abierta');
    expect(notasDeConexion()).toBe(1);
    await pulsar(/La app sigue probando/);
    expect(app.getPathname()).toBe('/por-enviar');
  });

  it('si alguna no está trabada, pide dejar la app abierta', async () => {
    servidor.trabadas.add(idDeVenta(1));
    servidor.responder('vender', 'normal', ...SIN_SENAL_AL_VENDER());
    const cola = [
      ventaGuardada(1, 300, [[GASEOSA, 1]], { hora: HOY - 90_000 }),
      ventaGuardada(2, 300, [[GASEOSA, 1]], { hora: HOY - 80_000 }),
    ];
    await conSenal(servidor, HOY, { cola });
    await seLee('Faltan enviar 2 ventas. Deja la app abierta hasta que terminen.');
    expect(leido()).not.toContain('La app sigue probando');
  });
});

describe('CA-5 · el aviso de lo que no entró', () => {
  it('una: cuánto, y tocarlo abre la lista', async () => {
    const app = await conSenal(servidor, HOY, { cola: [noAceptada(1, HOY)] });
    await seLee('1 venta de S/ 12.00 no entró a tus cuentas. Toca para verla.');
    expect(leido()).not.toContain('no se pudo guardar en internet');
    expect(notasDeConexion()).toBe(0);
    await pulsar(/no entró a tus cuentas/);
    expect(app.getPathname()).toBe('/por-enviar');
  });

  it('cuenta solo las sin anotar', async () => {
    const otra = ventaGuardada(2, 1800, [[GASEOSA, 6]], {
      hora: HOY - 600_000,
      pago: TARJETA,
      rechazo: 'No.',
    });
    await conSenal(servidor, HOY, { cola: [noAceptada(1, HOY), otra, anotada(3, HOY)] });
    await seLee('2 ventas, S/ 30.00, no entraron a tus cuentas. Toca para verlas.');
  });

  it('con todas anotadas ya no avisa', async () => {
    await conSenal(servidor, HOY, { cola: [anotada(1, HOY)] });
    expect(leido()).not.toContain('tus cuentas');
    expect(botones(/tus cuentas/)).toEqual([]);
  });

  it('con una por enviar y otra no aceptada, la de conexión y la otra, sin mezclar', async () => {
    await sinSenal(servidor, HOY, {
      cola: [...tresVentas(HOY).slice(0, 1), noAceptada(4, HOY)],
    });
    await seLee(
      T.seguir,
      'Falta enviar 1 venta.',
      '1 venta de S/ 12.00 no entró a tus cuentas. Toca para verla.',
    );
    expect(notasDeConexion()).toBe(1);
  });
});

describe('CA-9 · los dos días', () => {
  const sinDias = () => expect(leido()).not.toContain('días sin internet');

  it('a las 47:59:59 nada', async () => {
    await sinSenal(servidor, A_LAS_48 - 3000);
    await seLee(T.sinVentas);
    sinDias();
  });

  it('a las 48:00:00 avisa «hasta mañana, 4:15 p. m.», y es la única nota', async () => {
    await sinSenal(servidor, A_LAS_48);
    await seLee(T.dosDias('mañana'));
    expect(leido()).not.toContain('Puedes seguir vendiendo');
    expect(notasDeConexion()).toBe(1);
    expect(botones(/días sin internet/)).toEqual([]);
  });

  it('antes de la medianoche dice «mañana», y desde ella «hoy»', async () => {
    // Las 11:59:30 p. m. del miércoles 23 en Lima.
    await sinSenal(servidor, Date.parse('2026-12-24T04:59:30Z'));
    await seLee(T.dosDias('mañana'));
    await avanzar(61_000);
    await seLee(T.dosDias('hoy'));
  });

  it('sale solo con la app abierta', async () => {
    await sinSenal(servidor, A_LAS_48 - 10_000);
    sinDias();
    await avanzar(41_000);
    await seLee(T.dosDias('mañana'));
  });

  it('con ventas por enviar gana a «Faltan enviar», y se toca', async () => {
    const app = await sinSenal(servidor, DOS_DIAS, {
      cola: tresVentas(DOS_DIAS),
    });
    await seLee(T.dosDias('mañana'));
    expect(notasDeConexion()).toBe(1);
    expect(leido()).not.toContain('Faltan enviar');
    await pulsar(/Llevas 2 días sin internet/);
    expect(app.getPathname()).toBe('/por-enviar');
  });

  it('con internet, abrirla dos días después no lo dice', async () => {
    await conSenal(servidor, DOS_DIAS);
    sinDias();
    await vender([GASEOSA, 1]);
  });

  it('a las 71:59:59 todavía se vende', async () => {
    await sinSenal(servidor, LUNES + 72 * 3_600_000 - 3000);
    await pulsar(agregar('Huevo'));
    expect(lineas()).toEqual([['Huevo', 1]]);
    expect(leido()).not.toContain(T.tituloDias);
  });

  it('al volver la señal se quita', async () => {
    await sinSenal(servidor, DOS_DIAS);
    await seLee(T.dosDias('mañana'));
    await vuelveLaSenal(servidor);
    sinDias();
    expect(notasDeConexion()).toBe(0);
    expect(screen.queryByText(T.tituloDias)).toBeNull();
  });
});

describe('plan.md · abrir la app desde cero', () => {
  it('sin fecha guardada no avisa nada de días: se cuenta desde ahora', async () => {
    await sinSenal(servidor, DOS_DIAS + 30 * 24 * 3_600_000, { conexion: null });
    await seLee(T.sinVentas);
    expect(leido()).not.toContain('días sin internet');
    expect(leido()).not.toContain(T.tituloDias);
  });

  it('con la tienda entera: «Ver venta» y la cuadrícula siguen igual sin señal', async () => {
    await abrirInicio(servidor, LISTA);
    servidor.cortado = true;
    await avanzar(31_000);
    await pulsar(agregar('Huevo'));
    expect(lineas()).toEqual([['Huevo', 1]]);
    expect(botones(/^Ver venta(?!s)/)).toHaveLength(1);
  });
});
