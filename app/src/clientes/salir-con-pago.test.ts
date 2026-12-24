// Salir de la cuenta con un pago sin respuesta (spec 011, CA-31; plan.md, «Contratos»: vive en
// `pendientes` y se olvida al salir). Se sale por las pantallas de verdad; el pago se anota sin la
// suya.
import { act } from 'expo-router/testing-library';

import {
  almacen,
  avanzar,
  abrirApp,
  error,
  guardarSesion,
  llenarIngreso,
  MENSAJE,
  OTRO_TOKEN,
  prepararCelular,
  tocable,
  tocar,
} from '../acceso/tests/apoyo';
import { AJENA, cerrarApp } from '../productos/tests/catalogo';
import { AHORA } from '../ventas/tests/hechas';
import { irA, terminar, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import { CARMEN, CLIENTES, rastrosDe } from './tests/clientes';
import { losPagos, unPago } from './tests/pagos';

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
  irA(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  servidor.clientes = CLIENTES;
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const DIEZ = unPago(1, CARMEN, 1000);
const enDuda = () => losPagos().pagoEnDuda(CARMEN.id);
/** Dentro de un objeto: así quien llama no espera también la respuesta. */
async function anotar() {
  let anotando: ReturnType<ReturnType<typeof losPagos>['anotarPago']> | undefined;
  await act(() => {
    anotando = losPagos().anotarPago(DIEZ);
  });
  return { anotando: anotando! };
}
/** En «Inicio», con un pago que se anotó y cuya respuesta se perdió. */
async function conUnoEnDuda() {
  guardarSesion();
  await abrirApp();
  await avanzar(500);
  servidor.responder('registrar_pago', 'se_pierde');
  const { anotando } = await anotar();
  await expect(terminar(anotando)).resolves.toEqual({ estado: 'sin_conexion' });
  expect(enDuda()).toEqual(DIEZ);
}
const salir = async () => {
  await tocar('Ajustes');
  await tocar('Salir');
  await tocable('Empezar');
  await avanzar(1000);
};
const ingresar = async () => {
  await tocar('Ya tengo cuenta');
  await llenarIngreso();
  await tocar('Ingresar');
  await tocable('Ajustes');
  await avanzar(1000);
};

it('CA-31 · tras «Salir» no queda, ni al volver a entrar a la misma bodega', async () => {
  await conUnoEnDuda();
  await salir();
  expect(almacen.has('sesion')).toBe(false);
  expect(enDuda()).toBeNull();
  expect(rastrosDe(DIEZ.id)).toEqual([]);
  await ingresar();
  expect(enDuda()).toBeNull();
});

it('CA-31 · ni al entrar con otra bodega, aunque tuviera a la misma persona', async () => {
  await conUnoEnDuda();
  await salir();
  servidor.responder('ingresar', {
    status: 201,
    cuerpo: { token: OTRO_TOKEN, bodega: AJENA.bodega },
  });
  await ingresar();
  expect(enDuda()).toBeNull();
});

it('CA-31 · ni con `sesion_cerrada`', async () => {
  await conUnoEnDuda();
  servidor.responder('listar_productos', error(401, 'sesion_cerrada', MENSAJE.sesionCerrada));
  await avanzar(31_000);
  expect(almacen.has('sesion')).toBe(false);
  expect(enDuda()).toBeNull();
});

it('CA-31 · la respuesta que se pierde después de «Salir» no lo deja en duda para quien entra', async () => {
  guardarSesion();
  await abrirApp();
  await avanzar(500);
  const soltar = servidor.retener('registrar_pago');
  const { anotando } = await anotar();
  await salir();
  await ingresar();
  soltar('sin_conexion');
  await expect(terminar(anotando)).resolves.toEqual({ estado: 'cerrada' });
  expect(enDuda()).toBeNull();
});
