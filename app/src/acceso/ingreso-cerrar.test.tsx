// CA-17 y CA-19 (spec 021): en «Ingreso», «Cerrar mi cuenta en los otros celulares» (docs/diseno 20d), y los
// dos avisos de una vez de «Inicio» (docs/diseno 02l). La opción sale solo a quien sacó el servidor, y
// siempre apagada.
import { fireEvent } from 'expo-router/testing-library';

import { cerrarApp } from '../productos/tests/catalogo';
import { dice, diceEnOrden, hayBoton, noDice } from '../ventas/tests/anular';
import { arrancar, boton, cerrar, pulsar, seLee } from '../ventas/tests/pantallas';
import { irA } from '../ventas/tests/ventas';
import {
  avanzar,
  avisos,
  campo,
  error,
  escribir,
  guardarSesion,
  MENSAJE,
  prepararCelular,
  tocable,
  volverDelFondo,
} from './tests/apoyo';
import { CINCO_AJENOS, EL_23, REDMI, SAMSUNG } from './tests/celulares';
import { horasPartidas, opcionDe, TEXTO_013 } from './tests/pantallas-celulares';
import {
  CREADO,
  crearElPin,
  entrarCon,
  estaMarcada,
  loSacaron,
  opcionDeCerrar,
  opcionesDeCerrar,
  TEXTO_021 as T,
} from './tests/pin-olvidado';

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

const marcar = async () => {
  await fireEvent.press(await opcionDeCerrar());
  await avanzar(100);
};
/** Si cada ingreso pidió cerrar los demás. Sin el campo es lo mismo que decir que no. */
const pidioCerrar = () =>
  servidor
    .de('ingresar')
    .map(({ cuerpo }) => Boolean((cuerpo as Record<string, unknown>).cerrar_los_demas));

describe('CA-19 · a quién le sale la opción', () => {
  it.each([
    MENSAJE.cerradoPorElDueno,
    MENSAJE.otroCelular,
    MENSAJE.pinRestablecido,
    MENSAJE.numeroLiberado,
    MENSAJE.sesionCerrada,
  ])('al que sacó el servidor, apagada y con su mensaje: «%s»', async (mensaje) => {
    guardarSesion();
    await loSacaron(servidor, mensaje);
    expect(avisos()).toEqual([mensaje]);
    diceEnOrden(mensaje, 'Tu celular', 'Tu PIN', T.cerrarOtros, T.marcalo, T.olvidaste);
    expect(await estaMarcada()).toBe(false);
    // Lo que pasó va en el lugar del dibujo y del saludo (docs/diseno 20d).
    noDice('Hola de nuevo');
  });

  it('con `cerrada=si` en la dirección, aunque ya no haya mensaje: también, apagada', async () => {
    await arrancar(EL_23, '/ingreso?cerrada=si');
    await seLee(MENSAJE.sesionCerrada);
    expect(await estaMarcada()).toBe(false);
  });

  it('a quien llega por «Ya tengo cuenta», no', async () => {
    await arrancar(EL_23);
    await pulsar('Ya tengo cuenta');
    await campo('Tu PIN');
    noDice(T.cerrarOtros, T.marcalo);
    expect(opcionesDeCerrar()).toEqual([]);
  });

  it('a quien tocó «Salir», tampoco', async () => {
    guardarSesion();
    await arrancar(EL_23, '/ajustes');
    await pulsar('Salir');
    await avanzar(1000);
    if (hayBoton('Ya tengo cuenta')) await pulsar('Ya tengo cuenta');
    await campo('Tu PIN');
    expect(opcionesDeCerrar()).toEqual([]);
  });

  it('ni a quien escribió mal su PIN', async () => {
    servidor.responder('ingresar', error(401, 'credenciales_invalidas', MENSAJE.credenciales));
    await arrancar(EL_23, '/ingreso');
    await entrarCon();
    await seLee(MENSAJE.credenciales);
    expect(opcionesDeCerrar()).toEqual([]);
  });

  it('se vuelve a apagar si lo sacan otra vez', async () => {
    guardarSesion();
    const app = await loSacaron(servidor);
    await marcar();
    await entrarCon();
    expect(app.getPathname()).toBe('/inicio');
    servidor.cerrarEste(MENSAJE.cerradoPorElDueno);
    await avanzar(60_000);
    expect(app.getPathname()).toBe('/ingreso');
    expect(await estaMarcada()).toBe(false);
  });
});

describe('CA-19 · entrar con la opción', () => {
  beforeEach(() => {
    guardarSesion();
    servidor.celulares = [{ ...SAMSUNG, este: true }, ...CINCO_AJENOS.slice(1)];
  });

  it('marcada: cierra los demás, entra sin elegir ninguno, y lo dice', async () => {
    const app = await loSacaron(servidor);
    servidor.entraOtro({ ...SAMSUNG, id: REDMI.id.replace(/2$/, '9') });
    expect(servidor.celulares).toHaveLength(5);
    await marcar();
    expect(await estaMarcada()).toBe(true);
    await entrarCon();
    expect(app.getPathname()).toBe('/inicio');
    expect(pidioCerrar()).toEqual([true]);
    dice(T.cerramos(5));
    noDice(TEXTO_013.noEntran, T.yaVale);
    expect(servidor.celulares).toHaveLength(1);
  });

  it('apagada, o marcada y desmarcada: entra como siempre, y no cierra nada', async () => {
    servidor.celulares = [{ ...SAMSUNG, este: true }, REDMI];
    await loSacaron(servidor);
    await marcar();
    await marcar();
    expect(await estaMarcada()).toBe(false);
    await entrarCon();
    await tocable('Ajustes');
    expect(pidioCerrar()).toEqual([false]);
    expect(servidor.celulares.map((c) => c.id)).toContain(REDMI.id);
    noDice('Cerramos');
  });

  it('tras un PIN errado o sin conexión, se pide lo que se ve marcado', async () => {
    await loSacaron(servidor);
    await marcar();
    servidor.responder(
      'ingresar',
      error(401, 'credenciales_invalidas', MENSAJE.credenciales),
      'sin_conexion',
    );
    const seVe: boolean[] = [];
    for (let vez = 0; vez < 3; vez += 1) {
      seVe.push(await estaMarcada());
      await entrarCon();
    }
    expect(seVe[0]).toBe(true);
    expect(pidioCerrar()).toEqual(seVe);
    await tocable('Ajustes');
  });

  it('con un servidor anterior, que no cierra: se elige uno como hoy, y no dice que cerró', async () => {
    servidor.esAnterior = true;
    await loSacaron(servidor);
    servidor.celulares = CINCO_AJENOS;
    await marcar();
    await entrarCon();
    await seLee(TEXTO_013.noEntran);
    await fireEvent.press(await opcionDe('Redmi'));
    await pulsar(TEXTO_013.cerrarYEntrar);
    await avanzar(1000);
    await tocable('Ajustes');
    noDice('Cerramos');
  });
});

describe('CA-17 · «Cerramos…» en «Inicio»', () => {
  async function entrarCerrando(cuantos: number) {
    guardarSesion();
    servidor.celulares = [{ ...SAMSUNG, este: true }];
    const app = await loSacaron(servidor);
    servidor.celulares = CINCO_AJENOS.slice(0, cuantos);
    await marcar();
    await entrarCon();
    expect(app.getPathname()).toBe('/inicio');
    return app;
  }

  it.each([
    [1, T.cerramosUno],
    [2, T.cerramos(2)],
  ])('%i: «%s», y «Cambiar mi PIN» lo abre', async (cuantos, texto) => {
    const app = await entrarCerrando(cuantos);
    dice(texto);
    await pulsar(T.cambiar);
    await campo('Tu PIN de ahora');
    expect(app.getPathname()).toBe('/cambiar-pin');
  });

  it('ninguno: no dice nada', async () => {
    await entrarCerrando(0);
    noDice('Cerramos');
    expect(hayBoton(T.cambiar)).toBe(false);
  });

  it('a un vendedor, a quien no se le cierra ninguno, tampoco', async () => {
    servidor.entraUnVendedor = true;
    await entrarCerrando(2);
    expect(pidioCerrar()).toEqual([true]);
    noDice('Cerramos');
  });

  it.each([null, '2', -1, 1.5])('si el servidor dice %j, no inventa una cifra', async (raro) => {
    guardarSesion();
    await loSacaron(servidor);
    await marcar();
    servidor.responder('ingresar', {
      status: 201,
      cuerpo: {
        token: '7a'.repeat(32),
        bodega: { id: REDMI.id, nombre: 'Bodega inventada' },
        celulares_cerrados: raro,
      },
    });
    await entrarCon();
    noDice('Cerramos');
  });

  it('se dice una vez: ni al reabrir la app, ni al volver a entrar', async () => {
    const app = await entrarCerrando(2);
    dice(T.cerramos(2));
    await cerrar();
    await arrancar(Date.now());
    await tocable('Ajustes');
    noDice('Cerramos');
    expect(app.getPathname()).toBe('/inicio');
  });

  it('salir y volver a entrar no lo repite', async () => {
    await entrarCerrando(2);
    servidor.cerrarEste(MENSAJE.sesionCerrada);
    await avanzar(60_000);
    await campo('Tu PIN');
    await entrarCon();
    await tocable('Ajustes');
    noDice('Cerramos');
  });
});

describe('CA-17 · «Listo. Ya vale tu PIN nuevo.» en «Inicio»', () => {
  it.each([
    ['hoy', CREADO, 'hoy, 10:40 a. m.'],
    ['ayer', Date.parse('2026-12-22T23:15:00Z'), 'ayer, 6:15 p. m.'],
  ])('dice cuándo se creó el código: %s', async (_, creado, cuando) => {
    await crearElPin(servidor, creado);
    dice(T.restablecio(cuando));
    noDice('Cerramos');
    expect(horasPartidas()).toEqual([]);
    expect(hayBoton(T.cambiar)).toBe(false);
  });

  it('se dice una vez: ni al reabrir la app, ni al volver a entrar', async () => {
    await crearElPin(servidor);
    dice(T.yaVale);
    await cerrar();
    await arrancar(Date.now());
    await tocable('Ajustes');
    noDice(T.yaVale);
    servidor.cerrarEste(MENSAJE.sesionCerrada);
    await avanzar(60_000);
    await campo('Tu PIN');
    await entrarCon();
    await tocable('Ajustes');
    noDice(T.yaVale, 'Cerramos');
  });

  it('con una venta a medias o sin productos, también se lee', async () => {
    servidor.productos = [];
    await crearElPin(servidor);
    dice(T.yaVale);
    await boton('Ajustes');
  });
});

describe('CA-17 · los avisos de «Inicio» se van al pasar a otra pantalla', () => {
  const conCerrados = async () => {
    guardarSesion();
    servidor.celulares = [{ ...SAMSUNG, este: true }];
    const app = await loSacaron(servidor);
    servidor.celulares = CINCO_AJENOS.slice(0, 2);
    await marcar();
    await entrarCon();
    return app;
  };
  const AVISOS: [string, () => Promise<{ getPathname(): string }>, string][] = [
    ['el PIN nuevo', () => crearElPin(servidor), T.yaVale],
    ['los celulares cerrados', conCerrados, T.cerramos(2)],
  ];

  it.each(AVISOS)('%s: ir a «Productos» y volver', async (_, entrar, texto) => {
    const app = await entrar();
    dice(texto);
    await pulsar('Productos');
    expect(app.getPathname()).toBe('/productos');
    noDice(texto);
    await pulsar('Inicio');
    expect(app.getPathname()).toBe('/inicio');
    noDice(texto);
  });

  it.each(AVISOS)('%s: ir a «Ajustes» y «Volver»', async (_, entrar, texto) => {
    const app = await entrar();
    await pulsar('Ajustes');
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/inicio');
    noDice(texto);
  });

  it('tocar «Cambiar mi PIN» y «Volver» tampoco lo repite', async () => {
    const app = await conCerrados();
    await pulsar(T.cambiar);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/inicio');
    noDice('Cerramos');
  });

  it.each(AVISOS)('%s: salir un momento de la app no es otra pantalla', async (_, entrar, texto) => {
    await entrar();
    await volverDelFondo(20);
    dice(texto);
  });
});

it('CA-17 · «Inicio» no dice nada a quien entra como siempre', async () => {
  await arrancar(EL_23, '/ingreso');
  await escribir('Tu celular', '900000001');
  await entrarCon();
  await tocable('Ajustes');
  noDice(T.yaVale, 'Cerramos');
  expect(hayBoton(T.cambiar)).toBe(false);
});
