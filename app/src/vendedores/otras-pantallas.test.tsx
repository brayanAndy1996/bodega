// CA-15 (spec 023) · los textos nuevos de las pantallas que ya estaban (contrato/valores.md, «Textos»: desde
// «Celulares» hasta «Mi plan»; docs/diseno 01d y 32c). Los del panel, en `panel/src/tests/vendedores.test.tsx`.
import type { CelularAbierto, MiSuscripcion } from '@mi-bodega/cliente';

import {
  aLaVista,
  avanzar,
  campo,
  escribir,
  MENSAJE,
  prepararCelular,
} from '../acceso/tests/apoyo';
import { ESTE, MOTO, REDMI } from '../acceso/tests/celulares';
import { AL_DIA, RECIEN_BASICO, VENCIDA } from '../acceso/tests/plan';
import { TEXTO_021 } from '../acceso/tests/pin-olvidado';
import { EL_28, MARIA, MAXIMILIANO } from '../acceso/tests/vendedores';
import { CARMEN, JULIO } from '../clientes/tests/clientes';
import { T as PLAN } from '../plan/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { nombreLeido } from '../productos/tests/stock';
import { diceEnOrden, hayBoton, noDice } from '../ventas/tests/anular';
import { arrancar, boton, pulsar, seLee } from '../ventas/tests/pantallas';
import { colaDe } from '../ventas/tests/sin-senal';
import { celularCerrado } from '../ventas/tests/marcadas';
import { GASEOSA, irA } from '../ventas/tests/ventas';
import {
  abrirComoDueno,
  abrirComoVendedor,
  CODIGO,
  mensajeAlVendedor,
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

describe('«Celulares con tu cuenta»', () => {
  const con = (celular: CelularAbierto, persona: string | null) => ({ ...celular, persona });

  it('el de un vendedor dice de quién es, bajo el modelo; los del dueño, no', async () => {
    servidor.celulares = [ESTE, con(REDMI, 'María'), con(MOTO, null)];
    await abrirComoDueno(servidor, { ruta: '/celulares' });
    await seLee('Redmi 23053RN02A');
    diceEnOrden('Redmi 23053RN02A', 'María', 'Se usó', 'Entró el 2 de diciembre', 'Motorola moto g54', 'Se usó');
    expect(aLaVista().filter((e) => e.type === 'Text' && nombreLeido(e) === 'María')).toHaveLength(1);
    // Quien no ve la pantalla también lo oye, y el botón de cerrar sigue siendo el de ese celular.
    const oidas = aLaVista()
      .map((e) => String(e.props.accessibilityLabel ?? ''))
      .filter((nombre) => /^Redmi/.test(nombre));
    expect(oidas.join()).toContain('María');
    await boton('Cerrar Redmi 23053RN02A');
  });
});

describe('la bienvenida', () => {
  it('«Tengo un código» lleva a crear el PIN', async () => {
    const app = await arrancar(EL_28);
    await seLee('Empezar');
    diceEnOrden('Empezar', 'Ya tengo cuenta', T.tengoUnCodigo);
    await pulsar(T.tengoUnCodigo);
    expect(app.getPathname()).toBe('/crear-pin');
    await campo(TEXTO_021.codigo);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/');
  });

  it('también con ventas de este celular por enviar', async () => {
    celularCerrado(servidor, colaDe(2, GASEOSA, EL_28));
    servidor.cortado = true;
    await arrancar(EL_28);
    await avanzar(1000);
    await seLee('Faltan enviar 2 ventas');
    await boton(T.tengoUnCodigo);
  });
});

describe('«Olvidé mi PIN»', () => {
  it.each([
    ['con contacto', '900000009'],
    ['sin contacto', null],
  ])('le dice a un vendedor a quién pedirle el código, %s', async (_, contacto) => {
    servidor.contacto = contacto;
    await arrancar(EL_28, '/pin-olvidado');
    await avanzar(500);
    await seLee(TEXTO_021.olvide, T.eresVendedor);
    // Lo de antes sigue.
    await seLee(TEXTO_021.perdisteElChip, TEXTO_021.noSePierden);
  });
});

describe('«Inicio», una vez, a quien entró con un código', () => {
  async function entraCon(celular: string, codigo = CODIGO) {
    const app = await arrancar(EL_28);
    await pulsar(T.tengoUnCodigo);
    await escribir(TEXTO_021.celular, celular);
    await escribir(TEXTO_021.codigo, mensajeAlVendedor('María', codigo.replace(/(....)(?=.)/g, '$1 ')));
    await escribir(TEXTO_021.pin, '135790');
    await escribir(TEXTO_021.repite, '135790');
    await pulsar(TEXTO_021.boton);
    await avanzar(1000);
    expect(app.getPathname()).toBe('/inicio');
    return app;
  }

  it('a un vendedor: ya vale su PIN, sin nombrar al administrador, y no vuelve a salir', async () => {
    servidor.vendedores = [{ ...MARIA, estado: 'por_entrar', usado: null, codigo_vence: EL_28 + 1 }];
    servidor.crearCodigo('900000002', CODIGO, EL_28);
    await entraCon('900 000 002');
    await seLee(T.yaVale);
    noDice('administrador', 'restableció', 'PIN nuevo');
    expect(servidor.vendedores[0]).toMatchObject({ estado: 'con_acceso' });
    await pulsar('Productos');
    await pulsar('Inicio');
    noDice(T.yaVale);
    expect(servidor.delDueno()).toEqual([]);
  });

  it('al dueño, el de siempre', async () => {
    servidor.vendedores = [MARIA];
    servidor.crearCodigo('900000001', CODIGO, EL_28);
    await entraCon('900 000 001');
    await seLee('Ya vale tu PIN nuevo. El administrador lo restableció hoy, 10:40 a. m.');
    noDice(T.yaVale);
  });
});

describe('«Cuenta» de quien no tiene celular', () => {
  it.each([
    ['a un vendedor: a quién pedirlo', abrirComoVendedor, true],
    ['al dueño, lo de siempre', (s: Servidor, ruta: string) => abrirComoDueno(s, { ruta }), false],
  ])('%s', async (_, abrir, aVendedor) => {
    servidor.clientes = [CARMEN, JULIO];
    await abrir(servidor, `/cuenta/${JULIO.id}`);
    await seLee('Don Julio del 302', 'Recordar por WhatsApp');
    if (aVendedor) await seLee(T.paraRecordarle);
    else noDice(T.paraRecordarle);
  });

  it('con celular no lo dice', async () => {
    servidor.clientes = [CARMEN];
    await abrirComoVendedor(servidor, `/cuenta/${CARMEN.id}`);
    await seLee('Sra. Carmen', 'Recordar por WhatsApp');
    noDice(T.paraRecordarle);
  });
});

describe('«Mi plan», qué incluye', () => {
  it.each<[string, MiSuscripcion, string, string, string]>([
    ['Negocio', AL_DIA, PLAN.cinco, T.hasta10, T.sinVendedores],
    ['Negocio en «Solo ver»', VENCIDA, PLAN.cinco, T.hasta10, T.sinVendedores],
    ['Básico', RECIEN_BASICO, PLAN.uno, T.sinVendedores, T.hasta10],
  ])('%s: los vendedores, tras los celulares', async (_, suscripcion, celulares, dice, no) => {
    servidor.suscripcion = suscripcion;
    await abrirComoDueno(servidor, { ruta: '/mi-plan' });
    await seLee(PLAN.incluye);
    diceEnOrden(PLAN.incluye, celulares, dice, PLAN.losDos);
    noDice(no);
  });
});

it('«Vendedores» del dueño no se ve en la app de un vendedor ni en la bienvenida', async () => {
  await abrirComoVendedor(servidor, '/ajustes');
  await seLee('Cambiar mi PIN');
  noDice(MAXIMILIANO.nombre, T.titulo);
  expect(hayBoton(T.titulo)).toBe(false);
  noDice(MENSAJE.soloDueno);
});
