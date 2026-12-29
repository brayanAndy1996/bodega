// CA-17 y CA-18 (spec 021): «Crear mi PIN nuevo» (contrato/valores.md, «En la app» y «Leer el código»;
// docs/diseno 44). Pegar el mensaje, ir a WhatsApp y volver, no tener respuesta, y dónde NO quedan el código
// ni el PIN.
import { router } from 'expo-router';
import { act } from 'expo-router/testing-library';

import { cerrarApp } from '../productos/tests/catalogo';
import { dice, diceEnOrden, hayBoton, noDice } from '../ventas/tests/anular';
import { apagado } from '../ventas/tests/sin-senal';
import { celularCerrado, enIngreso, IDS } from '../ventas/tests/marcadas';
import { arrancar, boton, leido, pulsar, seLee } from '../ventas/tests/pantallas';
import { irA } from '../ventas/tests/ventas';
import {
  avanzar,
  avisos,
  BODEGA,
  cambiarEstado,
  campo,
  DISPOSITIVO,
  error,
  escribir,
  fallas,
  guardarSesion,
  MENSAJE,
  ocupados,
  pasesGuardados,
  prepararCelular,
  type Puesta,
  sesionGuardada,
  tocable,
  token,
  TOKEN,
  volverDelFondo,
} from './tests/apoyo';
import { EL_23, TRES } from './tests/celulares';
import { mensajeDelPanel } from './tests/mensaje-del-panel';
import { conPlataforma } from './tests/plataforma';
import {
  CELULAR,
  CODIGO,
  CODIGO_AGRUPADO,
  CREADO,
  crearElPin,
  dondeEsta,
  enCasillas,
  enCrear,
  huellasDe,
  llenarCrear,
  PIN_NUEVO,
  TEXTO_021 as T,
  tituloEs,
  valorDe,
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

const pedidos = () => servidor.de('crear_pin_con_codigo');
const codigoCreado = () => servidor.crearCodigo(CELULAR, CODIGO, CREADO);
const CASILLAS = [T.celular, T.codigo, T.pin, T.repite];
/** Cómo está cada casilla, con el celular y el código sin espacios. */
const loEscrito = async () => {
  const valores = [];
  for (const casilla of CASILLAS) {
    valores.push((await valorDe(casilla)).replace(/ /g, ''));
  }
  return valores;
};
const VACIAS = ['', '', '', ''];
const LLENAS = [CELULAR, CODIGO, PIN_NUEVO, PIN_NUEVO];
const SIN_LOS_PIN = [CELULAR, CODIGO, '', ''];

/** Entró: «Inicio», con la sesión nueva guardada como al ingresar. */
function entro(app: { getPathname(): string }) {
  expect(app.getPathname()).toBe('/inicio');
  expect(sesionGuardada()).toEqual({ token: token(1), bodega: BODEGA });
}

describe('CA-17 · «Crear mi PIN nuevo»', () => {
  it('sus textos en orden, y las casillas vacías', async () => {
    const app = await enCrear();
    expect(app.getPathname()).toBe('/crear-pin');
    tituloEs(T.crear);
    diceEnOrden(
      T.crear, T.celular, '+51', T.codigo, T.pegar, T.pin, T.noUses, T.repite, T.nota, T.boton,
    );
    expect(await loEscrito()).toEqual(VACIAS);
    expect(avisos()).toEqual([]);
    expect(pedidos()).toEqual([]);
  });

  it('los PIN van ocultos, el código a la vista, y los tres con teclado de números', async () => {
    await enCrear();
    for (const casilla of [T.codigo, T.pin, T.repite]) {
      const { props } = await campo(casilla);
      expect(['number-pad', 'numeric']).toContain(props.keyboardType ?? props.inputMode);
      expect(Boolean(props.secureTextEntry)).toBe(casilla !== T.codigo);
    }
  });

  it('manda lo escrito, limpio, y entra como un ingreso', async () => {
    servidor.celulares = TRES;
    const app = await crearElPin(servidor);
    entro(app);
    const [pedido, ...otros] = pedidos();
    expect(otros).toEqual([]);
    const { dispositivo, celular, modelo, ...cuerpo } = pedido!.cuerpo!;
    expect(cuerpo).toStrictEqual({ codigo: CODIGO, nuevo: PIN_NUEVO });
    expect(celular!.replace(/ /g, '')).toBe(CELULAR);
    expect(dispositivo).toMatch(/^[0-9a-f-]{36}$/);
    expect(modelo ?? null).toBeNull();
    expect(pasesGuardados()).toStrictEqual([[CELULAR, token(1), BODEGA.id]]);
    // No queda nada atrás: «Volver» no lleva otra vez al código.
    expect(app.getRouterState()).toMatchObject({ index: 0 });
  });

  it('dice qué celular es, como al ingresar', async () => {
    conPlataforma({ Manufacturer: 'samsung', Brand: 'samsung', Model: 'SM-A145M' });
    await crearElPin(servidor);
    expect(pedidos()[0]!.cuerpo!.modelo).toMatch(/SM-A145M/);
  });

  it('desde «Cambiar mi PIN», con la sesión abierta: la reemplaza', async () => {
    guardarSesion();
    servidor.crearCodigo(CELULAR, CODIGO, CREADO);
    const app = await arrancar(EL_23, '/cambiar-pin');
    await pulsar(T.olvidaste);
    await pulsar(T.tengoCodigo);
    await llenarCrear();
    await pulsar(T.boton);
    await avanzar(61_000);
    entro(app);
    expect(pedidos()[0]!.cuerpo!.dispositivo).toBe(DISPOSITIVO);
    noDice(MENSAJE.pinRestablecido);
  });

  it('un celular cerrado por el código envía sus 6 ventas, una vez cada una', async () => {
    celularCerrado(servidor);
    servidor.olvidarToken(TOKEN);
    codigoCreado();
    const app = await enIngreso();
    await seLee('6 ventas');
    await pulsar(T.olvidaste);
    await pulsar(T.tengoCodigo);
    await llenarCrear();
    await pulsar(T.boton);
    await avanzar(60_000);
    entro(app);
    const conLaNueva = servidor.entregadas().filter(([, suyo]) => suyo === token(1));
    expect(conLaNueva.map(([id]) => id).sort()).toEqual([...IDS].sort());
    expect(servidor.ventas()).toHaveLength(6);
  });
});

describe('CA-18 · pegar y escribir el código', () => {
  it('el mensaje entero deja los 12 números, y con ellos se entra', async () => {
    codigoCreado();
    const app = await enCrear();
    const mensaje = mensajeDelPanel();
    // Android corta lo pegado en `maxLength`: ahí se perdería el código.
    const { maxLength } = (await campo(T.codigo)).props as { maxLength?: number };
    expect(maxLength ?? Infinity).toBeGreaterThan(mensaje.length + 100);
    await escribir(T.codigo, mensaje);
    expect(await valorDe(T.codigo)).toBe(CODIGO_AGRUPADO);
    await llenarCrear({ codigo: mensaje });
    await pulsar(T.boton);
    await avanzar(1000);
    entro(app);
    expect(pedidos()[0]!.cuerpo!.codigo).toBe(CODIGO);
  });

  it.each(['123456789012', '1234-5678-9012', '1234 5678 9012'])('«%s» se ve agrupado', async (que) => {
    await enCrear();
    await escribir(T.codigo, que);
    expect(await valorDe(T.codigo)).toBe(CODIGO_AGRUPADO);
  });

  it('un segundo mensaje, pegado detrás del primer código, es el que se envía', async () => {
    servidor.crearCodigo(CELULAR, '222233334444', CREADO);
    const app = await enCrear();
    await llenarCrear({ codigo: mensajeDelPanel() });
    await escribir(T.codigo, `${await valorDe(T.codigo)}${mensajeDelPanel('2222 3333 4444')}`);
    expect(await valorDe(T.codigo)).toBe('2222 3333 4444');
    await pulsar(T.boton);
    await avanzar(1000);
    entro(app);
    expect(pedidos().map(({ cuerpo }) => cuerpo!.codigo)).toEqual(['222233334444']);
  });

  it('se puede escribir cifra por cifra, y corregir una', async () => {
    await enCrear();
    for (const cifra of CODIGO) await escribir(T.codigo, `${await valorDe(T.codigo)}${cifra}`);
    expect(await valorDe(T.codigo)).toBe(CODIGO_AGRUPADO);
    await escribir(T.codigo, '1234 5678 901');
    expect(await valorDe(T.codigo)).toBe('1234 5678 901');
  });

  it.each(['1234 5678 901', '1234567890123'])(
    '«%s» queda como se escribió, y el botón dice cuántos son',
    async (mal) => {
      await enCrear();
      await llenarCrear({ codigo: mal });
      expect(await valorDe(T.codigo)).toBe(mal);
      noDice(T.docenumeros);
      await pulsar(T.boton);
      dice(T.docenumeros);
      expect(pedidos()).toEqual([]);
      // Corregido, se envía.
      codigoCreado();
      await escribir(T.codigo, CODIGO);
      await pulsar(T.boton);
      expect(pedidos()).toHaveLength(1);
      noDice(T.docenumeros);
    },
  );

  it.each<[string, Parameters<typeof llenarCrear>[0]]>([
    ['el celular', { celular: '' }],
    ['el código', { codigo: '' }],
    ['el PIN nuevo', { pin: '', repetido: PIN_NUEVO }],
    ['repetir el PIN', { repetido: '' }],
    ['una cifra del PIN', { pin: '13579' }],
  ])('si falta %s no se envía nada', async (_, datos) => {
    await enCrear();
    await llenarCrear(datos);
    await pulsar(T.boton);
    expect(pedidos()).toEqual([]);
  });

  it('dos PIN distintos: lo dice y no envía', async () => {
    await enCrear();
    await llenarCrear({ repetido: '135791' });
    await pulsar(T.boton);
    expect(avisos()).toEqual([T.distintos]);
    expect(pedidos()).toEqual([]);
  });

  it('dos toques son un pedido, y mientras espera se dice ocupado', async () => {
    codigoCreado();
    const soltar = servidor.retener('crear_pin_con_codigo');
    const app = await enCrear();
    await llenarCrear();
    const { onClick } = (await boton(T.boton)).props as { onClick: (evento: object) => void };
    // Los dos antes de que la pantalla alcance a dibujar nada.
    await act(() => {
      onClick({});
      onClick({});
    });
    await avanzar(300);
    expect(ocupados()).toHaveLength(1);
    soltar('normal');
    await avanzar(1000);
    expect(pedidos()).toHaveLength(1);
    entro(app);
  });
});

describe('CA-17 · lo que dice el servidor', () => {
  it('código errado: el mensaje y «Pedir otro código», que lleva a «Olvidé mi PIN»', async () => {
    const app = await enCrear();
    await llenarCrear();
    await pulsar(T.boton);
    await seLee(MENSAJE.codigoErrado);
    diceEnOrden(MENSAJE.codigoErrado, T.pedirOtro);
    expect(avisos().join()).toContain(MENSAJE.codigoErrado);
    noDice(T.sinRespuesta);
    // El celular y el código quedan para revisarlos.
    expect((await loEscrito()).slice(0, 2)).toEqual([CELULAR, CODIGO]);
    await pulsar(T.pedirOtro);
    await avanzar(500);
    expect(app.getPathname()).toBe('/pin-olvidado');
    tituloEs(T.olvide);
    for (const secreto of [CODIGO, PIN_NUEVO]) expect(dondeEsta(app, secreto)).toEqual([]);
  });

  it.each<[string, Puesta, string]>([
    ['un PIN fácil', error(422, 'pin_facil', MENSAJE.pinFacil), MENSAJE.pinFacil],
    ['un celular mal escrito', error(422, 'celular_invalido', MENSAJE.celularInvalido), MENSAJE.celularInvalido],
    [
      'la conexión frenada',
      error(429, 'conexion_frenada', MENSAJE.conexionFrenada, 1800),
      MENSAJE.conexionFrenada,
    ],
  ])('%s: solo su mensaje, y se puede corregir', async (_, respuesta, mensaje) => {
    codigoCreado();
    servidor.responder('crear_pin_con_codigo', respuesta);
    const app = await enCrear();
    await llenarCrear();
    await pulsar(T.boton);
    await seLee(mensaje);
    expect(avisos()).toEqual([mensaje]);
    expect(hayBoton(T.pedirOtro)).toBe(false);
    await llenarCrear();
    await pulsar(T.boton);
    await avanzar(1000);
    entro(app);
  });

  it('un servidor anterior, que no tiene la ruta, no deja la pantalla cargando', async () => {
    servidor.esAnterior = true;
    const app = await enCrear();
    await llenarCrear();
    await pulsar(T.boton);
    await avanzar(11_000);
    expect(ocupados()).toEqual([]);
    expect(avisos()).toHaveLength(1);
    expect(app.getPathname()).toBe('/crear-pin');
  });
});

describe('CA-18 · sin respuesta', () => {
  it.each<[string, Puesta]>([
    ['se usó y la respuesta se perdió', 'se_pierde'],
    ['no llegó al servidor', 'sin_conexion'],
    ['contestó otra cosa', { status: 201, texto: '<html></html>' }],
    // La base pudo guardarlo sin alcanzar a responder, como al cambiar el PIN (003).
    ['la base se cayó al guardar', error(503, 'no_disponible', MENSAJE.noDisponible)],
  ])('%s: la app lo dice, y se prueba otra vez con lo mismo', async (_, respuesta) => {
    codigoCreado();
    servidor.responder('crear_pin_con_codigo', respuesta);
    const app = await enCrear();
    await llenarCrear();
    await pulsar(T.boton);
    await seLee(T.sinRespuesta);
    expect(avisos()).toEqual([T.sinRespuesta]);
    expect(await loEscrito()).toEqual(LLENAS);
    expect(sesionGuardada()).toBeUndefined();
    // No se reenvía solo.
    await avanzar(30_000);
    expect(pedidos()).toHaveLength(1);
    await pulsar(T.boton);
    await avanzar(1000);
    expect(pedidos()).toHaveLength(2);
    if (respuesta === 'se_pierde') {
      // Ya se había usado: el mensaje manda a entrar con el PIN nuevo.
      await seLee(MENSAJE.codigoErrado);
      noDice(T.sinRespuesta);
    } else entro(app);
  });

  it('si no contesta nunca, lo dice a los 10 segundos', async () => {
    servidor.responder('crear_pin_con_codigo', 'colgado');
    await enCrear();
    await llenarCrear();
    await pulsar(T.boton);
    await avanzar(9_000);
    noDice(T.sinRespuesta);
    await avanzar(1_500);
    dice(T.sinRespuesta);
    expect(ocupados()).toEqual([]);
  });
});

describe('CA-17 · «Crear mi PIN nuevo» sin internet', () => {
  it('lo dice antes de que falle, con el botón apagado, y se puede ir escribiendo', async () => {
    servidor.cortado = true;
    await enCrear();
    await avanzar(1000);
    dice(T.crearSinInternet);
    expect(apagado(T.boton)).toBe(true);
    await llenarCrear({ codigo: mensajeDelPanel() });
    expect(await loEscrito()).toEqual(LLENAS);
    await pulsar(T.boton);
    expect(pedidos()).toEqual([]);
    noDice(T.sinRespuesta);
  });

  it('al volver la señal se enciende solo en 60 segundos o menos, sin perder lo escrito', async () => {
    codigoCreado();
    servidor.cortado = true;
    const app = await enCrear();
    await avanzar(1000);
    await llenarCrear();
    dice(T.crearSinInternet);
    servidor.cortado = false;
    await avanzar(60_000);
    noDice(T.crearSinInternet);
    expect(apagado(T.boton)).toBe(false);
    expect(await loEscrito()).toEqual(LLENAS);
    await pulsar(T.boton);
    await avanzar(1000);
    entro(app);
  });

  it('con internet, o con un servidor anterior, no lo dice', async () => {
    await enCrear();
    await avanzar(1000);
    noDice(T.crearSinInternet);
    expect(apagado(T.boton)).toBe(false);
    await pulsar('Volver');
    servidor.esAnterior = true;
    await pulsar(T.tengoCodigo);
    await avanzar(1000);
    noDice(T.crearSinInternet);
    expect(apagado(T.boton)).toBe(false);
  });
});

describe('CA-18 · ir a WhatsApp y volver', () => {
  it('borra solo los dos PIN', async () => {
    await enCrear();
    await llenarCrear();
    await volverDelFondo(40);
    expect(await loEscrito()).toEqual(SIN_LOS_PIN);
    expect(enCasillas(PIN_NUEVO)).toEqual([]);
  });

  it('se borran al irse, no al volver', async () => {
    await enCrear();
    await llenarCrear();
    await cambiarEstado('background');
    await avanzar(100);
    expect(enCasillas(PIN_NUEVO)).toEqual([]);
  });

  it('una llamada o las notificaciones no borran nada', async () => {
    await enCrear();
    await llenarCrear();
    await cambiarEstado('inactive');
    await cambiarEstado('active');
    await avanzar(500);
    expect(await loEscrito()).toEqual(LLENAS);
  });

  it('con el pedido en camino: se borran, y la respuesta entra igual', async () => {
    codigoCreado();
    const soltar = servidor.retener('crear_pin_con_codigo');
    const app = await enCrear();
    await llenarCrear();
    await pulsar(T.boton);
    await cambiarEstado('background');
    await avanzar(100);
    expect(enCasillas(PIN_NUEVO)).toEqual([]);
    await cambiarEstado('active');
    soltar('normal');
    await avanzar(1000);
    entro(app);
    dice(T.yaVale);
  });

  it('a medio llenar, el código recién pegado sigue ahí', async () => {
    await enCrear();
    await escribir(T.celular, CELULAR);
    await volverDelFondo(60);
    await escribir(T.codigo, mensajeDelPanel());
    await volverDelFondo(60);
    expect(await loEscrito()).toEqual(SIN_LOS_PIN);
  });
});

describe('CA-18 y CA-20 · el código y los PIN no quedan en ningún lado', () => {
  it('al salir de la pantalla se va todo', async () => {
    const app = await enCrear();
    await llenarCrear({ codigo: mensajeDelPanel() });
    await pulsar('Volver');
    await avanzar(500);
    for (const secreto of [CODIGO, PIN_NUEVO, CELULAR]) expect(dondeEsta(app, secreto)).toEqual([]);
    await pulsar(T.tengoCodigo);
    await campo(T.codigo);
    expect(await loEscrito()).toEqual(VACIAS);
  });

  it('debajo de otra pantalla tampoco queda nada, y al volver está vacía', async () => {
    const app = await enCrear();
    await llenarCrear();
    await pulsar(T.boton);
    await seLee(MENSAJE.codigoErrado);
    // Un enlace, por ejemplo, la tapa sin cerrarla.
    await act(() => router.push('/ingreso'));
    await avanzar(500);
    expect(app.getPathname()).toBe('/ingreso');
    for (const secreto of [CODIGO, PIN_NUEVO, CELULAR]) expect(dondeEsta(app, secreto)).toEqual([]);
    await act(() => router.back());
    await avanzar(500);
    expect(app.getPathname()).toBe('/crear-pin');
    expect(await loEscrito()).toEqual(VACIAS);
    noDice(MENSAJE.codigoErrado);
  });

  it('tras «Pedir otro código» y volver con el nuevo, las casillas están vacías', async () => {
    await enCrear();
    await llenarCrear();
    await pulsar(T.boton);
    await pulsar(T.pedirOtro);
    await avanzar(500);
    expect(enCasillas(CODIGO)).toEqual([]);
    await pulsar(T.tengoCodigo);
    await campo(T.codigo);
    expect(await loEscrito()).toEqual(VACIAS);
    noDice(MENSAJE.codigoErrado);
  });

  it('tras entrar, no están en «Inicio», en lo guardado, en el historial ni en la consola', async () => {
    const app = await crearElPin(servidor);
    entro(app);
    for (const secreto of [CODIGO, PIN_NUEVO]) expect(dondeEsta(app, secreto)).toEqual([]);
  });

  it.each<[string, Puesta]>([
    ['un código errado', 'normal'],
    ['sin conexión', 'sin_conexion'],
    ['una página web', { status: 200, texto: `<html>${CODIGO} ${PIN_NUEVO}</html>` }],
    ['un 503', error(503, 'no_disponible', MENSAJE.noDisponible)],
  ])('con %s tampoco', async (_, respuesta) => {
    servidor.responder('crear_pin_con_codigo', respuesta);
    const app = await enCrear();
    await llenarCrear();
    await pulsar(T.boton);
    await avanzar(1000);
    expect(avisos()).toHaveLength(1);
    for (const secreto of [CODIGO, PIN_NUEVO]) expect(huellasDe(app, secreto)).toEqual([]);
    expect(avisos().join().replace(/\s/g, '')).not.toContain(CODIGO);
  });

  it('si el celular no puede guardar la sesión, lo dice y no los escribe en la consola', async () => {
    fallas.guardar.add('sesion');
    const app = await crearElPin(servidor);
    expect(app.getPathname()).toBe('/crear-pin');
    expect(ocupados()).toEqual([]);
    dice('Tu celular no pudo guardar los datos.');
    for (const secreto of [CODIGO, PIN_NUEVO]) expect(huellasDe(app, secreto)).toEqual([]);
  });

  it('salir con el pedido en camino: la respuesta no los trae de vuelta', async () => {
    codigoCreado();
    const soltar = servidor.retener('crear_pin_con_codigo');
    const app = await enCrear();
    await llenarCrear();
    await pulsar(T.boton);
    await pulsar('Volver');
    await avanzar(500);
    for (const secreto of [CODIGO, PIN_NUEVO]) expect(dondeEsta(app, secreto)).toEqual([]);
    soltar('normal');
    await avanzar(1000);
    for (const secreto of [CODIGO, PIN_NUEVO]) expect(dondeEsta(app, secreto)).toEqual([]);
    // El código ya se usó: como al ingresar, la sesión sirve si nadie entró por otro lado.
    entro(app);
    await tocable('Ajustes');
    expect(leido()).not.toContain(T.crear);
  });
});
