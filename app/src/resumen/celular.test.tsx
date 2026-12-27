// Lo que queda en el celular (spec 015, CA-21 y RNF-06; contrato/valores.md, «En el celular»: nada del
// resumen se guarda, y al cambiar de cuenta no queda ninguna cifra).
import { screen } from 'expo-router/testing-library';
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';

import {
  almacen,
  avanzar,
  avisos,
  error,
  fallas,
  volverDelFondo,
  expuestoEnAlgunLado,
  llenarIngreso,
  prepararCelular,
  tocable,
  tocar,
} from '../acceso/tests/apoyo';
import { conHoy, elMartes } from '../acceso/tests/resumen';
import { cerrarApp, delDuenoEnElCelular } from '../productos/tests/catalogo';
import { carpeta } from '../tests/expo-sqlite';
import { dice, girando, noDice } from '../ventas/tests/anular';
import { abrirInicio, botones, HOY, pulsar } from '../ventas/tests/pantallas';
import { irA, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import { abrirCon, periodo } from './tests/apoyo';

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
  // Cifras que no pueden salir de otra cosa: S/ 9182.73 de ganancia y S/ 7373.73 vendidos.
  servidor.resumen = conHoy({ vendido: 737373, efectivo: 636363 }, 918273);
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const VALORES = ['918273', '9182.73', '737373', '7373.73', '636363', '6363.63'];

/** Lo que hay en cada archivo de la app, tal como está escrito. */
const enLosArchivos = () =>
  readdirSync(carpeta, { recursive: true, withFileTypes: true })
    .filter((f) => f.isFile())
    .map((f) => readFileSync(path.join(f.parentPath, f.name), 'latin1'))
    .join('\n');

async function mirarTodo() {
  await abrirInicio(servidor, TIENDA_POR_KILO);
  await avanzar(500);
  await pulsar('Resumen');
  dice('9182.73');
  await periodo('7 días');
  await periodo('Este mes');
  await periodo('Hoy');
  await pulsar('Inicio');
  await avanzar(1000);
}

it('ningún archivo ni almacén del celular lleva ganancias ni cifras del resumen', async () => {
  await mirarTodo();
  expect(delDuenoEnElCelular(VALORES)).toEqual([]);
  expect(VALORES.filter((v) => enLosArchivos().includes(v))).toEqual([]);
  expect(enLosArchivos()).not.toMatch(/ganancia/i);
  await screen.unmount();
  // Tampoco en los registros.
  for (const valor of VALORES) expect(expuestoEnAlgunLado(valor)).toEqual([]);
});

it('tras «Salir» y entrar, no queda ninguna cifra de la cuenta anterior', async () => {
  await mirarTodo();
  await pulsar('Ajustes');
  await tocar('Salir');
  await avanzar(1000);
  expect(almacen.has('sesion')).toBe(false);
  // La cuenta que entra no llega a recibir las suyas.
  servidor.resumen = null;
  await tocar('Ya tengo cuenta');
  await llenarIngreso();
  await tocar('Ingresar');
  await tocable('Ajustes');
  await avanzar(4_000);
  noDice('7373.73', '9182.73', 'Hoy vendiste');
  await pulsar('Resumen');
  noDice('7373.73', '9182.73', '6363.63', 'Vendiste');
});

// 016: el almacén no deja borrar la sesión cerrada. Se dice, y no queda nada del dueño.
const NO_PUDO = 'Tu celular no pudo cerrar la sesión. Prueba de nuevo.';
const DEL_DUENO = [
  'ganancia',
  '14.25',
  'Gastos',
  '12.00',
  'No están restados',
  'Ver gastos',
  'costo anotado',
  '4.90',
];

it.each([
  ['a todo se le contesta que la sesión se cerró', false],
  ['solo la lista de productos lo sabe, y las ventas quedan', true],
])(
  'no se puede borrar la sesión y %s: el aviso, sin ganancia ni gastos; después todo funciona',
  async (_, quedanLasVentas) => {
    servidor.resumen = elMartes();
    const app = await abrirCon(servidor);
    dice('14.25', '12.00', 'ganancia');
    const { token } = JSON.parse(almacen.get('sesion')!) as { token: string };
    const cerrar = () => servidor.cerrarEste('Cerraron la sesión desde otro celular.', token);
    fallas.borrar.add('sesion');
    if (quedanLasVentas) {
      servidor.responder(
        'listar_productos',
        error(401, 'sesion_cerrada', 'Cerraron la sesión desde otro celular.'),
      );
    } else cerrar();
    await volverDelFondo(61);
    await avanzar(2000);
    expect(app.getPathname()).toBe('/resumen');
    expect(avisos()).toEqual([NO_PUDO]);
    noDice(...DEL_DUENO);
    if (quedanLasVentas) {
      dice('Vendiste', 'S/ 57.50', 'ventas', 'en efectivo');
      await periodo('Este mes');
      noDice('ganancia', '274.32', 'Gastos', '462.90', 'costo anotado');
      cerrar();
    }

    fallas.borrar.clear();
    await pulsar('Inicio');
    await avanzar(2000);
    expect(app.getPathname()).toBe('/ingreso');
    await llenarIngreso();
    await tocar('Ingresar');
    await tocable('Ajustes');
    await avanzar(2000);
    await pulsar('Resumen');
    dice('S/ 57.50', 'ganancia', 'S/ 12.00', 'No están restados de tu ganancia ni de tu efectivo.');
    noDice(NO_PUDO);
  },
);

it.each(['se le contesta que la sesión se cerró', 'se queda sin conexión'])(
  'sin cifras y sin poder borrar la sesión, si el resumen %s: solo el aviso, sin rueda ni «Probar de nuevo»',
  async (caso) => {
    servidor.resumen = elMartes();
    fallas.borrar.add('sesion');
    const cerrada = error(401, 'sesion_cerrada', 'Cerraron la sesión desde otro celular.');
    servidor.responder('listar_productos', cerrada);
    servidor.responder('ver_resumen_dueno', caso === 'se queda sin conexión' ? 'sin_conexion' : cerrada);
    await abrirCon(servidor);
    await avanzar(2000);
    expect(avisos()).toEqual([NO_PUDO]);
    expect(girando()).toBe(false);
    noDice('Probar de nuevo', 'necesitas internet', 'Vendiste', ...DEL_DUENO);
    expect(botones('Probar de nuevo')).toEqual([]);
  },
);
