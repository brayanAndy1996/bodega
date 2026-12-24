// CA-17 (spec 013): al registrarse y al ingresar se envía el modelo de este celular; si no lo sabe, no
// se envía y se entra igual. Cómo se escribe lo prueba `modelo.test.ts`.
import { cerrarApp } from '../productos/tests/catalogo';
import { pulsar } from '../ventas/tests/pantallas';
import { irA } from '../ventas/tests/ventas';
import {
  almacen,
  avanzar,
  DISPOSITIVO,
  irAIngreso,
  irARegistro,
  llenarIngreso,
  llenarRegistro,
  prepararCelular,
  REGISTRO,
  tocable,
} from './tests/apoyo';
import { EL_23, REDMI } from './tests/celulares';
import { alTope, NUMERO, opcionDe, PIN, TEXTO_013 as T } from './tests/pantallas-celulares';
import { conPlataforma } from './tests/plataforma';
import { toqueSeco } from '../ventas/tests/anular';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_23);
  servidor = prepararCelular();
  almacen.set('dispositivo', DISPOSITIVO);
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const CASOS: [string, Record<string, unknown>, { modelo?: string }][] = [
  ['un Samsung', { Brand: 'samsung', Model: 'SM-A145M' }, { modelo: 'Samsung SM-A145M' }],
  ['un OPPO', { Brand: 'OPPO', Model: 'OPPO A17' }, { modelo: 'OPPO A17' }],
  ['uno que no lo dice', { Brand: undefined, Model: undefined }, {}],
];
const cuerpos = (operacion: 'registrar_bodega' | 'ingresar') =>
  servidor.de(operacion).map((p) => p.cuerpo);

describe('CA-17 · el modelo viaja', () => {
  it.each(CASOS)('al registrarse en %s', async (_, constantes, suyo) => {
    conPlataforma(constantes);
    await irARegistro();
    await llenarRegistro();
    servidor.responder('registrar_bodega', 'sin_conexion');
    await pulsar('Crear mi bodega');
    await pulsar('Crear mi bodega');
    await tocable('Ajustes');
    const { nombre, celular, pin } = REGISTRO;
    const enviado = { nombre, celular, pin, dispositivo: DISPOSITIVO, ...suyo };
    expect(cuerpos('registrar_bodega')).toStrictEqual([enviado, enviado]);
  });

  it.each(CASOS)('al ingresar en %s', async (_, constantes, suyo) => {
    conPlataforma(constantes);
    await irAIngreso();
    await llenarIngreso();
    await pulsar('Ingresar');
    await tocable('Ajustes');
    expect(cuerpos('ingresar')).toStrictEqual([
      { celular: NUMERO, pin: PIN, dispositivo: DISPOSITIVO, ...suyo },
    ]);
  });

  it('también al entrar cerrando otro', async () => {
    conPlataforma({ Brand: 'motorola', Model: 'moto g54' });
    await alTope(servidor);
    await toqueSeco(await opcionDe('Redmi 23053RN02A'));
    await avanzar(300);
    await pulsar(T.cerrarYEntrar);
    await tocable('Ajustes');
    expect(cuerpos('ingresar').at(-1)).toStrictEqual({
      celular: NUMERO,
      pin: PIN,
      dispositivo: DISPOSITIVO,
      modelo: 'Motorola moto g54',
      cerrar: REDMI.id,
    });
  });
});
