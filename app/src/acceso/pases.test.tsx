// El pase de cada número (003, CA-18; valores.md, «Celular conocido» y «En el celular»). Desde la 014 cada
// pase dice también de qué bodega es.
import { screen } from 'expo-router/testing-library';

import {
  abrirApp,
  almacen,
  avanzar,
  avisos,
  bloqueo,
  BODEGA,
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
  sesionGuardada,
  tocar,
  token,
  TOKEN,
  irALaLista,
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

/** La bodega que responde `entrar`. */
const SUYA = 'b';
type Pase = [numero: string, token: string, bodega: string];
/** Lo que debe quedar guardado, del más reciente al más antiguo. Sin decirla, la bodega es `SUYA`. */
const lista = (...entradas: ([string, string] | Pase)[]): Pase[] =>
  entradas.map(([numero, suyo, bodega = SUYA]) => [numero, suyo, bodega]);

/** Ingresa desde un celular sin sesión abierta y devuelve lo que se envió. */
async function entrar(celular: string, recibe: string) {
  almacen.delete('sesion');
  servidor.responder('ingresar', {
    status: 201,
    cuerpo: { token: recibe, bodega: { id: SUYA, nombre: 'Bodega inventada' } },
  });
  await irAIngreso();
  await llenarIngreso(celular);
  await tocar('Ingresar');
  await irALaLista();
  await screen.findByText('Leche inventada');
  expect(expuestoEnAlgunLado(recibe)).toEqual([]);
  await screen.unmount();
  return enviado();
}

describe('CA-18 · el ingreso envía el token anterior de ese número', () => {
  it('la primera vez va sin pase y lo guarda; la siguiente lo envía y guarda el nuevo', async () => {
    const primero = await entrar('900480317', token(1));
    expect(primero).not.toHaveProperty('pase');
    expect(pasesGuardados()).toStrictEqual(lista(['900480317', token(1)]));

    const segundo = await entrar('900480317', token(2));
    expect(segundo).toStrictEqual({
      celular: '900480317',
      pin: '480216',
      dispositivo: primero.dispositivo,
      pase: token(1),
    });
    expect(pasesGuardados()).toStrictEqual(lista(['900480317', token(2)]));

    expect((await entrar('900480317', token(3))).pase).toBe(token(2));
  });

  it('tras «Salir» envía el de la sesión que se cerró', async () => {
    await irAIngreso();
    await llenarIngreso();
    await tocar('Ingresar');
    await irALaLista();
    await screen.findByText('Leche inventada');
    await tocar('Inicio');
    await tocar('Ajustes');
    await tocar('Salir');
    await tocar('Ya tengo cuenta');
    expect(almacen.has('sesion')).toBe(false);
    expect(pasesGuardados()).toStrictEqual(lista(['900480317', OTRO_TOKEN, BODEGA.id]));
    await llenarIngreso();
    await tocar('Ingresar');
    await irALaLista();
    await screen.findByText('Leche inventada');
    expect(enviado().pase).toBe(OTRO_TOKEN);
  });

  it('tras «sesion_cerrada» envía el de la sesión cerrada', async () => {
    await entrar('900480317', token(1));
    servidor.responder('listar_productos', error(401, 'sesion_cerrada', MENSAJE.sesionCerrada));
    await abrirApp();
    await screen.findByText(MENSAJE.sesionCerrada);
    expect(almacen.has('sesion')).toBe(false);
    expect(pasesGuardados()).toStrictEqual(lista(['900480317', token(1)]));
    expect(expuestoEnAlgunLado(token(1))).toEqual([]);
    await llenarIngreso();
    await tocar('Ingresar');
    await irALaLista();
    await screen.findByText('Leche inventada');
    expect(enviado().pase).toBe(token(1));
  });

  it('al registrarse guarda el pase del número, y el ingreso lo envía', async () => {
    await irARegistro();
    await llenarRegistro({ ...REGISTRO, celular: '+51 900 480 317' });
    await tocar('Crear mi bodega');
    await irALaLista();
    await screen.findByText('Leche inventada');
    const { bodega } = sesionGuardada() as { bodega: { id: string } };
    expect(pasesGuardados()).toStrictEqual(lista(['900480317', TOKEN, bodega.id]));
    await screen.unmount();
    expect((await entrar('900480317', token(1))).pase).toBe(TOKEN);
  });

  it('en un celular con dos cuentas, cada una envía el suyo', async () => {
    expect(await entrar('900480317', token(1))).not.toHaveProperty('pase');
    expect(await entrar('900111222', token(2))).not.toHaveProperty('pase');
    expect(pasesGuardados()).toStrictEqual(
      lista(['900111222', token(2)], ['900480317', token(1)]),
    );
    expect((await entrar('900480317', token(3))).pase).toBe(token(1));
    expect(pasesGuardados()).toStrictEqual(
      lista(['900480317', token(3)], ['900111222', token(2)]),
    );
    expect((await entrar('900111222', token(4))).pase).toBe(token(2));
    expect(pasesGuardados()).toStrictEqual(
      lista(['900111222', token(4)], ['900480317', token(3)]),
    );
  });

  it.each(['+51900480317', '+51 900 480 317', '900 480 317', '900-480-317', '(+51) 900.480.317', '51900480317'])(
    'el número escrito «%s» es el mismo',
    async (escrito) => {
      await entrar('900480317', token(1));
      expect((await entrar(escrito, token(2))).pase).toBe(token(1));
      expect(pasesGuardados()).toStrictEqual(lista(['900480317', token(2)]));
    },
  );

  it.each([
    ['PIN errado', error(401, 'credenciales_invalidas', MENSAJE.credenciales)],
    ['bloqueo', bloqueo(900)],
    ['sin conexión', 'sin_conexion' as const],
  ])('un ingreso que no entra (%s) no toca los pases', async (_, respuesta) => {
    const pases = JSON.stringify(lista(['900111222', token(9)], ['900480317', token(1)]));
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

describe('014, CA-26 · los pases que dejó la app anterior, sin bodega', () => {
  it('se siguen enviando al ingresar, y el nuevo ya la lleva', async () => {
    almacen.set('pases', JSON.stringify([['900111222', token(9)], ['900480317', token(1)]]));
    expect((await entrar('900480317', token(2))).pase).toBe(token(1));
    // El de la otra persona sigue sirviendo: no se sabe de qué bodega es, y no se inventa.
    expect(pasesGuardados()).toStrictEqual([
      ...lista(['900480317', token(2)]),
      ['900111222', token(9)],
    ]);
    expect((await entrar('900111222', token(3))).pase).toBe(token(9));
  });
});

describe('CA-18 · los 5 números más recientes, el último que entró primero', () => {
  // Entran en un orden distinto del numérico, para que no se confunda con «ordenados».
  const numero = (n: number) => `90000000${n}`;
  /** Los pases de esos números, cada uno con el token de su primer ingreso. */
  const de = (...n: number[]) => lista(...n.map((i): [string, string] => [numero(i), token(i)]));

  it('el sexto saca al que hace más que no entra', async () => {
    for (const n of [6, 2, 5, 1, 4, 3]) await entrar(numero(n), token(n));
    expect(pasesGuardados()).toStrictEqual(de(3, 4, 1, 5, 2));
    expect(await entrar(numero(6), token(6))).not.toHaveProperty('pase');
    expect(pasesGuardados()).toStrictEqual(de(6, 3, 4, 1, 5));
  });

  it('volver a entrar lo pone primero y no lo repite', async () => {
    for (const n of [2, 5, 1, 4, 3]) await entrar(numero(n), token(n));
    expect(pasesGuardados()).toStrictEqual(de(3, 4, 1, 5, 2));
    expect((await entrar(numero(2), token(12))).pase).toBe(token(2));
    expect(pasesGuardados()).toStrictEqual([
      ...lista([numero(2), token(12)]),
      ...de(3, 4, 1, 5),
    ]);
    await entrar(numero(7), token(7));
    expect(pasesGuardados()).toStrictEqual([
      ...de(7),
      ...lista([numero(2), token(12)]),
      ...de(3, 4, 1),
    ]);
  });
});

describe('CA-18 · si no se puede leer, se ingresa sin pase', () => {
  it.each([
    'esto no es JSON',
    '[["900480317","',
    '',
    'null',
    '{}',
    `{"900480317":"${'0f'.repeat(32)}"}`,
    '"900480317"',
    '[null]',
    '["900480317"]',
    '[["900480317"]]',
    '[["900480317",5]]',
  ])('con «%s» guardado entra, y queda bien escrito', async (danado) => {
    almacen.set('pases', danado);
    expect(await entrar('900480317', token(1))).not.toHaveProperty('pase');
    expect(pasesGuardados()).toStrictEqual(lista(['900480317', token(1)]));
  });

  it('si el celular falla al leerlos, entra igual', async () => {
    almacen.set('pases', JSON.stringify(lista(['900480317', token(1)])));
    fallas.leer.add('pases');
    expect(await entrar('900480317', token(2))).not.toHaveProperty('pase');
  });
});

describe('CA-18 · si no se puede guardar, se entra igual', () => {
  it('al ingresar', async () => {
    fallas.guardar.add('pases');
    await entrar('900480317', token(1));
    expect(sesionGuardada()).toMatchObject({ token: token(1) });
    expect(almacen.has('pases')).toBe(false);
  });

  it('al registrarse', async () => {
    fallas.guardar.add('pases');
    await irARegistro();
    await llenarRegistro();
    await tocar('Crear mi bodega');
    await irALaLista();
    expect(await screen.findByText('Leche inventada')).toBeOnTheScreen();
    expect(sesionGuardada()).toMatchObject({ token: TOKEN });
    expect(avisos()).toEqual([]);
  });
});
