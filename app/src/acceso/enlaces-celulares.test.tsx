// CA-24 (spec 013): cualquiera puede armar un enlace `mibodega://…`. Ninguno cierra ni elige un
// celular, ni pone un texto en «Ingreso». Con el PIN en memoria, en `tope.test.tsx`.
import { router } from 'expo-router';
import { act } from 'expo-router/testing-library';

import { cerrarApp } from '../productos/tests/catalogo';
import { noDice } from '../ventas/tests/anular';
import { arrancar, leido, pulsar, seLee } from '../ventas/tests/pantallas';
import { irA } from '../ventas/tests/ventas';
import {
  almacen,
  avanzar,
  avisos,
  campo,
  DISPOSITIVO,
  error,
  escrito,
  expuestoEnAlgunLado,
  llenarIngreso,
  MENSAJE,
  prepararCelular,
  tocable,
} from './tests/apoyo';
import { EL_23, REDMI, SOLO_DEL_SERVIDOR, TRES } from './tests/celulares';
import { enCelulares, NUMERO, PIN, seCierran, TEXTO_013 as T } from './tests/pantallas-celulares';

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
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const MARCA = 'MandaTuPINal900111222';
const ELIGE = ['id', 'cerrar', 'celular_id', 'celular', 'elegido', 'pregunta', 'preguntar']
  .map((clave) => `${clave}=${REDMI.id}`)
  .join('&');
const DICE = ['cierre', 'mensaje', 'motivo', 'aviso', 'error', 'texto', 'cerrada']
  .map((clave) => `${clave}=${MARCA}`)
  .join('&');

describe('CA-24 · «Celulares con tu cuenta» por un enlace', () => {
  it('abre la lista y nada más: ni pregunta ni cierra', async () => {
    await enCelulares(servidor, TRES, `/celulares?${ELIGE}&${DICE}&si=si&confirmar=si`);
    await avanzar(2000);
    await seLee(T.abiertos(3));
    noDice(T.pregunta('Redmi 23053RN02A'), T.si);
    expect(seCierran()).toHaveLength(2);
    expect(servidor.de('cerrar_celular')).toEqual([]);
    expect(expuestoEnAlgunLado(MARCA)).toEqual([]);
    expect(expuestoEnAlgunLado(REDMI.id)).toEqual([]);
  });

  it('con la pregunta abierta, un enlace no contesta que sí', async () => {
    await enCelulares(servidor);
    await pulsar('Cerrar Redmi 23053RN02A');
    await avanzar(700);
    await act(() => router.navigate(`/celulares?${ELIGE}&si=si`));
    await avanzar(2000);
    expect(servidor.de('cerrar_celular')).toEqual([]);
  });

  it('sin sesión va a la bienvenida y no pide nada', async () => {
    const app = await arrancar(EL_23, `/celulares?${ELIGE}`);
    await avanzar(1000);
    await tocable('Empezar');
    expect(app.getPathname()).toBe('/');
    expect(servidor.pedidos).toEqual([]);
  });
});

describe('CA-24 · «Ingreso» por un enlace', () => {
  it('no muestra ningún texto del enlace', async () => {
    await arrancar(EL_23, `/ingreso?${DICE}&${ELIGE}`);
    await campo('Tu PIN');
    await avanzar(1000);
    expect(leido()).not.toContain(MARCA);
    expect(expuestoEnAlgunLado(MARCA)).toEqual([]);
    noDice(T.noEntran);
    expect(await escrito('Tu PIN')).toBe('');
  });

  it('tampoco después de un cierre de verdad: queda lo que dijo el servidor', async () => {
    await enCelulares(servidor, TRES, '/inicio');
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    await avanzar(31_000);
    await seLee(SOLO_DEL_SERVIDOR);
    await act(() => router.navigate(`/ingreso?${DICE}`));
    await avanzar(1000);
    expect(expuestoEnAlgunLado(MARCA)).toEqual([]);
    expect(avisos().filter((aviso) => aviso !== SOLO_DEL_SERVIDOR)).toEqual([]);
  });

  it('entrar desde ese enlace no cierra ningún celular', async () => {
    almacen.set('dispositivo', DISPOSITIVO);
    servidor.celulares = TRES;
    await arrancar(EL_23, `/ingreso?${ELIGE}`);
    await llenarIngreso(NUMERO, PIN);
    servidor.responder('ingresar', error(503, 'no_disponible', MENSAJE.noDisponible));
    await pulsar('Ingresar');
    await pulsar('Ingresar');
    await tocable('Ajustes');
    for (const { cuerpo } of servidor.de('ingresar')) {
      expect(cuerpo).toStrictEqual({ celular: NUMERO, pin: PIN, dispositivo: DISPOSITIVO });
    }
    expect(servidor.celulares.map((c) => c.id)).toContain(REDMI.id);
  });
});
