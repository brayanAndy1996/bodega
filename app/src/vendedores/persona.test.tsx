// CA-15 (spec 023) · la pantalla de un vendedor y la pregunta de quitarle el acceso, caso por caso
// (contrato/valores.md, «Textos»: «María» y «Quitar»; docs/diseno 51 y 48 «recién quitada»).
import { router } from 'expo-router';
import { fireEvent } from 'expo-router/testing-library';

import {
  avanzar,
  avisos,
  campo,
  error,
  escribir,
  MENSAJE,
  nombresTocables,
  ocupados,
  prepararCelular,
} from '../acceso/tests/apoyo';
import { VENCIDA } from '../acceso/tests/plan';
import { EL_28, MARIA, MAXIMILIANO, ROSA } from '../acceso/tests/vendedores';
import { cerrarApp } from '../productos/tests/catalogo';
import { teclaAtras } from '../productos/tests/stock';
import { diceEnOrden, hayBoton, noDice, toqueSeco } from '../ventas/tests/anular';
import { boton, pulsar, seLee } from '../ventas/tests/pantallas';
import { apagado } from '../ventas/tests/sin-senal';
import { irA } from '../ventas/tests/ventas';
import {
  abrirComoDueno,
  enLaFila,
  enPersona,
  PIN,
  preguntando,
  quienes,
  type Servidor,
  T,
} from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: Servidor;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_28);
  servidor = prepararCelular();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const dados = () => servidor.de('dar_codigo_a_vendedor');
const quitados = () => servidor.de('quitar_vendedor');
const estadoDe = (id: string) => servidor.vendedores!.find((v) => v.id === id)!.estado;

describe('la pantalla de cada uno', () => {
  it('con acceso: su número, su estado y las dos cosas que se pueden hacer', async () => {
    const app = await enPersona(servidor);
    expect(app.getPathname()).toBe(`/vendedores/${MARIA.id}`);
    diceEnOrden('María', '900 000 002', T.uso, T.escribeTuPin, T.crearOtro, T.quitar);
    noDice(T.volverADar, T.pregunta('María'));
    const { props } = await campo(T.escribeTuPin);
    expect([props.value ?? '', Boolean(props.secureTextEntry)]).toEqual(['', true]);
    expect(avisos()).toEqual([]);
  });

  it('por entrar: también tiene acceso, y se le puede quitar', async () => {
    await enPersona(servidor, MAXIMILIANO);
    diceEnOrden('Maximiliano', '900 000 003', T.venceManana, T.crearOtro, T.quitar);
  });

  it.each(['sin_acceso', 'sin_acceso_por_plan'] as const)('%s: solo «Volver a darle acceso»', async (estado) => {
    await enPersona(servidor, { ...ROSA, estado }, [{ ...ROSA, estado }]);
    diceEnOrden('Rosa', '900 000 004', T.yaNo, T.escribeTuPin, T.volverADar);
    noDice(T.crearOtro, T.quitar);
  });

  it('por un enlace también se abre', async () => {
    await abrirComoDueno(servidor, { ruta: `/vendedores/${MARIA.id}` });
    await campo(T.escribeTuPin);
    diceEnOrden('María', '900 000 002', T.uso, T.crearOtro, T.quitar);
  });
});

describe('un enlace a quien no está', () => {
  it.each([
    ['ninguno', []],
    ['otros', [MAXIMILIANO, ROSA]],
  ])('lo dice, con «Volver» y nada más: hay %s', async (_, vendedores) => {
    const app = await abrirComoDueno(servidor, { ruta: `/vendedores/${MARIA.id}`, vendedores });
    await seLee(T.noEsta);
    expect(nombresTocables()).toEqual(['Volver']);
    noDice('Maximiliano', 'Rosa', T.escribeTuPin);
    await pulsar('Volver');
    expect(app.getPathname()).not.toBe(`/vendedores/${MARIA.id}`);
  });
});

describe('«Crear un código para su PIN» y «Volver a darle acceso»', () => {
  it('sin el PIN entero no sale nada; con él, solo el PIN', async () => {
    await enPersona(servidor);
    await pulsar(T.crearOtro);
    await escribir(T.escribeTuPin, '48021');
    await pulsar(T.crearOtro);
    expect(dados()).toEqual([]);
    await escribir(T.escribeTuPin, PIN);
    await pulsar(T.crearOtro);
    await seLee(T.codigoPara('María'), T.codigo);
    expect(dados().map((p) => [p.ruta, p.cuerpo])).toEqual([
      [`/v1/dueno/vendedores/${MARIA.id}/codigos-de-pin`, { pin: PIN }],
    ]);
  });

  it('a quien no lo tenía se le devuelve, y pasa arriba en la lista', async () => {
    await enPersona(servidor, ROSA, [MARIA, ROSA]);
    await escribir(T.escribeTuPin, PIN);
    await pulsar(T.volverADar);
    await seLee(T.codigoPara('Rosa'));
    expect(estadoDe(ROSA.id)).toBe('con_acceso');
    await pulsar(T.listo);
    if (hayBoton('Volver') && !quienes().length) await pulsar('Volver');
    await avanzar(300);
    await seLee(T.vendedores(2));
    noDice(T.sinAcceso, T.yaNo);
  });

  it.each<[string, () => void, string]>([
    ['PIN errado', () => (servidor.pinDelDueno = '111111'), MENSAJE.pinActualErrado],
    ['cinco errados', () =>
      servidor.responder('dar_codigo_a_vendedor', error(429, 'demasiados_intentos', MENSAJE.demasiados, 900)), MENSAJE.demasiados],
    ['el código 21 del día', () =>
      servidor.responder('dar_codigo_a_vendedor', error(429, 'demasiados_codigos', 'Hoy se crearon 20 códigos. Por seguridad, hay que esperar.', 3600)), 'Hoy se crearon 20 códigos.'],
    ['su número ya es de otra cuenta', () => servidor.conOtraCuenta.add(ROSA.celular), MENSAJE.numeroDeOtraCuenta],
    ['ya hay 10', () => (servidor.topeDeVendedores = 2), MENSAJE.topeDeVendedores],
    ['el plan bajó a Básico', () => (servidor.topeDeVendedores = 0), MENSAJE.planSinVendedores],
  ])('%s: el mensaje del servidor, y ningún código', async (_, poner, mensaje) => {
    await enPersona(servidor, ROSA);
    poner();
    await escribir(T.escribeTuPin, PIN);
    await pulsar(T.volverADar);
    await avanzar(300);
    await seLee(mensaje);
    noDice(T.codigoPara('Rosa'), T.codigo);
    expect(estadoDe(ROSA.id)).toBe('sin_acceso');
  });

  it('en «Solo ver», a quien tiene acceso sí se le da un código y sí se le quita', async () => {
    servidor.vence(VENCIDA);
    await enPersona(servidor);
    expect([apagado(T.crearOtro), apagado(T.quitar)]).toEqual([false, false]);
    await escribir(T.escribeTuPin, PIN);
    await pulsar(T.crearOtro);
    await seLee(T.codigoPara('María'), T.codigo);
  });

  it.each([
    ['con acceso', MARIA, T.crearOtro],
    ['sin acceso', ROSA, T.volverADar],
  ])('%s, sin respuesta: no se sabe si se creó; otro toque da otro', async (_, persona, dar) => {
    await enPersona(servidor, persona);
    await escribir(T.escribeTuPin, PIN);
    servidor.responder('dar_codigo_a_vendedor', 'se_pierde');
    await pulsar(dar);
    await avanzar(300);
    expect(avisos()).toEqual([T.noSabemosDelCodigo]);
    noDice(T.codigo);
    if (!(await campo(T.escribeTuPin)).props.value) await escribir(T.escribeTuPin, PIN);
    await pulsar(dar);
    await avanzar(300);
    await seLee(T.codigoPara(persona.nombre), '2222 3333 4444');
    noDice(T.noSabemosDelCodigo);
    expect(dados()).toHaveLength(2);
  });

  it('dos toques son un código', async () => {
    const soltar = servidor.retener('dar_codigo_a_vendedor');
    await enPersona(servidor);
    await escribir(T.escribeTuPin, PIN);
    const crear = await boton(T.crearOtro);
    await fireEvent.press(crear);
    await toqueSeco(crear);
    await avanzar(300);
    expect([dados().length, ocupados().length]).toEqual([1, 1]);
    soltar('normal');
    await avanzar(300);
    await seLee(T.codigo);
  });

  it('si la sesión del dueño ya no vale, va al ingreso con el motivo y sin código', async () => {
    const app = await enPersona(servidor);
    servidor.responder('dar_codigo_a_vendedor', error(401, 'sesion_cerrada', MENSAJE.pinRestablecido));
    await escribir(T.escribeTuPin, PIN);
    await pulsar(T.crearOtro);
    await avanzar(1000);
    expect(app.getPathname()).toBe('/ingreso');
    expect(avisos()).toEqual([MENSAJE.pinRestablecido]);
    noDice(T.codigo);
    expect([dados().length, router.canGoBack()]).toEqual([1, false]);
  });
});

describe('«Quitarle el acceso»', () => {
  it('pregunta antes, dice qué pasa y no pide el PIN', async () => {
    await preguntando(servidor);
    diceEnOrden(T.pregunta('María'), T.quePasa, T.si, T.no);
    expect(quitados()).toEqual([]);
  });

  it('«No» deja todo igual', async () => {
    await preguntando(servidor);
    await pulsar(T.no);
    noDice(T.pregunta('María'));
    expect([quitados(), estadoDe(MARIA.id)]).toEqual([[], 'con_acceso']);
    await boton(T.quitar);
  });

  it('el botón de atrás del celular la cierra como «No»: sin salir de María ni quitarla', async () => {
    const atras = teclaAtras();
    const app = await preguntando(servidor);
    await atras();
    noDice(T.pregunta('María'), T.si);
    expect(app.getPathname()).toBe(`/vendedores/${MARIA.id}`);
    expect([quitados(), estadoDe(MARIA.id)]).toEqual([[], 'con_acceso']);
    await pulsar(T.quitar);
    await seLee(T.pregunta('María'));
  });

  it('mientras se quita, el botón de atrás no hace nada: después se sabe en qué quedó', async () => {
    const atras = teclaAtras();
    const app = await preguntando(servidor);
    const soltar = servidor.retener('quitar_vendedor');
    await pulsar(T.si);
    await atras();
    await seLee(T.pregunta('María'), T.quitando);
    expect(app.getPathname()).toBe(`/vendedores/${MARIA.id}`);
    soltar('normal');
    await avanzar(500);
    await seLee(T.yaNoEntra('María'));
    expect(quitados()).toHaveLength(1);
  });

  it('dos toques seguidos en «Quitarle el acceso» solo preguntan', async () => {
    await enPersona(servidor);
    const quitar = await boton(T.quitar);
    await toqueSeco(quitar);
    await toqueSeco(quitar);
    await avanzar(700);
    await seLee(T.pregunta('María'));
    expect(quitados()).toEqual([]);
  });

  it('«Sí, quitar»: lo dice en la lista, con María entre los que no tienen acceso', async () => {
    const app = await preguntando(servidor);
    await pulsar(T.si);
    await avanzar(500);
    expect(quitados().map((p) => p.ruta)).toEqual([`/v1/dueno/vendedores/${MARIA.id}`]);
    expect(app.getPathname()).toBe('/vendedores');
    await seLee(T.yaNoEntra('María'));
    diceEnOrden(T.yaNoEntra('María'), T.sabeTuPin, T.cambiar, T.vendedores(1), 'Maximiliano', T.sinAcceso);
    await expect(enLaFila('María')).resolves.toBe(`María 900 000 002 ${T.yaNo}`);
    expect(quienes()).toEqual(expect.arrayContaining(['María', 'Rosa']));
    await pulsar(T.cambiar);
    expect(app.getPathname()).toBe('/cambiar-pin');
  });

  it('si era la última, la lista dice que ya no puede entrar y se puede agregar a otra', async () => {
    await preguntando(servidor, [MARIA]);
    await pulsar(T.si);
    await avanzar(500);
    diceEnOrden(T.yaNoEntra('María'), T.cambiar, T.nadieConAcceso, T.sinAcceso, T.yaNo);
    await boton(T.agregar);
  });

  it('mientras espera dice «Quitando…», y dos toques son un pedido', async () => {
    const soltar = servidor.retener('quitar_vendedor');
    await preguntando(servidor);
    const si = await boton(T.si);
    await fireEvent.press(si);
    await toqueSeco(si);
    await avanzar(300);
    await seLee(T.quitando);
    expect(quitados()).toHaveLength(1);
    soltar('normal');
    await avanzar(500);
    await seLee(T.yaNoEntra('María'));
  });

  it('sin respuesta lo dice con la pregunta puesta, y otra vez la quita', async () => {
    await preguntando(servidor);
    servidor.responder('quitar_vendedor', 'se_pierde');
    await pulsar(T.si);
    await avanzar(300);
    await seLee(T.pregunta('María'), T.sinRespuestaAlQuitar);
    noDice(T.quitando);
    await pulsar(T.si);
    await avanzar(500);
    await seLee(T.yaNoEntra('María'));
    expect(quitados()).toHaveLength(2);
  });

  it('si la sesión del dueño ya no vale, va al ingreso con el motivo', async () => {
    const app = await preguntando(servidor);
    servidor.responder('quitar_vendedor', error(401, 'sesion_cerrada', MENSAJE.pinRestablecido));
    await pulsar(T.si);
    await avanzar(1000);
    expect(app.getPathname()).toBe('/ingreso');
    await seLee(MENSAJE.pinRestablecido);
  });
});
