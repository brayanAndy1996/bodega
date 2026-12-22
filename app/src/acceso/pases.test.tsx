// El pase de cada número (003, CA-18; valores.md, «Celular conocido» y «En el celular»).
import { screen } from 'expo-router/testing-library';

import {
  abrirApp,
  almacen,
  avanzar,
  bloqueo,
  error,
  expuestoEnAlgunLado,
  fallas,
  irAIngreso,
  irARegistro,
  llenarIngreso,
  llenarRegistro,
  MENSAJE,
  OTRO_TOKEN,
  pasesGuardados,
  prepararCelular,
  REGISTRO,
  tocar,
  token,
  TOKEN,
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

const enviado = () => servidor.de('ingresar').at(-1)!.cuerpo!;

/** Ingresa desde un celular sin sesión abierta y devuelve lo que se envió. */
async function entrar(celular: string, recibe: string) {
  almacen.delete('sesion');
  servidor.responder('ingresar', {
    status: 201,
    cuerpo: { token: recibe, bodega: { id: 'b', nombre: 'Bodega inventada' } },
  });
  await irAIngreso();
  await llenarIngreso(celular);
  await tocar('Ingresar');
  await screen.findByText('Leche de ejemplo');
  expect(expuestoEnAlgunLado(recibe)).toEqual([]);
  await screen.unmount();
  return enviado();
}

describe('CA-18 · el ingreso envía el token anterior de ese número', () => {
  it('la primera vez va sin pase y lo guarda; la siguiente lo envía y guarda el nuevo', async () => {
    const primero = await entrar('900480317', token(1));
    expect(primero).not.toHaveProperty('pase');
    expect(pasesGuardados()).toStrictEqual({ '900480317': token(1) });

    const segundo = await entrar('900480317', token(2));
    expect(segundo).toStrictEqual({
      celular: '900480317',
      pin: '480216',
      dispositivo: primero.dispositivo,
      pase: token(1),
    });
    expect(pasesGuardados()).toStrictEqual({ '900480317': token(2) });

    expect((await entrar('900480317', token(3))).pase).toBe(token(2));
  });

  it('tras «Salir» envía el de la sesión que se cerró', async () => {
    await irAIngreso();
    await llenarIngreso();
    await tocar('Ingresar');
    await screen.findByText('Leche de ejemplo');
    await tocar('Ajustes');
    await tocar('Salir');
    await tocar('Ya tengo cuenta');
    expect(almacen.has('sesion')).toBe(false);
    expect(pasesGuardados()).toStrictEqual({ '900480317': OTRO_TOKEN });
    await llenarIngreso();
    await tocar('Ingresar');
    await screen.findByText('Leche de ejemplo');
    expect(enviado().pase).toBe(OTRO_TOKEN);
  });

  it('tras «sesion_cerrada» envía el de la sesión cerrada', async () => {
    await entrar('900480317', token(1));
    servidor.responder('listar_productos', error(401, 'sesion_cerrada', MENSAJE.sesionCerrada));
    await abrirApp();
    await screen.findByText(MENSAJE.sesionCerrada);
    expect(almacen.has('sesion')).toBe(false);
    expect(pasesGuardados()).toStrictEqual({ '900480317': token(1) });
    expect(expuestoEnAlgunLado(token(1))).toEqual([]);
    await llenarIngreso();
    await tocar('Ingresar');
    await screen.findByText('Leche de ejemplo');
    expect(enviado().pase).toBe(token(1));
  });

  it('al registrarse guarda el pase del número, y el ingreso lo envía', async () => {
    await irARegistro();
    await llenarRegistro({ ...REGISTRO, celular: '+51 900 480 317' });
    await tocar('Crear mi bodega');
    await screen.findByText('Leche de ejemplo');
    expect(pasesGuardados()).toStrictEqual({ '900480317': TOKEN });
    await screen.unmount();
    expect((await entrar('900480317', token(1))).pase).toBe(TOKEN);
  });

  it('en un celular con dos cuentas, cada una envía el suyo', async () => {
    expect(await entrar('900480317', token(1))).not.toHaveProperty('pase');
    expect(await entrar('900111222', token(2))).not.toHaveProperty('pase');
    expect(pasesGuardados()).toStrictEqual({ '900480317': token(1), '900111222': token(2) });
    expect((await entrar('900480317', token(3))).pase).toBe(token(1));
    expect((await entrar('900111222', token(4))).pase).toBe(token(2));
    expect(pasesGuardados()).toStrictEqual({ '900480317': token(3), '900111222': token(4) });
  });

  it.each(['+51900480317', '+51 900 480 317', '900 480 317', '900-480-317', '(+51) 900.480.317', '51900480317'])(
    'el número escrito «%s» es el mismo',
    async (escrito) => {
      await entrar('900480317', token(1));
      expect((await entrar(escrito, token(2))).pase).toBe(token(1));
      expect(pasesGuardados()).toStrictEqual({ '900480317': token(2) });
    },
  );

  it.each([
    ['PIN errado', error(401, 'credenciales_invalidas', MENSAJE.credenciales)],
    ['bloqueo', bloqueo(900)],
    ['sin conexión', 'sin_conexion' as const],
  ])('un ingreso que no entra (%s) no toca los pases', async (_, respuesta) => {
    const pases = JSON.stringify({ '900480317': token(1) });
    almacen.set('pases', pases);
    servidor.responder('ingresar', respuesta);
    await irAIngreso();
    await llenarIngreso();
    await tocar('Ingresar');
    await avanzar(1000);
    expect(enviado().pase).toBe(token(1));
    expect(almacen.get('pases')).toBe(pases);
    expect(expuestoEnAlgunLado(token(1))).toEqual([]);
  });
});

describe('CA-18 · los 5 números más recientes', () => {
  // En otro orden que el numérico: un objeto de JavaScript ordena estas claves por su valor.
  const numero = (n: number) => `90000000${n}`;
  const guardados = () => Object.keys(pasesGuardados() as object).sort();

  it('el sexto saca al que hace más que no entra', async () => {
    for (const n of [6, 2, 5, 1, 4, 3]) await entrar(numero(n), token(n));
    expect(guardados()).toEqual([1, 2, 3, 4, 5].map(numero));
    expect(await entrar(numero(6), token(16))).not.toHaveProperty('pase');
  });

  it('volver a entrar lo cuenta como reciente', async () => {
    for (const n of [2, 5, 1, 4, 3]) await entrar(numero(n), token(n));
    expect((await entrar(numero(2), token(12))).pase).toBe(token(2));
    await entrar(numero(7), token(7));
    expect(guardados()).toEqual([1, 2, 3, 4, 7].map(numero));
    expect((await entrar(numero(2), token(22))).pase).toBe(token(12));
  });
});

describe('CA-18 · si no se puede leer, se ingresa sin pase', () => {
  it.each([
    'esto no es JSON',
    '{"900480317":"',
    '',
    'null',
    '[]',
    '"900480317"',
    '{"900480317":5}',
    '{"900480317":{"token":"x"}}',
  ])('con «%s» guardado entra, y queda bien escrito', async (danado) => {
    almacen.set('pases', danado);
    expect(await entrar('900480317', token(1))).not.toHaveProperty('pase');
    expect(pasesGuardados()).toStrictEqual({ '900480317': token(1) });
  });

  it('si el celular falla al leerlos, entra igual', async () => {
    almacen.set('pases', JSON.stringify({ '900480317': token(1) }));
    fallas.leer.add('pases');
    expect(await entrar('900480317', token(2))).not.toHaveProperty('pase');
  });
});
