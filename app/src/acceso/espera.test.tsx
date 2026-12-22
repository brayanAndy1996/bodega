// La espera tras varios PIN errados (003, CA-16; valores.md, «Cómo se dice la espera»; plan.md, 21).
// El reloj es simulado. La hora de cada caso se escribe a mano.
import { screen } from 'expo-router/testing-library';

import {
  avanzar,
  avisos,
  bloqueo,
  campo,
  error,
  escrito,
  escribir,
  expuestoEnAlgunLado,
  irAIngreso,
  irARegistro,
  llenarIngreso,
  llenarRegistro,
  MENSAJE,
  nombresTocables,
  prepararCelular,
  REGISTRO,
  sesionGuardada,
  tocable,
  tocar,
  volverDelFondo,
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
  expect(expuestoEnAlgunLado('480216')).toEqual([]);
  jest.restoreAllMocks();
});

const OTRO_CELULAR = '¿Usas la app en otro celular? Desde ese puedes entrar.';
const OLVIDO =
  'Escríbenos por WhatsApp desde tu número registrado y te enviaremos un PIN nuevo.';
const LISTO = 'Ya puedes probar otra vez.';
const enEspera = (tiempo: string) => `Podrás probar otra vez en ${tiempo}.`;

const TABLA: [number, string][] = [
  [1, '1 minuto'],
  [60, '1 minuto'],
  [61, '2 minutos'],
  [900, '15 minutos'],
  [3540, '59 minutos'],
  [3541, '1 hora'],
  [3600, '1 hora'],
  [3601, '2 horas'],
  [86400, '24 horas'],
];

async function bloquearse(segundos: number) {
  servidor.responder('ingresar', bloqueo(segundos));
  await irAIngreso();
  await llenarIngreso();
  await tocar('Ingresar');
  await screen.findByText('Espera un momento');
}

/** Se ve esa espera y todavía no se puede probar. */
function verEspera(tiempo: string) {
  expect(screen.getByText(enEspera(tiempo))).toBeOnTheScreen();
  expect(screen.queryByText(LISTO)).toBeNull();
  expect(screen.queryByRole('button', { name: 'Probar de nuevo' })).toBeNull();
}

async function verListo() {
  expect(screen.getByText(LISTO)).toBeOnTheScreen();
  expect(screen.queryByText(/Podrás probar/)).toBeNull();
  expect(await tocable('Probar de nuevo')).toBeOnTheScreen();
}

describe('CA-16 · «Espera un momento»', () => {
  it('reemplaza al formulario, con los textos del diseño', async () => {
    await bloquearse(900);
    verEspera('15 minutos');
    for (const texto of ['Ingresar', MENSAJE.demasiados, OTRO_CELULAR, '¿Olvidaste tu PIN?']) {
      expect(screen.queryAllByText(texto).length ? texto : `falta: ${texto}`).toBe(texto);
    }
    if (!screen.queryByText(OLVIDO)) await tocar('¿Olvidaste tu PIN?');
    expect(screen.getByText(OLVIDO)).toBeOnTheScreen();
    expect(screen.queryByText('Hola de nuevo')).toBeNull();
    expect(screen.queryByLabelText('Tu PIN')).toBeNull();
    expect(screen.queryByLabelText('Tu celular')).toBeNull();
    expect(screen.queryByRole('button', { name: 'Ingresar' })).toBeNull();
    expect(nombresTocables()).toContain('Volver');
    expect(sesionGuardada()).toBeUndefined();
  });

  it.each(TABLA)('con %i segundos dice «en %s»', async (segundos, tiempo) => {
    await bloquearse(segundos);
    verEspera(tiempo);
  });

  it('descuenta los minutos solo, y al llegar a cero deja probar', async () => {
    await bloquearse(900);
    await avanzar(58_000);
    verEspera('15 minutos');
    await avanzar(4_000); // van 62 s
    verEspera('14 minutos');
    await avanzar(776_000); // van 838 s
    verEspera('2 minutos');
    await avanzar(4_000); // van 842 s
    verEspera('1 minuto');
    await avanzar(55_000); // van 897 s
    verEspera('1 minuto');
    await avanzar(5_000); // van 902 s
    await verListo();
    expect(servidor.pedidos).toHaveLength(1);
  });

  it('pasa de horas a minutos', async () => {
    await bloquearse(3601);
    verEspera('2 horas');
    await avanzar(3_000);
    verEspera('1 hora');
    await avanzar(60_000);
    verEspera('59 minutos');
  });

  it('cuenta la hora real: el tiempo sigue corriendo con la app en segundo plano', async () => {
    await bloquearse(900);
    await volverDelFondo(600);
    verEspera('5 minutos');
    await volverDelFondo(600);
    await verListo();
  });

  it('«Probar de nuevo» vuelve al formulario con el celular escrito y el PIN vacío', async () => {
    await bloquearse(61);
    await avanzar(63_000);
    await tocar('Probar de nuevo');
    await campo('Tu PIN');
    expect(screen.getByText('Hola de nuevo')).toBeOnTheScreen();
    expect(screen.queryByText('Espera un momento')).toBeNull();
    expect(String(await escrito('Tu celular')).replace(/\s/g, '')).toBe('900480317');
    expect(await escrito('Tu PIN')).toBe('');
    expect(avisos()).toEqual([]);
    await escribir('Tu PIN', '480216');
    await tocar('Ingresar');
    await irALaLista();
    expect(await screen.findByText('Leche inventada')).toBeOnTheScreen();
    expect(servidor.de('ingresar')).toHaveLength(2);
  });

  it('si el servidor vuelve a frenar, se espera lo que diga ahora', async () => {
    await bloquearse(60);
    await avanzar(62_000);
    await tocar('Probar de nuevo');
    servidor.responder('ingresar', bloqueo(86400));
    await escribir('Tu PIN', '480216');
    await tocar('Ingresar');
    await screen.findByText('Espera un momento');
    verEspera('24 horas');
  });

  it('«Volver» lleva a la bienvenida', async () => {
    await bloquearse(900);
    await tocar('Volver');
    expect(await tocable('Empezar')).toBeOnTheScreen();
  });
});

describe('CA-16 · un 429 sin «espera_segundos»', () => {
  const sinEspera = error(429, 'demasiados_intentos', MENSAJE.demasiados);

  function verSoloElMensaje() {
    expect(avisos()).toEqual([MENSAJE.demasiados]);
    expect(screen.queryByText('Espera un momento')).toBeNull();
    expect(screen.queryByText(/Podrás probar/)).toBeNull();
    expect(sesionGuardada()).toBeUndefined();
  }

  it('al ingresar sale como aviso y el formulario sigue', async () => {
    servidor.responder('ingresar', sinEspera);
    await irAIngreso();
    await llenarIngreso();
    await tocar('Ingresar');
    await screen.findByText(MENSAJE.demasiados);
    verSoloElMensaje();
    expect(await campo('Tu PIN')).toBeOnTheScreen();
  });

  it('en el registro sale como aviso', async () => {
    servidor.responder('registrar_bodega', sinEspera);
    await irARegistro();
    await llenarRegistro();
    await tocar('Crear mi bodega');
    await screen.findByText(MENSAJE.demasiados);
    verSoloElMensaje();
  });
});

describe('CA-16 · en las demás pantallas sale como aviso', () => {
  async function registrarCon(respuesta: ReturnType<typeof error>) {
    servidor.responder('registrar_bodega', respuesta);
    await irARegistro();
    await llenarRegistro();
    await tocar('Crear mi bodega');
    await avanzar(1000);
    expect(await escrito('Tu celular')).toBe(REGISTRO.celular);
    expect(screen.queryByText('Espera un momento')).toBeNull();
    expect(sesionGuardada()).toBeUndefined();
  }

  it.each(TABLA)('el registro, con %i segundos, une el mensaje y «en %s»', async (segundos, tiempo) => {
    await registrarCon(bloqueo(segundos));
    expect(avisos()).toEqual([`${MENSAJE.demasiados} ${enEspera(tiempo)}`]);
  });

  it.each([
    ['conexion_frenada', MENSAJE.conexionFrenada],
    ['registros_frenados', MENSAJE.registrosFrenados],
  ])('el registro, con %s, muestra solo el mensaje', async (codigo, mensaje) => {
    await registrarCon(error(429, codigo, mensaje, 3600));
    expect(avisos()).toEqual([mensaje]);
    expect(screen.queryByText(/Podrás probar/)).toBeNull();
  });

  it('el ingreso, con demasiados_ingresos, avisa con la espera y no bloquea la pantalla', async () => {
    servidor.responder(
      'ingresar',
      error(429, 'demasiados_ingresos', MENSAJE.demasiadosIngresos, 7200),
    );
    await irAIngreso();
    await llenarIngreso();
    await tocar('Ingresar');
    expect(
      await screen.findByText('Entraste muchas veces hoy. Podrás probar otra vez en 2 horas.'),
    ).toBeOnTheScreen();
    expect(screen.queryByText('Espera un momento')).toBeNull();
  });

  it('el ingreso, con conexion_frenada, no bloquea la pantalla y muestra solo el mensaje', async () => {
    servidor.responder('ingresar', error(429, 'conexion_frenada', MENSAJE.conexionFrenada, 3600));
    await irAIngreso();
    await llenarIngreso();
    await tocar('Ingresar');
    expect(await screen.findByText(MENSAJE.conexionFrenada)).toBeOnTheScreen();
    expect(avisos()).toEqual([MENSAJE.conexionFrenada]);
    expect(screen.queryByText('Espera un momento')).toBeNull();
    expect(screen.queryByText(/Podrás probar/)).toBeNull();
    expect(await campo('Tu PIN')).toBeOnTheScreen();
  });
});
