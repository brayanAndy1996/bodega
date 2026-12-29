// CA-17 (spec 021): «Olvidé mi PIN» y «Mi número ya tiene cuenta» (contrato/valores.md, «En la app»;
// docs/diseno 43, 19b y 22c), y por dónde se llega. Con el contacto que no hay, que tarda, que no llega o
// que no sirve, y con un servidor de antes de la 021.
import { Linking } from 'react-native';

import { cerrarApp } from '../productos/tests/catalogo';
import { dice, diceEnOrden, hayBoton, noDice, toqueSeco } from '../ventas/tests/anular';
import { teclaAtras } from '../productos/tests/stock';
import { arrancar, boton, botones, leido, pulsar, seLee } from '../ventas/tests/pantallas';
import { irA } from '../ventas/tests/ventas';
import {
  avanzar,
  bloqueo,
  campo,
  error,
  escribir,
  escrito,
  expuestoEnAlgunLado,
  guardarSesion,
  llenarRegistro,
  MENSAJE,
  prepararCelular,
} from './tests/apoyo';
import { EL_23 } from './tests/celulares';
import {
  CELULAR,
  CONTACTO,
  dondeEsta,
  enlaceWhatsapp,
  enOlvide,
  enYaTiene,
  entrarCon,
  huellasDe,
  PASOS_CON_CONTACTO,
  PASOS_SIN_CONTACTO,
  PIN_NUEVO,
  sonLosPasos,
  TEXTO_021 as T,
  tituloEs,
} from './tests/pin-olvidado';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
let abrir: jest.SpyInstance;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_23);
  servidor = prepararCelular();
  abrir = jest.spyOn(Linking, 'openURL');
  abrir.mockReset().mockResolvedValue(true);
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const abiertos = () => abrir.mock.calls.map(([url]) => url as string);
/** El de Android trae el enlace entero en su error. */
const noAbre = () =>
  abrir.mockImplementation((url: string) => Promise.reject(new Error(`No se pudo: ${url}`)));
/** Por muchas veces que lo pida. */
const sinSenal = () => Array.from({ length: 50 }, () => 'sin_conexion' as const);
const ANTES = 'te enviaremos un PIN nuevo';

describe('CA-17 · «¿Olvidaste tu PIN?» abre «Olvidé mi PIN»', () => {
  it('en «Ingreso», y «Volver» regresa', async () => {
    const app = await arrancar(EL_23, '/ingreso');
    await campo('Tu PIN');
    noDice(ANTES);
    await pulsar(T.olvidaste);
    await avanzar(500);
    expect(app.getPathname()).toBe('/pin-olvidado');
    tituloEs(T.olvide);
    noDice(ANTES);
    await pulsar('Volver');
    await campo('Tu PIN');
    expect(app.getPathname()).toBe('/ingreso');
  });

  it('en «Espera un momento»', async () => {
    servidor.responder('ingresar', bloqueo(900));
    const app = await arrancar(EL_23, '/ingreso');
    await entrarCon();
    await seLee('Espera un momento');
    await pulsar(T.olvidaste);
    await avanzar(500);
    expect(app.getPathname()).toBe('/pin-olvidado');
    sonLosPasos(PASOS_CON_CONTACTO);
  });

  it('en «Cambiar mi PIN», debajo de «Tu PIN de ahora»', async () => {
    guardarSesion();
    const app = await arrancar(EL_23, '/cambiar-pin');
    await campo('Tu PIN de ahora');
    diceEnOrden('Tu PIN de ahora', T.olvidaste, 'Tu PIN nuevo');
    await pulsar(T.olvidaste);
    await avanzar(500);
    expect(app.getPathname()).toBe('/pin-olvidado');
    await pulsar('Volver');
    await campo('Tu PIN de ahora');
  });
});

describe('CA-17 · «Olvidé mi PIN»', () => {
  it('con contacto: los pasos, los dos botones y lo de debajo', async () => {
    await enOlvide();
    tituloEs(T.olvide);
    sonLosPasos(PASOS_CON_CONTACTO);
    diceEnOrden(T.escribir, T.tengoCodigo);
    noDice(T.escribele, T.sinInternet, T.siEsTuya);
    // El número no se muestra mientras WhatsApp se pueda abrir.
    expect(expuestoEnAlgunLado(CONTACTO)).toEqual([]);
    expect(servidor.pedidos.map((p) => p.operacion)).toEqual(['ayuda']);
  });

  it.each<[string, () => void]>([
    ['sin configurar', () => (servidor.contacto = null)],
    ['que no viene', () => servidor.responder('ayuda', { status: 200, cuerpo: {} })],
    ['en un servidor anterior, que da 404', () => (servidor.esAnterior = true)],
  ])('sin contacto, %s: el otro paso 1, y solo «Ya tengo mi código»', async (_, poner) => {
    poner();
    await enOlvide();
    sonLosPasos(PASOS_SIN_CONTACTO);
    noDice(T.escribenos, T.sinInternet);
    expect(hayBoton(T.escribir)).toBe(false);
    await pulsar(T.tengoCodigo);
    await campo(T.codigo);
  });

  it.each(['51900000009', '90000000', '9000000090', '900000009?text=x', 'https://ajeno.prueba/9', ''])(
    'un contacto que no son 9 cifras vale como vacío: «%s»',
    async (whatsapp) => {
      servidor.responder('ayuda', { status: 200, cuerpo: { whatsapp } });
      const app = await enOlvide();
      sonLosPasos(PASOS_SIN_CONTACTO);
      expect(hayBoton(T.escribir)).toBe(false);
      if (whatsapp) expect(dondeEsta(app, whatsapp)).toEqual([]);
    },
  );

  it('«Escribir por WhatsApp» abre el chat con su texto, una vez aunque se toque dos', async () => {
    const app = await enOlvide();
    const escribirle = await boton(T.escribir);
    await toqueSeco(escribirle);
    await toqueSeco(escribirle);
    await avanzar(300);
    expect(abiertos()).toEqual([enlaceWhatsapp(T.mensajeOlvide)]);
    noDice('Tu celular no pudo abrir WhatsApp');
    expect(dondeEsta(app, CONTACTO)).toEqual([]);
  });

  it('si WhatsApp no se abre, dice a qué número; al abrirse, deja de decirlo', async () => {
    noAbre();
    const app = await enOlvide();
    await pulsar(T.escribir);
    dice(T.noSeAbrio);
    // A la vista sí; en la consola, el almacén o la dirección, no.
    expect(huellasDe(app, CONTACTO)).toEqual([]);
    expect(expuestoEnAlgunLado('wa.me')).toEqual([]);
    abrir.mockResolvedValue(true);
    await pulsar(T.escribir);
    noDice('Tu celular no pudo abrir WhatsApp');
    expect(abiertos()).toHaveLength(2);
  });

  it('el contacto no queda en la pantalla siguiente', async () => {
    noAbre();
    const app = await enOlvide();
    await pulsar(T.escribir);
    await pulsar(T.tengoCodigo);
    await campo(T.codigo);
    expect(leido().replace(/\s/g, '')).not.toContain(CONTACTO);
    expect(huellasDe(app, CONTACTO)).toEqual([]);
  });

  it('sin internet lo dice, y quien ya tiene su código sigue', async () => {
    servidor.cortado = true;
    await enOlvide();
    await seLee(T.sinInternet);
    // Sin saber a quién escribirle, va como sin contacto.
    sonLosPasos(PASOS_SIN_CONTACTO);
    noDice(T.escribenos);
    expect(hayBoton(T.escribir)).toBe(false);
    await pulsar(T.tengoCodigo);
    await campo(T.codigo);
  });

  it('cuando vuelve el internet, se puede escribir sin salir de la pantalla', async () => {
    servidor.cortado = true;
    await enOlvide();
    await seLee(T.sinInternet);
    servidor.cortado = false;
    await avanzar(60_000);
    noDice(T.sinInternet);
    sonLosPasos(PASOS_CON_CONTACTO);
    await pulsar(T.escribir);
    expect(abiertos()).toEqual([enlaceWhatsapp(T.mensajeOlvide)]);
  });

  it('si no contesta nunca, a los 10 segundos dice que necesita internet', async () => {
    servidor.responder('ayuda', 'colgado', 'colgado', 'colgado');
    await enOlvide();
    await avanzar(10_000);
    await seLee(T.sinInternet);
  });

  it('mientras el contacto tarda se puede seguir, y al llegar no saca de donde está', async () => {
    const soltar = servidor.retener('ayuda');
    const app = await enOlvide();
    noDice(T.sinInternet);
    await pulsar(T.tengoCodigo);
    await escribir(T.codigo, '1234');
    soltar('normal');
    await avanzar(1000);
    expect(app.getPathname()).toBe('/crear-pin');
    expect(await escrito(T.codigo)).toBe('1234');
    await pulsar('Volver');
    sonLosPasos(PASOS_CON_CONTACTO);
    expect(hayBoton(T.escribir)).toBe(true);
  });
});

describe('CA-17 · «Registro» con un celular que ya tiene cuenta', () => {
  async function registrar(respuesta: ReturnType<typeof error>, mensaje: string) {
    servidor.responder('registrar_bodega', respuesta);
    await pulsar('Crear mi bodega');
    await seLee(mensaje);
  }
  const yaRegistrado = error(409, 'celular_registrado', MENSAJE.celularRegistrado);

  it('«Yo no creé esa cuenta» sale debajo del aviso, y solo con ese error', async () => {
    await arrancar(EL_23, '/registro');
    await llenarRegistro();
    expect(hayBoton(T.yoNo)).toBe(false);
    await registrar(error(422, 'pin_facil', MENSAJE.pinFacil), MENSAJE.pinFacil);
    expect(hayBoton(T.yoNo)).toBe(false);
    await registrar(yaRegistrado, MENSAJE.celularRegistrado);
    diceEnOrden(MENSAJE.celularRegistrado, T.yoNo);
    expect(botones(T.yoNo)).toHaveLength(1);
    await registrar(error(503, 'no_disponible', MENSAJE.noDisponible), MENSAJE.noDisponible);
    expect(hayBoton(T.yoNo)).toBe(false);
  });

  it('abre «Mi número ya tiene cuenta», con sus textos y su mensaje', async () => {
    const app = await enYaTiene(servidor);
    tituloEs(T.yaTiene);
    diceEnOrden(T.yaTiene, T.siEsTuya, T.siEsDeOtro, T.escribir, T.tengoCuenta);
    noDice(T.escribenos, T.teEnviaremos, T.conEse, T.perdisteElChip, T.tengoCodigo);
    expect(expuestoEnAlgunLado(CONTACTO)).toEqual([]);
    await pulsar(T.escribir);
    expect(abiertos()).toEqual([enlaceWhatsapp(T.mensajeAjena)]);
    // Lo que se escribió en «Registro» no viaja a esta pantalla.
    for (const secreto of [CELULAR, PIN_NUEVO]) {
      expect(huellasDe(app, secreto)).toEqual([]);
      expect(leido().replace(/\s/g, '')).not.toContain(secreto);
    }
  });

  it('el botón de atrás del celular vuelve al formulario, con lo escrito', async () => {
    const atras = teclaAtras();
    const app = await enYaTiene(servidor);
    await atras();
    expect(app.getPathname()).toBe('/registro');
    noDice(T.yaTiene, T.siEsTuya);
    expect(await escrito('Nombre de tu bodega')).toBe('Bodega inventada');
    expect(String(await escrito('Tu celular')).replace(/ /g, '')).toBe(CELULAR);
    await boton('Crear mi bodega');
  });

  it('«Ya tengo cuenta» lleva a «Ingreso», sin la opción de cerrar', async () => {
    const app = await enYaTiene(servidor);
    await pulsar(T.tengoCuenta);
    await campo('Tu PIN');
    expect(app.getPathname()).toBe('/ingreso');
    noDice(T.cerrarOtros);
  });

  it('si WhatsApp no se abre, dice a qué número', async () => {
    noAbre();
    await enYaTiene(servidor);
    await pulsar(T.escribir);
    dice(T.noSeAbrio);
    expect(expuestoEnAlgunLado('wa.me')).toEqual([]);
  });

  it.each<[string, () => void]>([
    ['sin contacto', () => (servidor.contacto = null)],
    ['con un servidor anterior', () => (servidor.esAnterior = true)],
    ['si el contacto no llega', () => servidor.responder('ayuda', ...sinSenal())],
  ])('%s dice a quién escribirle, no hay botón de WhatsApp, y se puede entrar', async (_, poner) => {
    poner();
    await enYaTiene(servidor);
    diceEnOrden(T.yaTiene, T.siEsTuya, T.siEsDeOtroSinContacto, T.tengoCuenta);
    noDice(T.siEsDeOtro, 'escríbenos');
    expect(hayBoton(T.escribir)).toBe(false);
    await pulsar(T.tengoCuenta);
    await campo('Tu PIN');
  });
});
