// «Ya no entran más celulares», al ingresar con el tope lleno (spec 013, CA-21 y CA-22;
// contrato/valores.md, «Textos en la app» y «En el celular»; docs/diseno 33). Las medidas están en
// `medidas-celulares.test.tsx`.
import { router } from 'expo-router';
import { act, screen } from 'expo-router/testing-library';

import { cerrarApp } from '../productos/tests/catalogo';
import { desdeAbajo } from '../ventas/tests/alturas';
import { diceEnOrden, noDice, toqueSeco } from '../ventas/tests/anular';
import { boton, botones, leido, pulsar, seLee } from '../ventas/tests/pantallas';
import { apagado } from '../ventas/tests/sin-senal';
import { irA } from '../ventas/tests/ventas';
import {
  aLaVista,
  avanzar,
  avisos,
  BODEGA,
  campo,
  DISPOSITIVO,
  error,
  escribir,
  escrito,
  MENSAJE,
  nombresTocables,
  OTRO_TOKEN,
  prepararCelular,
  type Respuesta,
  sesionGuardada,
} from './tests/apoyo';
import {
  CINCO_AJENOS,
  EL_23,
  INFINIX,
  MOTO,
  OPPO,
  REDMI,
  SAMSUNG,
  SIN_NOMBRE,
} from './tests/celulares';
import {
  alTope,
  dondeEstaElPin,
  horasPartidas,
  marcados,
  NUMERO,
  opcionDe,
  PIN,
  TEXTO_013 as T,
} from './tests/pantallas-celulares';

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

const R = 'Redmi 23053RN02A';
const ingresos = () => servidor.de('ingresar').map((p) => p.cuerpo);
const abiertos = () => servidor.celulares.map((c) => c.id);
const INGRESO = { celular: NUMERO, pin: PIN, dispositivo: DISPOSITIVO };

async function elegir(nombre: string) {
  await toqueSeco(await opcionDe(nombre));
  await avanzar(300);
}

/** Otra vez en el formulario: con el número escrito y sin el PIN en ninguna parte. */
async function elFormularioSinPin() {
  await campo('Tu PIN');
  noDice(T.noEntran);
  expect(await escrito('Tu celular')).toBe(NUMERO);
  expect(await escrito('Tu PIN')).toBe('');
  expect(dondeEstaElPin()).toEqual([]);
}

describe('CA-21 · los cinco', () => {
  it('se ven con lo que ayuda a reconocerlos, ninguno marcado y el botón apagado', async () => {
    const app = await alTope(servidor);
    expect(app.getPathname()).toBe('/ingreso');
    diceEnOrden(
      'Ingresar', T.noEntran, T.eligeCual(5),
      'Samsung SM-A145M', 'Se usó hoy, 10:42 a. m.', 'Entró el 24 de noviembre',
      R, 'Se usó ayer, 6:15 p. m.', 'Entró el 2 de diciembre',
      'Motorola moto g54', 'OPPO A17',
      'Celular sin nombre', 'Se usó el 20 de diciembre, 4:40 p. m.', 'Entró el 8 de noviembre',
      T.eligeUno,
    );
    expect(marcados()).toEqual([]);
    expect(apagado(T.eligeUno)).toBe(true);
    expect(botones(/^Cerrar/)).toEqual([]);
    expect(leido()).not.toContain(T.este);
    expect(avisos()).toEqual([]);
    expect(horasPartidas()).toEqual([]);
    // Reemplaza al formulario, y el PIN no se muestra.
    expect(aLaVista().filter((e) => e.type === 'TextInput')).toEqual([]);
    expect(dondeEstaElPin()).toEqual([]);
    expect(ingresos()).toStrictEqual([INGRESO]);
  });

  it('el botón apagado no envía nada', async () => {
    await alTope(servidor);
    await toqueSeco(await boton(T.eligeUno));
    await avanzar(500);
    expect(ingresos()).toHaveLength(1);
  });

  it('se marca uno solo, y se puede cambiar', async () => {
    await alTope(servidor);
    await elegir(R);
    expect(marcados()).toEqual([R]);
    expect(apagado(T.cerrarYEntrar)).toBe(false);
    noDice(T.eligeUno);
    await elegir('OPPO A17');
    expect(marcados()).toEqual(['OPPO A17']);
    expect(ingresos()).toHaveLength(1);
  });

  it('tocar el botón cierra ese y entra, sin escribir el PIN otra vez', async () => {
    const app = await alTope(servidor);
    await elegir(R);
    await pulsar(T.cerrarYEntrar);
    await avanzar(500);
    expect(app.getPathname()).toBe('/inicio');
    expect(ingresos()).toStrictEqual([INGRESO, { ...INGRESO, cerrar: REDMI.id }]);
    expect(servidor.celulares).toHaveLength(5);
    expect(abiertos()).not.toContain(REDMI.id);
    expect(sesionGuardada()).toStrictEqual({ token: OTRO_TOKEN, bodega: BODEGA });
    expect(dondeEstaElPin()).toEqual([]);
  });

  it('dos toques envían un pedido, y mientras no se cambia de celular', async () => {
    const app = await alTope(servidor);
    await elegir(R);
    const soltar = servidor.retener('ingresar');
    const entrar = await boton(T.cerrarYEntrar);
    await toqueSeco(entrar);
    await toqueSeco(entrar);
    await avanzar(300);
    expect(ingresos()).toHaveLength(2);
    soltar('normal');
    await avanzar(500);
    expect(app.getPathname()).toBe('/inicio');
    expect(ingresos()).toHaveLength(2);
  });

  it('el número de la frase es cuántos trae la lista', async () => {
    servidor.responder('ingresar', {
      status: 409,
      cuerpo: {
        codigo: 'tope_de_celulares',
        mensaje: MENSAJE.topeDeCelulares,
        celulares: CINCO_AJENOS.slice(0, 3),
      },
    });
    await alTope(servidor);
    await seLee(T.eligeCual(3));
  });
});

describe('CA-21 · si algo cambia mientras elige', () => {
  it('si otro ocupó el lugar, sale la lista de ahora, sin nada marcado; elegir otra vez entra', async () => {
    const app = await alTope(servidor);
    await elegir(R);
    // El que eligió ya salió, y entró otro.
    servidor.celulares = [INFINIX, SAMSUNG, MOTO, OPPO, SIN_NOMBRE];
    await pulsar(T.cerrarYEntrar);
    await seLee(T.entroOtro);
    diceEnOrden(T.noEntran, T.eligeCual(5), 'Infinix', 'Se usó hoy, 10:44 a. m.', 'Entró hoy');
    expect(leido()).not.toContain(R);
    expect(marcados()).toEqual([]);
    expect(apagado(T.eligeUno)).toBe(true);
    expect(avisos()).toEqual([T.entroOtro]);
    await elegir('Infinix');
    await pulsar(T.cerrarYEntrar);
    await avanzar(500);
    expect(app.getPathname()).toBe('/inicio');
    expect(ingresos().at(-1)).toStrictEqual({ ...INGRESO, cerrar: INFINIX.id });
  });

  it('si en ese rato quedó un lugar, entra sin cerrar otro', async () => {
    const app = await alTope(servidor);
    await elegir(R);
    servidor.celulares = [SAMSUNG, MOTO, OPPO];
    await pulsar(T.cerrarYEntrar);
    await avanzar(500);
    expect(app.getPathname()).toBe('/inicio');
    expect(servidor.celulares).toHaveLength(4);
  });

  it.each<[string, Respuesta, string]>([
    ['sin respuesta', 'sin_conexion', MENSAJE.sinConexion],
    ['si se pierde la respuesta', 'se_pierde', MENSAJE.sinConexion],
    ['con un 503', error(503, 'no_disponible', MENSAJE.noDisponible), MENSAJE.noDisponible],
  ])('%s, el aviso sale encima del botón y lo elegido sigue marcado; repetir entra', async (_, respuesta, mensaje) => {
    const app = await alTope(servidor);
    await elegir(R);
    servidor.responder('ingresar', respuesta);
    await pulsar(T.cerrarYEntrar);
    await seLee(mensaje);
    expect(avisos()).toEqual([mensaje]);
    const [aviso] = aLaVista().filter(
      (e) => e.props.accessibilityRole === 'alert' || e.props.role === 'alert',
    );
    expect(desdeAbajo(aviso!).desde).toBeGreaterThanOrEqual(
      desdeAbajo(await boton(T.cerrarYEntrar)).hasta,
    );
    expect(marcados()).toEqual([R]);
    await pulsar(T.cerrarYEntrar);
    await avanzar(500);
    expect(app.getPathname()).toBe('/inicio');
    // Uno solo se cerró, aunque se haya pedido dos veces.
    expect(servidor.celulares).toHaveLength(5);
    expect(abiertos()).not.toContain(REDMI.id);
  });

  it.each<[string, Respuesta, string]>([
    ['un 401', error(401, 'credenciales_invalidas', MENSAJE.credenciales), MENSAJE.credenciales],
    [
      'un 429 por ingresos',
      error(429, 'demasiados_ingresos', MENSAJE.demasiadosIngresos, 7200),
      MENSAJE.demasiadosIngresos,
    ],
    [
      'un 429 por la conexión',
      error(429, 'conexion_frenada', MENSAJE.conexionFrenada, 3600),
      MENSAJE.conexionFrenada,
    ],
  ])('con %s vuelve al formulario con su aviso', async (_, respuesta, mensaje) => {
    await alTope(servidor);
    await elegir(R);
    servidor.responder('ingresar', respuesta);
    await pulsar(T.cerrarYEntrar);
    await seLee(mensaje);
    await elFormularioSinPin();
    expect(abiertos()).toContain(REDMI.id);
  });

  it('con el 429 por errores, a la espera de siempre; después, el formulario', async () => {
    await alTope(servidor);
    await elegir(R);
    servidor.responder('ingresar', error(429, 'demasiados_intentos', MENSAJE.demasiados, 60));
    await pulsar(T.cerrarYEntrar);
    await seLee(MENSAJE.demasiados);
    noDice(T.noEntran);
    expect(dondeEstaElPin()).toEqual([]);
    await avanzar(61_000);
    await pulsar('Probar de nuevo');
    await elFormularioSinPin();
  });
});

describe('CA-21 · el PIN se va con la pantalla', () => {
  it('«Volver» regresa al formulario con el número escrito y sin el PIN', async () => {
    await alTope(servidor);
    await elegir(R);
    await pulsar('Volver');
    await elFormularioSinPin();
    expect(avisos()).toEqual([]);
    // Sin escribirlo otra vez no se puede entrar.
    await pulsar('Ingresar');
    expect(ingresos()).toHaveLength(1);
    await escribir('Tu PIN', PIN);
    await pulsar('Ingresar');
    await seLee(T.noEntran);
    expect(marcados()).toEqual([]);
  });

  it('un enlace que abre otra pantalla lo borra: al volver no está ni se puede entrar con él', async () => {
    await alTope(servidor);
    await elegir(R);
    await act(() => router.push('/registro'));
    await avanzar(500);
    await campo('Nombre de tu bodega');
    expect(dondeEstaElPin()).toEqual([]);
    await act(() => router.back());
    await avanzar(500);
    await elFormularioSinPin();
    expect(ingresos()).toHaveLength(1);
  });

  it.each([
    `/ingreso?cerrar=${OPPO.id}&elegido=${OPPO.id}&celular_id=${OPPO.id}&pin=135790`,
    `/ingreso?cerrada=si&cerrar=${REDMI.id}`,
  ])('CA-24 · con la lista a la vista, %s no elige ni cierra ninguno', async (enlace) => {
    await alTope(servidor);
    await act(() => router.navigate(enlace));
    await avanzar(1000);
    expect(marcados()).toEqual([]);
    expect(botones(T.cerrarYEntrar)).toEqual([]);
    expect(ingresos()).toHaveLength(1);
    expect(servidor.celulares).toEqual(CINCO_AJENOS);
    expect(dondeEstaElPin('135790')).toEqual([]);
    expect(dondeEstaElPin()).toEqual([]);
  });

  it('una respuesta que llega después de «Volver» no trae la lista de vuelta', async () => {
    await alTope(servidor);
    await elegir(R);
    const soltar = servidor.retener('ingresar');
    await pulsar(T.cerrarYEntrar);
    const [volver] = botones('Volver');
    await toqueSeco(volver!);
    await avanzar(300);
    if (leido().includes(T.noEntran)) {
      // «Volver» espera a la respuesta: también vale.
      soltar(error(503, 'no_disponible', MENSAJE.noDisponible));
      await avanzar(300);
      await pulsar('Volver');
      return elFormularioSinPin();
    }
    soltar({
      status: 409,
      cuerpo: {
        codigo: 'tope_de_celulares',
        mensaje: MENSAJE.topeDeCelulares,
        celulares: CINCO_AJENOS,
      },
    });
    await avanzar(500);
    await elFormularioSinPin();
  });
});

describe('CA-22 · con la lista vacía', () => {
  it.each<[string, () => void]>([
    [
      'entra un vendedor',
      () => {
        servidor.entraUnVendedor = true;
      },
    ],
    [
      'llega mal formada',
      () =>
        servidor.responder('ingresar', {
          status: 409,
          cuerpo: { codigo: 'tope_de_celulares', mensaje: MENSAJE.topeDeCelulares, celulares: 5 },
        }),
    ],
  ])('porque %s: que se lo pida al dueño, y ningún botón más que «Volver»', async (_, preparar) => {
    preparar();
    await alTope(servidor);
    diceEnOrden('Ingresar', T.noEntran, T.pideleAlDueno);
    noDice(T.eligeUno, 'Elige cuál cerrar');
    expect(nombresTocables()).toEqual(['Volver']);
    expect(screen.queryAllByRole('radio')).toEqual([]);
    await pulsar('Volver');
    await elFormularioSinPin();
  });
});
