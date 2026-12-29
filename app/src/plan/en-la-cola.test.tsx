// Lo que espera en la cola (spec 022, CA-6, CA-8, CA-9 y CA-17; contrato/valores.md, «Errores» y «Ventas que
// llegan»): el 429 `ventas_en_espera` y el 422 de más de 3 días. Ninguna venta se pierde.
import { avanzar, MENSAJE, prepararCelular } from '../acceso/tests/apoyo';
import { AL_DIA, VENCIDA } from '../acceso/tests/plan';
import { cerrarApp } from '../productos/tests/catalogo';
import { dice, noDice } from '../ventas/tests/anular';
import { colaDe, escribirVentasDeLa006, filasDeCola } from '../ventas/tests/archivos';
import { HOY, pulsar, reiniciar, seLee, venta } from '../ventas/tests/pantallas';
import { TEXTO_007 } from '../ventas/tests/sin-senal';
import { GASEOSA, irA } from '../ventas/tests/ventas';
import { abrir, enterarse } from './tests/apoyo';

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
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const COLA = () => colaDe(3, GASEOSA, HOY);
const IDS = COLA().map((v) => v.id);
const pendientes = () => venta().porEnviar.map((v) => v.id);
const guardadas = () => servidor.ventas().map((v) => v.id).sort();

describe('CA-8 · el tope de marcadas', () => {
  /** Vencida, en el tope y con tres ventas por enviar, en «Ventas por enviar». */
  async function enEspera(ruta = '/por-enviar') {
    escribirVentasDeLa006({ cola: COLA() });
    servidor.vence(VENCIDA);
    servidor.topeDeMarcadas = true;
    return abrir(servidor, ruta);
  }

  it('el 429 las deja en la cola, y se dice con el mensaje del servidor', async () => {
    await enEspera();
    expect(servidor.ventas()).toEqual([]);
    expect(pendientes()).toEqual(IDS);
    expect(venta().noAceptadas).toEqual([]);
    await seLee(MENSAJE.ventasEnEspera, 'Faltan enviar 3 ventas');
    noDice(TEXTO_007.trabada, 'cuaderno');
  });

  it('siguen al cerrar la app y abrirla; al activar entran solas, una vez cada una', async () => {
    await enEspera('/inicio');
    await enterarse();
    await enterarse();
    await reiniciar(HOY + 3_600_000);
    expect(filasDeCola().map((f) => [f.id, f.rechazo])).toEqual(IDS.map((id) => [id, null]));
    servidor.activan(AL_DIA);
    await avanzar(30_000);
    await avanzar(1000);
    expect(guardadas()).toEqual(IDS);
    expect(pendientes()).toEqual([]);
    expect(servidor.producto(GASEOSA.id).stock).toBe(21);
  });

  it('con otra respuesta después, vuelve a decir lo de siempre', async () => {
    await enEspera();
    await seLee(MENSAJE.ventasEnEspera);
    servidor.topeDeMarcadas = false;
    IDS.forEach((id) => servidor.trabadas.add(id));
    await enterarse();
    await enterarse();
    expect(pendientes()).toEqual(IDS);
    noDice(MENSAJE.ventasEnEspera);
  });
});

describe('CA-5 · más de 3 días después', () => {
  it('la que no entra lo dice con su mensaje; al activar, «Probar otra vez» la entra', async () => {
    escribirVentasDeLa006({ cola: COLA().slice(0, 1) });
    servidor.vence(VENCIDA);
    servidor.fueraDeSoloVer.add(IDS[0]!);
    await abrir(servidor, '/por-enviar');
    await seLee('1 venta de S/ 3.00 no entró a tus cuentas');
    dice(MENSAJE.tardeEnSoloVer);
    await enterarse();
    // No se insiste sola.
    expect(servidor.enviadas()).toEqual([IDS[0]]);
    servidor.activan(AL_DIA);
    await pulsar('Probar otra vez');
    await avanzar(500);
    expect(guardadas()).toEqual([IDS[0]]);
    noDice(MENSAJE.tardeEnSoloVer);
  });
});

it('CA-6 · las que esperaban al vencer entran todas, y ninguna queda en el celular', async () => {
  servidor.cortado = true;
  escribirVentasDeLa006({ cola: colaDe(9, GASEOSA, HOY) });
  servidor.vence(VENCIDA);
  await abrir(servidor);
  expect(pendientes()).toHaveLength(9);
  servidor.pedidos.length = 0;
  servidor.cortado = false;
  await enterarse();
  await enterarse();
  expect(servidor.ventas()).toHaveLength(9);
  expect(servidor.enviadas()).toHaveLength(9);
  expect(pendientes()).toEqual([]);
});
