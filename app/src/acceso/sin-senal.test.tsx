// 18c Ajustes sin señal y con ventas por enviar (spec 007, CA-5, CA-8 y CA-16), y «Salir» cuando
// el servidor cierra la sesión a mitad del envío (CA-26).
import { screen } from 'expo-router/testing-library';

import { filasDeCola } from '../ventas/tests/archivos';
import {
  botones,
  leido,
  pulsar,
  seLee,
  venta,
  ventaTrabada,
  vender,
} from '../ventas/tests/pantallas';
import {
  anotada,
  apagado,
  conSenal,
  HORA,
  noAceptada,
  sinSenal,
  TEXTO_007 as T,
  tresVentas,
  ventaGuardada,
} from '../ventas/tests/sin-senal';
import { GASEOSA, LECHE, PAN, sueltas } from '../ventas/tests/ventas';
import {
  avanzar,
  cambiarEstado,
  error,
  fallas,
  llenarIngreso,
  MENSAJE,
  prepararCelular,
  tocable,
  tocar,
} from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

const HOY = Date.parse('2026-12-22T15:42:00Z');
const NUBE = 'Tus datos están guardados en internet';

async function aAjustes() {
  await pulsar('Ajustes');
  await tocable('Salir');
  await avanzar(1000);
}

describe('CA-16 · «Salir» sin señal', () => {
  it('apagado, con el motivo en su segunda línea; tocarlo no hace nada', async () => {
    await sinSenal(servidor, HOY);
    await aAjustes();
    await seLee('Salir', T.necesitaSalir);
    expect(leido()).not.toContain('Para volver necesitas');
    expect(apagado('Salir')).toBe(true);
    await pulsar('Salir');
    expect(servidor.de('salir')).toEqual([]);
  });

  it('si la señal se fue con la app abierta, también al entrar', async () => {
    await conSenal(servidor, HOY);
    servidor.cortado = true;
    await aAjustes();
    await seLee(T.necesitaSalir);
    expect(apagado('Salir')).toBe(true);
  });

  it('al volver la señal se enciende solo', async () => {
    await sinSenal(servidor, HOY);
    await aAjustes();
    expect(apagado('Salir')).toBe(true);
    servidor.cortado = false;
    await avanzar(31_000);
    expect(apagado('Salir')).toBe(false);
    await seLee('Para volver necesitas tu celular y tu PIN');
    await pulsar('Salir');
    await tocable('Empezar');
  });

  it('con internet, como siempre', async () => {
    await conSenal(servidor, HOY);
    await aAjustes();
    expect(apagado('Salir')).toBe(false);
    expect(leido()).not.toContain(T.necesitaSalir);
  });
});

describe('CA-8 · la tarjeta de la nube con ventas por enviar', () => {
  it('sin internet: cuántas faltan y que no se borre la app; abre la lista', async () => {
    const app = await sinSenal(servidor, HOY, { cola: tresVentas(HOY) });
    await aAjustes();
    await seLee('Faltan enviar 3 ventas', T.loDemas);
    expect(leido()).not.toContain(NUBE);
    await pulsar(/Faltan enviar 3 ventas/);
    expect(app.getPathname()).toBe('/por-enviar');
  });

  it('sin nada por enviar no lo dice', async () => {
    await sinSenal(servidor, HOY);
    await aAjustes();
    await seLee(NUBE);
    expect(leido()).not.toMatch(/Faltan? enviar|No borres/);
  });

  it('con internet y una recién hecha, todavía la nube de siempre', async () => {
    servidor.responder('vender', ...Array.from({ length: 20 }, () => 'sin_conexion' as const));
    const cola = [ventaGuardada(1, 300, [[GASEOSA, 1]], { hora: HOY - 10_000 })];
    await conSenal(servidor, HOY, { cola });
    await aAjustes();
    await seLee(NUBE);
    expect(leido()).not.toContain('Falta enviar');
  });

  it('al avisar que falta enviar una recién hecha, la tarjeta no dice lo contrario', async () => {
    await conSenal(servidor, HOY);
    await ventaTrabada(servidor, [GASEOSA, 1]);
    await aAjustes();
    await seLee(NUBE);
    await pulsar('Salir');
    await avanzar(4000);
    await seLee('Hay ventas que todavía no se enviaron.', 'Falta enviar 1 venta');
    expect(leido()).not.toContain(NUBE);
  });

  it('con internet y una de hace un minuto, sí', async () => {
    servidor.responder('vender', ...Array.from({ length: 20 }, () => 'sin_conexion' as const));
    const cola = [ventaGuardada(1, 300, [[GASEOSA, 1]], { hora: HOY - HORA })];
    await conSenal(servidor, HOY, { cola });
    await aAjustes();
    await seLee('Falta enviar 1 venta', 'No borres la app ni sus datos');
  });
});

describe('CA-5 y CA-7 · la fila de las que no entraron', () => {
  it('cuenta las anotadas y las que no, y abre la lista', async () => {
    const otra = ventaGuardada(2, 1800, [[PAN, 60]], { hora: HOY - HORA, rechazo: 'No.' });
    const app = await conSenal(servidor, HOY, { cola: [anotada(1, HOY), otra] });
    await aAjustes();
    await seLee(T.noEntraron, '2 ventas · S/ 30.00');
    await pulsar(/Ventas que no entraron a tus cuentas/);
    expect(app.getPathname()).toBe('/por-enviar');
  });

  it('con una anotada sigue ahí', async () => {
    await conSenal(servidor, HOY, { cola: [anotada(1, HOY)] });
    await aAjustes();
    await seLee(T.noEntraron, '1 venta · S/ 12.00', NUBE);
  });

  it('sin ninguna, no sale', async () => {
    await conSenal(servidor, HOY);
    await aAjustes();
    expect(leido()).not.toContain(T.noEntraron);
  });

  it('una sin anotar, también sin señal', async () => {
    await sinSenal(servidor, HOY, { cola: [noAceptada(1, HOY)] });
    await aAjustes();
    await seLee(T.noEntraron, '1 venta · S/ 12.00');
  });
});

describe('CA-26 · «Salir» y la sesión ya cerrada por una venta', () => {
  const AVISO =
    'Hay ventas que todavía no se enviaron. Si sales, se enviarán solas cuando haya internet. No borres la app. Toca «Salir» otra vez para salir.';
  const cerrada = error(401, 'sesion_cerrada', MENSAJE.sesionCerrada);

  /** Una venta que no puede entrar y otra a medias; luego, «Ajustes». */
  async function conVentaAMedias() {
    await conSenal(servidor, HOY);
    const id = await ventaTrabada(servidor, [GASEOSA, 2]);
    await vender([PAN, 3]);
    await aAjustes();
    return id;
  }

  /** La app vuelve a la vista: intenta enviar, y el servidor contesta que la sesión ya no está. */
  async function laVentaRecibeSesionCerrada() {
    const antes = servidor.de('vender').length;
    servidor.responder('vender', cerrada);
    await cambiarEstado('background');
    await cambiarEstado('active');
    await avanzar(1000);
    expect(servidor.de('vender').length).toBeGreaterThan(antes);
  }

  async function volverAEntrar() {
    if (botones('Ya tengo cuenta').length) await pulsar('Ya tengo cuenta');
    await llenarIngreso();
    await tocar('Ingresar');
    await avanzar(1000);
    await tocable('Ajustes');
  }

  it.each([
    ['«sesion_cerrada»', cerrada],
    ['un 204', { status: 204 }],
  ])('si «Salir» contesta %s después, la venta a medias se borra y la cola queda', async (_, respuesta) => {
    const id = await conVentaAMedias();
    await pulsar('Salir');
    await avanzar(3000);
    await seLee(AVISO);
    const soltar = servidor.retener('salir');
    await pulsar('Salir');
    await laVentaRecibeSesionCerrada();
    soltar(respuesta);
    await avanzar(2000);
    expect(filasDeCola().map((f) => f.id)).toEqual([id]);
    servidor.trabadas.delete(id);
    await volverAEntrar();
    expect(botones(/^Ver venta(?!s)/)).toEqual([]);
    expect(venta().lineas).toEqual([]);
    expect(servidor.ventas().map((v) => v.id)).toEqual([id]);
  });

  it('si la venta la recibe durante el primer toque, también', async () => {
    const id = await conVentaAMedias();
    servidor.responder('vender', cerrada);
    await pulsar('Salir');
    await avanzar(4000);
    expect(leido()).not.toContain(AVISO);
    expect(filasDeCola().map((f) => f.id)).toEqual([id]);
    servidor.trabadas.delete(id);
    await volverAEntrar();
    expect(venta().lineas).toEqual([]);
    expect(servidor.ventas().map((v) => v.id)).toEqual([id]);
  });

  it.each([
    ['un 204', { status: 204 }],
    ['«sesion_cerrada»', cerrada],
    ['nada: se cortó', 'sin_conexion' as const],
  ])('si contesta %s cuando la persona ya entró otra vez, su venta nueva no se toca', async (_, respuesta) => {
    const id = await conVentaAMedias();
    await pulsar('Salir');
    await avanzar(3000);
    await seLee(AVISO);
    const soltar = servidor.retener('salir');
    await pulsar('Salir');
    await laVentaRecibeSesionCerrada();
    servidor.trabadas.delete(id);
    await volverAEntrar();
    const habia = venta().lineas.length;
    await vender([LECHE, 2]);
    soltar(respuesta);
    await avanzar(1000);
    expect(venta().lineas).toHaveLength(habia + 1);
    await tocable('Ajustes');
  });

  it('si el celular no puede leer su almacén, avisa de lo que falta enviar y no borra nada', async () => {
    await conVentaAMedias();
    fallas.leer.add('sesion');
    await pulsar('Salir');
    await avanzar(4000);
    fallas.leer.clear();
    await seLee(AVISO);
    expect(venta().lineas).toHaveLength(1);
    expect(servidor.de('salir')).toEqual([]);
  });

  it('si no se tocó «Salir», la venta a medias sigue', async () => {
    const id = await conVentaAMedias();
    await laVentaRecibeSesionCerrada();
    await avanzar(1000);
    await screen.findByText(MENSAJE.sesionCerrada);
    expect(filasDeCola().map((f) => f.id)).toEqual([id]);
    await volverAEntrar();
    expect(sueltas(venta().lineas).map((l) => [l.nombre, l.cantidad])).toEqual([[PAN.nombre, 3]]);
  });

  it('tocar «Salir» una vez y quedarse tampoco la borra cuando después se cierra la sesión', async () => {
    await conVentaAMedias();
    await pulsar('Salir');
    await avanzar(3000);
    await seLee(AVISO);
    await pulsar('Volver');
    await laVentaRecibeSesionCerrada();
    await avanzar(1000);
    await screen.findByText(MENSAJE.sesionCerrada);
    await volverAEntrar();
    expect(sueltas(venta().lineas).map((l) => [l.nombre, l.cantidad])).toEqual([[PAN.nombre, 3]]);
  });
});

describe('CA-16 · abrir Ajustes por un enlace sin señal', () => {
  it('«Salir» apagado', async () => {
    await sinSenal(servidor, HOY, {}, '/ajustes');
    await tocable('Salir');
    expect(apagado('Salir')).toBe(true);
  });
});
