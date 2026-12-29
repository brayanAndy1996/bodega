// «Mi plan» y su fila en «Ajustes» (spec 022, CA-15, CA-19 y CA-20; contrato/valores.md, «Textos»; docs/diseno 47 y
// 18g).
import type { MiSuscripcion } from '@mi-bodega/cliente';
import { Linking } from 'react-native';

import {
  avanzar,
  error,
  MENSAJE,
  nombresTocables,
  prepararCelular,
  volverDelFondo,
} from '../acceso/tests/apoyo';
import { SOLO_DEL_SERVIDOR } from '../acceso/tests/celulares';
import {
  AL_DIA,
  EN_GRACIA,
  EN_PRUEBA,
  RECIEN_BASICO,
  TERMINA_PRONTO,
  VENCIDA,
} from '../acceso/tests/plan';
import { cerrarApp } from '../productos/tests/catalogo';
import { dice, diceEnOrden, hayBoton, noDice, tituloALaVista } from '../ventas/tests/anular';
import { arrancar, HOY, pulsar, seLee } from '../ventas/tests/pantallas';
import { irA, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import { abrir, abrirVencida, enterarse, T } from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const RUTA = '/mi-plan';
const conPlan = async (suscripcion: MiSuscripcion) => {
  servidor.suscripcion = suscripcion;
  const app = await abrir(servidor, RUTA);
  if (!tituloALaVista(T.miPlan)) throw new Error('falta la pantalla /mi-plan');
  return app;
};
const PARA_SEGUIR = [T.paraSeguir, T.habla];

describe('CA-19 · «Mi plan», fila por fila', () => {
  it.each<[string, MiSuscripcion, string[]]>([
    ['en prueba', EN_PRUEBA, ['Plan Negocio', 'En prueba', T.prueba, T.incluye, T.cinco, T.losDos, T.hayBasico]],
    ['activa', TERMINA_PRONTO, ['Plan Negocio', 'Activo', T.activa, T.incluye, T.cinco, T.losDos, T.hayBasico]],
    ['activa, Básico', RECIEN_BASICO, ['Plan Básico', 'Activo', T.activa, T.incluye, T.uno, T.losDos, T.hayNegocio]],
    ['en gracia', EN_GRACIA, ['Plan Negocio', 'Terminó', T.gracia, T.incluye, T.cinco, T.losDos, T.hayBasico]],
    ['en «Solo ver»', VENCIDA, ['Plan Negocio', 'Solo ver', T.soloVer, T.incluye, T.cinco, T.losDos, T.hayBasico]],
  ])('%s', async (_, suscripcion, textos) => {
    await conPlan(suscripcion);
    diceEnOrden(T.miPlan, ...textos, ...PARA_SEGUIR, T.escribir);
    expect(nombresTocables().sort()).toEqual([T.escribir, 'Volver']);
    // Solo lo de su plan.
    const otros = suscripcion.plan === 'basico' ? [T.cinco, T.hayBasico] : [T.uno, T.hayNegocio];
    noDice(...otros, T.paraVer);
  });

  it('en gracia tras la prueba, con las fechas de la prueba', async () => {
    await conPlan({ ...EN_GRACIA, ultimo_dia: '2027-01-06', vende_hasta: '2027-01-11' });
    dice('Terminó el 6 de enero de 2027. Puedes seguir vendiendo hasta el 11 de enero de 2027.');
  });

  it('CA-15 · con el celular 2 años adelantado dice lo mismo', async () => {
    servidor.suscripcion = TERMINA_PRONTO;
    await abrir(servidor, RUTA, TIENDA_POR_KILO, HOY + 730 * 86_400_000);
    await seLee(T.activa, 'Activo');
  });
});

describe('CA-19 · «Escribir por WhatsApp»', () => {
  it('se abre con el contacto de la ayuda y el mensaje puesto', async () => {
    const abrirEnlace = jest.spyOn(Linking, 'openURL').mockReset().mockResolvedValue(undefined);
    await conPlan(VENCIDA);
    await pulsar(T.escribir);
    expect(abrirEnlace.mock.calls).toEqual([
      [`https://wa.me/51900000009?text=${encodeURIComponent(T.mensaje)}`],
    ]);
  });

  it.each<[string, string | null]>([
    ['sin contacto', null],
    ['con uno que no son 9 cifras', '51900000009'],
  ])('%s no hay botón, y lo demás sigue', async (_, contacto) => {
    servidor.contacto = contacto;
    await conPlan(TERMINA_PRONTO);
    dice(T.activa, ...PARA_SEGUIR);
    expect(hayBoton(T.escribir)).toBe(false);
  });
});

describe('CA-20 · cambia al activar otro, sin cerrar la app', () => {
  it('de «Solo ver» a Básico, con la pantalla abierta: solo', async () => {
    await abrirVencida(servidor, RUTA);
    await seLee(T.soloVer);
    servidor.activan(RECIEN_BASICO);
    await enterarse();
    await seLee('Plan Básico', 'Activo', T.activa);
    noDice(T.soloVer, 'Plan Negocio');
  });

  it('de Negocio a Básico, al volver a la app', async () => {
    await conPlan(TERMINA_PRONTO);
    dice('Plan Negocio');
    servidor.activan(RECIEN_BASICO);
    await volverDelFondo(61);
    await seLee('Plan Básico', T.uno);
  });
});

describe('cuando no se puede ver', () => {
  it('sin internet lo dice, y «Probar de nuevo» lo trae', async () => {
    servidor.cortado = true;
    servidor.suscripcion = TERMINA_PRONTO;
    await abrir(servidor, RUTA);
    await avanzar(1000);
    await seLee(T.miPlan, T.paraVer);
    noDice('Plan Negocio', T.incluye);
    await pulsar(T.probar);
    await seLee(T.paraVer);
    servidor.cortado = false;
    await pulsar(T.probar);
    await avanzar(300);
    await seLee(T.activa);
    noDice(T.paraVer);
  });

  it('CA-1 · a quien no es el dueño, aunque llegue por un enlace: el mensaje del servidor, y nada más', async () => {
    servidor.esVendedor = true;
    servidor.suscripcion = TERMINA_PRONTO;
    await abrir(servidor, RUTA);
    await seLee(T.miPlan, MENSAJE.soloDueno);
    noDice('Plan ', 'Negocio', 'febrero', T.incluye);
  });

  it('CA-19 · con un 403, el mensaje es el que mande el servidor y no uno de la app', async () => {
    servidor.responder('ver_suscripcion', error(403, 'solo_dueno', SOLO_DEL_SERVIDOR));
    await abrir(servidor, RUTA);
    await seLee(T.miPlan, SOLO_DEL_SERVIDOR);
    noDice(MENSAJE.soloDueno, T.incluye, T.paraVer);
  });

  it('por un enlace sin haber entrado no se ve ni se pide', async () => {
    servidor.suscripcion = TERMINA_PRONTO;
    const app = await arrancar(HOY, RUTA);
    await avanzar(1000);
    expect(app.getPathname()).toBe('/');
    expect(servidor.de('ver_suscripcion')).toEqual([]);
    noDice('Plan ', T.incluye);
  });
});

describe('CA-19 · la fila de «Ajustes»', () => {
  it.each<[string, MiSuscripcion, string]>([
    ['Negocio', TERMINA_PRONTO, 'Negocio, hasta el 6 de febrero'],
    ['Básico', RECIEN_BASICO, 'Básico, hasta el 6 de febrero'],
    ['en prueba', EN_PRUEBA, 'Negocio, hasta el 6 de enero'],
    ['lejos de vencer', AL_DIA, 'Negocio, hasta el 30 de junio'],
  ])('%s: va tras el nombre de la bodega y abre «Mi plan»', async (_, suscripcion, detalle) => {
    servidor.suscripcion = suscripcion;
    const app = await abrir(servidor, '/ajustes');
    diceEnOrden('Nombre de tu bodega', T.miPlan, detalle, 'Nombres automáticos');
    await pulsar(T.miPlan);
    expect(app.getPathname()).toBe(RUTA);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/ajustes');
  });

  it('sin saberlo, y sin internet, invita a mirarlo', async () => {
    servidor.cortado = true;
    const app = await abrir(servidor, '/ajustes');
    diceEnOrden(T.miPlan, T.sinSaberlo);
    await pulsar(T.miPlan);
    expect(app.getPathname()).toBe(RUTA);
    await seLee(T.paraVer);
  });

  it('está aunque no se sepa si es el dueño, y se quita cuando un 403 dice que no lo es', async () => {
    servidor.esVendedor = true;
    const soltar = servidor.retener('ver_suscripcion');
    await abrir(servidor, '/ajustes');
    diceEnOrden('Nombre de tu bodega', T.miPlan, T.sinSaberlo, 'Nombres automáticos');
    soltar('normal');
    await avanzar(300);
    expect(hayBoton(T.miPlan)).toBe(false);
    noDice(T.miPlan, T.sinSaberlo);
    // Las demás siguen.
    expect([hayBoton('Cambiar mi PIN'), hayBoton('Salir')]).toEqual([true, true]);
  });

  it('un 503 no la quita', async () => {
    servidor.responder('ver_suscripcion', error(503, 'no_disponible', MENSAJE.noDisponible));
    await abrir(servidor, '/ajustes');
    diceEnOrden(T.miPlan, T.sinSaberlo);
    expect(hayBoton(T.miPlan)).toBe(true);
  });
});
